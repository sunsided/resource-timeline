//! The forms of violations.

use resource_timeline::envelope::{
    EnvelopeViolation, StateEnvelopeViolation, StateVerdict, Verdict,
};
use resource_timeline::zone::Conflict;
use resource_timeline::{ActivityId, Bound, PlanViolation, StateViolation, Violation};
use serde::Serialize;

use super::Int;

/// The plain ids of `activities`.
fn ids(activities: &[ActivityId]) -> Vec<u32> {
    activities.iter().map(|activity| activity.0).collect()
}

/// A [`Violation`] or an [`EnvelopeViolation`].
#[derive(Debug, Clone, Serialize)]
pub struct ViolationJson {
    /// The tick.
    at: Int,
    /// The level there.
    level: Int,
    /// The kind of the broken bound.
    bound: &'static str,
    /// The value of the broken bound.
    limit: Int,
    /// The activities that push the level towards it.
    contributors: Vec<u32>,
}

impl ViolationJson {
    /// The form of a violation from its parts.
    fn new(at: i64, level: i64, bound: Bound, contributors: &[ActivityId]) -> Self {
        Self {
            at: Int(at),
            level: Int(level),
            bound: match bound {
                Bound::BelowMin(_) => "belowMin",
                Bound::AboveMax(_) => "aboveMax",
                Bound::BelowTarget(_) => "belowTarget",
            },
            limit: Int(bound.value()),
            contributors: ids(contributors),
        }
    }
}

impl From<&Violation> for ViolationJson {
    fn from(violation: &Violation) -> Self {
        Self::new(
            violation.at,
            violation.level,
            violation.bound,
            &violation.contributors,
        )
    }
}

impl From<&EnvelopeViolation> for ViolationJson {
    fn from(violation: &EnvelopeViolation) -> Self {
        Self::new(
            violation.at,
            violation.level,
            violation.bound,
            &violation.contributors,
        )
    }
}

/// A [`StateViolation`].
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum StateViolationJson {
    /// [`StateViolation::Mismatch`].
    Mismatch {
        /// The tick.
        at: Int,
        /// The required value.
        required: u32,
        /// The value there.
        actual: u32,
        /// The activity with the requirement.
        requirer: u32,
        /// The activity that set the value, `null` for the initial one.
        setter: Option<u32>,
    },
    /// [`StateViolation::Conflict`].
    Conflict {
        /// The tick.
        at: Int,
        /// The activities that set a value there.
        setters: Vec<u32>,
    },
}

impl From<&StateViolation> for StateViolationJson {
    fn from(violation: &StateViolation) -> Self {
        match violation {
            StateViolation::Mismatch {
                at,
                required,
                actual,
                requirer,
                setter,
            } => Self::Mismatch {
                at: Int(*at),
                required: *required,
                actual: *actual,
                requirer: requirer.0,
                setter: setter.map(|activity| activity.0),
            },
            StateViolation::Conflict { at, setters } => Self::Conflict {
                at: Int(*at),
                setters: ids(setters),
            },
        }
    }
}

/// A [`PlanViolation`], with the tasks of a zone [`Conflict`].
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum PlanViolationJson {
    /// [`PlanViolation::Level`].
    Level {
        /// The index of the timeline.
        timeline: usize,
        /// The explanation.
        #[serde(flatten)]
        violation: ViolationJson,
        /// The two tasks that are in the same zone.
        #[serde(skip_serializing_if = "Option::is_none")]
        conflict: Option<[u32; 2]>,
    },
    /// [`PlanViolation::State`].
    State {
        /// The index of the state timeline.
        state: usize,
        /// The explanation.
        #[serde(flatten)]
        violation: StateViolationJson,
    },
}

impl PlanViolationJson {
    /// The form of `violation`, where `conflict` is the zone conflict behind it.
    #[must_use]
    pub fn new(violation: &PlanViolation, conflict: Option<Conflict>) -> Self {
        match violation {
            PlanViolation::Level {
                timeline,
                violation,
            } => Self::Level {
                timeline: timeline.index(),
                violation: violation.into(),
                conflict: conflict.map(|conflict| [conflict.first.0, conflict.second.0]),
            },
            PlanViolation::State {
                timeline,
                violation,
            } => Self::State {
                state: timeline.index(),
                violation: violation.into(),
            },
        }
    }
}

/// A [`Verdict`] or a [`StateVerdict`].
#[derive(Debug, Clone, Serialize)]
pub struct VerdictJson<V> {
    /// How sure the violation is.
    verdict: &'static str,
    /// The violation, unless every schedule is safe.
    #[serde(skip_serializing_if = "Option::is_none")]
    violation: Option<V>,
}

impl From<&Verdict> for VerdictJson<ViolationJson> {
    fn from(verdict: &Verdict) -> Self {
        let (verdict, violation) = match verdict {
            Verdict::Safe => ("safe", None),
            Verdict::Possible(violation) => ("possible", Some(violation.into())),
            Verdict::Certain(violation) => ("certain", Some(violation.into())),
        };

        Self { verdict, violation }
    }
}

/// A [`StateEnvelopeViolation`].
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum StateEnvelopeViolationJson {
    /// [`StateEnvelopeViolation::Mismatch`].
    Mismatch {
        /// The tick.
        at: Int,
        /// The required value.
        required: u32,
        /// The activity with the requirement.
        requirer: u32,
    },
    /// [`StateEnvelopeViolation::Conflict`].
    Conflict {
        /// The tick.
        at: Int,
        /// The activities that can set a value there.
        setters: Vec<u32>,
    },
}

impl From<&StateEnvelopeViolation> for StateEnvelopeViolationJson {
    fn from(violation: &StateEnvelopeViolation) -> Self {
        match violation {
            StateEnvelopeViolation::Mismatch {
                at,
                required,
                requirer,
            } => Self::Mismatch {
                at: Int(*at),
                required: *required,
                requirer: requirer.0,
            },
            StateEnvelopeViolation::Conflict { at, setters } => Self::Conflict {
                at: Int(*at),
                setters: ids(setters),
            },
        }
    }
}

impl From<&StateVerdict> for VerdictJson<StateEnvelopeViolationJson> {
    fn from(verdict: &StateVerdict) -> Self {
        let (verdict, violation) = match verdict {
            StateVerdict::Safe => ("safe", None),
            StateVerdict::Possible(violation) => ("possible", Some(violation.into())),
            StateVerdict::Certain(violation) => ("certain", Some(violation.into())),
        };

        Self { verdict, violation }
    }
}
