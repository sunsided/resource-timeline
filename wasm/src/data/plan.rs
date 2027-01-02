//! The forms of the arguments and results of plans.

use serde::{Deserialize, Serialize};

use super::impact::DemandJson;
use super::timeline::read_budget;
use super::{Int, RangeJson, present};

/// The limits of a search.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct SearchOptions {
    /// The largest number of pieces to examine.
    #[serde(deserialize_with = "present")]
    max_checks: Option<u32>,
}

impl SearchOptions {
    /// The largest number of pieces. Without one the search ends with the window.
    #[must_use]
    pub fn max_checks(self) -> usize {
        read_budget(self.max_checks)
    }
}

/// An activity for the greedy scheduler.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RequestJson {
    /// The id.
    pub activity: u32,
    /// Higher ones go first.
    #[serde(default)]
    pub priority: u32,
    /// The allowed starts.
    pub window: RangeJson,
    /// The demands, relative to the start.
    pub demands: Vec<DemandJson>,
}

/// The options of zones.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ZoneOptions {
    /// The first tick of their timelines.
    pub start: Int,
    /// The largest number of impacts in each.
    #[serde(deserialize_with = "present")]
    budget: Option<u32>,
}

impl ZoneOptions {
    /// The largest number of impacts in each zone.
    #[must_use]
    pub fn budget(self) -> usize {
        read_budget(self.budget)
    }
}

/// A zone and the two tasks that share it.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct ZoneJson {
    /// The index of its timeline.
    pub timeline: usize,
    /// The tasks.
    pub tasks: [u32; 2],
}
