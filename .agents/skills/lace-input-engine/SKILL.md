---
name: lace-input-engine
description: Use when writing, testing, or debugging the Rust input engine for Lace Keyboard, including key selection, typo reduction, multi-touch, flicks, key repeat, Ctrl/Alt/Shift state, and space bar cursor control.
---

# Lace input engine

`crates/lace-core` turns touch events into actions. It must stay pure Rust: no JNI, Android types, clock access, threads, or I/O. This lets it run under `cargo test` in Termux.

## Interface

```rust
pub enum Phase { Down, Move, Up, Cancel }

pub struct Touch {
    pub phase: Phase,
    pub pointer: i32,
    pub x_dp: f32,
    pub y_dp: f32,
    pub time_ms: i64,
}

impl Engine {
    pub fn touch(&mut self, touch: Touch, out: &mut Vec<Action>);
    pub fn tick(&mut self, now_ms: i64, out: &mut Vec<Action>);
    pub fn next_deadline(&self) -> Option<i64>;
    pub fn reset(&mut self, out: &mut Vec<Action>);
    pub fn word(&self) -> &str;
    pub fn suggestions(&self) -> Vec<String>;
    pub fn accept(&mut self, index: usize, out: &mut Vec<Action>);
    pub fn forget_word(&mut self);
}
```

- Coordinates are in dp, so tuning does not depend on the screen.
- The engine never waits. The caller schedules `tick` for `next_deadline` and reschedules after every call.
- `reset` runs when the input field changes. It clears pointers, timers, and one-key modifiers. Its actions only update what is drawn. Locked modifiers and the current layer are kept until the user decides otherwise; see the open questions in `docs/SPEC.md`.
- The caller owns `out` and reuses it, so normal typing does not allocate.

Actions describe intent: text to insert, a named key with modifiers, a layer change, haptic feedback, or a visual state change. They do not contain Android key codes.

## Tuning values

Keep these in one `Config` struct. They are starting points to adjust through real use, not measured results.

| Name | Start | Purpose |
| --- | --- | --- |
| `touch_bias_y_dp` | 3 | Moves the touch point up to offset fingers landing low |
| `flick_distance_dp` | 14 | Upward travel needed for a flick |
| `hold_ms` | 220 | Time before the space bar starts cursor control |
| `double_tap_ms` | 300 | Locks a modifier |
| `repeat_delay_ms` | 400 | Time before a key starts repeating |
| `repeat_interval_ms` | 40 | Time between repeats |
| `cursor_step_x_dp` | 10 | Horizontal travel per character |
| `cursor_step_y_dp` | 22 | Vertical travel per line |
| `cursor_edge_dp` | 16 | Distance from an edge that triggers continuous movement |
| `cursor_edge_delay_ms` | 250 | Time at an edge before continuous movement starts |
| `cursor_edge_ms` | 70 | Time between steps at an edge |

## Choosing a key

1. Subtract `touch_bias_y_dp` from `y`.
2. Give every key a **core**: its touch area shrunk by half a column on the left and right, and by half its height on the top and bottom. A normal key's core is a point. A wide key's core is a horizontal line, so its whole width counts equally. The first and last keys in a row also own the empty space beside them, so `a` and `l` are treated as wide keys.
3. Choose the key whose core is closest. Scale horizontal and vertical distance separately, because keys are taller than they are wide.
4. Clamp points outside the keyboard to its edge. A touch-down always selects a key.

The key is **chosen on touch-down and does not change** as the finger drifts. Small slips while lifting a finger are a common source of typos.

Do not add dictionary-based correction. Changing `ls` or a variable name is worse than leaving a typo.

## When keys fire

| Key | Fires |
| --- | --- |
| Letters, digits, symbols | On release, since it may become a flick |
| Space | On release before `hold_ms` |
| Backspace and arrows | On touch-down, then repeats |
| Esc, Tab, Enter, emoji | On release, no repeat |
| Modifiers, the Lace Code key, `ABC` | On touch-down |

**Fast typing:** if a second finger lands while a character key is still down, fire the first key immediately, then track the second. Output must follow touch-down order. The first finger's later release does nothing. A new touch also stops a repeating key.

Modifiers are recorded at touch-down, so releasing `Shift` just before the letter still gives a capital.

**Flick:** on release, upward travel must reach `flick_distance_dp` and exceed horizontal travel. Keys without a flick symbol treat the gesture as a tap.

**Cancel:** discards the pointer and fires nothing.

## Modifiers

`Ctrl`, `Alt`, and `Shift` each have their own state:

```text
Off --tap--> OneShot --tap within double_tap_ms--> Locked --tap--> Off
              |
              +--next non-modifier key--> Off
              +--tap after double_tap_ms--> Off
```

Holding a modifier while pressing another key applies it to that key. Releasing it afterwards returns it to `Off`, not `OneShot`.

`Shift` capitalizes letters and is passed along with special keys. It leaves digits and symbols typed as text unchanged, but a one-shot `Shift` still clears.

Modifiers combine, so `Ctrl` + `Alt` + letter must work. A one-shot modifier stays active for an entire cursor-control gesture and clears when the gesture ends.

## Space bar cursor control

```text
Idle --space down--> Pending
Pending --release before hold_ms--> type space --> Idle
Pending --second finger lands--> type space --> Idle, handle second finger
Pending --hold_ms passes--> Cursor
Cursor --move--> emit arrow keys
Cursor --release or cancel--> Idle, type nothing
```

- On entering `Cursor`, use the finger's current position as the new origin. Earlier movement must not cause a jump. Send one haptic action.
- If a release from before the deadline arrives after the timer ran, treat it as a tap.
- The whole keyboard becomes the tracking area. Ignore other fingers until the gesture ends, except on modifier keys. Those apply to the steps that follow, so holding or tapping `Shift` selects text.
- Process movement in increments of at most 1 dp. Emit one arrow action for each full step and keep the remainder. A slow slide and a fast slide over the same distance give the same number of steps.
- Measure each step from the furthest point reached in the opposite direction. Reversing then responds after one step, and finger jitter does not lose progress.
- Lock to one axis so a horizontal slide does not change lines. Once either axis has a full step, choose the one with more travel in dp. Switch only when the other axis has a full step and more travel than the current one since the last step. A step on one axis clears the other.
- Within `cursor_edge_dp` of an edge, repeat in the direction of the last step, after `cursor_edge_delay_ms`. This matters most for **down**, because the space bar is already near the bottom of the screen.
- Moving 4 dp away from the edge stops the repeat until the next step.

Do not add acceleration until basic movement feels right to the user. It makes landing on an exact character harder.

## Suggestions

`suggest.rs` follows the actions the engine returns and keeps only the current word. The word lists are in `src/words`, most useful first.

- A suggestion must start with exactly what was typed, so accepting it only adds characters.
- After an arrow, a paste, `Tab`, or deleting past the start of the word, the text before the cursor is unknown. Suggest nothing until the next word starts.
- Commands come first where a shell expects a command.
- Never learn words. That would mean storing typed text.

## Required tests

Tests live in `crates/lace-core/tests/spec.rs` and are named after the requirement IDs in `docs/SPEC.md`. Keep these cases covered:

- Every key's center selects that key, for all rows and both layers.
- Every point on a 1 dp grid selects a key.
- Points beside `a` and `l` select `a` and `l`.
- Drifting within the flick distance keeps the original key.
- Overlapping presses of `a` then `b` produce `ab`, whichever finger lifts first.
- A space tap types one space. A hold without movement types nothing.
- A 35 dp right slide after the hold gives exactly three right arrows.
- Movement before `hold_ms` produces no arrows.
- A mostly horizontal slide produces no vertical arrows.
- Holding at the bottom edge repeats down and stops on release.
- `Ctrl` one-shot followed by `c` then `c` gives `Ctrl+C`, then `c`.
- Cancel and `reset` leave no pending timer.

Use fixed timestamps in tests, never the real clock.

## Changing the feel

When the user reports typos, ask which key they meant and which one appeared. Adjust one value at a time and add the case as a test. Do not log typed text to investigate.
