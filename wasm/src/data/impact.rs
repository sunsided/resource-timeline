//! The forms of impacts and demands.

use resource_timeline::{Impact, StateImpact};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Map;

use super::{Int, rest, take};

/// An [`Impact`].
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum ImpactJson {
    /// [`Impact::Step`].
    Step {
        /// The tick of the change.
        at: Int,
        /// The change.
        delta: Int,
    },
    /// [`Impact::Claim`].
    Claim {
        /// The first tick of the hold.
        start: Int,
        /// The first tick after it.
        end: Int,
        /// The units held.
        amount: Int,
    },
    /// [`Impact::Rate`].
    Rate {
        /// The first tick of the change.
        start: Int,
        /// The tick at which it stops.
        end: Int,
        /// The change per tick.
        per_tick: Int,
    },
}

impl From<ImpactJson> for Impact {
    fn from(impact: ImpactJson) -> Self {
        match impact {
            ImpactJson::Step { at, delta } => Self::Step {
                at: at.0,
                delta: delta.0,
            },
            ImpactJson::Claim { start, end, amount } => Self::Claim {
                start: start.0,
                end: end.0,
                amount: amount.0,
            },
            ImpactJson::Rate {
                start,
                end,
                per_tick,
            } => Self::Rate {
                start: start.0,
                end: end.0,
                per_tick: per_tick.0,
            },
        }
    }
}

impl From<Impact> for ImpactJson {
    fn from(impact: Impact) -> Self {
        match impact {
            Impact::Step { at, delta } => Self::Step {
                at: Int(at),
                delta: Int(delta),
            },
            Impact::Claim { start, end, amount } => Self::Claim {
                start: Int(start),
                end: Int(end),
                amount: Int(amount),
            },
            Impact::Rate {
                start,
                end,
                per_tick,
            } => Self::Rate {
                start: Int(start),
                end: Int(end),
                per_tick: Int(per_tick),
            },
        }
    }
}

/// A [`StateImpact`].
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", deny_unknown_fields)]
pub enum StateImpactJson {
    /// [`StateImpact::Set`].
    Set {
        /// The tick of the change.
        at: Int,
        /// The new value.
        value: u32,
    },
    /// [`StateImpact::Require`].
    Require {
        /// The first tick of the requirement.
        start: Int,
        /// The first tick after it.
        end: Int,
        /// The required value.
        value: u32,
    },
}

impl From<StateImpactJson> for StateImpact {
    fn from(impact: StateImpactJson) -> Self {
        match impact {
            StateImpactJson::Set { at, value } => Self::Set { at: at.0, value },
            StateImpactJson::Require { start, end, value } => Self::Require {
                start: start.0,
                end: end.0,
                value,
            },
        }
    }
}

impl From<StateImpact> for StateImpactJson {
    fn from(impact: StateImpact) -> Self {
        match impact {
            StateImpact::Set { at, value } => Self::Set { at: Int(at), value },
            StateImpact::Require { start, end, value } => Self::Require {
                start: Int(start),
                end: Int(end),
                value,
            },
        }
    }
}

/// A demand: an impact with the index of its timeline in the plan, as one flat object.
#[derive(Debug, Clone, Copy)]
pub enum DemandJson {
    /// On the numeric timeline with this index.
    Level(usize, ImpactJson),
    /// On the state timeline with this index.
    State(usize, StateImpactJson),
}

impl<'de> Deserialize<'de> for DemandJson {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut map = Map::deserialize(deserializer)?;
        if let Some(timeline) = take(&mut map, "timeline")? {
            return Ok(Self::Level(timeline, rest(map)?));
        }

        match take(&mut map, "state")? {
            Some(state) => Ok(Self::State(state, rest(map)?)),
            None => Err(D::Error::custom("missing field `timeline` or `state`")),
        }
    }
}
