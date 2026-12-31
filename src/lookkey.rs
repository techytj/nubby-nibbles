//! The key and the controller button that switch between the new look and Classic during
//! a game. Picked in Settings (LOOK KEY), kept in settings.txt as look_key=L and
//! look_stick=R3.
use crate::pad::Brand;
use macroquad::prelude::{is_key_down, KeyCode};

pub const DEFAULT: KeyCode = KeyCode::L;

/// Every key that can be picked. The ones the game already uses are left out.
const KEYS: [(KeyCode, &str); 42] = [
    (KeyCode::B, "B"),
    (KeyCode::C, "C"),
    (KeyCode::F, "F"),
    (KeyCode::G, "G"),
    (KeyCode::H, "H"),
    (KeyCode::I, "I"),
    (KeyCode::J, "J"),
    (KeyCode::K, "K"),
    (KeyCode::L, "L"),
    (KeyCode::O, "O"),
    (KeyCode::Q, "Q"),
    (KeyCode::R, "R"),
    (KeyCode::T, "T"),
    (KeyCode::U, "U"),
    (KeyCode::V, "V"),
    (KeyCode::X, "X"),
    (KeyCode::Y, "Y"),
    (KeyCode::Z, "Z"),
    (KeyCode::Key0, "0"),
    (KeyCode::Key1, "1"),
    (KeyCode::Key2, "2"),
    (KeyCode::Key3, "3"),
    (KeyCode::Key4, "4"),
    (KeyCode::Key5, "5"),
    (KeyCode::Key6, "6"),
    (KeyCode::Key7, "7"),
    (KeyCode::Key8, "8"),
    (KeyCode::Key9, "9"),
    (KeyCode::F1, "F1"),
    (KeyCode::F2, "F2"),
    (KeyCode::F3, "F3"),
    (KeyCode::F4, "F4"),
    (KeyCode::F5, "F5"),
    (KeyCode::F6, "F6"),
    (KeyCode::F7, "F7"),
    (KeyCode::F8, "F8"),
    (KeyCode::F9, "F9"),
    (KeyCode::F10, "F10"),
    (KeyCode::F11, "F11"),
    (KeyCode::F12, "F12"),
    (KeyCode::Tab, "TAB"),
    (KeyCode::Backspace, "BACKSPACE"),
];

/// The controller button: a click of one of the sticks, the only buttons that are free on
/// every controller (on Android TV the triggers are shields too).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stick {
    Left,
    Right,
}

impl Stick {
    /// As saved in settings.txt.
    pub fn name(self) -> &'static str {
        match self {
            Stick::Left => "L3",
            Stick::Right => "R3",
        }
    }

    /// What this controller's maker calls it: RS on Xbox, R3 on PlayStation and the rest.
    pub fn label(self, brand: Option<Brand>) -> &'static str {
        match (self, brand) {
            (Stick::Left, Some(Brand::Xbox)) => "LS",
            (Stick::Right, Some(Brand::Xbox)) => "RS",
            _ => self.name(),
        }
    }

    pub fn words(self) -> &'static str {
        match self {
            Stick::Left => "LEFT STICK",
            Stick::Right => "RIGHT STICK",
        }
    }

    /// The one saved in settings.txt, or the right stick.
    pub fn saved(settings: &str) -> Stick {
        if settings.lines().any(|l| l.trim() == "look_stick=L3") {
            Stick::Left
        } else {
            Stick::Right
        }
    }
}

/// What to call a key on screen; None if it can't be picked.
pub fn name(key: KeyCode) -> Option<&'static str> {
    KEYS.iter().find(|(k, _)| *k == key).map(|(_, n)| *n)
}

/// The key saved in settings.txt, or L.
pub fn saved(settings: &str) -> KeyCode {
    let want = settings.lines().find_map(|l| l.trim().strip_prefix("look_key="));
    want.and_then(|w| KEYS.iter().find(|(_, n)| *n == w.trim())).map_or(DEFAULT, |(k, _)| *k)
}

/// Ctrl, Alt or Super is held: that's a shortcut for something else (Ctrl+Shift+F, Alt+Tab).
pub fn chord() -> bool {
    use KeyCode::*;
    [LeftControl, RightControl, LeftAlt, RightAlt, LeftSuper, RightSuper].into_iter().any(is_key_down)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_survive_a_save() {
        for (k, n) in KEYS {
            assert_eq!(saved(&format!("show_fps=1\nlook_key={n}\nlook=new\n")), k);
            assert_eq!(name(k), Some(n));
        }
        for s in [Stick::Left, Stick::Right] {
            assert_eq!(Stick::saved(&format!("look_key=L\nlook_stick={}\n", s.name())), s);
        }
        assert_eq!(Stick::saved(""), Stick::Right);
        assert_eq!([Stick::Left, Stick::Right].map(|s| s.label(Some(Brand::Xbox))), ["LS", "RS"]);
        assert_eq!([Stick::Left, Stick::Right].map(|s| s.label(Some(Brand::PlayStation))), ["L3", "R3"]);
        assert_eq!(saved("look=classic\n"), DEFAULT);
        assert_eq!(saved("look_key=W\n"), DEFAULT);
    }

    #[test]
    fn keys_the_game_uses_cant_be_picked() {
        use KeyCode::*;
        for k in [Up, Down, Left, Right, W, A, S, D, Enter, KpEnter, Space, P, Escape, M, N, E, LeftShift, RightShift] {
            assert_eq!(name(k), None);
        }
    }
}
