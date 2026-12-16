use serde::{Deserialize, Serialize};

/// Parámetros animables con fotogramas clave.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Param {
    LightAngle,
    Gamma,
    Seed,
    Saturation,
    Contrast,
    Grain,
}

impl Param {
    pub const ALL: [Param; 6] = [Param::LightAngle, Param::Gamma, Param::Seed, Param::Saturation, Param::Contrast, Param::Grain];
    pub fn label(self) -> &'static str {
        match self {
            Param::LightAngle => "Luz · ángulo",
            Param::Gamma => "Gamma",
            Param::Seed => "Ruido · semilla",
            Param::Saturation => "Saturación",
            Param::Contrast => "Contraste",
            Param::Grain => "Grano",
        }
    }
}

/// Curva del tramo que empieza en una clave.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ease {
    Linear,
    Smooth,
    /// Mantiene el valor hasta la siguiente clave.
    Step,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Key {
    pub frame: u32,
    pub value: f32,
    pub ease: Ease,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Track {
    pub param: Param,
    pub keys: Vec<Key>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Timeline {
    pub frames: u32,
    pub fps: u32,
    pub tracks: Vec<Track>,
    /// Inicio del recorte (incluido).
    #[serde(default)]
    pub start: u32,
    /// Fin del recorte (excluido); 0 = hasta el final.
    #[serde(default)]
    pub end: u32,
}

impl Timeline {
    pub fn new(frames: u32, fps: u32) -> Timeline {
        Timeline { frames: frames.max(1), fps: fps.max(1), tracks: Vec::new(), start: 0, end: 0 }
    }

    /// Rango recortado `[inicio, fin)`, siempre con al menos un fotograma y dentro de la duración.
    pub fn range(&self) -> (u32, u32) {
        let n = self.frames.max(1);
        let s = self.start.min(n - 1);
        let e = if self.end == 0 || self.end > n { n } else { self.end };
        (s, e.max(s + 1))
    }

    pub fn track(&self, param: Param) -> Option<&Track> {
        self.tracks.iter().find(|t| t.param == param)
    }

    /// Añade o reemplaza la clave de `param` en `frame`.
    pub fn set_key(&mut self, param: Param, frame: u32, value: f32, ease: Ease) {
        let i = match self.tracks.iter().position(|t| t.param == param) {
            Some(i) => i,
            None => {
                self.tracks.push(Track { param, keys: Vec::new() });
                self.tracks.len() - 1
            }
        };
        let keys = &mut self.tracks[i].keys;
        let k = Key { frame, value, ease };
        match keys.binary_search_by_key(&frame, |k| k.frame) {
            Ok(j) => keys[j] = k,
            Err(j) => keys.insert(j, k),
        }
    }

    pub fn remove_key(&mut self, param: Param, frame: u32) {
        if let Some(t) = self.tracks.iter_mut().find(|t| t.param == param) {
            t.keys.retain(|k| k.frame != frame);
        }
        self.tracks.retain(|t| !t.keys.is_empty());
    }

    /// Valor animado de `param` en `frame`, o `None` si el parámetro no tiene claves.
    pub fn value(&self, param: Param, frame: u32) -> Option<f32> {
        let keys = &self.track(param)?.keys;
        let first = keys.first()?;
        if frame <= first.frame {
            return Some(first.value);
        }
        for w in keys.windows(2) {
            let (a, b) = (w[0], w[1]);
            if frame < b.frame {
                let t = (frame - a.frame) as f32 / (b.frame - a.frame) as f32;
                let t = match a.ease {
                    Ease::Linear => t,
                    Ease::Smooth => t * t * (3.0 - 2.0 * t),
                    Ease::Step => 0.0,
                };
                return Some(a.value + (b.value - a.value) * t);
            }
        }
        Some(keys.last()?.value)
    }
}
