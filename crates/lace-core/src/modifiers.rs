use crate::action::{Action, Modifier, ModifierState, Mods};

#[derive(Clone, Copy, Debug)]
struct Hold {
    before: ModifierState,
    after: ModifierState,
    used: bool,
}

#[derive(Clone, Copy, Debug, Default)]
struct Slot {
    state: ModifierState,
    pressed_at_ms: i64,
    hold: Option<Hold>,
}

#[derive(Debug, Default)]
pub(crate) struct Modifiers {
    slots: [Slot; 3],
}

impl Modifiers {
    pub fn active(&self) -> Mods {
        let mut mods = Mods::NONE;
        for modifier in Modifier::ALL {
            if self.slots[modifier as usize].state != ModifierState::Off {
                mods |= modifier.mask();
            }
        }
        mods
    }

    pub fn state(&self, modifier: Modifier) -> ModifierState {
        self.slots[modifier as usize].state
    }

    /// Returns false if another finger already holds this modifier.
    pub fn press(
        &mut self,
        modifier: Modifier,
        now_ms: i64,
        double_tap_ms: i64,
        out: &mut Vec<Action>,
    ) -> bool {
        let slot = &mut self.slots[modifier as usize];
        if slot.hold.is_some() {
            return false;
        }
        let before = slot.state;
        let after = match before {
            ModifierState::Off => ModifierState::OneShot,
            ModifierState::OneShot if now_ms - slot.pressed_at_ms <= double_tap_ms => {
                ModifierState::Locked
            }
            ModifierState::OneShot | ModifierState::Locked => ModifierState::Off,
        };
        slot.pressed_at_ms = now_ms;
        slot.hold = Some(Hold {
            before,
            after,
            used: false,
        });
        // A modifier being turned off still applies while it is held.
        if after != ModifierState::Off {
            self.set(modifier, after, out);
        }
        true
    }

    pub fn release(&mut self, modifier: Modifier, out: &mut Vec<Action>) {
        if let Some(hold) = self.slots[modifier as usize].hold.take() {
            let state = if hold.used && hold.after == ModifierState::OneShot {
                ModifierState::Off
            } else {
                hold.after
            };
            self.set(modifier, state, out);
        }
    }

    pub fn cancel(&mut self, modifier: Modifier, out: &mut Vec<Action>) {
        if let Some(hold) = self.slots[modifier as usize].hold.take() {
            let state = if hold.used {
                ModifierState::Off
            } else {
                hold.before
            };
            self.set(modifier, state, out);
        }
    }

    /// Records that another key was pressed while modifiers were held.
    pub fn mark_used(&mut self) {
        for hold in self.slots.iter_mut().filter_map(|slot| slot.hold.as_mut()) {
            hold.used = true;
        }
    }

    /// Like [`Self::mark_used`], but a modifier pressed less than `min_ms` ago
    /// still counts as a tap.
    pub fn mark_held(&mut self, now_ms: i64, min_ms: i64) {
        for slot in &mut self.slots {
            if let Some(hold) = &mut slot.hold {
                hold.used |= now_ms - slot.pressed_at_ms >= min_ms;
            }
        }
    }

    pub fn clear_one_shots(&mut self, out: &mut Vec<Action>) {
        for modifier in Modifier::ALL {
            let slot = &self.slots[modifier as usize];
            if slot.state == ModifierState::OneShot && slot.hold.is_none() {
                self.set(modifier, ModifierState::Off, out);
            }
        }
    }

    pub fn reset(&mut self, out: &mut Vec<Action>) {
        for slot in &mut self.slots {
            slot.hold = None;
        }
        self.clear_one_shots(out);
    }

    fn set(&mut self, modifier: Modifier, state: ModifierState, out: &mut Vec<Action>) {
        let slot = &mut self.slots[modifier as usize];
        if slot.state != state {
            slot.state = state;
            out.push(Action::Modifier(modifier, state));
        }
    }
}
