//! Tests named after the requirement IDs in `docs/SPEC.md`.

use lace_core::{
    Action, Binding, Config, Engine, Haptic, Key, Layer, Layout, LayoutError, Modifier,
    ModifierState, Mods, Phase, Touch,
};

const LAYOUT: &str = include_str!("../../../design/layout.json");
const WIDTH: f32 = 360.0;
const SYMBOLS: &str = "!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~";

struct Keyboard {
    engine: Engine,
    config: Config,
    now: i64,
    out: Vec<Action>,
}

impl Keyboard {
    fn new() -> Self {
        let config = Config::default();
        Self {
            engine: Engine::new(Layout::from_json(LAYOUT).unwrap(), config.clone()),
            config,
            now: 1_000,
            out: Vec::new(),
        }
    }

    /// The point where a finger must land to hit the center of a key.
    fn center(&self, id: &str) -> (f32, f32) {
        let key = self
            .engine
            .layout()
            .keys()
            .iter()
            .find(|key| key.id == id)
            .unwrap_or_else(|| panic!("no key {id}"));
        let x = (key.left + key.width / 2.0) * WIDTH / self.engine.layout().columns();
        let y = key.top_dp + key.height_dp / 2.0 + self.config.touch_bias_y_dp;
        (x, y)
    }

    fn send(&mut self, phase: Phase, pointer: i32, (x_dp, y_dp): (f32, f32)) {
        let touch = Touch {
            phase,
            pointer,
            x_dp,
            y_dp,
            time_ms: self.now,
        };
        self.engine.touch(touch, &mut self.out);
    }

    fn down(&mut self, pointer: i32, id: &str) {
        self.send(Phase::Down, pointer, self.center(id));
    }

    fn up(&mut self, pointer: i32, id: &str) {
        self.send(Phase::Up, pointer, self.center(id));
    }

    fn tap(&mut self, id: &str) {
        self.down(0, id);
        self.wait(30);
        self.up(0, id);
        self.wait(30);
    }

    fn slow_tap(&mut self, id: &str) {
        self.tap(id);
        self.wait(self.config.double_tap_ms);
    }

    fn flick(&mut self, id: &str) {
        let (x, y) = self.center(id);
        self.send(Phase::Down, 0, (x, y));
        self.wait(40);
        self.send(Phase::Up, 0, (x, y - 20.0));
        self.wait(40);
    }

    /// Advances time, running timers exactly when they are due.
    fn wait(&mut self, ms: i64) {
        let end = self.now + ms;
        while let Some(deadline) = self.engine.next_deadline().filter(|due| *due <= end) {
            self.engine.tick(deadline, &mut self.out);
        }
        self.now = end;
    }

    /// Holds the space bar until cursor control starts. Returns the position.
    fn hold_space(&mut self) -> (f32, f32) {
        let start = self.center("space");
        self.send(Phase::Down, 0, start);
        self.wait(self.config.hold_ms);
        assert!(self.out.contains(&Action::CursorMode(true)));
        start
    }

    /// Moves in a straight line made of `parts` touch events.
    fn slide(&mut self, from: (f32, f32), by: (f32, f32), parts: u32) -> (f32, f32) {
        for part in 1..=parts {
            let progress = part as f32 / parts as f32;
            self.wait(1);
            let point = (from.0 + by.0 * progress, from.1 + by.1 * progress);
            self.send(Phase::Move, 0, point);
        }
        (from.0 + by.0, from.1 + by.1)
    }

    /// What the app would receive so far, in a readable form.
    fn typed(&mut self) -> String {
        let text = self.out.iter().filter_map(describe).collect();
        self.out.clear();
        text
    }
}

fn describe(action: &Action) -> Option<String> {
    let (key, mods) = match action {
        Action::Text(character) => return Some(character.to_string()),
        Action::Paste => return Some("<Paste>".into()),
        Action::Emoji => return Some("<Emoji>".into()),
        Action::Key { key, mods } => (key, mods),
        _ => return None,
    };
    let mut text = String::from("<");
    for (mask, prefix) in [(Mods::CTRL, "C-"), (Mods::ALT, "A-"), (Mods::SHIFT, "S-")] {
        if mods.intersects(mask) {
            text += prefix;
        }
    }
    match key {
        Key::Char(character) => text.push(*character),
        Key::Named(named) => text += &format!("{named:?}"),
    }
    Some(text + ">")
}

#[test]
fn lay_1_layout_matches_the_design_file() {
    let layout = Layout::from_json(LAYOUT).unwrap();
    assert_eq!(layout.height_dp(), 302.0);
    assert_eq!(layout.reference_width_dp(), WIDTH);
    assert_eq!(layout.keys().len(), 53);
}

#[test]
fn lay_1_broken_layouts_are_rejected() {
    let layout = |keys: &str| {
        Layout::from_json(&format!(
            r#"{{"columns":2,"referenceWidthDp":100,"rows":[{{"heightDp":50,"keys":[{keys}]}}]}}"#
        ))
    };
    assert!(layout(r#"{"id":"a","w":2,"label":"a"}"#).is_ok());
    assert!(matches!(
        layout(r#"{"id":"a","w":1,"label":"a"}"#),
        Err(LayoutError::RowWidth { .. })
    ));
    assert!(matches!(
        layout(r#"{"id":"mystery","w":2,"label":"??"}"#),
        Err(LayoutError::UnknownKey(_))
    ));
    assert!(matches!(
        layout(r#"{"id":"a","w":0.5,"label":"a"},{"id":"b","w":1.5,"label":"b"}"#),
        Err(LayoutError::InvalidSize(_))
    ));
    assert!(matches!(Layout::from_json("{"), Err(LayoutError::Json(_))));
}

#[test]
fn lay_3_every_symbol_can_be_typed_on_both_layers() {
    let layout = Layout::from_json(LAYOUT).unwrap();
    for layer in [Layer::Base, Layer::Symbols] {
        for symbol in SYMBOLS.chars() {
            let mut keyboard = Keyboard::new();
            if layer == Layer::Symbols {
                keyboard.tap("sym");
            }
            let wanted = Binding::Char(symbol);
            let key = layout
                .keys()
                .iter()
                .find(|key| key.face(layer).tap == wanted || key.face(layer).flick == Some(wanted))
                .unwrap_or_else(|| panic!("{symbol} is missing on {layer:?}"));
            if key.face(layer).tap == wanted {
                keyboard.tap(&key.id);
            } else {
                keyboard.flick(&key.id);
            }
            assert_eq!(keyboard.typed(), symbol.to_string());
        }
    }
}

#[test]
fn lay_4_symbols_stay_on_the_same_key() {
    let layout = Layout::from_json(LAYOUT).unwrap();
    for key in layout.keys() {
        if let Some(flick) = key.base.flick {
            let symbols = key.symbols;
            assert!(
                symbols.tap == flick || symbols.flick == Some(flick),
                "{} moves its symbol",
                key.id
            );
        }
    }
}

#[test]
fn lay_5_symbol_layer_stays_open_until_abc() {
    let mut keyboard = Keyboard::new();
    for id in ["sym", "u", "u", "sym", "u"] {
        keyboard.tap(id);
    }
    assert_eq!(keyboard.typed(), "++u");
}

#[test]
fn emo_1_the_emoji_key_opens_the_picker_on_both_layers() {
    let mut keyboard = Keyboard::new();
    type_keys(&mut keyboard, "gi");
    keyboard.tap("emoji");
    assert_eq!(keyboard.typed(), "gi<Emoji>");
    assert_eq!(keyboard.engine.word(), "");
    keyboard.tap("sym");
    keyboard.tap("emoji");
    assert_eq!(keyboard.typed(), "<Emoji>");
}

#[test]
fn typ_1_key_centers_select_their_key() {
    let layout = Layout::from_json(LAYOUT).unwrap();
    for width in [320.0, WIDTH, 411.0] {
        for (index, key) in layout.keys().iter().enumerate() {
            let x = (key.left + key.width / 2.0) * width / layout.columns();
            let y = key.top_dp + key.height_dp / 2.0;
            assert_eq!(layout.key_at(x, y, width), index, "{}", key.id);
        }
    }
}

#[test]
fn typ_1_every_point_types_something_nearby() {
    let layout = Layout::from_json(LAYOUT).unwrap();
    for x in 0..=360 {
        for y in 0..=302 {
            let (x, y) = (x as f32, y as f32);
            let key = &layout.keys()[layout.key_at(x, y, WIDTH)];
            let middle = key.top_dp + key.height_dp / 2.0;
            assert!(
                (y - middle).abs() <= key.height_dp,
                "{x},{y} hit {}",
                key.id
            );
        }
    }
}

#[test]
fn typ_1_space_beside_a_and_l_belongs_to_them() {
    let layout = Layout::from_json(LAYOUT).unwrap();
    let id = |x, y| layout.keys()[layout.key_at(x, y, WIDTH)].id.as_str();
    // The row spans 140 to 194 dp.
    for y in [155.0, 167.0, 179.0] {
        assert_eq!(id(0.0, y), "a");
        assert_eq!(id(360.0, y), "l");
    }
}

#[test]
fn typ_1_touches_outside_the_keyboard_use_the_edge() {
    let layout = Layout::from_json(LAYOUT).unwrap();
    let id = |x, y| layout.keys()[layout.key_at(x, y, WIDTH)].id.as_str();
    assert_eq!(id(-50.0, -50.0), "esc");
    assert_eq!(id(900.0, 900.0), "enter");
}

#[test]
fn typ_2_drifting_keeps_the_first_key() {
    let mut keyboard = Keyboard::new();
    let (x, y) = keyboard.center("g");
    for (dx, dy) in [(40.0, 0.0), (-40.0, 5.0), (0.0, 60.0), (10.0, -13.0)] {
        keyboard.send(Phase::Down, 0, (x, y));
        keyboard.send(Phase::Move, 0, (x + dx, y + dy));
        keyboard.send(Phase::Up, 0, (x + dx, y + dy));
    }
    assert_eq!(keyboard.typed(), "gggg");
}

#[test]
fn typ_3_overlapping_keys_keep_touch_down_order() {
    for first_up in [0, 1] {
        let mut keyboard = Keyboard::new();
        let ids = ["a", "b"];
        keyboard.down(0, "a");
        keyboard.wait(20);
        keyboard.down(1, "b");
        keyboard.wait(20);
        keyboard.up(first_up, ids[first_up as usize]);
        keyboard.wait(20);
        keyboard.up(1 - first_up, ids[1 - first_up as usize]);
        assert_eq!(keyboard.typed(), "ab");
    }
}

#[test]
fn typ_3_overlap_with_the_space_bar() {
    let mut keyboard = Keyboard::new();
    keyboard.down(0, "a");
    keyboard.down(1, "space");
    keyboard.down(2, "b");
    // The space bar has already fired, so holding it longer does nothing.
    keyboard.wait(1_000);
    for (pointer, id) in [(0, "a"), (1, "space"), (2, "b")] {
        keyboard.up(pointer, id);
    }
    assert_eq!(keyboard.typed(), "a b");
}

#[test]
fn typ_4_flicks() {
    let mut keyboard = Keyboard::new();
    keyboard.flick("u");
    keyboard.flick("1");
    keyboard.flick("z");
    assert_eq!(keyboard.typed(), "+!z");
    keyboard.tap("sym");
    keyboard.flick("1");
    assert_eq!(keyboard.typed(), "<Function(1)>");
}

#[test]
fn typ_4_sideways_movement_is_not_a_flick() {
    let mut keyboard = Keyboard::new();
    let (x, y) = keyboard.center("u");
    keyboard.send(Phase::Down, 0, (x, y));
    keyboard.send(Phase::Up, 0, (x + 25.0, y - 20.0));
    assert_eq!(keyboard.typed(), "u");
}

#[test]
fn typ_5_backspace_repeats_until_released() {
    let mut keyboard = Keyboard::new();
    keyboard.down(0, "backspace");
    assert_eq!(keyboard.typed(), "<Backspace>");
    keyboard.wait(399);
    assert_eq!(keyboard.typed(), "");
    keyboard.wait(1 + 40 * 2);
    assert_eq!(keyboard.typed(), "<Backspace>".repeat(3));
    keyboard.up(0, "backspace");
    keyboard.wait(1_000);
    assert_eq!(keyboard.typed(), "");
}

#[test]
fn typ_5_a_late_timer_does_not_cause_a_burst() {
    let mut keyboard = Keyboard::new();
    keyboard.down(0, "backspace");
    keyboard.typed();
    keyboard.now += 2_000;
    keyboard.engine.tick(keyboard.now, &mut keyboard.out);
    assert_eq!(keyboard.typed(), "<Backspace>");
    assert_eq!(keyboard.engine.next_deadline(), Some(keyboard.now + 40));
}

#[test]
fn typ_7_press_is_reported_on_touch_down() {
    let mut keyboard = Keyboard::new();
    keyboard.down(0, "a");
    assert!(matches!(keyboard.out[0], Action::Press(_)));
    assert_eq!(keyboard.out[1], Action::Haptic(Haptic::KeyPress));
    assert_eq!(keyboard.typed(), "");
}

#[test]
fn mod_1_one_shot_applies_once() {
    let mut keyboard = Keyboard::new();
    for id in ["ctrl", "c", "c", "shift", "a", "a"] {
        keyboard.tap(id);
    }
    assert_eq!(keyboard.typed(), "<C-c>cAa");
}

#[test]
fn mod_1_one_shot_survives_a_layer_change() {
    let mut keyboard = Keyboard::new();
    for id in ["ctrl", "sym", "j"] {
        keyboard.tap(id);
    }
    assert_eq!(keyboard.typed(), "<C-[>");
}

#[test]
fn mod_1_second_slow_tap_turns_it_off() {
    let mut keyboard = Keyboard::new();
    keyboard.slow_tap("ctrl");
    keyboard.slow_tap("ctrl");
    keyboard.tap("c");
    assert_eq!(keyboard.typed(), "c");
}

#[test]
fn mod_2_double_tap_locks() {
    let mut keyboard = Keyboard::new();
    keyboard.tap("shift");
    keyboard.tap("shift");
    assert_eq!(
        keyboard.engine.modifier(Modifier::Shift),
        ModifierState::Locked
    );
    for id in ["a", "b", "shift", "c"] {
        keyboard.tap(id);
    }
    assert_eq!(keyboard.typed(), "ABc");
}

#[test]
fn mod_3_holding_applies_to_every_key() {
    let mut keyboard = Keyboard::new();
    keyboard.down(1, "shift");
    keyboard.tap("a");
    keyboard.tap("b");
    keyboard.up(1, "shift");
    keyboard.tap("c");
    assert_eq!(keyboard.typed(), "ABc");
}

#[test]
fn mod_3_modifier_released_before_the_key() {
    let mut keyboard = Keyboard::new();
    keyboard.down(1, "shift");
    keyboard.down(0, "a");
    keyboard.up(1, "shift");
    keyboard.up(0, "a");
    keyboard.tap("b");
    assert_eq!(keyboard.typed(), "Ab");
}

#[test]
fn mod_3_modifier_pressed_after_the_key() {
    let mut keyboard = Keyboard::new();
    keyboard.down(0, "a");
    keyboard.down(1, "shift");
    keyboard.up(0, "a");
    keyboard.up(1, "shift");
    keyboard.tap("b");
    assert_eq!(keyboard.typed(), "aB");
}

#[test]
fn mod_4_modifiers_combine() {
    let mut keyboard = Keyboard::new();
    for id in ["ctrl", "alt", "x", "ctrl", "shift", "c", "alt", "left"] {
        keyboard.tap(id);
    }
    assert_eq!(keyboard.typed(), "<C-A-x><C-S-c><A-Left>");
}

#[test]
fn mod_6_shift_leaves_digits_and_symbols_alone() {
    let mut keyboard = Keyboard::new();
    for id in ["shift", "1", "a", "shift", "tab", "shift", "minus", "a"] {
        keyboard.tap(id);
    }
    assert_eq!(keyboard.typed(), "1a<S-Tab>-a");
    for id in ["ctrl", "shift", "minus"] {
        keyboard.tap(id);
    }
    assert_eq!(keyboard.typed(), "<C-->");
}

#[test]
fn cur_1_tap_types_one_space() {
    let mut keyboard = Keyboard::new();
    keyboard.tap("space");
    keyboard.wait(1_000);
    assert_eq!(keyboard.typed(), " ");
}

#[test]
fn cur_1_late_events_still_count_as_a_tap() {
    let mut keyboard = Keyboard::new();
    let (x, y) = keyboard.center("space");
    keyboard.down(0, "space");
    // The timer runs first, then a release from before the deadline arrives.
    keyboard.engine.tick(keyboard.now + 230, &mut keyboard.out);
    keyboard.now += 210;
    keyboard.send(Phase::Move, 0, (x + 30.0, y));
    keyboard.send(Phase::Up, 0, (x + 45.0, y));
    assert_eq!(keyboard.typed(), " ");
}

#[test]
fn cur_2_and_9_hold_vibrates_and_types_nothing() {
    let mut keyboard = Keyboard::new();
    keyboard.hold_space();
    assert!(keyboard.out.contains(&Action::Haptic(Haptic::CursorStart)));
    keyboard.wait(1_000);
    keyboard.up(0, "space");
    assert!(keyboard.out.contains(&Action::CursorMode(false)));
    assert_eq!(keyboard.typed(), "");
}

#[test]
fn cur_3_horizontal_steps() {
    let mut keyboard = Keyboard::new();
    let start = keyboard.hold_space();
    let end = keyboard.slide(start, (35.0, 0.0), 7);
    assert_eq!(keyboard.typed(), "<Right>".repeat(3));
    keyboard.slide(end, (-20.0, 0.0), 7);
    assert_eq!(keyboard.typed(), "<Left>".repeat(2));
}

#[test]
fn cur_3_movement_before_the_hold_does_not_count() {
    let mut keyboard = Keyboard::new();
    let start = keyboard.center("space");
    keyboard.send(Phase::Down, 0, start);
    keyboard.wait(100);
    let end = keyboard.slide(start, (40.0, 0.0), 5);
    keyboard.wait(200);
    assert_eq!(keyboard.typed(), "");
    keyboard.slide(end, (10.0, 0.0), 5);
    assert_eq!(keyboard.typed(), "<Right>");
}

#[test]
fn cur_4_vertical_steps() {
    let mut keyboard = Keyboard::new();
    let start = keyboard.hold_space();
    let end = keyboard.slide(start, (0.0, -70.0), 10);
    assert_eq!(keyboard.typed(), "<Up>".repeat(3));
    keyboard.slide(end, (0.0, 44.0), 10);
    assert_eq!(keyboard.typed(), "<Down>".repeat(2));
}

#[test]
fn cur_5_speed_does_not_change_the_result() {
    for by in [(73.0, 0.0), (-73.0, 12.0), (15.0, -115.0), (40.0, -90.0)] {
        let results: Vec<String> = [1, 3, 20, 200]
            .into_iter()
            .map(|parts| {
                let mut keyboard = Keyboard::new();
                let start = keyboard.hold_space();
                keyboard.slide(start, by, parts);
                keyboard.typed()
            })
            .collect();
        assert!(!results[0].is_empty());
        assert!(
            results.iter().all(|r| *r == results[0]),
            "{by:?} {results:?}"
        );
    }
}

#[test]
fn cur_5_jitter_does_not_lose_steps() {
    let mut keyboard = Keyboard::new();
    let start = keyboard.hold_space();
    let mut at = start;
    for _ in 0..34 {
        at = keyboard.slide(at, (1.5, 0.0), 1);
        at = keyboard.slide(at, (-0.5, 0.0), 1);
    }
    assert_eq!(keyboard.typed(), "<Right>".repeat(3));
}

#[test]
fn cur_6_slides_stay_on_their_main_axis() {
    // Up to 40 degrees away from each axis.
    for degrees in 0..=40 {
        let (minor, major) = (degrees as f32).to_radians().sin_cos();
        for sign in [-1.0, 1.0] {
            let mut keyboard = Keyboard::new();
            let start = keyboard.hold_space();
            keyboard.slide(start, (100.0 * major, sign * 100.0 * minor), 25);
            let typed = keyboard.typed();
            assert!(typed.contains("Right"));
            assert!(!typed.contains("Up") && !typed.contains("Down"), "{typed}");

            let mut keyboard = Keyboard::new();
            let start = keyboard.hold_space();
            keyboard.slide(start, (sign * 100.0 * minor, -100.0 * major), 25);
            let typed = keyboard.typed();
            assert!(typed.contains("Up"));
            assert!(
                !typed.contains("Left") && !typed.contains("Right"),
                "{typed}"
            );
        }
    }
}

#[test]
fn cur_6_turning_a_corner_switches_axis() {
    let mut keyboard = Keyboard::new();
    let start = keyboard.hold_space();
    let corner = keyboard.slide(start, (0.0, -44.0), 10);
    assert_eq!(keyboard.typed(), "<Up>".repeat(2));
    let corner = keyboard.slide(corner, (30.0, 0.0), 10);
    assert_eq!(keyboard.typed(), "<Right>".repeat(3));
    keyboard.slide(corner, (0.0, -44.0), 10);
    assert_eq!(keyboard.typed(), "<Up>".repeat(2));
}

#[test]
fn cur_7_holding_at_the_bottom_edge_repeats() {
    let mut keyboard = Keyboard::new();
    let start = keyboard.hold_space();
    let end = keyboard.slide(start, (0.0, 24.0), 4);
    assert_eq!(keyboard.typed(), "<Down>");
    keyboard.wait(250 + 70 * 2);
    assert_eq!(keyboard.typed(), "<Down>".repeat(3));

    // Moving back a little stops it, even though the finger is still low.
    keyboard.slide(end, (0.0, -6.0), 3);
    keyboard.wait(1_000);
    assert_eq!(keyboard.typed(), "");
    keyboard.up(0, "space");
    assert_eq!(keyboard.engine.next_deadline(), None);
}

#[test]
fn cur_7_release_stops_the_repeat() {
    let mut keyboard = Keyboard::new();
    let start = keyboard.hold_space();
    let end = keyboard.slide(start, (170.0, 0.0), 10);
    keyboard.wait(400);
    assert!(keyboard.typed().len() > "<Right>".len() * 17);
    keyboard.send(Phase::Up, 0, end);
    keyboard.wait(1_000);
    assert_eq!(keyboard.typed(), "");
}

#[test]
fn cur_8_one_shot_lasts_for_the_whole_gesture() {
    let mut keyboard = Keyboard::new();
    keyboard.tap("ctrl");
    let start = keyboard.hold_space();
    let end = keyboard.slide(start, (30.0, 0.0), 5);
    keyboard.send(Phase::Up, 0, end);
    keyboard.tap("c");
    assert_eq!(keyboard.typed(), "<C-Right><C-Right><C-Right>c");
}

#[test]
fn cur_other_fingers_are_ignored() {
    let mut keyboard = Keyboard::new();
    keyboard.hold_space();
    keyboard.down(1, "a");
    keyboard.up(1, "a");
    keyboard.up(0, "space");
    assert_eq!(keyboard.typed(), "");
}

#[test]
fn pst_1_paste_is_only_on_the_symbol_layer() {
    let mut keyboard = Keyboard::new();
    for id in ["v", "sym", "v"] {
        keyboard.tap(id);
    }
    assert_eq!(keyboard.typed(), "v<Paste>");
}

#[test]
fn rel_1_cancel_and_reset_stop_everything() {
    for id in ["a", "backspace", "space", "shift"] {
        for reset in [false, true] {
            for held_ms in [10, 600] {
                let mut keyboard = Keyboard::new();
                keyboard.down(0, id);
                keyboard.wait(held_ms);
                keyboard.typed();
                if reset {
                    keyboard.engine.reset(&mut keyboard.out);
                } else {
                    keyboard.send(Phase::Cancel, 0, (0.0, 0.0));
                }
                assert!(keyboard.out.iter().any(|a| matches!(a, Action::Release(_))));
                assert_eq!(keyboard.engine.next_deadline(), None);
                keyboard.up(0, id);
                keyboard.wait(1_000);
                assert_eq!(keyboard.typed(), "", "{id}");
                keyboard.tap("b");
                assert_eq!(keyboard.typed(), "b", "{id}");
            }
        }
    }
}

#[test]
fn rel_1_reset_clears_one_shots_but_keeps_locks() {
    let mut keyboard = Keyboard::new();
    keyboard.tap("alt");
    keyboard.tap("ctrl");
    keyboard.tap("ctrl");
    keyboard.engine.reset(&mut keyboard.out);
    keyboard.tap("c");
    assert_eq!(keyboard.typed(), "<C-c>");
}

#[test]
fn rel_2_invalid_positions_are_ignored() {
    let mut keyboard = Keyboard::new();
    keyboard.hold_space();
    keyboard.send(Phase::Move, 0, (f32::NAN, f32::INFINITY));
    keyboard.up(0, "space");
    assert_eq!(keyboard.typed(), "");

    keyboard.send(Phase::Down, 0, (f32::NAN, f32::INFINITY));
    keyboard.send(Phase::Up, 0, (f32::NAN, f32::INFINITY));
    assert_eq!(keyboard.typed(), "<Escape>");
}

#[test]
fn rel_2_random_touches_never_break_the_engine() {
    let mut keyboard = Keyboard::new();
    let mut seed = 0x2545_f491_4f6c_dd1d_u64;
    let mut random = move |limit: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % limit
    };
    let mut pressed = 0_i64;
    for _ in 0..200_000 {
        let phase = match random(20) {
            0..=5 => Phase::Down,
            6..=12 => Phase::Move,
            13..=18 => Phase::Up,
            _ => Phase::Cancel,
        };
        let point = match random(500) {
            0 => (f32::NAN, f32::INFINITY),
            _ => (random(400) as f32 - 20.0, random(360) as f32 - 20.0),
        };
        keyboard.send(phase, random(4) as i32, point);
        keyboard.wait(random(120) as i64);
        for action in keyboard.out.drain(..) {
            match action {
                Action::Press(_) => pressed += 1,
                Action::Release(_) => pressed -= 1,
                _ => {}
            }
        }
        assert!((0..=4).contains(&pressed));
    }
    for pointer in 0..4 {
        keyboard.send(Phase::Up, pointer, (0.0, 0.0));
    }
    assert_eq!(keyboard.engine.next_deadline(), None);
}

#[test]
fn typ_8_flick_is_reported_while_the_finger_moves() {
    let mut keyboard = Keyboard::new();
    let (x, y) = keyboard.center("q");
    let flicks = |keyboard: &Keyboard| -> Vec<bool> {
        let flick = |action: &Action| match action {
            Action::Flick(_, on) => Some(*on),
            _ => None,
        };
        keyboard.out.iter().filter_map(flick).collect()
    };
    keyboard.send(Phase::Down, 0, (x, y));
    keyboard.send(Phase::Move, 0, (x, y - 20.0));
    keyboard.send(Phase::Move, 0, (x, y - 22.0));
    assert_eq!(flicks(&keyboard), [true]);
    keyboard.send(Phase::Move, 0, (x, y));
    assert_eq!(flicks(&keyboard), [true, false]);
    keyboard.send(Phase::Up, 0, (x, y));
    assert_eq!(keyboard.typed(), "q");
}

#[test]
fn cur_10_holding_shift_selects() {
    let mut keyboard = Keyboard::new();
    let start = keyboard.hold_space();
    let middle = keyboard.slide(start, (-20.0, 0.0), 5);
    keyboard.down(1, "shift");
    keyboard.wait(300);
    let end = keyboard.slide(middle, (-20.0, 0.0), 5);
    keyboard.up(1, "shift");
    let end = keyboard.slide(end, (-10.0, 0.0), 5);
    keyboard.send(Phase::Up, 0, end);
    keyboard.tap("a");
    assert_eq!(keyboard.typed(), "<Left><Left><S-Left><S-Left><Left>a");
}

#[test]
fn cur_10_tapping_shift_selects_until_the_gesture_ends() {
    let mut keyboard = Keyboard::new();
    let start = keyboard.hold_space();
    keyboard.down(1, "shift");
    keyboard.wait(50);
    keyboard.up(1, "shift");
    let end = keyboard.slide(start, (-20.0, 0.0), 5);
    keyboard.send(Phase::Up, 0, end);
    keyboard.tap("a");
    assert_eq!(keyboard.typed(), "<S-Left><S-Left>a");
}

#[test]
fn cur_10_shift_released_after_the_space_bar_is_not_left_on() {
    let mut keyboard = Keyboard::new();
    let start = keyboard.hold_space();
    keyboard.down(1, "shift");
    let end = keyboard.slide(start, (-20.0, 0.0), 5);
    keyboard.send(Phase::Up, 0, end);
    keyboard.up(1, "shift");
    keyboard.tap("a");
    assert_eq!(keyboard.typed(), "<S-Left><S-Left>a");
}

#[test]
fn cur_10_selecting_continues_at_an_edge() {
    let mut keyboard = Keyboard::new();
    let start = keyboard.hold_space();
    keyboard.down(1, "shift");
    let height = keyboard.engine.layout().height_dp();
    keyboard.slide(start, (0.0, height - 1.0 - start.1), 5);
    keyboard.typed();
    keyboard.wait(1_000);
    let typed = keyboard.typed();
    assert!(typed.starts_with("<S-Down><S-Down>"), "{typed}");
}

fn type_keys(keyboard: &mut Keyboard, text: &str) {
    for c in text.chars() {
        match c {
            ' ' => keyboard.tap("space"),
            '|' => keyboard.flick("e"),
            '.' => keyboard.tap("period"),
            _ => keyboard.tap(&c.to_string()),
        }
    }
}

#[test]
fn sug_1_suggestions_continue_the_current_word() {
    let mut keyboard = Keyboard::new();
    assert!(keyboard.engine.suggestions().is_empty());
    type_keys(&mut keyboard, "gi");
    assert_eq!(keyboard.engine.word(), "gi");
    assert_eq!(keyboard.engine.suggestions()[0], "git");
    for word in keyboard.engine.suggestions() {
        assert!(word.starts_with("gi") && word.len() > 2, "{word}");
    }
    assert!(keyboard.engine.suggestions().len() <= 3);
    type_keys(&mut keyboard, "t ");
    assert!(keyboard.engine.suggestions().is_empty());
}

#[test]
fn sug_2_accepting_types_only_the_rest() {
    let mut keyboard = Keyboard::new();
    type_keys(&mut keyboard, "gi");
    keyboard.engine.accept(0, &mut keyboard.out);
    assert_eq!(keyboard.typed(), "git ");
    keyboard.engine.accept(0, &mut keyboard.out);
    assert_eq!(keyboard.typed(), "");
}

#[test]
fn sug_2_accepting_with_a_key_still_down_keeps_the_order() {
    let mut keyboard = Keyboard::new();
    type_keys(&mut keyboard, "g");
    let choice = keyboard.engine.suggestions()[0].clone();
    assert_eq!(choice, "git");
    keyboard.down(0, "i");
    keyboard.engine.accept(0, &mut keyboard.out);
    keyboard.up(0, "i");
    assert_eq!(keyboard.typed(), "git ");

    type_keys(&mut keyboard, "g");
    keyboard.down(0, "x");
    keyboard.engine.accept(0, &mut keyboard.out);
    keyboard.up(0, "x");
    assert_eq!(keyboard.typed(), "gx");
}

#[test]
fn sug_3_commands_come_first_where_a_shell_expects_one() {
    let mut keyboard = Keyboard::new();
    type_keys(&mut keyboard, "gre");
    assert_eq!(keyboard.engine.suggestions()[0], "grep");
    keyboard.tap("enter");
    type_keys(&mut keyboard, "cd re");
    let argument = keyboard.engine.suggestions();
    keyboard.tap("enter");
    type_keys(&mut keyboard, "ls | re");
    assert_ne!(keyboard.engine.suggestions(), argument);
}

#[test]
fn sug_4_an_unknown_position_gives_no_suggestions() {
    for id in ["left", "backspace", "tab"] {
        let mut keyboard = Keyboard::new();
        keyboard.tap(id);
        type_keys(&mut keyboard, "gi");
        assert_eq!(keyboard.engine.word(), "", "{id}");
        type_keys(&mut keyboard, " gi");
        assert_eq!(keyboard.engine.word(), "gi", "{id}");
    }
    let mut keyboard = Keyboard::new();
    type_keys(&mut keyboard, "gix");
    keyboard.tap("backspace");
    assert_eq!(keyboard.engine.word(), "gi");
    keyboard.engine.forget_word();
    assert!(keyboard.engine.suggestions().is_empty());
}
