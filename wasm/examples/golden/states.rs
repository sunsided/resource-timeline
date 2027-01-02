//! State timelines.

use resource_timeline::{ActivityId, StateImpact, StateTimeline};
use serde_json::{Value, json};

use crate::cases::{Calls, Cases, bytes, result, state_impact, state_violation, unit, with};
use crate::random::Random;

/// A random impact on a state, sometimes one that is wrong.
pub fn random_state_impact(random: &mut Random) -> StateImpact {
    let start = random.range(-1, 30);
    let value = random.small(2);
    if random.range(0, 1) == 0 {
        StateImpact::Set { at: start, value }
    } else {
        StateImpact::Require {
            start,
            end: start + random.range(0, 9),
            value,
        }
    }
}

/// The full data of `timeline`, as `toJSON` gives it.
pub fn state_json(timeline: &StateTimeline) -> Value {
    let impacts: Vec<Value> = timeline
        .impacts()
        .iter()
        .map(|(id, on)| with(state_impact(on), "activity", &json!(id.0)))
        .collect();

    json!({
        "start": timeline.start(),
        "initial": timeline.initial(),
        "budget": timeline.budget(),
        "impacts": impacts,
    })
}

/// Asks `timeline` for everything about its value.
fn query(random: &mut Random, timeline: &StateTimeline, calls: &mut Calls) {
    let violation = result(timeline.first_violation(), |violation| {
        violation.as_ref().map_or(Value::Null, state_violation)
    });
    calls.add("firstViolation", &json!([]), violation);
    for _ in 0..4 {
        let at = random.range(-1, 40);
        let value = result(timeline.value_at(at), |value| json!(value));
        calls.add("valueAt", &json!([at]), value);
    }

    let values = timeline
        .values()
        .map(|(at, value)| json!({ "at": at, "value": value }))
        .collect();
    calls.add("values", &json!([]), values);
}

/// Adds all cases.
pub fn add(cases: &mut Cases) {
    for seed in 0..40 {
        let mut random = Random(1000 + seed);
        let (start, initial) = (random.range(0, 2), random.small(2));
        let mut timeline = StateTimeline::new(start, initial, 7);
        let options = json!({ "start": start, "initial": initial, "budget": 7 });
        let mut calls = Calls::default();
        for name in ["start", "initial", "budget"] {
            calls.add(name, &json!([]), options[name].clone());
        }

        for _ in 0..random.range(1, 9) {
            let activity = random.small(4);
            let impact = random_state_impact(&mut random);
            let done = timeline.add(ActivityId(activity), impact);
            calls.add("add", &json!([activity, state_impact(&impact)]), unit(done));
        }

        query(&mut random, &timeline, &mut calls);
        let activity = random.small(4);
        let removed = timeline.remove(ActivityId(activity));
        calls.add("remove", &json!([activity]), json!(removed));
        query(&mut random, &timeline, &mut calls);

        let data = state_json(&timeline);
        let mut encoded = vec![0; timeline.encoded_len()];
        timeline.encode(&mut encoded).expect("enough room");
        calls.add("impacts", &json!([]), data["impacts"].clone());
        calls.add("clone", &json!([]), data.clone());
        calls.add("toJSON", &json!([]), data.clone());
        calls.add("encode", &json!([]), bytes(&encoded));
        cases.object("StateTimeline", &json!([options]), calls);
        cases.function("StateTimeline.decode", &json!([bytes(&encoded)]), data);
    }
}
