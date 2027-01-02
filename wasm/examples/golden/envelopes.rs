//! Envelopes of levels and states.

use resource_timeline::envelope::{
    Anchor, Contingent, Endpoint, Envelope, EnvelopeViolation, Flexible, FlexibleState, Precedence,
    StateEnvelope, StateEnvelopeViolation, StateVerdict, Uncertain, Verdict,
};
use resource_timeline::{
    ActivityId, Bounds, Impact, Kind, StateImpact, StateTimeline, Timeline, Window,
};
use serde_json::{Value, json};

use crate::cases::{Calls, Cases, impact, result, state_impact, violation};
use crate::random::Random;
use crate::states::{random_state_impact, state_json};
use crate::timelines::{random_impact, timeline_json};

/// A random window of starts.
fn random_window(random: &mut Random) -> Window {
    let first = random.range(1, 15);
    Window::new(first, first + random.range(0, 8)).expect("in order")
}

/// The JSON form of a window.
fn window_json(window: Window) -> Value {
    json!([window.earliest(), window.latest()])
}

/// A timeline with some fixed impacts.
fn random_base(random: &mut Random) -> Timeline {
    let mut timeline = if random.range(0, 2) == 0 {
        Timeline::claimable(0, 4, 9).expect("valid")
    } else {
        let bounds = Bounds::new(0, 60).expect("in order");
        Timeline::depletable(0, 30, bounds, 9).expect("valid")
    };
    for activity in 0..3 {
        // A wrong impact is left out.
        let _ = timeline.add(ActivityId(activity), random_impact(random, timeline.kind()));
    }

    timeline
}

/// A random impact that lasts as long as its activity, and its JSON form.
fn random_uncertain(random: &mut Random, kind: Kind) -> (Uncertain, Value) {
    let (start, end) = (Anchor::Start(0), Anchor::End(random.range(0, 2)));
    let (Anchor::Start(offset) | Anchor::End(offset)) = end;
    let end_json = json!({ "fromEnd": offset });
    let amount = random.range(1, 3);
    match random.range(0, 2) {
        0 if kind == Kind::Depletable => (
            Uncertain::Step {
                at: end,
                delta: -amount,
            },
            json!({ "type": "step", "at": end_json, "delta": -amount }),
        ),
        1 if kind == Kind::Depletable => (
            Uncertain::Rate {
                start,
                end,
                per_tick: -amount,
            },
            json!({ "type": "rate", "start": 0, "end": end_json, "perTick": -amount }),
        ),
        _ => (
            Uncertain::Claim { start, end, amount },
            json!({ "type": "claim", "start": 0, "end": end_json, "amount": amount }),
        ),
    }
}

/// Random precedences between the activities 10 to 13, and their JSON form.
fn random_precedences(random: &mut Random) -> (Vec<Precedence>, Value) {
    let mut precedences = Vec::new();
    let mut forms = Vec::new();
    for _ in 0..random.range(0, 2) {
        let (before, after) = (10 + random.small(1), 12 + random.small(1));
        let gap = random.range(-9, 1);
        let mut precedence = Precedence::after_end(ActivityId(before), ActivityId(after), gap);
        let mut form = json!({ "before": before, "after": after, "gap": gap });
        if random.range(0, 1) == 0 {
            precedence.from = Endpoint::Start;
            precedence.to = Endpoint::End;
            form["from"] = json!("start");
            form["to"] = json!("end");
        }

        precedences.push(precedence);
        forms.push(form);
    }

    (precedences, json!(forms))
}

/// The JSON form of a violation of an envelope.
fn envelope_violation(found: &EnvelopeViolation) -> Value {
    let contributors: Vec<u32> = found.contributors.iter().map(|id| id.0).collect();
    violation(found.at, found.level, found.bound, &contributors)
}

/// The JSON form of a verdict.
fn verdict_json(verdict: &Verdict) -> Value {
    match verdict {
        Verdict::Safe => json!({ "verdict": "safe" }),
        Verdict::Possible(found) => {
            json!({ "verdict": "possible", "violation": envelope_violation(found) })
        }
        Verdict::Certain(found) => {
            json!({ "verdict": "certain", "violation": envelope_violation(found) })
        }
    }
}

/// Asks `envelope` for everything.
fn query(envelope: &Envelope<'_>, calls: &mut Calls) {
    for id in [10, 12, 99] {
        let window = envelope.window(ActivityId(id)).map(window_json);
        calls.add("window", &json!([id]), json!(window));
        let duration = envelope.duration(ActivityId(id)).map(window_json);
        calls.add("duration", &json!([id]), json!(duration));
    }

    for at in [-1, 0, 7, 16, 40] {
        let lower = result(envelope.lower_at(at), |level| json!(level));
        calls.add("lowerAt", &json!([at]), lower);
        let upper = result(envelope.upper_at(at), |level| json!(level));
        calls.add("upperAt", &json!([at]), upper);
        let lowest = result(envelope.lowest_from(at), |level| json!(level));
        calls.add("lowestFrom", &json!([at]), lowest);
    }

    let samples = (0..8)
        .map(|index| 3 + 4 * index)
        .map(|at| {
            let lower = envelope.lower_at(at).expect("small levels");
            let upper = envelope.upper_at(at).expect("small levels");
            json!({ "at": at, "lower": lower, "upper": upper })
        })
        .collect();
    calls.add("samples", &json!([3, 4, 8]), samples);
    calls.add("check", &json!([]), result(envelope.check(), verdict_json));
}

/// Two random activities with a fixed impact, and their JSON forms.
fn random_fixed(random: &mut Random, kind: Kind) -> (Vec<(u32, Window, Impact)>, Vec<Value>) {
    [10, 12]
        .into_iter()
        .map(|id| {
            let (window, on) = (random_window(random), random_impact(random, kind));
            let form = json!({
                "activity": id,
                "window": window_json(window),
                "impacts": [impact(&on)],
            });
            ((id, window, on), form)
        })
        .unzip()
}

/// An activity with its starts, its durations and its impact.
type Uncertainty = (u32, Window, Window, Uncertain);

/// Two random activities with an uncertain duration, and their JSON forms.
fn random_contingent(random: &mut Random, kind: Kind) -> (Vec<Uncertainty>, Vec<Value>) {
    [11, 13]
        .into_iter()
        .map(|id| {
            let (window, duration) = (random_window(random), random_window(random));
            let (on, form) = random_uncertain(random, kind);
            let form = json!({
                "activity": id,
                "window": window_json(window),
                "duration": window_json(duration),
                "impacts": [form],
            });
            ((id, window, duration, on), form)
        })
        .unzip()
}

/// An envelope with two activities of each kind.
fn add_envelope(random: &mut Random, cases: &mut Cases) {
    let timeline = random_base(random);
    let (fixed, mut activities) = random_fixed(random, timeline.kind());
    let (uncertain, forms) = random_contingent(random, timeline.kind());
    activities.extend(forms);

    let flexible: Vec<Flexible<'_>> = fixed
        .iter()
        .map(|(id, window, on)| Flexible {
            activity: ActivityId(*id),
            window: *window,
            impacts: std::slice::from_ref(on),
        })
        .collect();
    let contingent: Vec<Contingent<'_>> = uncertain
        .iter()
        .map(|(id, window, duration, on)| Contingent {
            activity: ActivityId(*id),
            window: *window,
            duration: *duration,
            impacts: std::slice::from_ref(on),
        })
        .collect();

    let (precedences, forms) = random_precedences(random);
    let cut_budget = if random.range(0, 3) == 0 { 10 } else { 4096 };
    let envelope = Envelope::new(&timeline, &flexible)
        .and_then(|envelope| envelope.with_contingent(&contingent))
        .and_then(|envelope| envelope.with_precedences(&precedences))
        .and_then(|envelope| envelope.with_cut_budget(cut_budget));
    let arguments = json!([
        { "$Timeline": timeline_json(&timeline) },
        { "activities": activities, "precedences": forms, "cutBudget": cut_budget },
    ]);

    match envelope {
        Ok(envelope) => {
            let mut calls = Calls::default();
            query(&envelope, &mut calls);
            cases.object("Envelope", &arguments, calls);
        }
        Err(error) => cases.function("Envelope", &arguments, result(Err(error), |()| json!(null))),
    }
}

/// The JSON form of a verdict about a state.
fn state_verdict(verdict: &StateVerdict) -> Value {
    let (name, found) = match verdict {
        StateVerdict::Safe => return json!({ "verdict": "safe" }),
        StateVerdict::Possible(found) => ("possible", found),
        StateVerdict::Certain(found) => ("certain", found),
    };
    let found = match found {
        StateEnvelopeViolation::Mismatch {
            at,
            required,
            requirer,
        } => {
            json!({ "type": "mismatch", "at": at, "required": required, "requirer": requirer.0 })
        }
        StateEnvelopeViolation::Conflict { at, setters } => {
            let setters: Vec<u32> = setters.iter().map(|id| id.0).collect();
            json!({ "type": "conflict", "at": at, "setters": setters })
        }
    };

    json!({ "verdict": name, "violation": found })
}

/// A state envelope with two activities.
fn add_state_envelope(random: &mut Random, cases: &mut Cases) {
    let mut timeline = StateTimeline::new(0, 0, 9);
    // A wrong impact is left out.
    let _ = timeline.add(ActivityId(1), random_state_impact(random));
    let parts: Vec<(ActivityId, Window, StateImpact)> = (10..12)
        .map(|id| {
            let window = random_window(random);
            (ActivityId(id), window, random_state_impact(random))
        })
        .collect();
    let flexible: Vec<FlexibleState<'_>> = parts
        .iter()
        .map(|(activity, window, on)| FlexibleState {
            activity: *activity,
            window: *window,
            impacts: std::slice::from_ref(on),
        })
        .collect();
    let forms: Vec<Value> = parts
        .iter()
        .map(|(activity, window, on)| {
            json!({
                "activity": activity.0,
                "window": window_json(*window),
                "impacts": [state_impact(on)],
            })
        })
        .collect();
    let arguments = json!([{ "$StateTimeline": state_json(&timeline) }, forms]);

    match StateEnvelope::new(&timeline, &flexible) {
        Ok(envelope) => {
            let mut calls = Calls::default();
            calls.add("check", &json!([]), result(envelope.check(), state_verdict));
            cases.object("StateEnvelope", &arguments, calls);
        }
        Err(error) => cases.function(
            "StateEnvelope",
            &arguments,
            result(Err(error), |()| json!(null)),
        ),
    }
}

/// Adds all cases.
pub fn add(cases: &mut Cases) {
    for seed in 0..120 {
        add_envelope(&mut Random(3000 + seed), cases);
        add_state_envelope(&mut Random(4000 + seed), cases);
    }
}
