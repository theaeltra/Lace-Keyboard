//! Integers shared with `Protocol.kt`. Each action takes three: kind, value, extra.

use lace_core::{Action, Haptic, Key, Layer, ModifierState, NamedKey, Phase};

pub const TEXT: i32 = 0;
pub const CHAR_KEY: i32 = 1;
pub const NAMED_KEY: i32 = 2;
pub const PASTE: i32 = 3;
pub const PRESS: i32 = 4;
pub const RELEASE: i32 = 5;
pub const LAYER: i32 = 6;
pub const MODIFIER: i32 = 7;
pub const CURSOR_MODE: i32 = 8;
pub const HAPTIC: i32 = 9;
pub const FLICK: i32 = 10;
pub const EMOJI: i32 = 11;

pub const KEY_ESCAPE: i32 = 0;
pub const KEY_TAB: i32 = 1;
pub const KEY_ENTER: i32 = 2;
pub const KEY_BACKSPACE: i32 = 3;
pub const KEY_FORWARD_DELETE: i32 = 4;
pub const KEY_LEFT: i32 = 5;
pub const KEY_DOWN: i32 = 6;
pub const KEY_UP: i32 = 7;
pub const KEY_RIGHT: i32 = 8;
pub const KEY_HOME: i32 = 9;
pub const KEY_END: i32 = 10;
pub const KEY_PAGE_UP: i32 = 11;
pub const KEY_PAGE_DOWN: i32 = 12;
/// F1 is 101, F12 is 112.
pub const KEY_FUNCTION: i32 = 100;

pub const LAYER_BASE: i32 = 0;
pub const LAYER_SYMBOLS: i32 = 1;

pub const STATE_OFF: i32 = 0;
pub const STATE_ONE_SHOT: i32 = 1;
pub const STATE_LOCKED: i32 = 2;

pub const HAPTIC_KEY_PRESS: i32 = 0;
pub const HAPTIC_CURSOR_START: i32 = 1;

pub const PHASE_DOWN: i32 = 0;
pub const PHASE_MOVE: i32 = 1;
pub const PHASE_UP: i32 = 2;
pub const PHASE_CANCEL: i32 = 3;

pub const NO_DEADLINE: i64 = -1;

pub fn phase(value: i32) -> Option<Phase> {
    match value {
        PHASE_DOWN => Some(Phase::Down),
        PHASE_MOVE => Some(Phase::Move),
        PHASE_UP => Some(Phase::Up),
        PHASE_CANCEL => Some(Phase::Cancel),
        _ => None,
    }
}

pub fn encode(actions: &[Action], out: &mut Vec<i32>) {
    out.clear();
    for &action in actions {
        out.extend(encode_action(action));
    }
}

fn encode_action(action: Action) -> [i32; 3] {
    match action {
        Action::Text(c) => [TEXT, c as i32, 0],
        Action::Key {
            key: Key::Char(c),
            mods,
        } => [CHAR_KEY, c as i32, mods.bits().into()],
        Action::Key {
            key: Key::Named(key),
            mods,
        } => [NAMED_KEY, named_key(key), mods.bits().into()],
        Action::Paste => [PASTE, 0, 0],
        Action::Emoji => [EMOJI, 0, 0],
        Action::Press(index) => [PRESS, index as i32, 0],
        Action::Release(index) => [RELEASE, index as i32, 0],
        Action::Flick(index, on) => [FLICK, index as i32, on.into()],
        Action::Layer(Layer::Base) => [LAYER, LAYER_BASE, 0],
        Action::Layer(Layer::Symbols) => [LAYER, LAYER_SYMBOLS, 0],
        Action::Modifier(modifier, state) => {
            let state = match state {
                ModifierState::Off => STATE_OFF,
                ModifierState::OneShot => STATE_ONE_SHOT,
                ModifierState::Locked => STATE_LOCKED,
            };
            [MODIFIER, modifier.mask().bits().into(), state]
        }
        Action::CursorMode(on) => [CURSOR_MODE, on.into(), 0],
        Action::Haptic(Haptic::KeyPress) => [HAPTIC, HAPTIC_KEY_PRESS, 0],
        Action::Haptic(Haptic::CursorStart) => [HAPTIC, HAPTIC_CURSOR_START, 0],
    }
}

fn named_key(key: NamedKey) -> i32 {
    match key {
        NamedKey::Escape => KEY_ESCAPE,
        NamedKey::Tab => KEY_TAB,
        NamedKey::Enter => KEY_ENTER,
        NamedKey::Backspace => KEY_BACKSPACE,
        NamedKey::ForwardDelete => KEY_FORWARD_DELETE,
        NamedKey::Left => KEY_LEFT,
        NamedKey::Down => KEY_DOWN,
        NamedKey::Up => KEY_UP,
        NamedKey::Right => KEY_RIGHT,
        NamedKey::Home => KEY_HOME,
        NamedKey::End => KEY_END,
        NamedKey::PageUp => KEY_PAGE_UP,
        NamedKey::PageDown => KEY_PAGE_DOWN,
        NamedKey::Function(n) => KEY_FUNCTION + i32::from(n),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lace_core::{Modifier, Mods};
    use std::collections::BTreeMap;

    fn constants(source: &str, prefix: &str) -> BTreeMap<String, i64> {
        source
            .lines()
            .filter_map(|line| {
                let (name, value) = line.trim().strip_prefix(prefix)?.split_once('=')?;
                let name = name.split(':').next()?.trim();
                let value = value.trim().trim_end_matches(';').trim_end_matches('L');
                Some((name.to_owned(), value.parse().ok()?))
            })
            .collect()
    }

    #[test]
    fn kotlin_uses_the_same_constants() {
        let rust = constants(include_str!("protocol.rs"), "pub const ");
        let mut kotlin = constants(
            include_str!("../../../app/src/main/kotlin/io/github/theaeltra/lace/Protocol.kt"),
            "const val ",
        );
        for (name, mods) in [
            ("MOD_CTRL", Mods::CTRL),
            ("MOD_ALT", Mods::ALT),
            ("MOD_SHIFT", Mods::SHIFT),
        ] {
            assert_eq!(kotlin.remove(name), Some(mods.bits().into()), "{name}");
        }
        assert_eq!(rust.len(), 38);
        assert_eq!(rust, kotlin);
    }

    #[test]
    fn actions_become_triples() {
        let mut out = vec![99];
        encode(
            &[
                Action::Text('é'),
                Action::Key {
                    key: Key::Char('c'),
                    mods: Mods::CTRL | Mods::ALT,
                },
                Action::Key {
                    key: Key::Named(NamedKey::Function(12)),
                    mods: Mods::SHIFT,
                },
                Action::Modifier(Modifier::Shift, ModifierState::Locked),
                Action::CursorMode(true),
            ],
            &mut out,
        );
        assert_eq!(
            out,
            [
                [TEXT, 0xE9, 0],
                [CHAR_KEY, 99, 3],
                [NAMED_KEY, 112, 4],
                [MODIFIER, 4, STATE_LOCKED],
                [CURSOR_MODE, 1, 0],
            ]
            .concat()
        );
    }

    #[test]
    fn unknown_phases_are_rejected() {
        assert_eq!(phase(PHASE_CANCEL), Some(Phase::Cancel));
        assert_eq!(phase(4), None);
        assert_eq!(phase(-1), None);
    }
}
