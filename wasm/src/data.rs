//! The JSON forms of values that cross the border.
//!
//! Ticks and levels are `i64` in the crate and [`Int`] here. Objects with an unknown property
//! are rejected, so that a misspelled one is noticed.

pub mod envelope;
pub mod impact;
pub mod plan;
pub mod timeline;
pub mod violation;

use resource_timeline::{ActivityId, Breakpoint, Error, Target, Window};
use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value};

/// The largest integer that JavaScript represents exactly together with all smaller ones.
const MAX_SAFE: u64 = (1 << 53) - 1;

/// A tick or level that is a safe integer of JavaScript in both directions.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Int(pub i64);

impl<'de> Deserialize<'de> for Int {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = i64::deserialize(deserializer)?;
        if value.unsigned_abs() > MAX_SAFE {
            return Err(D::Error::custom(format!("{value} is not a safe integer")));
        }

        Ok(Self(value))
    }
}

impl Serialize for Int {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if self.0.unsigned_abs() > MAX_SAFE {
            return Err(serde::ser::Error::custom(format!(
                "{} is not a safe integer",
                self.0
            )));
        }

        serializer.serialize_i64(self.0)
    }
}

/// Reads an optional property that is present, so that `null` (also `NaN`) is an error.
///
/// # Errors
///
/// Returns the error of `T`.
pub fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}

/// An inclusive range `[first, last]`, for windows and durations.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct RangeJson(pub Int, pub Int);

impl RangeJson {
    /// The window of the crate.
    ///
    /// # Errors
    ///
    /// Returns an error if the range is inverted.
    pub const fn build(self) -> Result<Window, Error> {
        Window::new(self.0.0, self.1.0)
    }
}

impl From<Window> for RangeJson {
    fn from(window: Window) -> Self {
        Self(Int(window.earliest()), Int(window.latest()))
    }
}

/// A [`Target`].
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TargetJson {
    /// The tick.
    pub at: Int,
    /// The lowest allowed level there.
    pub min: Int,
}

impl From<TargetJson> for Target {
    fn from(target: TargetJson) -> Self {
        Self {
            at: target.at.0,
            min: target.min.0,
        }
    }
}

impl From<Target> for TargetJson {
    fn from(target: Target) -> Self {
        Self {
            at: Int(target.at),
            min: Int(target.min),
        }
    }
}

/// A [`Breakpoint`].
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BreakpointJson {
    /// The tick.
    pub at: Int,
    /// The level at the tick.
    pub level: Int,
    /// The change per tick after it.
    pub slope: Int,
}

impl From<BreakpointJson> for Breakpoint {
    fn from(point: BreakpointJson) -> Self {
        Self {
            at: point.at.0,
            level: point.level.0,
            slope: point.slope.0,
        }
    }
}

impl From<Breakpoint> for BreakpointJson {
    fn from(point: Breakpoint) -> Self {
        Self {
            at: Int(point.at),
            level: Int(point.level),
            slope: Int(point.slope),
        }
    }
}

/// The level at a tick.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct SampleJson {
    /// The tick.
    pub at: Int,
    /// The level.
    pub level: Int,
}

impl From<(i64, i64)> for SampleJson {
    fn from((at, level): (i64, i64)) -> Self {
        Self {
            at: Int(at),
            level: Int(level),
        }
    }
}

/// An impact with its activity, as one flat object.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Owned<T> {
    /// The activity.
    pub activity: u32,
    /// The impact.
    #[serde(flatten)]
    pub impact: T,
}

impl<T> Owned<T> {
    /// The pair that the crate uses.
    pub fn build<U: From<T>>(self) -> (ActivityId, U) {
        (ActivityId(self.activity), self.impact.into())
    }
}

impl<U, T: From<U>> From<(ActivityId, U)> for Owned<T> {
    fn from((activity, impact): (ActivityId, U)) -> Self {
        Self {
            activity: activity.0,
            impact: impact.into(),
        }
    }
}

// Derived code for flattened objects cannot reject unknown properties.
impl<'de, T: DeserializeOwned> Deserialize<'de> for Owned<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut map = Map::deserialize(deserializer)?;
        let activity = take(&mut map, "activity")?
            .ok_or_else(|| D::Error::custom("missing field `activity`"))?;

        Ok(Self {
            activity,
            impact: rest(map)?,
        })
    }
}

/// Takes the property `name` out of `map`, if it is there.
///
/// # Errors
///
/// Returns an error if its value is not a `T`.
pub fn take<T: DeserializeOwned, E: serde::de::Error>(
    map: &mut Map<String, Value>,
    name: &str,
) -> Result<Option<T>, E> {
    map.remove(name)
        .map(|value| {
            serde_json::from_value(value).map_err(|error| E::custom(format!("{name}: {error}")))
        })
        .transpose()
}

/// Reads the properties left in `map`.
///
/// # Errors
///
/// Returns an error if they are not a `T`.
pub fn rest<T: DeserializeOwned, E: serde::de::Error>(map: Map<String, Value>) -> Result<T, E> {
    serde_json::from_value(Value::Object(map)).map_err(E::custom)
}

/// The state value from a tick on.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct StateSampleJson {
    /// The tick.
    pub at: Int,
    /// The value, `null` where contradicting sets leave it open.
    pub value: Option<u32>,
}

impl From<(i64, Option<u32>)> for StateSampleJson {
    fn from((at, value): (i64, Option<u32>)) -> Self {
        Self { at: Int(at), value }
    }
}

/// The lowest and the highest level at a tick.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct EnvelopeSampleJson {
    /// The tick.
    pub at: Int,
    /// The lowest level of any schedule.
    pub lower: Int,
    /// The highest level of any schedule.
    pub upper: Int,
}

impl From<(i64, i64, i64)> for EnvelopeSampleJson {
    fn from((at, lower, upper): (i64, i64, i64)) -> Self {
        Self {
            at: Int(at),
            lower: Int(lower),
            upper: Int(upper),
        }
    }
}
