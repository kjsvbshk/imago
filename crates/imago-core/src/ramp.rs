//! Rampas de caracteres ordenadas de menos a más tinta.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ramp {
    chars: Vec<char>,
}

impl Ramp {
    /// Crea una rampa con los caracteres de `s`, en orden (por `char`, no por byte).
    /// Una cadena vacía produce la rampa `" "`.
    pub fn new(s: &str) -> Ramp {
        let chars: Vec<char> = s.chars().collect();
        Ramp { chars: if chars.is_empty() { vec![' '] } else { chars } }
    }
    pub fn len(&self) -> usize {
        self.chars.len()
    }
    pub fn is_empty(&self) -> bool {
        self.chars.is_empty()
    }
    pub fn get(&self, i: usize) -> char {
        self.chars[i]
    }
    pub fn chars(&self) -> &[char] {
        &self.chars
    }
    pub fn as_string(&self) -> String {
        self.chars.iter().collect()
    }
    /// Índice para una luminancia en 0..1 (valores fuera de rango o NaN se saturan).
    pub fn index_for(&self, lum: f32) -> usize {
        let n = self.chars.len() - 1;
        let l = if lum.is_nan() { 0.0 } else { lum.clamp(0.0, 1.0) };
        ((l * n as f32).round() as usize).min(n)
    }
}

/// Rampas predefinidas: `clasico`, `bloques`, `binario`, `denso`.
pub fn preset(name: &str) -> Option<Ramp> {
    let s = match name {
        "clasico" | "clásico" => " .:-=+*xoa0#%@",
        "bloques" => " ░▒▓█",
        "binario" => " .01",
        "denso" => " .'`,:;-~+=*tfjxnuvczoa0#%@",
        _ => return None,
    };
    Some(Ramp::new(s))
}

/// Ordena `chars` por cobertura de tinta ascendente (empates: orden original) y quita duplicados.
pub fn calibrate(chars: &str, coverage: impl Fn(char) -> f32) -> Ramp {
    let mut seen = Vec::new();
    for c in chars.chars() {
        if !seen.contains(&c) {
            seen.push(c);
        }
    }
    let mut scored: Vec<(f32, char)> = seen.into_iter().map(|c| (coverage(c), c)).collect();
    scored.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    Ramp { chars: scored.into_iter().map(|(_, c)| c).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ramp_counts_chars_not_bytes() {
        assert_eq!(preset("bloques").unwrap().len(), 5);
        assert_eq!(preset("bloques").unwrap().get(4), '█');
    }

    #[test]
    fn index_for_extremes() {
        let r = preset("clasico").unwrap();
        assert_eq!(r.len(), 14);
        assert_eq!(r.index_for(0.0), 0);
        assert_eq!(r.index_for(1.0), 13);
        assert_eq!(r.index_for(-1.0), 0);
        assert_eq!(r.index_for(2.0), 13);
        assert_eq!(r.index_for(f32::NAN), 0);
    }

    #[test]
    fn calibrate_sorts_by_coverage() {
        let cov = |c: char| match c {
            '@' => 0.6,
            '.' => 0.05,
            _ => 0.0,
        };
        assert_eq!(calibrate("@. .", cov).as_string(), " .@");
    }

    #[test]
    fn unknown_preset_is_none() {
        assert!(preset("nope").is_none());
    }
}
