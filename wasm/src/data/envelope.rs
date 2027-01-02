//! The forms of activities and precedences in envelopes.

use resource_timeline::envelope::{Anchor, Endpoint, Precedence, Uncertain};
use resource_timeline::{ActivityId, Impact};
use serde::Deserialize;

use super::impact::StateImpactJson;
use super::{Int, RangeJson, present};

/// An [`Anchor`]: a number counts from the start.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(untagged, expecting = "expected a whole number or { fromEnd: number }")]
pub enum AnchorJson {
    /// [`Anchor::Start`].
    Start(Int),
    /// [`Anchor::End`].
    End(FromEnd),
}

/// The object that counts from the end.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FromEnd {
    /// Ticks after the end.
    from_end: Int,
}

impl From<AnchorJson> for Anchor {
    fn from(anchor: AnchorJson) -> Self {
        match anchor {
            AnchorJson::Start(offset) => Self::Start(offset.0),
            AnchorJson::End(offset) => Self::End(offset.from_end.0),
        }
    }
}

/// An [`Uncertain`] impact. With all ticks counted from the start it is an [`Impact`], too.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum UncertainJson {
    /// [`Uncertain::Step`].
    Step {
        /// The tick of the change.
        at: AnchorJson,
        /// The change.
        delta: Int,
    },
    /// [`Uncertain::Claim`].
    Claim {
        /// The first tick of the hold.
        start: AnchorJson,
        /// The first tick after it.
        end: AnchorJson,
        /// The units held.
        amount: Int,
    },
    /// [`Uncertain::Rate`].
    Rate {
        /// The first tick of the change.
        start: AnchorJson,
        /// The tick at which it stops.
        end: AnchorJson,
        /// The change per tick.
        per_tick: Int,
    },
}

impl From<UncertainJson> for Uncertain {
    fn from(impact: UncertainJson) -> Self {
        match impact {
            UncertainJson::Step { at, delta } => Self::Step {
                at: at.into(),
                delta: delta.0,
            },
            UncertainJson::Claim { start, end, amount } => Self::Claim {
                start: start.into(),
                end: end.into(),
                amount: amount.0,
            },
            UncertainJson::Rate {
                start,
                end,
                per_tick,
            } => Self::Rate {
                start: start.into(),
                end: end.into(),
                per_tick: per_tick.0,
            },
        }
    }
}

impl UncertainJson {
    /// The impact of an activity without a duration, `None` if a tick counts from the end.
    #[must_use]
    pub fn fixed(self) -> Option<Impact> {
        let anchors = match self {
            Self::Step { at, .. } => [at, at],
            Self::Claim { start, end, .. } | Self::Rate { start, end, .. } => [start, end],
        };
        if anchors
            .iter()
            .any(|anchor| matches!(anchor, AnchorJson::End(_)))
        {
            return None;
        }

        Uncertain::from(self).resolve(0)
    }
}

/// An activity with a start window, and with a `duration` if that is uncertain.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActivityJson {
    /// The id.
    pub activity: u32,
    /// The allowed starts.
    pub window: RangeJson,
    /// The possible durations.
    #[serde(default, deserialize_with = "present")]
    pub duration: Option<RangeJson>,
    /// The impacts, relative to the start or the end.
    pub impacts: Vec<UncertainJson>,
}

/// An activity with a start window and impacts on a state timeline.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StateActivityJson {
    /// The id.
    pub activity: u32,
    /// The allowed starts.
    pub window: RangeJson,
    /// The impacts, relative to the start.
    pub impacts: Vec<StateImpactJson>,
}

/// An [`Endpoint`].
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EndpointJson {
    /// [`Endpoint::Start`].
    Start,
    /// [`Endpoint::End`].
    End,
}

impl From<EndpointJson> for Endpoint {
    fn from(endpoint: EndpointJson) -> Self {
        match endpoint {
            EndpointJson::Start => Self::Start,
            EndpointJson::End => Self::End,
        }
    }
}

/// A [`Precedence`]. By default one activity starts after another has ended.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrecedenceJson {
    /// The earlier activity.
    before: u32,
    /// The time point of the earlier activity.
    #[serde(default = "end")]
    from: EndpointJson,
    /// The later activity.
    after: u32,
    /// The time point of the later activity.
    #[serde(default = "start")]
    to: EndpointJson,
    /// The smallest distance.
    #[serde(default)]
    gap: Int,
}

/// The default of [`PrecedenceJson::from`].
const fn end() -> EndpointJson {
    EndpointJson::End
}

/// The default of [`PrecedenceJson::to`].
const fn start() -> EndpointJson {
    EndpointJson::Start
}

impl From<PrecedenceJson> for Precedence {
    fn from(precedence: PrecedenceJson) -> Self {
        Self {
            before: ActivityId(precedence.before),
            from: precedence.from.into(),
            after: ActivityId(precedence.after),
            to: precedence.to.into(),
            gap: precedence.gap.0,
        }
    }
}

/// The options of an envelope.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EnvelopeOptions {
    /// The activities.
    pub activities: Vec<ActivityJson>,
    /// The precedences between them.
    #[serde(default)]
    pub precedences: Vec<PrecedenceJson>,
    /// The node budget of the exact cut.
    #[serde(default, deserialize_with = "present")]
    pub cut_budget: Option<u32>,
}
