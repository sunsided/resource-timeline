//! Plans, the greedy scheduler and zones.

use resource_timeline::greedy::{Request, schedule};
use resource_timeline::zone::{Conflict, Overlaps};
use resource_timeline::{
    ActivityId, Demand, Plan, PlanViolation, StateId, StateTimeline, Target, TimelineId, Window,
};
use serde_json::{Value, json};

use crate::cases::{Calls, Cases, demand, level_violation, result, state_violation, unit, with};
use crate::random::Random;
use crate::states::{random_state_impact, state_json};
use crate::timelines::{random_impact, random_timeline, timeline_json};

/// The timelines of a plan.
struct Handles {
    /// The numeric ones.
    timelines: Vec<TimelineId>,
    /// The state.
    state: StateId,
}

/// Creates a plan with random timelines.
fn create(random: &mut Random, calls: &mut Calls) -> (Plan, Handles) {
    let mut plan = Plan::new();
    let mut timelines = Vec::new();
    for _ in 0..2 {
        let (timeline, options) = random_timeline(random);
        let id = plan.add_timeline(timeline).expect("memory");
        let argument = json!([{ "$Timeline": options }]);
        calls.add("addTimeline", &argument, json!(id.index()));
        timelines.push(id);
    }

    let state = plan.add_state(StateTimeline::new(0, 1, 9)).expect("memory");
    let argument = json!([{ "$StateTimeline": { "initial": 1, "budget": 9 } }]);
    calls.add("addState", &argument, json!(state.index()));

    (plan, Handles { timelines, state })
}

/// Random demands on the timelines of `plan`.
fn random_demands(random: &mut Random, plan: &Plan, handles: &Handles) -> Vec<Demand> {
    (0..random.range(1, 3))
        .map(|_| {
            if random.range(0, 3) == 0 {
                return Demand::State {
                    timeline: handles.state,
                    impact: random_state_impact(random),
                };
            }

            let timeline = handles.timelines[usize::from(random.range(0, 1) == 0)];
            let kind = plan.timeline(timeline).expect("known").kind();
            Demand::Level {
                timeline,
                impact: random_impact(random, kind),
            }
        })
        .collect()
}

/// The JSON form of `demands`.
fn demands_json(demands: &[Demand]) -> Value {
    demands.iter().map(demand).collect()
}

/// The first violation of `plan`.
fn first_violation(plan: &Plan) -> Value {
    result(plan.first_violation(), |found| match found {
        None => Value::Null,
        Some(
            found @ PlanViolation::Level {
                timeline,
                violation,
            },
        ) => {
            let form = with(
                level_violation(violation),
                "timeline",
                &json!(timeline.index()),
            );
            match Conflict::of(plan, found) {
                Some(Conflict { first, second, .. }) => {
                    with(form, "conflict", &json!([first.0, second.0]))
                }
                None => form,
            }
        }
        Some(PlanViolation::State {
            timeline,
            violation,
        }) => with(
            state_violation(violation),
            "state",
            &json!(timeline.index()),
        ),
    })
}

/// Places activities where they fit, and some at random.
fn place(random: &mut Random, plan: &mut Plan, handles: &Handles, calls: &mut Calls) {
    for activity in 0..6 {
        let demands = random_demands(random, plan, handles);
        let form = demands_json(&demands);
        let (from, to) = (random.range(0, 20), random.range(18, 60));
        let window = Window::new(from, to);
        let checks = if random.range(0, 5) == 0 { 2 } else { 1000 };
        let found = window.and_then(|window| plan.earliest_start(&demands, window, checks));
        calls.add(
            "earliestStart",
            &json!([form, [from, to], { "maxChecks": checks }]),
            result(found, |start| json!(start)),
        );

        let start = random.range(0, 30);
        let fits = plan.fits(&demands, start);
        calls.add(
            "fits",
            &json!([form, start]),
            result(fits, |fits| json!(fits)),
        );
        let start = found.ok().flatten().unwrap_or(start);
        if found.is_ok_and(|found| found.is_some()) || activity == 5 {
            let done = plan.place(ActivityId(activity), start, &demands);
            calls.add("place", &json!([activity, start, form]), unit(done));
            calls.add("firstViolation", &json!([]), first_violation(plan));
        }
    }
}

/// Schedules three random requests.
fn add_schedule(random: &mut Random, plan: &mut Plan, handles: &Handles, calls: &mut Calls) {
    let demands: Vec<Vec<Demand>> = (0..3)
        .map(|_| random_demands(random, plan, handles))
        .collect();
    let mut forms = Vec::new();
    let requests: Vec<Request<'_>> = (20..)
        .zip(&demands)
        .map(|(activity, demands)| {
            let (priority, last) = (random.small(2), random.range(5, 50));
            forms.push(json!({
                "activity": activity,
                "priority": priority,
                "window": [0, last],
                "demands": demands_json(demands),
            }));
            Request {
                activity: ActivityId(activity),
                priority,
                window: Window::new(0, last).expect("in order"),
                demands,
            }
        })
        .collect();

    let starts = schedule(plan, &requests, usize::MAX);
    calls.add(
        "schedule",
        &json!([forms]),
        result(starts, |starts| json!(starts)),
    );
}

/// Asks `plan` for copies of its timelines.
fn copies(plan: &Plan, calls: &mut Calls) {
    let timelines: Vec<Value> = plan.timelines().iter().map(timeline_json).collect();
    let states: Vec<Value> = plan.states().iter().map(state_json).collect();
    calls.add("timeline", &json!([1]), timelines[1].clone());
    calls.add("state", &json!([0]), states[0].clone());
    calls.add("timelines", &json!([]), json!(timelines));
    calls.add("states", &json!([]), json!(states));
}

/// Three tasks, where the second shares a zone with each of the others.
fn add_zones(cases: &mut Cases) {
    let (a, b, c) = (ActivityId(1), ActivityId(2), ActivityId(3));
    let edges = [(a, b), (b, c)];
    let mut plan = Plan::new();
    let mut calls = Calls::default();
    let overlaps = Overlaps::new(&edges).expect("valid");
    let zones = overlaps.add_zones(&mut plan, 2, 4).expect("memory");
    let forms: Vec<Value> = (0..2)
        .map(|index| {
            let zone = zones.zone(index).expect("an edge");
            let (first, second) = zones.edge(zone).expect("a zone");
            json!({ "timeline": zone.index(), "tasks": [first.0, second.0] })
        })
        .collect();
    let options = json!({ "start": 2, "budget": 4 });
    calls.add(
        "addZones",
        &json!([[[1, 2], [2, 3]], options]),
        json!(forms),
    );

    for (task, start) in [(a, 2), (c, 4), (b, 6)] {
        let demands: Vec<Demand> = zones
            .of(task)
            .map(|zone| resource_timeline::zone::occupy(zone, 0, 8))
            .collect();
        let form = demands_json(&demands);
        let window = Window::new(2, 40).expect("in order");
        let earliest = plan.earliest_start(&demands, window, usize::MAX);
        calls.add(
            "earliestStart",
            &json!([form, [2, 40]]),
            result(earliest, |start| json!(start)),
        );
        let done = plan.place(task, start, &demands);
        calls.add("place", &json!([task.0, start, form]), unit(done));
        calls.add("firstViolation", &json!([]), first_violation(&plan));
    }

    cases.object("Plan", &json!([]), calls);
}

/// Adds all cases.
pub fn add(cases: &mut Cases) {
    add_zones(cases);
    for seed in 0..60 {
        let mut random = Random(2000 + seed);
        let mut calls = Calls::default();
        let (mut plan, handles) = create(&mut random, &mut calls);
        place(&mut random, &mut plan, &handles, &mut calls);

        let activity = random.small(5);
        let removed = plan.remove(ActivityId(activity));
        calls.add("remove", &json!([activity]), json!(removed));
        add_schedule(&mut random, &mut plan, &handles, &mut calls);

        let (at, min) = (random.range(-1, 60), random.range(0, 30));
        let done = plan.add_target(handles.timelines[0], Target { at, min });
        calls.add(
            "addTarget",
            &json!([0, { "at": at, "min": min }]),
            unit(done),
        );
        calls.add("firstViolation", &json!([]), first_violation(&plan));
        copies(&plan, &mut calls);
        cases.object("Plan", &json!([]), calls);
    }
}
