use crate::action::NamedKey;
use crate::config::Config;

const ROUNDING_DP: f32 = 0.01;
/// Travel away from an edge that stops continuous movement. It is large enough
/// to ignore finger jitter.
const EDGE_RELEASE_DP: f32 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Axis {
    X,
    Y,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Direction {
    fn new(axis: Axis, forward: bool) -> Self {
        match (axis, forward) {
            (Axis::X, false) => Self::Left,
            (Axis::X, true) => Self::Right,
            (Axis::Y, false) => Self::Up,
            (Axis::Y, true) => Self::Down,
        }
    }

    fn key(self) -> NamedKey {
        match self {
            Self::Left => NamedKey::Left,
            Self::Right => NamedKey::Right,
            Self::Up => NamedKey::Up,
            Self::Down => NamedKey::Down,
        }
    }
}

/// Travel on one axis since the last step.
///
/// Steps are measured from the furthest point reached in the other direction.
/// Reversing therefore responds after one step of travel, while small jitter
/// does not lose progress.
#[derive(Clone, Copy, Debug, Default)]
struct Track {
    position: f32,
    low: f32,
    high: f32,
}

impl Track {
    fn push(&mut self, delta: f32) {
        self.position += delta;
        self.low = self.low.min(self.position);
        self.high = self.high.max(self.position);
    }

    fn travel(&self) -> f32 {
        (self.position - self.low).max(self.high - self.position)
    }

    fn has_step(&self, step: f32) -> bool {
        self.travel() >= step - ROUNDING_DP
    }

    /// Removes one step and returns whether it was forward.
    fn take_step(&mut self, step: f32) -> Option<bool> {
        if !self.has_step(step) {
            return None;
        }
        let forward = self.position - self.low >= self.high - self.position;
        let rest = (self.travel() - step).max(0.0);
        *self = Self::default();
        self.push(if forward { rest } else { -rest });
        Some(forward)
    }
}

#[derive(Clone, Copy, Debug)]
struct EdgeRepeat {
    direction: Direction,
    next_ms: i64,
    /// Furthest point reached toward the edge.
    furthest: f32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Bounds {
    pub width_dp: f32,
    pub height_dp: f32,
}

#[derive(Debug)]
pub(crate) struct Cursor {
    x: f32,
    y: f32,
    track_x: Track,
    track_y: Track,
    axis: Option<Axis>,
    heading: Option<Direction>,
    edge: Option<EdgeRepeat>,
    pub moved: bool,
}

impl Cursor {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            x,
            y,
            track_x: Track::default(),
            track_y: Track::default(),
            axis: None,
            heading: None,
            edge: None,
            moved: false,
        }
    }

    pub fn next_deadline(&self) -> Option<i64> {
        self.edge.map(|edge| edge.next_ms)
    }

    /// Moves in small increments, so the result does not depend on how often
    /// the screen reports the finger's position.
    pub fn move_to(
        &mut self,
        x: f32,
        y: f32,
        now_ms: i64,
        bounds: Bounds,
        config: &Config,
        emit: &mut impl FnMut(NamedKey),
    ) {
        let (start_x, start_y) = (self.x, self.y);
        let (dx, dy) = (x - start_x, y - start_y);
        let count = dx.abs().max(dy.abs()).ceil();
        for index in 1..=count as u32 {
            let progress = index as f32 / count;
            self.x = start_x + dx * progress;
            self.y = start_y + dy * progress;
            if let Some(direction) = self.advance(dx / count, dy / count, config) {
                self.heading = Some(direction);
                self.moved = true;
                emit(direction.key());
            }
            self.update_edge(now_ms, bounds, config);
        }
    }

    pub fn tick(&mut self, now_ms: i64, config: &Config, emit: &mut impl FnMut(NamedKey)) {
        if let Some(edge) = &mut self.edge
            && edge.next_ms <= now_ms
        {
            edge.next_ms = next_repeat(edge.next_ms, config.cursor_edge_ms, now_ms);
            self.moved = true;
            emit(edge.direction.key());
        }
    }

    fn advance(&mut self, dx: f32, dy: f32, config: &Config) -> Option<Direction> {
        self.track_x.push(dx);
        self.track_y.push(dy);
        let full_x = self.track_x.has_step(config.cursor_step_x_dp);
        let full_y = self.track_y.has_step(config.cursor_step_y_dp);
        let mostly_x = self.track_x.travel() >= self.track_y.travel();

        let axis = match self.axis {
            None if !full_x && !full_y => return None,
            None if mostly_x => Axis::X,
            None => Axis::Y,
            Some(Axis::X) if full_y && !mostly_x => Axis::Y,
            Some(Axis::Y) if full_x && mostly_x => Axis::X,
            Some(axis) => axis,
        };
        let switched = self.axis.is_some_and(|current| current != axis);
        self.axis = Some(axis);

        let (track, other, step) = match axis {
            Axis::X => (
                &mut self.track_x,
                &mut self.track_y,
                config.cursor_step_x_dp,
            ),
            Axis::Y => (
                &mut self.track_y,
                &mut self.track_x,
                config.cursor_step_y_dp,
            ),
        };
        let forward = track.take_step(step)?;
        *other = Track::default();
        if switched {
            *track = Track::default();
        }
        Some(Direction::new(axis, forward))
    }

    fn update_edge(&mut self, now_ms: i64, bounds: Bounds, config: &Config) {
        let Some(direction) = self.heading else {
            return;
        };
        // `along` grows toward the edge and reaches `limit` in the edge area.
        let (along, limit) = match direction {
            Direction::Left => (-self.x, -config.cursor_edge_dp),
            Direction::Right => (self.x, bounds.width_dp - config.cursor_edge_dp),
            Direction::Up => (-self.y, -config.cursor_edge_dp),
            Direction::Down => (self.y, bounds.height_dp - config.cursor_edge_dp),
        };
        if along < limit {
            self.edge = None;
            return;
        }
        match &mut self.edge {
            Some(edge) if edge.direction == direction => {
                edge.furthest = edge.furthest.max(along);
                if edge.furthest - along > EDGE_RELEASE_DP {
                    self.edge = None;
                    // Continuous movement resumes only after a new step.
                    self.heading = None;
                }
            }
            _ => {
                self.edge = Some(EdgeRepeat {
                    direction,
                    next_ms: now_ms + config.cursor_edge_delay_ms,
                    furthest: along,
                });
            }
        }
    }
}

/// Schedules the next repeat without a burst of catch-up repeats after a delay.
pub(crate) fn next_repeat(due_ms: i64, interval_ms: i64, now_ms: i64) -> i64 {
    let next = due_ms + interval_ms;
    if next > now_ms {
        next
    } else {
        now_ms + interval_ms
    }
}
