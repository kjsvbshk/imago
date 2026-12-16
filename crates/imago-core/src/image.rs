/// Color RGB de 8 bits por canal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Rgb { r, g, b }
    }

    /// Parsea `#RRGGBB` (el `#` es opcional).
    pub fn from_hex(s: &str) -> Option<Rgb> {
        let s = s.strip_prefix('#').unwrap_or(s);
        if s.len() != 6 || !s.is_ascii() {
            return None;
        }
        let p = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).ok();
        Some(Rgb { r: p(0)?, g: p(2)?, b: p(4)? })
    }
}

/// Imagen RGB en memoria, fila mayor.
#[derive(Clone, Debug, PartialEq)]
pub struct RgbImage {
    pub width: u32,
    pub height: u32,
    pub data: Vec<Rgb>,
}

impl RgbImage {
    pub fn new(width: u32, height: u32, fill: Rgb) -> Self {
        RgbImage { width, height, data: vec![fill; (width * height) as usize] }
    }
    pub fn get(&self, x: u32, y: u32) -> Rgb {
        self.data[(y * self.width + x) as usize]
    }
    pub fn set(&mut self, x: u32, y: u32, c: Rgb) {
        self.data[(y * self.width + x) as usize] = c;
    }
}

/// Imagen en escala de grises de 8 bits, fila mayor.
#[derive(Clone, Debug, PartialEq)]
pub struct GrayImage {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

impl GrayImage {
    pub fn new(width: u32, height: u32, fill: u8) -> Self {
        GrayImage { width, height, data: vec![fill; (width * height) as usize] }
    }
    pub fn get(&self, x: u32, y: u32) -> u8 {
        self.data[(y * self.width + x) as usize]
    }
    pub fn set(&mut self, x: u32, y: u32, v: u8) {
        self.data[(y * self.width + x) as usize] = v;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgb_from_hex() {
        assert_eq!(Rgb::from_hex("#B7F774"), Some(Rgb { r: 0xB7, g: 0xF7, b: 0x74 }));
        assert_eq!(Rgb::from_hex("zz"), None);
    }

    #[test]
    fn rgb_image_get_set() {
        let mut img = RgbImage::new(2, 2, Rgb { r: 0, g: 0, b: 0 });
        img.set(1, 1, Rgb { r: 9, g: 8, b: 7 });
        assert_eq!(img.get(1, 1), Rgb { r: 9, g: 8, b: 7 });
        assert_eq!(img.get(0, 1), Rgb { r: 0, g: 0, b: 0 });
        let mut gray = GrayImage::new(2, 1, 5);
        gray.set(1, 0, 200);
        assert_eq!(gray.get(1, 0), 200);
    }
}
