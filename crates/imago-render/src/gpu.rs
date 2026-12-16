use crate::atlas::Atlas;
use crate::draw::{DrawList, ImageId, Prim};
use crate::fonts::Fonts;
use crate::geom::Color;
use anyhow::{anyhow, Context, Result};
use std::sync::Arc;
use wgpu::util::DeviceExt;

const SHADER: &str = r#"
struct U { size: vec2<f32>, pad: vec2<f32> };
@group(0) @binding(0) var<uniform> u: U;
@group(1) @binding(0) var tex: texture_2d<f32>;
@group(1) @binding(1) var smp: sampler;
struct VOut { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32>, @location(1) color: vec4<f32> };
@vertex fn vs(@location(0) p: vec2<f32>, @location(1) uv: vec2<f32>, @location(2) c: vec4<f32>) -> VOut {
    var o: VOut;
    o.pos = vec4<f32>(p.x / u.size.x * 2.0 - 1.0, 1.0 - p.y / u.size.y * 2.0, 0.0, 1.0);
    o.uv = uv;
    o.color = c;
    return o;
}
@fragment fn fs(i: VOut) -> @location(0) vec4<f32> {
    return textureSample(tex, smp, i.uv) * i.color;
}
"#;

const ATLAS_SIZE: u32 = 2048;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    pos: [f32; 2],
    uv: [f32; 2],
    color: [u8; 4],
}

#[derive(Clone, Copy, PartialEq)]
enum Tex {
    Atlas,
    Image(u32),
}

struct Batch {
    tex: Tex,
    scissor: [u32; 4],
    start: u32,
    end: u32,
}

struct GpuImage {
    texture: wgpu::Texture,
    bind: wgpu::BindGroup,
    w: u32,
    h: u32,
}

struct SurfaceState {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
}

/// Renderer 2D sobre wgpu. Dibuja `DrawList` en la ventana o en una textura fuera de pantalla.
pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    format: wgpu::TextureFormat,
    samples: u32,
    uniform: wgpu::Buffer,
    uniform_bind: wgpu::BindGroup,
    tex_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    atlas_tex: wgpu::Texture,
    atlas_bind: wgpu::BindGroup,
    atlas: Atlas,
    images: Vec<Option<GpuImage>>,
    vbuf: wgpu::Buffer,
    vcap: u64,
    surface: Option<SurfaceState>,
    msaa: Option<(wgpu::TextureView, u32, u32)>,
    adapter_name: String,
}

impl Renderer {
    /// Renderer sin ventana (pruebas, capturas y exportación).
    pub fn headless() -> Result<Renderer> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            force_fallback_adapter: false,
            compatible_surface: None,
            apply_limit_buckets: false,
        }))
        .map_err(|e| anyhow!("no hay adaptador gráfico: {e}"))?;
        Self::build(adapter, wgpu::TextureFormat::Rgba8Unorm, None)
    }

    /// Renderer para una ventana de winit.
    pub fn windowed(window: Arc<winit::window::Window>) -> Result<Renderer> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let size = window.inner_size();
        let surface = instance.create_surface(window).context("no se pudo crear la superficie de la ventana")?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            force_fallback_adapter: false,
            compatible_surface: Some(&surface),
            apply_limit_buckets: false,
        }))
        .map_err(|e| anyhow!("no hay adaptador gráfico compatible: {e}"))?;
        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| !f.has_srgb_suffix())
            .or_else(|| caps.formats.first().copied())
            .ok_or_else(|| anyhow!("la superficie no ofrece formatos"))?;
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            desired_maximum_frame_latency: 2,
            alpha_mode: caps.alpha_modes.first().copied().unwrap_or(wgpu::CompositeAlphaMode::Auto),
            view_formats: vec![],
        };
        Self::build(adapter, format, Some((surface, config)))
    }

    fn build(adapter: wgpu::Adapter, format: wgpu::TextureFormat, surface: Option<(wgpu::Surface<'static>, wgpu::SurfaceConfiguration)>) -> Result<Renderer> {
        let adapter_name = adapter.get_info().name;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("imago"),
            required_limits: wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
            ..Default::default()
        }))
        .context("no se pudo abrir el dispositivo gráfico")?;
        let samples = if adapter.get_texture_format_features(format).flags.sample_count_supported(4) { 4 } else { 1 };

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("imago-2d"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let uniform_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                count: None,
            }],
        });
        let tex_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&uniform_layout), Some(&tex_layout)],
            immediate_size: 0,
        });
        let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Unorm8x4];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("imago-2d"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Vertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &attrs,
                })],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState { count: samples, mask: !0, alpha_to_coverage_enabled: false },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let uniform = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(&[1.0f32, 1.0, 0.0, 0.0]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let uniform_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &uniform_layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() }],
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let atlas_tex = make_texture(&device, ATLAS_SIZE, ATLAS_SIZE);
        let atlas_bind = make_bind(&device, &tex_layout, &atlas_tex, &sampler);
        let vcap = 1 << 20;
        let vbuf = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: vcap,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let surface = surface.map(|(surface, config)| {
            surface.configure(&device, &config);
            SurfaceState { surface, config }
        });
        Ok(Renderer {
            device,
            queue,
            pipeline,
            format,
            samples,
            uniform,
            uniform_bind,
            tex_layout,
            sampler,
            atlas_tex,
            atlas_bind,
            atlas: Atlas::new(ATLAS_SIZE),
            images: Vec::new(),
            vbuf,
            vcap,
            surface,
            msaa: None,
            adapter_name,
        })
    }

    /// Nombre del adaptador gráfico en uso.
    pub fn adapter_name(&self) -> &str {
        &self.adapter_name
    }

    /// Cambia el tamaño de la superficie; ignora 0×0 (ventana minimizada).
    pub fn resize(&mut self, w: u32, h: u32) {
        if w == 0 || h == 0 {
            return;
        }
        if let Some(s) = &mut self.surface {
            s.config.width = w;
            s.config.height = h;
            s.surface.configure(&self.device, &s.config);
        }
    }

    /// Sube una imagen RGBA8 (sin premultiplicar).
    pub fn create_image(&mut self, w: u32, h: u32, rgba: &[u8]) -> ImageId {
        let (w, h) = (w.max(1), h.max(1));
        let texture = make_texture(&self.device, w, h);
        write_rgba(&self.queue, &texture, 0, 0, w, h, rgba);
        let bind = make_bind(&self.device, &self.tex_layout, &texture, &self.sampler);
        let img = GpuImage { texture, bind, w, h };
        if let Some(i) = self.images.iter().position(|s| s.is_none()) {
            self.images[i] = Some(img);
            ImageId(i as u32)
        } else {
            self.images.push(Some(img));
            ImageId(self.images.len() as u32 - 1)
        }
    }

    /// Reemplaza los píxeles de una imagen (la recrea si cambia el tamaño).
    pub fn update_image(&mut self, id: ImageId, w: u32, h: u32, rgba: &[u8]) {
        let (w, h) = (w.max(1), h.max(1));
        let same = matches!(self.images.get(id.0 as usize), Some(Some(g)) if g.w == w && g.h == h);
        if same {
            if let Some(Some(g)) = self.images.get(id.0 as usize) {
                write_rgba(&self.queue, &g.texture, 0, 0, w, h, rgba);
            }
        } else if let Some(slot) = self.images.get_mut(id.0 as usize) {
            let texture = make_texture(&self.device, w, h);
            write_rgba(&self.queue, &texture, 0, 0, w, h, rgba);
            let bind = make_bind(&self.device, &self.tex_layout, &texture, &self.sampler);
            *slot = Some(GpuImage { texture, bind, w, h });
        }
    }

    pub fn remove_image(&mut self, id: ImageId) {
        if let Some(slot) = self.images.get_mut(id.0 as usize) {
            *slot = None;
        }
    }

    /// Dibuja en la ventana. Devuelve `false` si no se pudo presentar este cuadro (se reintenta en el siguiente).
    pub fn render(&mut self, dl: &DrawList, fonts: &Fonts, scale: f32, clear: Color) -> Result<bool> {
        let Some(s) = &self.surface else { return Err(anyhow!("renderer sin ventana")) };
        let (w, h) = (s.config.width, s.config.height);
        let frame = match s.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                s.surface.configure(&self.device, &s.config);
                return Ok(false);
            }
            wgpu::CurrentSurfaceTexture::Validation => return Err(anyhow!("error de validación al adquirir el cuadro")),
            _ => return Ok(false),
        };
        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
        self.draw(dl, fonts, scale, clear, &view, w, h);
        self.queue.present(frame);
        Ok(true)
    }

    /// Dibuja fuera de pantalla y devuelve los píxeles RGBA8 (`w × h`).
    pub fn render_offscreen(&mut self, dl: &DrawList, fonts: &Fonts, w: u32, h: u32, scale: f32, clear: Color) -> Vec<u8> {
        let (w, h) = (w.max(1), h.max(1));
        let target = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("offscreen"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        self.draw(dl, fonts, scale, clear, &view, w, h);
        let row = (w * 4).div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let buf = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (row * h) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = self.device.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo { texture: &target, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            wgpu::TexelCopyBufferInfo {
                buffer: &buf,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(h) },
            },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        self.queue.submit([enc.finish()]);
        let slice = buf.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
        let Ok(data) = slice.get_mapped_range() else { return vec![0; (w * h * 4) as usize] };
        let bgra = matches!(self.format, wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb);
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            let line = &data[(y * row) as usize..(y * row + w * 4) as usize];
            if bgra {
                for p in line.as_chunks::<4>().0 {
                    out.extend_from_slice(&[p[2], p[1], p[0], p[3]]);
                }
            } else {
                out.extend_from_slice(line);
            }
        }
        drop(data);
        buf.unmap();
        out
    }

    fn msaa_view(&mut self, w: u32, h: u32) -> Option<wgpu::TextureView> {
        if self.samples == 1 {
            return None;
        }
        if !matches!(&self.msaa, Some((_, mw, mh)) if *mw == w && *mh == h) {
            let tex = self.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("msaa"),
                size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: self.samples,
                dimension: wgpu::TextureDimension::D2,
                format: self.format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            self.msaa = Some((tex.create_view(&wgpu::TextureViewDescriptor::default()), w, h));
        }
        self.msaa.as_ref().map(|(v, _, _)| v.clone())
    }

    #[allow(clippy::too_many_arguments)]
    fn draw(&mut self, dl: &DrawList, fonts: &Fonts, scale: f32, clear: Color, target: &wgpu::TextureView, w: u32, h: u32) {
        let (verts, batches) = match self.tessellate(dl, fonts, scale, w, h) {
            Some(r) => r,
            None => {
                // Atlas lleno a mitad de cuadro: se vacía y se reconstruye el cuadro entero.
                self.atlas.reset();
                self.tessellate(dl, fonts, scale, w, h).unwrap_or_default()
            }
        };
        for up in self.atlas.uploads.drain(..) {
            write_rgba(&self.queue, &self.atlas_tex, up.x, up.y, up.w, up.h, &up.rgba);
        }
        self.queue.write_buffer(&self.uniform, 0, bytemuck::cast_slice(&[w as f32, h as f32, 0.0, 0.0]));
        let bytes: &[u8] = bytemuck::cast_slice(&verts);
        if bytes.len() as u64 > self.vcap {
            self.vcap = (bytes.len() as u64).next_power_of_two();
            self.vbuf = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: self.vcap,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        if !bytes.is_empty() {
            self.queue.write_buffer(&self.vbuf, 0, bytes);
        }
        let msaa = self.msaa_view(w, h);
        let mut enc = self.device.create_command_encoder(&Default::default());
        {
            let c = wgpu::Color { r: clear[0] as f64 / 255.0, g: clear[1] as f64 / 255.0, b: clear[2] as f64 / 255.0, a: 1.0 };
            let (view, resolve) = match &msaa {
                Some(m) => (m, Some(target)),
                None => (target, None),
            };
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: resolve,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(c), store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.uniform_bind, &[]);
            pass.set_vertex_buffer(0, self.vbuf.slice(..));
            for b in &batches {
                let bind = match b.tex {
                    Tex::Atlas => &self.atlas_bind,
                    Tex::Image(i) => match self.images.get(i as usize) {
                        Some(Some(g)) => &g.bind,
                        _ => continue,
                    },
                };
                pass.set_bind_group(1, bind, &[]);
                pass.set_scissor_rect(b.scissor[0], b.scissor[1], b.scissor[2], b.scissor[3]);
                pass.draw(b.start..b.end, 0..1);
            }
        }
        self.queue.submit([enc.finish()]);
    }

    /// Convierte la lista en vértices y lotes. `None` si el atlas se llenó.
    fn tessellate(&mut self, dl: &DrawList, fonts: &Fonts, scale: f32, w: u32, h: u32) -> Option<(Vec<Vertex>, Vec<Batch>)> {
        let mut verts: Vec<Vertex> = Vec::with_capacity(dl.prims.len() * 4);
        let mut batches: Vec<Batch> = Vec::new();
        let white = self.atlas.white_uv();
        let scissor_of = |clip: u16| -> [u32; 4] {
            let r = dl.clips[clip as usize];
            let x0 = (r.x * scale).round().clamp(0.0, w as f32) as u32;
            let y0 = (r.y * scale).round().clamp(0.0, h as f32) as u32;
            let x1 = (r.right() * scale).round().clamp(0.0, w as f32) as u32;
            let y1 = (r.bottom() * scale).round().clamp(0.0, h as f32) as u32;
            [x0, y0, x1.saturating_sub(x0), y1.saturating_sub(y0)]
        };
        for (prim, clip) in &dl.prims {
            let scissor = scissor_of(*clip);
            if scissor[2] == 0 || scissor[3] == 0 {
                continue;
            }
            let tex = match prim {
                Prim::Image { id, .. } => Tex::Image(id.0),
                _ => Tex::Atlas,
            };
            let start = verts.len() as u32;
            match prim {
                Prim::Tri(p, c) => {
                    for q in p {
                        verts.push(Vertex { pos: [q[0] * scale, q[1] * scale], uv: white, color: *c });
                    }
                }
                Prim::Glyph { font, px, ch, x, baseline, color } => {
                    let e = match self.atlas.get(fonts, *font, *ch, px * scale) {
                        Ok(Some(e)) => e,
                        Ok(None) => continue,
                        Err(()) => return None,
                    };
                    let gx = (x * scale + e.xmin).round();
                    let gy = (baseline * scale).round() - e.top;
                    quad(&mut verts, [gx, gy, gx + e.w, gy + e.h], e.uv, *color);
                }
                Prim::Image { rect, uv, tint, .. } => {
                    let r = [rect.x * scale, rect.y * scale, rect.right() * scale, rect.bottom() * scale];
                    quad(&mut verts, r, *uv, *tint);
                }
            }
            let end = verts.len() as u32;
            match batches.last_mut() {
                Some(b) if b.tex == tex && b.scissor == scissor && b.end == start => b.end = end,
                _ => batches.push(Batch { tex, scissor, start, end }),
            }
        }
        Some((verts, batches))
    }
}

fn quad(v: &mut Vec<Vertex>, r: [f32; 4], uv: [f32; 4], color: Color) {
    let p = [[r[0], r[1]], [r[2], r[1]], [r[2], r[3]], [r[0], r[3]]];
    let t = [[uv[0], uv[1]], [uv[2], uv[1]], [uv[2], uv[3]], [uv[0], uv[3]]];
    for i in [0, 1, 2, 0, 2, 3] {
        v.push(Vertex { pos: p[i], uv: t[i], color });
    }
}

fn make_texture(device: &wgpu::Device, w: u32, h: u32) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}

fn make_bind(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, tex: &wgpu::Texture, sampler: &wgpu::Sampler) -> wgpu::BindGroup {
    let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(sampler) },
        ],
    })
}

fn write_rgba(queue: &wgpu::Queue, tex: &wgpu::Texture, x: u32, y: u32, w: u32, h: u32, rgba: &[u8]) {
    if rgba.len() < (w * h * 4) as usize {
        return;
    }
    queue.write_texture(
        wgpu::TexelCopyTextureInfo { texture: tex, mip_level: 0, origin: wgpu::Origin3d { x, y, z: 0 }, aspect: wgpu::TextureAspect::All },
        rgba,
        wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: Some(h) },
        wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
    );
}
