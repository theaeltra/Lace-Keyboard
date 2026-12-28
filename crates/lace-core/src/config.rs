/// Values that control how typing feels. The defaults are starting points to
/// adjust through real use.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    /// Moves the touch point up to offset fingers landing low.
    pub touch_bias_y_dp: f32,
    /// Upward travel needed for a flick.
    pub flick_distance_dp: f32,
    /// Time before the space bar starts cursor control.
    pub hold_ms: i64,
    /// Longest gap between the two taps that lock a modifier.
    pub double_tap_ms: i64,
    pub repeat_delay_ms: i64,
    pub repeat_interval_ms: i64,
    /// Horizontal travel per character.
    pub cursor_step_x_dp: f32,
    /// Vertical travel per line.
    pub cursor_step_y_dp: f32,
    /// Distance from a keyboard edge that triggers continuous movement.
    pub cursor_edge_dp: f32,
    /// Time at an edge before continuous movement starts.
    pub cursor_edge_delay_ms: i64,
    /// Time between steps at an edge.
    pub cursor_edge_ms: i64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            touch_bias_y_dp: 3.0,
            flick_distance_dp: 14.0,
            hold_ms: 220,
            double_tap_ms: 300,
            repeat_delay_ms: 400,
            repeat_interval_ms: 40,
            cursor_step_x_dp: 10.0,
            cursor_step_y_dp: 22.0,
            cursor_edge_dp: 16.0,
            cursor_edge_delay_ms: 250,
            cursor_edge_ms: 70,
        }
    }
}
