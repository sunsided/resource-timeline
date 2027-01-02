//! Timelines and their profiles.

use resource_timeline::{ActivityId, Bounds, Impact, Kind, LevelProfile, Target, Timeline};
use serde_json::{Value, json};

use crate::cases::{Calls, Cases, bytes, impact, level_violation, result, unit, with};
use crate::random::Random;

/// A random impact, sometimes one that is wrong.
pub fn random_impact(random: &mut Random, kind: Kind) -> Impact {
    let start = random.range(-1, 40);
    let end = start + random.range(0, 15);
    let choice = match kind {
        Kind::Depletable => random.range(0, 3),
        Kind::Claimable => random.range(0, 12).min(2),
    };
    match choice {
        0 => Impact::Step {
            at: start,
            delta: random.range(-20, 20),
        },
        1 => Impact::Rate {
            start,
            end,
            per_tick: random.range(-4, 4),
        },
        _ => Impact::Claim {
            start,
            end,
            amount: random.range(0, 4),
        },
    }
}

/// A random timeline and the options that create it.
pub fn random_timeline(random: &mut Random) -> (Timeline, Value) {
    let budget = usize::try_from(random.range(3, 12)).expect("positive");
    if random.range(0, 2) == 0 {
        let capacity = random.range(1, 6);
        let timeline = Timeline::claimable(0, capacity, budget).expect("valid");
        let options = json!({ "kind": "claimable", "capacity": capacity, "budget": budget });
        return (timeline, options);
    }

    let (start, initial) = (random.range(0, 3), random.range(20, 50));
    let (min, max) = (random.range(0, 20), random.range(50, 80));
    let bounds = Bounds::new(min, max).expect("in order");
    let timeline = Timeline::depletable(start, initial, bounds, budget).expect("valid");
    let options = json!({
        "kind": "depletable",
        "start": start,
        "initial": initial,
        "min": min,
        "max": max,
        "budget": budget,
    });

    (timeline, options)
}

/// The full data of `timeline`, as `toJSON` gives it.
pub fn timeline_json(timeline: &Timeline) -> Value {
    let impacts: Vec<Value> = timeline
        .impacts()
        .iter()
        .map(|(id, on)| with(impact(on), "activity", &json!(id.0)))
        .collect();
    let targets: Vec<Value> = timeline
        .targets()
        .iter()
        .map(|target| json!({ "at": target.at, "min": target.min }))
        .collect();
    let (start, budget, max) = (timeline.start(), timeline.budget(), timeline.bounds().max());

    let options = match timeline.kind() {
        Kind::Depletable => json!({
            "kind": "depletable",
            "start": start,
            "initial": timeline.initial(),
            "min": timeline.bounds().min(),
            "max": max,
            "budget": budget,
        }),
        Kind::Claimable => json!({
            "kind": "claimable",
            "start": start,
            "capacity": max,
            "budget": budget,
        }),
    };

    with(
        with(options, "impacts", &json!(impacts)),
        "targets",
        &json!(targets),
    )
}

/// The breakpoints of `profile`.
fn breakpoints(profile: &LevelProfile) -> Value {
    profile
        .breakpoints()
        .map(|point| json!({ "at": point.at, "level": point.level, "slope": point.slope }))
        .collect()
}

/// Changes `timeline` in random ways.
fn change(random: &mut Random, timeline: &mut Timeline, calls: &mut Calls) {
    for _ in 0..random.range(2, 14) {
        let activity = random.small(4);
        let added = random_impact(random, timeline.kind());
        let done = timeline.add(ActivityId(activity), added);
        calls.add("add", &json!([activity, impact(&added)]), unit(done));
    }

    for _ in 0..random.range(0, 2) {
        let (at, min) = (random.range(-1, 50), random.range(0, 40));
        let done = timeline.add_target(Target { at, min });
        calls.add("addTarget", &json!([{ "at": at, "min": min }]), unit(done));
    }

    let activity = random.small(4);
    let removed = timeline.remove(ActivityId(activity));
    calls.add("remove", &json!([activity]), json!(removed));
    let at = random.range(0, 50);
    let removed = timeline.remove_targets_at(at);
    calls.add("removeTargetsAt", &json!([at]), json!(removed));
}

/// Asks `timeline` for everything about its level.
fn query(random: &mut Random, timeline: &Timeline, calls: &mut Calls) {
    let violation = result(timeline.first_violation(), |violation| {
        violation.as_ref().map_or(Value::Null, level_violation)
    });
    calls.add("firstViolation", &json!([]), violation);
    calls.add("hasRates", &json!([]), json!(timeline.has_rates()));
    for _ in 0..3 {
        let at = random.range(-1, 60);
        let level = result(timeline.level_at(at), |level| json!(level));
        calls.add("levelAt", &json!([at]), level);
        let lowest = result(timeline.lowest_from(at), |level| json!(level));
        calls.add("lowestFrom", &json!([at]), lowest);
    }

    let (from, step) = (random.range(-1, 9), random.range(0, 7));
    let samples = timeline
        .samples(from, step, 9)
        .and_then(Iterator::collect::<Result<Vec<_>, _>>);
    let samples = result(samples, |samples| {
        samples
            .iter()
            .map(|(at, level)| json!({ "at": at, "level": level }))
            .collect()
    });
    calls.add("samples", &json!([from, step, 9]), samples);
}

/// Asks `timeline` for its parts and copies.
fn copies(timeline: &Timeline, calls: &mut Calls) {
    let data = timeline_json(timeline);
    calls.add("impacts", &json!([]), data["impacts"].clone());
    calls.add("targets", &json!([]), data["targets"].clone());
    calls.add("clone", &json!([]), data.clone());
    calls.add("toJSON", &json!([]), data);

    let profile = timeline.export().expect("small levels");
    calls.add("breakpoints", &json!([]), breakpoints(&profile));
    calls.add("profile", &json!([]), breakpoints(&profile));

    let mut encoded = vec![0; timeline.encoded_len()];
    timeline.encode(&mut encoded).expect("enough room");
    calls.add("encode", &json!([]), bytes(&encoded));
}

/// The profile of `timeline` as an object of its own.
fn add_profile(random: &mut Random, cases: &mut Cases, timeline: &Timeline) {
    let profile = timeline.export().expect("small levels");
    let points = breakpoints(&profile);
    let mut calls = Calls::default();
    calls.add("start", &json!([]), json!(profile.start()));
    calls.add("breakpoints", &json!([]), points.clone());
    calls.add("toJSON", &json!([]), points.clone());
    for _ in 0..3 {
        let at = random.range(-1, 60);
        let level = result(profile.level_at(at), |level| json!(level));
        calls.add("levelAt", &json!([at]), level);
    }

    let mut encoded = vec![0; profile.encoded_len()];
    profile.encode(&mut encoded).expect("enough room");
    calls.add("encode", &json!([]), bytes(&encoded));
    cases.object("LevelProfile", &json!([points]), calls);
    cases.function("LevelProfile.decode", &json!([bytes(&encoded)]), points);
}

/// Adds all cases.
pub fn add(cases: &mut Cases) {
    for seed in 0..60 {
        let mut random = Random(seed);
        let (mut timeline, options) = random_timeline(&mut random);
        let mut calls = Calls::default();
        for (name, value) in [
            ("start", json!(timeline.start())),
            ("initial", json!(timeline.initial())),
            ("min", json!(timeline.bounds().min())),
            ("max", json!(timeline.bounds().max())),
            ("budget", json!(timeline.budget())),
            ("kind", options["kind"].clone()),
        ] {
            calls.add(name, &json!([]), value);
        }

        change(&mut random, &mut timeline, &mut calls);
        query(&mut random, &timeline, &mut calls);
        copies(&timeline, &mut calls);
        cases.object("Timeline", &json!([options]), calls);

        let mut encoded = vec![0; timeline.encoded_len()];
        timeline.encode(&mut encoded).expect("enough room");
        cases.function(
            "Timeline.decode",
            &json!([bytes(&encoded)]),
            timeline_json(&timeline),
        );
        add_profile(&mut random, cases, &timeline);
    }
}
