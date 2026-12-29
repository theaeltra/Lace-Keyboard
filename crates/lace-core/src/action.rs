use std::ops::{BitOr, BitOrAssign};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NamedKey {
    Escape,
    Tab,
    Enter,
    Backspace,
    ForwardDelete,
    Left,
    Down,
    Up,
    Right,
    Home,
    End,
    PageUp,
    PageDown,
    /// F1 to F12.
    Function(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// A character combined with `Ctrl` or `Alt`. Letters are lowercase.
    Char(char),
    Named(NamedKey),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Layer {
    #[default]
    Base,
    Symbols,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modifier {
    Ctrl,
    Alt,
    Shift,
}

impl Modifier {
    pub const ALL: [Self; 3] = [Self::Ctrl, Self::Alt, Self::Shift];

    pub fn mask(self) -> Mods {
        match self {
            Self::Ctrl => Mods::CTRL,
            Self::Alt => Mods::ALT,
            Self::Shift => Mods::SHIFT,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ModifierState {
    #[default]
    Off,
    OneShot,
    Locked,
}

/// A set of active modifiers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mods(u8);

impl Mods {
    pub const NONE: Self = Self(0);
    pub const CTRL: Self = Self(1);
    pub const ALT: Self = Self(2);
    pub const SHIFT: Self = Self(4);

    pub fn bits(self) -> u8 {
        self.0
    }

    pub fn intersects(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }

    pub fn without(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }
}

impl BitOr for Mods {
    type Output = Self;

    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

impl BitOrAssign for Mods {
    fn bitor_assign(&mut self, other: Self) {
        self.0 |= other.0;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Haptic {
    KeyPress,
    CursorStart,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Insert a character as text, with `Shift` already applied.
    Text(char),
    /// Send a key event.
    Key {
        key: Key,
        mods: Mods,
    },
    Paste,
    /// Open the emoji picker.
    Emoji,
    /// A key is now drawn as pressed. The value is its index in the layout.
    Press(usize),
    Release(usize),
    /// Whether lifting the finger now would type the key's corner symbol.
    Flick(usize, bool),
    Layer(Layer),
    Modifier(Modifier, ModifierState),
    CursorMode(bool),
    Haptic(Haptic),
}
