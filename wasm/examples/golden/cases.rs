//! The list of cases, and the JSON forms that the package should use.

use resource_timeline::{Bound, Demand, Error, Impact, StateImpact, StateViolation, Violation};
use resource_timeline_wasm::bridge::code;
use serde_json::{Value, json};

/// The expected results of all cases.
#[derive(Default)]
pub struct Cases(Vec<Value>);

impl Cases {
    /// Adds the call of a function.
    pub fn function(&mut self, name: &str, arguments: &Value, expected: Value) {
        let mut case = json!({ "name": name, "arguments": arguments });
        case["expected"] = expected;
        self.0.push(case);
    }

    /// Adds the creation of an object and the calls of its methods.
    pub fn object(&mut self, name: &str, arguments: &Value, calls: Calls) {
        let mut case = json!({ "name": name, "arguments": arguments });
        case["calls"] = Value::Array(calls.0);
        self.0.push(case);
    }

    /// All cases.
    pub fn into_json(self) -> Value {
        Value::Array(self.0)
    }
}

/// The calls of methods: the name, the arguments and the result of each.
#[derive(Default)]
pub struct Calls(Vec<Value>);

impl Calls {
    /// Adds a call. Without arguments, `method` may be a property.
    pub fn add(&mut self, method: &str, arguments: &Value, expected: Value) {
        let call = vec![json!(method), arguments.clone(), expected];
        self.0.push(Value::Array(call));
    }
}

/// The result of a call, or the code of its error.
pub fn result<T>(result: Result<T, Error>, form: impl FnOnce(&T) -> Value) -> Value {
    match result {
        Ok(value) => form(&value),
        Err(error) => json!({ "$error": code(error) }),
    }
}

/// The result of a call that returns nothing.
pub fn unit(done: Result<(), Error>) -> Value {
    result(done, |()| Value::Null)
}

/// A `Uint8Array`.
pub fn bytes(bytes: &[u8]) -> Value {
    json!({ "$bytes": bytes })
}

/// An impact.
pub fn impact(impact: &Impact) -> Value {
    match *impact {
        Impact::Step { at, delta } => json!({ "type": "step", "at": at, "delta": delta }),
        Impact::Claim { start, end, amount } => {
            json!({ "type": "claim", "start": start, "end": end, "amount": amount })
        }
        Impact::Rate {
            start,
            end,
            per_tick,
        } => json!({ "type": "rate", "start": start, "end": end, "perTick": per_tick }),
    }
}

/// An impact on a state.
pub fn state_impact(impact: &StateImpact) -> Value {
    match *impact {
        StateImpact::Set { at, value } => json!({ "type": "set", "at": at, "value": value }),
        StateImpact::Require { start, end, value } => {
            json!({ "type": "require", "start": start, "end": end, "value": value })
        }
    }
}

/// `object` with another property.
pub fn with(mut object: Value, name: &str, value: &Value) -> Value {
    object[name] = value.clone();
    object
}

/// A demand.
pub fn demand(demand: &Demand) -> Value {
    match demand {
        Demand::Level {
            timeline,
            impact: on,
        } => with(impact(on), "timeline", &json!(timeline.index())),
        Demand::State {
            timeline,
            impact: on,
        } => with(state_impact(on), "state", &json!(timeline.index())),
    }
}

/// A violation from its parts.
pub fn violation(at: i64, level: i64, bound: Bound, contributors: &[u32]) -> Value {
    let (bound, limit) = match bound {
        Bound::BelowMin(limit) => ("belowMin", limit),
        Bound::AboveMax(limit) => ("aboveMax", limit),
        Bound::BelowTarget(limit) => ("belowTarget", limit),
    };

    json!({
        "at": at,
        "level": level,
        "bound": bound,
        "limit": limit,
        "contributors": contributors,
    })
}

/// A violation of a level.
pub fn level_violation(found: &Violation) -> Value {
    let contributors: Vec<u32> = found.contributors.iter().map(|id| id.0).collect();
    violation(found.at, found.level, found.bound, &contributors)
}

/// A violation of a state.
pub fn state_violation(violation: &StateViolation) -> Value {
    match violation {
        StateViolation::Mismatch {
            at,
            required,
            actual,
            requirer,
            setter,
        } => json!({
            "type": "mismatch",
            "at": at,
            "required": required,
            "actual": actual,
            "requirer": requirer.0,
            "setter": setter.map(|id| id.0),
        }),
        StateViolation::Conflict { at, setters } => {
            let setters: Vec<u32> = setters.iter().map(|id| id.0).collect();
            json!({ "type": "conflict", "at": at, "setters": setters })
        }
    }
}
