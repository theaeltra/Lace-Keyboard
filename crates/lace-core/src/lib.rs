//! Typing logic for Lace Keyboard: touch events in, actions out.

mod action;
mod config;
mod cursor;
mod engine;
mod layout;
mod modifiers;
mod suggest;

pub use action::{Action, Haptic, Key, Layer, Modifier, ModifierState, Mods, NamedKey};
pub use config::Config;
pub use engine::{Engine, Phase, Touch};
pub use layout::{Binding, Face, KeyCell, Layout, LayoutError};
