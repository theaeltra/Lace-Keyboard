use crate::action::{Action, Haptic, Key, Layer, Modifier, ModifierState, Mods, NamedKey};
use crate::config::Config;
use crate::cursor::{Bounds, Cursor, next_repeat};
use crate::layout::{Binding, Face, Layout};
use crate::modifiers::Modifiers;
use crate::suggest::Suggester;

const EXPECTED_POINTERS: usize = 10;
/// Far outside any keyboard. Bounds the work done for a faulty position.
const POSITION_LIMIT_DP: f32 = 4000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Down,
    Move,
    Up,
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Touch {
    pub phase: Phase,
    pub pointer: i32,
    pub x_dp: f32,
    pub y_dp: f32,
    pub time_ms: i64,
}

#[derive(Debug)]
enum Press {
    /// Fires on release, as a tap or a flick.
    Waiting {
        face: Face,
        mods: Mods,
        flicked: bool,
    },
    /// The space bar, before it becomes a space or starts cursor control.
    Space {
        hold_at_ms: i64,
        mods: Mods,
    },
    Repeating {
        key: NamedKey,
        mods: Mods,
        next_ms: i64,
    },
    Modifier(Modifier),
    Cursor {
        cursor: Cursor,
        hold_at_ms: i64,
        mods: Mods,
    },
    /// Has already fired and only waits for the finger to lift.
    Done,
}

#[derive(Debug)]
struct Pointer {
    id: i32,
    key: usize,
    start_x: f32,
    start_y: f32,
    x: f32,
    y: f32,
    press: Press,
}

/// Turns touches into actions. It never reads the clock: the caller runs
/// [`Engine::tick`] at [`Engine::next_deadline`].
#[derive(Debug)]
pub struct Engine {
    layout: Layout,
    config: Config,
    width_dp: f32,
    layer: Layer,
    modifiers: Modifiers,
    /// In touch-down order.
    pointers: Vec<Pointer>,
    suggester: Suggester,
}

impl Engine {
    pub fn new(layout: Layout, config: Config) -> Self {
        Self {
            width_dp: layout.reference_width_dp(),
            layout,
            config,
            layer: Layer::default(),
            modifiers: Modifiers::default(),
            pointers: Vec::with_capacity(EXPECTED_POINTERS),
            suggester: Suggester::default(),
        }
    }

    pub fn resize(&mut self, width_dp: f32) {
        if width_dp.is_finite() && width_dp > 0.0 {
            self.width_dp = width_dp;
        }
    }

    pub fn layout(&self) -> &Layout {
        &self.layout
    }

    pub fn layer(&self) -> Layer {
        self.layer
    }

    pub fn modifier(&self, modifier: Modifier) -> ModifierState {
        self.modifiers.state(modifier)
    }

    pub fn touch(&mut self, touch: Touch, out: &mut Vec<Action>) {
        let start = out.len();
        // Timers due before this touch must run first, even if the caller is late.
        self.run_timers(touch.time_ms, out);
        match touch.phase {
            Phase::Down => self.down(touch, out),
            Phase::Move => self.moved(touch, out),
            Phase::Up => {
                self.moved(touch, out);
                self.up(touch, out);
            }
            Phase::Cancel => self.cancel(touch.pointer, out),
        }
        self.suggester.follow(&out[start..]);
    }

    pub fn tick(&mut self, now_ms: i64, out: &mut Vec<Action>) {
        let start = out.len();
        self.run_timers(now_ms, out);
        self.suggester.follow(&out[start..]);
    }

    /// The word being typed, or an empty string if it is not known.
    pub fn word(&self) -> &str {
        self.suggester.word()
    }

    /// Longer words that start with [`Self::word`], best first.
    pub fn suggestions(&self) -> Vec<String> {
        self.suggester.suggestions()
    }

    /// Types the rest of a suggestion and a space. Never deletes anything.
    pub fn accept(&mut self, index: usize, out: &mut Vec<Action>) {
        let Some(choice) = self.suggestions().into_iter().nth(index) else {
            return;
        };
        let start = out.len();
        self.settle(out);
        self.suggester.follow(&out[start..]);

        // Settling can type another letter, which may no longer fit.
        let word = self.suggester.word();
        if let Some(rest) = choice.strip_prefix(word).filter(|_| !word.is_empty()) {
            let start = out.len();
            out.extend(rest.chars().chain([' ']).map(Action::Text));
            self.suggester.follow(&out[start..]);
        }
    }

    /// For when the cursor moved without the engine knowing.
    pub fn forget_word(&mut self) {
        self.suggester.forget();
    }

    fn run_timers(&mut self, now_ms: i64, out: &mut Vec<Action>) {
        let active = self.modifiers.active();
        let mut steered = false;
        for pointer in &mut self.pointers {
            match &mut pointer.press {
                Press::Repeating { key, mods, next_ms } if *next_ms <= now_ms => {
                    *next_ms = next_repeat(*next_ms, self.config.repeat_interval_ms, now_ms);
                    out.push(named(*key, *mods));
                }
                Press::Space { hold_at_ms, mods } if *hold_at_ms <= now_ms => {
                    pointer.press = Press::Cursor {
                        cursor: Cursor::new(pointer.x, pointer.y),
                        hold_at_ms: *hold_at_ms,
                        mods: *mods,
                    };
                    out.push(Action::CursorMode(true));
                    out.push(Action::Haptic(Haptic::CursorStart));
                }
                Press::Cursor { cursor, .. } => {
                    cursor.tick(now_ms, &self.config, &mut |key| {
                        steered = true;
                        out.push(named(key, active));
                    });
                }
                _ => {}
            }
        }
        if steered {
            self.modifiers.mark_held(now_ms, self.config.hold_ms);
        }
    }

    pub fn next_deadline(&self) -> Option<i64> {
        self.pointers
            .iter()
            .filter_map(|pointer| match &pointer.press {
                Press::Space { hold_at_ms, .. } => Some(*hold_at_ms),
                Press::Repeating { next_ms, .. } => Some(*next_ms),
                Press::Cursor { cursor, .. } => cursor.next_deadline(),
                _ => None,
            })
            .min()
    }

    /// Drops all touches, timers, and one-key modifiers. The actions only
    /// update what is drawn.
    pub fn reset(&mut self, out: &mut Vec<Action>) {
        for pointer in self.pointers.drain(..) {
            if matches!(pointer.press, Press::Cursor { .. }) {
                out.push(Action::CursorMode(false));
            }
            out.push(Action::Release(pointer.key));
        }
        self.modifiers.reset(out);
        self.suggester.start_line();
    }

    fn down(&mut self, touch: Touch, out: &mut Vec<Action>) {
        self.cancel(touch.pointer, out);
        let (x, y) = valid_position(&touch).unwrap_or_default();
        let biased_y = y - self.config.touch_bias_y_dp;
        let key = self.layout.key_at(x, biased_y, self.width_dp);
        let in_cursor_mode = |pointer: &Pointer| matches!(pointer.press, Press::Cursor { .. });
        if self.pointers.iter().any(in_cursor_mode) {
            let tap = self.layout.keys()[key].face(self.layer).tap;
            if !matches!(tap, Binding::Modifier(_)) {
                return;
            }
        } else {
            self.settle(out);
        }
        out.push(Action::Press(key));
        out.push(Action::Haptic(Haptic::KeyPress));

        let cell = &self.layout.keys()[key];
        let face = cell.face(self.layer);
        let mods = self.modifiers.active();
        let press = match face.tap {
            Binding::Modifier(modifier) => {
                let double_tap_ms = self.config.double_tap_ms;
                if self
                    .modifiers
                    .press(modifier, touch.time_ms, double_tap_ms, out)
                {
                    Press::Modifier(modifier)
                } else {
                    Press::Done
                }
            }
            Binding::Layer(layer) => {
                self.layer = layer;
                out.push(Action::Layer(layer));
                Press::Done
            }
            tap => {
                self.modifiers.mark_used();
                match tap {
                    _ if cell.trackpad => Press::Space {
                        hold_at_ms: touch.time_ms + self.config.hold_ms,
                        mods,
                    },
                    Binding::Named(key) if repeats(key) => {
                        out.push(named(key, mods));
                        self.modifiers.clear_one_shots(out);
                        Press::Repeating {
                            key,
                            mods,
                            next_ms: touch.time_ms + self.config.repeat_delay_ms,
                        }
                    }
                    _ => Press::Waiting {
                        face,
                        mods,
                        flicked: false,
                    },
                }
            }
        };
        self.pointers.push(Pointer {
            id: touch.pointer,
            key,
            start_x: x,
            start_y: y,
            x,
            y,
            press,
        });
    }

    fn moved(&mut self, touch: Touch, out: &mut Vec<Action>) {
        let Some((x, y)) = valid_position(&touch) else {
            return;
        };
        let bounds = Bounds {
            width_dp: self.width_dp,
            height_dp: self.layout.height_dp(),
        };
        let Some(pointer) = self.pointers.iter_mut().find(|p| p.id == touch.pointer) else {
            return;
        };
        pointer.x = x;
        pointer.y = y;
        if let Press::Waiting { face, flicked, .. } = &mut pointer.press {
            let up = pointer.start_y - y;
            let sideways = (x - pointer.start_x).abs();
            let now = face.flick.is_some() && up >= self.config.flick_distance_dp && up > sideways;
            if *flicked != now {
                *flicked = now;
                out.push(Action::Flick(pointer.key, now));
            }
        }
        if let Press::Cursor {
            cursor, hold_at_ms, ..
        } = &mut pointer.press
        {
            // Movement from before the hold can arrive after the timer ran.
            if touch.time_ms < *hold_at_ms {
                *cursor = Cursor::new(x, y);
                return;
            }
            let active = self.modifiers.active();
            let mut steered = false;
            cursor.move_to(x, y, touch.time_ms, bounds, &self.config, &mut |key| {
                steered = true;
                out.push(named(key, active));
            });
            if steered {
                self.modifiers.mark_held(touch.time_ms, self.config.hold_ms);
            }
        }
    }

    fn up(&mut self, touch: Touch, out: &mut Vec<Action>) {
        let Some(mut pointer) = self.remove(touch.pointer) else {
            return;
        };
        if let Press::Cursor {
            cursor,
            hold_at_ms,
            mods,
        } = &pointer.press
        {
            out.push(Action::CursorMode(false));
            // The hold timer can run before a release that happened earlier but
            // was delivered late. That was a tap.
            if touch.time_ms < *hold_at_ms && !cursor.moved {
                fire(Binding::Char(' '), *mods, out);
            }
            self.modifiers.mark_used();
            self.modifiers.clear_one_shots(out);
        } else if let Press::Modifier(modifier) = pointer.press {
            self.modifiers.release(modifier, out);
        } else {
            self.finish(&mut pointer, out);
        }
        out.push(Action::Release(pointer.key));
    }

    fn cancel(&mut self, id: i32, out: &mut Vec<Action>) {
        let Some(pointer) = self.remove(id) else {
            return;
        };
        match pointer.press {
            Press::Modifier(modifier) => self.modifiers.cancel(modifier, out),
            Press::Cursor { .. } => {
                out.push(Action::CursorMode(false));
                self.modifiers.mark_used();
                self.modifiers.clear_one_shots(out);
            }
            _ => {}
        }
        out.push(Action::Release(pointer.key));
    }

    /// Fires waiting keys before a new touch, so output follows touch-down order.
    fn settle(&mut self, out: &mut Vec<Action>) {
        let mut pointers = std::mem::take(&mut self.pointers);
        for pointer in &mut pointers {
            self.finish(pointer, out);
        }
        self.pointers = pointers;
    }

    fn finish(&mut self, pointer: &mut Pointer, out: &mut Vec<Action>) {
        let (binding, mods) = match pointer.press {
            Press::Waiting {
                face,
                mods,
                flicked,
            } => (face.flick.filter(|_| flicked).unwrap_or(face.tap), mods),
            Press::Space { mods, .. } => (Binding::Char(' '), mods),
            Press::Repeating { .. } => {
                pointer.press = Press::Done;
                return;
            }
            Press::Modifier(_) | Press::Cursor { .. } | Press::Done => return,
        };
        pointer.press = Press::Done;
        fire(binding, mods, out);
        self.modifiers.clear_one_shots(out);
    }

    fn remove(&mut self, id: i32) -> Option<Pointer> {
        let index = self.pointers.iter().position(|pointer| pointer.id == id)?;
        Some(self.pointers.remove(index))
    }
}

fn valid_position(touch: &Touch) -> Option<(f32, f32)> {
    let limit = |value: f32| value.clamp(-POSITION_LIMIT_DP, POSITION_LIMIT_DP);
    (touch.x_dp.is_finite() && touch.y_dp.is_finite())
        .then(|| (limit(touch.x_dp), limit(touch.y_dp)))
}

fn repeats(key: NamedKey) -> bool {
    matches!(
        key,
        NamedKey::Backspace | NamedKey::Left | NamedKey::Down | NamedKey::Up | NamedKey::Right
    )
}

fn named(key: NamedKey, mods: Mods) -> Action {
    Action::Key {
        key: Key::Named(key),
        mods,
    }
}

fn fire(binding: Binding, mods: Mods, out: &mut Vec<Action>) {
    let action = match binding {
        Binding::Char(character) if mods.intersects(Mods::CTRL | Mods::ALT) => Action::Key {
            key: Key::Char(character),
            // The app adds `Shift` for symbols that need it, so an active
            // `Shift` must not turn one symbol into another.
            mods: if character.is_ascii_alphabetic() {
                mods
            } else {
                mods.without(Mods::SHIFT)
            },
        },
        Binding::Char(character) if mods.intersects(Mods::SHIFT) => {
            Action::Text(character.to_ascii_uppercase())
        }
        Binding::Char(character) => Action::Text(character),
        Binding::Named(key) => named(key, mods),
        Binding::Paste => Action::Paste,
        Binding::Emoji => Action::Emoji,
        Binding::Modifier(_) | Binding::Layer(_) => return,
    };
    out.push(action);
}
