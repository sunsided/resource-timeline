//! The forms of whole timelines: the options of their constructors.

use resource_timeline::{Bounds, Error, Kind, StateTimeline, Timeline};
use serde::{Deserialize, Serialize};

use super::impact::{ImpactJson, StateImpactJson};
use super::{Int, Owned, TargetJson, present};

/// The budget of the crate for an optional one. Without one, memory is the limit.
#[must_use]
pub fn read_budget(budget: Option<u32>) -> usize {
    budget
        .and_then(|budget| usize::try_from(budget).ok())
        .unwrap_or(usize::MAX)
}

/// The optional budget for one of the crate. One that does not fit `u32` is no limit here.
#[must_use]
pub fn write_budget(budget: usize) -> Option<u32> {
    u32::try_from(budget)
        .ok()
        .filter(|&budget| budget != u32::MAX)
}

/// What describes a [`Timeline`] completely.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum TimelineJson {
    /// [`Kind::Depletable`].
    Depletable {
        /// The first tick.
        #[serde(default)]
        start: Int,
        /// The level at the start.
        initial: Int,
        /// The lowest allowed level.
        min: Int,
        /// The highest allowed level.
        max: Int,
        /// The largest number of impacts.
        #[serde(
            default,
            deserialize_with = "present",
            skip_serializing_if = "Option::is_none"
        )]
        budget: Option<u32>,
        /// The impacts.
        #[serde(default)]
        impacts: Vec<Owned<ImpactJson>>,
        /// The targets.
        #[serde(default)]
        targets: Vec<TargetJson>,
    },
    /// [`Kind::Claimable`].
    Claimable {
        /// The first tick.
        #[serde(default)]
        start: Int,
        /// The number of units.
        capacity: Int,
        /// The largest number of impacts.
        #[serde(
            default,
            deserialize_with = "present",
            skip_serializing_if = "Option::is_none"
        )]
        budget: Option<u32>,
        /// The impacts.
        #[serde(default)]
        impacts: Vec<Owned<ImpactJson>>,
        /// The targets.
        #[serde(default)]
        targets: Vec<TargetJson>,
    },
}

impl TimelineJson {
    /// Creates the timeline.
    ///
    /// # Errors
    ///
    /// Returns the errors of the constructors, [`Timeline::add`] and [`Timeline::add_target`].
    pub fn build(self) -> Result<Timeline, Error> {
        let (mut timeline, impacts, targets) = match self {
            Self::Depletable {
                start,
                initial,
                min,
                max,
                budget,
                impacts,
                targets,
            } => {
                let bounds = Bounds::new(min.0, max.0)?;
                let budget = read_budget(budget);
                (
                    Timeline::depletable(start.0, initial.0, bounds, budget)?,
                    impacts,
                    targets,
                )
            }
            Self::Claimable {
                start,
                capacity,
                budget,
                impacts,
                targets,
            } => (
                Timeline::claimable(start.0, capacity.0, read_budget(budget))?,
                impacts,
                targets,
            ),
        };

        for impact in impacts {
            let (activity, impact) = impact.build();
            timeline.add(activity, impact)?;
        }

        for target in targets {
            timeline.add_target(target.into())?;
        }

        Ok(timeline)
    }
}

impl From<&Timeline> for TimelineJson {
    fn from(timeline: &Timeline) -> Self {
        let start = Int(timeline.start());
        let budget = write_budget(timeline.budget());
        let impacts = timeline.impacts().iter().copied().map(Into::into).collect();
        let targets = timeline.targets().iter().copied().map(Into::into).collect();

        match timeline.kind() {
            Kind::Depletable => Self::Depletable {
                start,
                initial: Int(timeline.initial()),
                min: Int(timeline.bounds().min()),
                max: Int(timeline.bounds().max()),
                budget,
                impacts,
                targets,
            },
            Kind::Claimable => Self::Claimable {
                start,
                capacity: Int(timeline.bounds().max()),
                budget,
                impacts,
                targets,
            },
        }
    }
}

/// What describes a [`StateTimeline`] completely.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct StateTimelineJson {
    /// The first tick.
    start: Int,
    /// The value until the first set.
    initial: u32,
    /// The largest number of impacts.
    #[serde(deserialize_with = "present", skip_serializing_if = "Option::is_none")]
    budget: Option<u32>,
    /// The impacts.
    impacts: Vec<Owned<StateImpactJson>>,
}

impl StateTimelineJson {
    /// Creates the timeline.
    ///
    /// # Errors
    ///
    /// Returns the errors of [`StateTimeline::add`].
    pub fn build(self) -> Result<StateTimeline, Error> {
        let mut timeline = StateTimeline::new(self.start.0, self.initial, read_budget(self.budget));
        for impact in self.impacts {
            let (activity, impact) = impact.build();
            timeline.add(activity, impact)?;
        }

        Ok(timeline)
    }
}

impl From<&StateTimeline> for StateTimelineJson {
    fn from(timeline: &StateTimeline) -> Self {
        Self {
            start: Int(timeline.start()),
            initial: timeline.initial(),
            budget: write_budget(timeline.budget()),
            impacts: timeline.impacts().iter().copied().map(Into::into).collect(),
        }
    }
}
