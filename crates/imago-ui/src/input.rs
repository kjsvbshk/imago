/// Teclas que la interfaz y los atajos necesitan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Enter,
    Escape,
    Backspace,
    Delete,
    Tab,
    Space,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    F1,
    /// Letra o número (en minúscula), para atajos.
    Char(char),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mods {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
}

/// Estado de entrada de un cuadro, en píxeles lógicos.
#[derive(Clone, Debug, Default)]
pub struct Input {
    pub mouse: (f32, f32),
    /// Botón izquierdo mantenido.
    pub down: bool,
    /// Botón izquierdo presionado en este cuadro.
    pub pressed: bool,
    /// Botón izquierdo soltado en este cuadro.
    pub released: bool,
    pub right_pressed: bool,
    pub middle_down: bool,
    pub double_click: bool,
    /// Rueda (líneas; positivo = hacia arriba).
    pub wheel: f32,
    pub keys: Vec<Key>,
    /// Texto escrito en este cuadro.
    pub text: String,
    pub mods: Mods,
}

impl Input {
    pub fn key(&self, k: Key) -> bool {
        self.keys.contains(&k)
    }
    /// Atajo con Ctrl (y Shift si se pide).
    pub fn shortcut(&self, c: char, shift: bool) -> bool {
        self.mods.ctrl && self.mods.shift == shift && self.keys.contains(&Key::Char(c))
    }
}
