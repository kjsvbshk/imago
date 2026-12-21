//! IMAGO Studio — editor nativo de arte de caracteres (winit + wgpu, interfaz propia).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod brand;
mod export;
mod settings;
mod state;
mod view;

use anyhow::{Context, Result};
use imago_render::{Fonts, Renderer};
use imago_ui::{theme, Cursor, Input, Key, Mods};
use settings::Settings;
use state::{App, Request};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key as WKey, NamedKey};
use winit::window::{CursorIcon, ResizeDirection, Window, WindowId};

struct Args {
    screenshot: Option<PathBuf>,
    settings: bool,
    theme: Option<String>,
    frame: Option<u32>,
    open: Option<PathBuf>,
    size: (u32, u32),
    splash: bool,
    menu: Option<String>,
    video: bool,
    template: bool,
    new_dialog: bool,
    shortcuts: bool,
    radial: bool,
    tutorial: Option<usize>,
    settings_tab: Option<usize>,
    splash_at: Option<f32>,
}

fn parse_args() -> Args {
    let mut a = Args { screenshot: None, settings: false, theme: None, frame: None, open: None, size: (1440, 900), splash: false, menu: None, video: false, template: false, new_dialog: false, shortcuts: false, radial: false, tutorial: None, settings_tab: None, splash_at: None };
    let mut it = std::env::args().skip(1);
    while let Some(x) = it.next() {
        match x.as_str() {
            "--screenshot" => a.screenshot = it.next().map(PathBuf::from),
            "--settings" => a.settings = true,
            "--settings-tab" => {
                a.settings = true;
                a.settings_tab = it.next().and_then(|s| s.parse::<usize>().ok()).map(|n| n.saturating_sub(1));
            }
            "--splash" => a.splash = true,
            "--splash-at" => {
                a.splash = true;
                a.splash_at = it.next().and_then(|s| s.parse().ok());
            }
            "--theme" => a.theme = it.next(),
            "--frame" => a.frame = it.next().and_then(|s| s.parse().ok()),
            "--menu" => a.menu = it.next(),
            "--video" => a.video = true,
            "--template" => a.template = true,
            "--new" => a.new_dialog = true,
            "--shortcuts" => a.shortcuts = true,
            "--radial" => a.radial = true,
            "--tutorial" => a.tutorial = it.next().and_then(|s| s.parse::<usize>().ok()).map(|n| n.saturating_sub(1)),
            "--size" => {
                if let Some((w, h)) = it.next().and_then(|s| s.split_once('x').map(|(w, h)| (w.parse().ok(), h.parse().ok()))) {
                    if let (Some(w), Some(h)) = (w, h) {
                        a.size = (w, h);
                    }
                }
            }
            "--help" | "-h" => {
                println!("imago-studio [archivo] [--screenshot salida.png [--settings] [--splash] [--new] [--shortcuts] [--radial] [--tutorial n] [--video] [--template] [--theme id] [--frame n] [--size 1440x900] [--menu Nombre]]");
                std::process::exit(0);
            }
            other => a.open = Some(PathBuf::from(other)),
        }
    }
    a
}

fn main() {
    let args = parse_args();
    let r = if let Some(out) = args.screenshot.clone() { screenshot(&args, &out) } else { run(args) };
    if let Err(e) = r {
        eprintln!("error: {e:#}");
        if cfg!(not(debug_assertions)) {
            rfd::MessageDialog::new().set_title("IMAGO").set_description(format!("{e:#}")).set_level(rfd::MessageLevel::Error).show();
        }
        std::process::exit(1);
    }
}

/// Renderiza la interfaz sin ventana y guarda una captura (para verificar el diseño).
fn screenshot(args: &Args, out: &PathBuf) -> Result<()> {
    let fonts = Fonts::load();
    let mut settings = Settings::default();
    if let Some(t) = &args.theme {
        settings.theme = t.clone();
    }
    let mut app = App::new(&fonts, settings);
    let mut r = Renderer::headless()?;
    app.attach(&mut r);
    app.tutorial = args.tutorial;
    if args.video || args.template {
        let kind = if args.video { imago_doc::DocKind::Video } else { imago_doc::DocKind::Image };
        app.new_from(state::NewDoc { kind, aspect: 4.0 / 3.0, cols: app.settings.default_cols, template: args.template });
    }
    if let Some(p) = &args.open {
        app.open_path(p);
    }
    app.playing = false;
    if let Some(f) = args.frame {
        app.set_frame(f as i64);
    }
    app.settings_open = args.settings;
    if let Some(t) = args.settings_tab {
        app.settings_tab = t.min(5);
    }
    app.shortcuts_open = args.shortcuts;
    if args.radial {
        app.radial = Some((args.size.0 as f32 * 0.5, args.size.1 as f32 * 0.48));
    }
    if args.new_dialog {
        app.new_document();
    }
    if args.splash {
        let t = args.splash_at.unwrap_or(brand::INTRO_EXIT - 0.5);
        app.intro = Some(brand::Intro { frozen: Some(t), ..Default::default() });
    }
    let size = (args.size.0 as f32, args.size.1 as f32);
    let mut dl = None;
    for i in 0..3 {
        let mut input = Input { mouse: (-100.0, -100.0), dt: 1.0, ..Input::default() };
        if i == 1 {
            if let Some(m) = &args.menu {
                // Abre un menú de la barra de título para ver su despliegue.
                let x = menu_x(m, args.video);
                input = Input { mouse: (x, 20.0), pressed: true, down: true, dt: 1.0, ..Input::default() };
            }
        } else if i == 2 && args.menu.is_some() {
            let x = menu_x(args.menu.as_deref().unwrap_or("Archivo"), args.video);
            input = Input { mouse: (x, 20.0), released: true, dt: 1.0, ..Input::default() };
        }
        if args.radial {
            input.held = vec![imago_ui::Key::Char('c')];
        }
        dl = Some(view::frame(&mut app, &fonts, &input, size, &mut r).0);
    }
    let bg = theme(&app.settings.theme).bg;
    let px = r.render_offscreen(dl.as_ref().unwrap(), &fonts, args.size.0, args.size.1, 1.0, bg);
    image::save_buffer(out, &px, args.size.0, args.size.1, image::ExtendedColorType::Rgba8).with_context(|| format!("no se pudo guardar {}", out.display()))?;
    println!("captura → {}", out.display());
    Ok(())
}

/// Posición aproximada (centro) de cada menú de la barra de título, para las capturas.
fn menu_x(name: &str, video: bool) -> f32 {
    let mut names = vec!["Archivo", "Editar", "Capa", "Vista"];
    if video {
        names.push("Video");
    }
    names.extend(["Exportar", "Ayuda"]);
    let widths = [44.0, 36.0, 30.0, 30.0, 32.0, 50.0, 36.0];
    let mut x = 150.0;
    for n in &names {
        let w = match *n {
            "Archivo" => widths[0],
            "Editar" => widths[1],
            "Capa" => widths[2],
            "Vista" => widths[3],
            "Video" => widths[4],
            "Exportar" => widths[5],
            _ => widths[6],
        };
        if *n == name {
            return x + w / 2.0;
        }
        x += w + 18.0;
    }
    x
}

fn run(args: Args) -> Result<()> {
    let event_loop = EventLoop::new().context("no se pudo iniciar el bucle de eventos")?;
    event_loop.set_control_flow(ControlFlow::Wait);
    let fonts = Fonts::load();
    let mut app = App::new(&fonts, Settings::load());
    app.intro = Some(brand::Intro::default());
    let mut shell = Shell {
        app,
        fonts,
        window: None,
        renderer: None,
        input: Input::default(),
        scale: 1.0,
        last_click: None,
        last_frame: None,
        open: args.open,
        error: None,
        cursor: Cursor::Default,
        edge: None,
    };
    event_loop.run_app(&mut shell).context("el bucle de eventos terminó con error")?;
    if let Some(e) = shell.error {
        return Err(e);
    }
    Ok(())
}

struct Shell {
    app: App,
    fonts: Fonts,
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    input: Input,
    scale: f64,
    last_click: Option<(Instant, (f32, f32))>,
    last_frame: Option<Instant>,
    open: Option<PathBuf>,
    error: Option<anyhow::Error>,
    cursor: Cursor,
    edge: Option<ResizeDirection>,
}

impl Shell {
    fn ui_scale(&self) -> f64 {
        self.scale * self.app.settings.ui_scale as f64
    }

    fn logical_size(&self) -> (f32, f32) {
        let s = self.window.as_ref().map(|w| w.inner_size()).unwrap_or_default();
        let k = self.ui_scale();
        ((s.width as f64 / k) as f32, (s.height as f64 / k) as f32)
    }

    /// Borde de la ventana bajo el ratón (para redimensionar una ventana sin marco).
    fn edge_at(&self, p: PhysicalPosition<f64>) -> Option<ResizeDirection> {
        let w = self.window.as_ref()?;
        if w.is_maximized() {
            return None;
        }
        let s = w.inner_size();
        let m = 6.0 * self.scale;
        let (l, r, t, b) = (p.x < m, p.x > s.width as f64 - m, p.y < m, p.y > s.height as f64 - m);
        Some(match (l, r, t, b) {
            (true, _, true, _) => ResizeDirection::NorthWest,
            (_, true, true, _) => ResizeDirection::NorthEast,
            (true, _, _, true) => ResizeDirection::SouthWest,
            (_, true, _, true) => ResizeDirection::SouthEast,
            (true, _, _, _) => ResizeDirection::West,
            (_, true, _, _) => ResizeDirection::East,
            (_, _, true, _) => ResizeDirection::North,
            (_, _, _, true) => ResizeDirection::South,
            _ => return None,
        })
    }

    fn redraw(&mut self) {
        let size = self.logical_size();
        if size.0 < 1.0 || size.1 < 1.0 {
            return;
        }
        let now = Instant::now();
        self.input.dt = self.last_frame.map_or(0.016, |t| now.duration_since(t).as_secs_f32());
        self.last_frame = Some(now);
        let Some(r) = self.renderer.as_mut() else { return };
        let (dl, cursor) = view::frame(&mut self.app, &self.fonts, &self.input, size, r);
        let bg = theme(&self.app.settings.theme).bg;
        if let Err(e) = r.render(&dl, &self.fonts, self.scale as f32 * self.app.settings.ui_scale, bg) {
            self.app.err(format!("{e:#}"));
        }
        // Reinicia lo que dura un solo cuadro.
        self.input.pressed = false;
        self.input.released = false;
        self.input.right_pressed = false;
        self.input.double_click = false;
        self.input.wheel = 0.0;
        self.input.keys.clear();
        self.input.keys_up.clear();
        self.input.text.clear();
        let want = if self.edge.is_some() { None } else { Some(cursor) };
        if let (Some(w), Some(c)) = (&self.window, want) {
            if c != self.cursor {
                self.cursor = c;
                w.set_cursor(match c {
                    Cursor::Default => CursorIcon::Default,
                    Cursor::Pointer => CursorIcon::Pointer,
                    Cursor::Text => CursorIcon::Text,
                    Cursor::Crosshair => CursorIcon::Crosshair,
                    Cursor::Move => CursorIcon::Move,
                    Cursor::Grab => CursorIcon::Grab,
                    Cursor::ResizeEw => CursorIcon::EwResize,
                });
            }
        }
    }

    fn handle_requests(&mut self, el: &ActiveEventLoop) {
        let reqs: Vec<Request> = std::mem::take(&mut self.app.requests);
        let Some(w) = self.window.clone() else { return };
        for r in reqs {
            match r {
                Request::DragWindow => {
                    let _ = w.drag_window();
                    self.input.down = false;
                }
                Request::Minimize => w.set_minimized(true),
                Request::ToggleMaximize => w.set_maximized(!w.is_maximized()),
                Request::Close => self.close(el),
            }
        }
    }

    fn close(&mut self, el: &ActiveEventLoop) {
        if !self.app.may_discard() {
            return;
        }
        self.app.settings.save();
        el.exit();
    }
}

impl ApplicationHandler for Shell {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let icon = winit::window::Icon::from_rgba(brand::icon_rgba(64), 64, 64).ok();
        let attrs = Window::default_attributes()
            .with_title("IMAGO")
            .with_inner_size(LogicalSize::new(1440.0, 900.0))
            .with_min_inner_size(LogicalSize::new(1100.0, 700.0))
            .with_decorations(false)
            .with_window_icon(icon);
        let window = match el.create_window(attrs) {
            Ok(w) => Arc::new(w),
            Err(e) => {
                self.error = Some(anyhow::anyhow!("no se pudo crear la ventana: {e}"));
                el.exit();
                return;
            }
        };
        self.scale = window.scale_factor();
        match Renderer::windowed(window.clone()) {
            Ok(mut r) => {
                self.app.attach(&mut r);
                self.renderer = Some(r);
            }
            Err(e) => {
                self.error = Some(e.context("IMAGO necesita una GPU compatible con DirectX 12 o Vulkan"));
                el.exit();
                return;
            }
        }
        if let Some(p) = self.open.take() {
            self.app.open_path(&p);
        }
        self.window = Some(window.clone());
        window.request_redraw();
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let k = self.ui_scale();
        match event {
            WindowEvent::CloseRequested => self.close(el),
            WindowEvent::Resized(s) => {
                if let Some(r) = &mut self.renderer {
                    r.resize(s.width, s.height);
                }
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => self.scale = scale_factor,
            WindowEvent::CursorMoved { position, .. } => {
                self.input.mouse = ((position.x / k) as f32, (position.y / k) as f32);
                let edge = if self.input.down { self.edge } else { self.edge_at(position) };
                if edge != self.edge {
                    self.edge = edge;
                    if let Some(w) = &self.window {
                        self.cursor = Cursor::Default;
                        w.set_cursor(match edge {
                            Some(ResizeDirection::East | ResizeDirection::West) => CursorIcon::EwResize,
                            Some(ResizeDirection::North | ResizeDirection::South) => CursorIcon::NsResize,
                            Some(ResizeDirection::NorthWest | ResizeDirection::SouthEast) => CursorIcon::NwseResize,
                            Some(_) => CursorIcon::NeswResize,
                            None => CursorIcon::Default,
                        });
                    }
                }
            }
            WindowEvent::CursorLeft { .. } => {
                if !self.input.down {
                    self.input.mouse = (-1000.0, -1000.0);
                }
            }
            WindowEvent::MouseInput { state, button, .. } => match (button, state) {
                (MouseButton::Left, ElementState::Pressed) => {
                    if let (Some(dir), Some(w)) = (self.edge, &self.window) {
                        let _ = w.drag_resize_window(dir);
                        return;
                    }
                    self.input.pressed = true;
                    self.input.down = true;
                    let now = Instant::now();
                    let m = self.input.mouse;
                    if let Some((t, p)) = self.last_click {
                        if now.duration_since(t) < Duration::from_millis(400) && (p.0 - m.0).abs() < 4.0 && (p.1 - m.1).abs() < 4.0 {
                            self.input.double_click = true;
                        }
                    }
                    self.last_click = Some((now, m));
                }
                (MouseButton::Left, ElementState::Released) => {
                    self.input.released = true;
                    self.input.down = false;
                }
                (MouseButton::Right, ElementState::Pressed) => self.input.right_pressed = true,
                (MouseButton::Middle, s) => self.input.middle_down = s == ElementState::Pressed,
                _ => {}
            },
            WindowEvent::MouseWheel { delta, .. } => {
                self.input.wheel += match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => (p.y / 40.0) as f32,
                };
            }
            WindowEvent::ModifiersChanged(m) => {
                let s = m.state();
                self.input.mods = Mods { ctrl: s.control_key(), shift: s.shift_key(), alt: s.alt_key() };
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let key = match &event.logical_key {
                    WKey::Named(n) => match n {
                        NamedKey::Enter => Some(Key::Enter),
                        NamedKey::Escape => Some(Key::Escape),
                        NamedKey::Backspace => Some(Key::Backspace),
                        NamedKey::Delete => Some(Key::Delete),
                        NamedKey::Tab => Some(Key::Tab),
                        NamedKey::Space => Some(Key::Space),
                        NamedKey::ArrowLeft => Some(Key::Left),
                        NamedKey::ArrowRight => Some(Key::Right),
                        NamedKey::ArrowUp => Some(Key::Up),
                        NamedKey::ArrowDown => Some(Key::Down),
                        NamedKey::Home => Some(Key::Home),
                        NamedKey::End => Some(Key::End),
                        NamedKey::F1 => Some(Key::F1),
                        _ => None,
                    },
                    WKey::Character(s) => s.chars().next().map(|c| Key::Char(c.to_ascii_lowercase())),
                    _ => None,
                };
                if event.state != ElementState::Pressed {
                    if let Some(k) = key {
                        self.input.held.retain(|h| *h != k);
                        self.input.keys_up.push(k);
                    }
                    if let Some(w) = &self.window {
                        w.request_redraw();
                    }
                    return;
                }
                if let Some(k) = key {
                    self.input.keys.push(k);
                    if !self.input.held.contains(&k) {
                        self.input.held.push(k);
                    }
                }
                if !self.input.mods.ctrl && !self.input.mods.alt {
                    if let Some(t) = &event.text {
                        self.input.text.extend(t.chars().filter(|c| !c.is_control()));
                    }
                }
            }
            WindowEvent::Focused(false) => self.input.held.clear(),
            WindowEvent::DroppedFile(p) => self.app.open_path(&p),
            WindowEvent::RedrawRequested => {
                self.redraw();
                self.handle_requests(el);
                if let Some(w) = &self.window {
                    w.set_title(&format!("IMAGO — {}{}", self.app.title(), if self.app.dirty { " ●" } else { "" }));
                }
                return;
            }
            _ => return,
        }
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        if self.app.animating() || self.app.ui.animating() || self.app.tool == state::Tool::Text && self.app.text_at.is_some() {
            if let Some(w) = &self.window {
                w.request_redraw();
            }
            el.set_control_flow(ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(16)));
        } else {
            el.set_control_flow(ControlFlow::Wait);
        }
    }
}
