use std::fmt;

use serde::Deserialize;

use crate::action::{Layer, Modifier, NamedKey};

const WIDTH_TOLERANCE: f32 = 0.001;

/// What a key does when tapped or flicked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Binding {
    Char(char),
    Named(NamedKey),
    Modifier(Modifier),
    Layer(Layer),
    Paste,
    Emoji,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Face {
    pub tap: Binding,
    pub flick: Option<Binding>,
}

/// One key. Horizontal values are in columns, vertical values in dp.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyCell {
    pub id: String,
    pub left: f32,
    pub width: f32,
    pub top_dp: f32,
    pub height_dp: f32,
    pub base: Face,
    pub symbols: Face,
    /// Holding this key starts cursor control.
    pub trackpad: bool,
    core_left: f32,
    core_right: f32,
}

impl KeyCell {
    pub fn face(&self, layer: Layer) -> Face {
        match layer {
            Layer::Base => self.base,
            Layer::Symbols => self.symbols,
        }
    }

    fn distance_squared(&self, column: f32, y_dp: f32) -> f32 {
        let dx = (self.core_left - column)
            .max(column - self.core_right)
            .max(0.0);
        let dy = (y_dp - self.top_dp - self.height_dp / 2.0) / self.height_dp;
        dx * dx + dy * dy
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    columns: f32,
    height_dp: f32,
    reference_width_dp: f32,
    keys: Vec<KeyCell>,
}

impl Layout {
    /// Reads the format used by `design/layout.json`.
    pub fn from_json(json: &str) -> Result<Self, LayoutError> {
        let raw: RawLayout = serde_json::from_str(json).map_err(LayoutError::Json)?;
        if !is_positive(raw.columns) || !is_positive(raw.reference_width_dp) {
            return Err(LayoutError::InvalidSize("layout".into()));
        }

        let mut keys = Vec::new();
        let mut top_dp = 0.0;
        for (index, row) in raw.rows.into_iter().enumerate() {
            if !is_positive(row.height_dp) || row.inset_columns < 0.0 || row.keys.is_empty() {
                return Err(LayoutError::InvalidSize(format!("row {}", index + 1)));
            }

            let last = row.keys.len() - 1;
            let mut left = row.inset_columns;
            for (position, key) in row.keys.into_iter().enumerate() {
                // A narrower key would have no core.
                if !key.w.is_finite() || key.w < 1.0 {
                    return Err(LayoutError::InvalidSize(format!("key {:?}", key.id)));
                }
                let right = left + key.w;
                // The first and last keys also own the empty space beside them.
                let touch_left = if position == 0 { 0.0 } else { left };
                let touch_right = if position == last { raw.columns } else { right };

                let base = face(Some(&key.id), key.label.as_deref(), key.flick.as_deref())?;
                let symbols = match &key.sym {
                    Some(sym) => face(
                        sym.id.as_deref(),
                        sym.label.as_deref(),
                        sym.flick.as_deref(),
                    )?,
                    None => base,
                };
                keys.push(KeyCell {
                    left,
                    width: key.w,
                    top_dp,
                    height_dp: row.height_dp,
                    base,
                    symbols,
                    trackpad: key.role.as_deref() == Some("trackpad"),
                    core_left: touch_left + 0.5,
                    core_right: touch_right - 0.5,
                    id: key.id,
                });
                left = right;
            }

            let total = left + row.inset_columns;
            if (total - raw.columns).abs() > WIDTH_TOLERANCE {
                return Err(LayoutError::RowWidth {
                    row: index + 1,
                    total,
                    expected: raw.columns,
                });
            }
            top_dp += row.height_dp;
        }
        if keys.is_empty() {
            return Err(LayoutError::InvalidSize("layout".into()));
        }

        Ok(Self {
            columns: raw.columns,
            height_dp: top_dp,
            reference_width_dp: raw.reference_width_dp,
            keys,
        })
    }

    /// Keys from left to right, top to bottom.
    pub fn keys(&self) -> &[KeyCell] {
        &self.keys
    }

    pub fn columns(&self) -> f32 {
        self.columns
    }

    pub fn height_dp(&self) -> f32 {
        self.height_dp
    }

    pub fn reference_width_dp(&self) -> f32 {
        self.reference_width_dp
    }

    /// Returns the index of the closest key. Points outside the keyboard count
    /// as points on its edge.
    pub fn key_at(&self, x_dp: f32, y_dp: f32, width_dp: f32) -> usize {
        let column = (x_dp / width_dp * self.columns).clamp(0.0, self.columns);
        let y_dp = y_dp.clamp(0.0, self.height_dp);
        let mut closest = (0, f32::INFINITY);
        for (index, key) in self.keys.iter().enumerate() {
            let distance = key.distance_squared(column, y_dp);
            if distance < closest.1 {
                closest = (index, distance);
            }
        }
        closest.0
    }
}

#[derive(Debug)]
pub enum LayoutError {
    Json(serde_json::Error),
    InvalidSize(String),
    RowWidth {
        row: usize,
        total: f32,
        expected: f32,
    },
    UnknownKey(String),
}

impl fmt::Display for LayoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(error) => write!(f, "invalid layout JSON: {error}"),
            Self::InvalidSize(place) => write!(f, "invalid size in {place}"),
            Self::RowWidth {
                row,
                total,
                expected,
            } => write!(f, "row {row} is {total} columns wide, expected {expected}"),
            Self::UnknownKey(name) => write!(f, "unknown key {name:?}"),
        }
    }
}

impl std::error::Error for LayoutError {}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawLayout {
    columns: f32,
    reference_width_dp: f32,
    rows: Vec<RawRow>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawRow {
    height_dp: f32,
    #[serde(default)]
    inset_columns: f32,
    keys: Vec<RawKey>,
}

#[derive(Deserialize)]
struct RawKey {
    id: String,
    w: f32,
    label: Option<String>,
    flick: Option<String>,
    role: Option<String>,
    sym: Option<RawFace>,
}

#[derive(Deserialize)]
struct RawFace {
    id: Option<String>,
    label: Option<String>,
    flick: Option<String>,
}

fn is_positive(value: f32) -> bool {
    value.is_finite() && value > 0.0
}

fn face(id: Option<&str>, label: Option<&str>, flick: Option<&str>) -> Result<Face, LayoutError> {
    let tap = id
        .and_then(special)
        .or_else(|| label.and_then(single_char).map(Binding::Char))
        .ok_or_else(|| LayoutError::UnknownKey(id.or(label).unwrap_or_default().into()))?;
    let flick = flick
        .map(|text| {
            single_char(text)
                .map(Binding::Char)
                .or_else(|| special(&text.to_ascii_lowercase()))
                .ok_or_else(|| LayoutError::UnknownKey(text.into()))
        })
        .transpose()?;
    Ok(Face { tap, flick })
}

fn single_char(text: &str) -> Option<char> {
    let mut chars = text.chars();
    let first = chars.next()?;
    chars.next().is_none().then_some(first)
}

fn special(id: &str) -> Option<Binding> {
    let named = match id {
        "space" => return Some(Binding::Char(' ')),
        "ctrl" => return Some(Binding::Modifier(Modifier::Ctrl)),
        "alt" => return Some(Binding::Modifier(Modifier::Alt)),
        "shift" => return Some(Binding::Modifier(Modifier::Shift)),
        "sym" => return Some(Binding::Layer(Layer::Symbols)),
        "abc" => return Some(Binding::Layer(Layer::Base)),
        "paste" => return Some(Binding::Paste),
        "emoji" => return Some(Binding::Emoji),
        "esc" => NamedKey::Escape,
        "tab" => NamedKey::Tab,
        "enter" => NamedKey::Enter,
        "backspace" => NamedKey::Backspace,
        "forward_delete" => NamedKey::ForwardDelete,
        "left" => NamedKey::Left,
        "down" => NamedKey::Down,
        "up" => NamedKey::Up,
        "right" => NamedKey::Right,
        "home" => NamedKey::Home,
        "end" => NamedKey::End,
        "pgup" => NamedKey::PageUp,
        "pgdn" => NamedKey::PageDown,
        _ => {
            let number = id.strip_prefix('f')?.parse().ok()?;
            if !(1..=12).contains(&number) {
                return None;
            }
            NamedKey::Function(number)
        }
    };
    Some(Binding::Named(named))
}
