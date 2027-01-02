// What the golden cases do not show: defaults, copies, limits and wrong arguments.
import assert from "node:assert/strict";
import { test } from "node:test";
import * as rt from "@sunsided/resource-timeline";

const big = Number.MAX_SAFE_INTEGER;
const battery = (options) =>
  new rt.Timeline({ kind: "depletable", initial: 100, min: 20, max: 120, ...options });
const step = (at, delta) => ({ type: "step", at, delta });
const heat = { type: "rate", start: 0, end: { fromEnd: 0 }, perTick: -2 };

/** Fails unless `call` throws a RangeError with this `code`. */
const assertCode = (call, code) => assert.throws(call, { name: "RangeError", code });

test("a violation says when, how much, and because of whom", () => {
  const timeline = battery();
  assert.equal(timeline.firstViolation(), null);
  timeline.add(1, step(5, -40));
  timeline.add(2, { type: "rate", start: 10, end: 20, perTick: -5 });
  assert.deepEqual(timeline.firstViolation(), {
    at: 19,
    level: 15,
    bound: "belowMin",
    limit: 20,
    contributors: [1, 2],
  });
  assert.deepEqual(timeline.breakpoints(), [
    { at: 0, level: 100, slope: 0 },
    { at: 5, level: 60, slope: 0 },
    { at: 10, level: 60, slope: -5 },
    { at: 20, level: 10, slope: 0 },
  ]);
  assert.equal(timeline.remove(2), 1);
  assert.equal(timeline.firstViolation(), null);
});

test("options have defaults", () => {
  const timeline = battery();
  assert.equal(timeline.start, 0);
  assert.equal(timeline.budget, Infinity);
  assert.equal("budget" in timeline.toJSON(), false);
  assert.deepEqual(new rt.StateTimeline().toJSON(), { start: 0, initial: 0, impacts: [] });
  assert.equal(battery({ budget: undefined }).budget, Infinity);
  assert.equal(rt.Timeline.decode(timeline.encode()).budget, Infinity);

  const plan = new rt.Plan();
  plan.addTimeline(battery());
  const demands = [{ timeline: 0, ...step(0, -50) }];
  const starts = plan.schedule([
    { activity: 1, window: [3, 9], demands },
    { activity: 2, window: [3, 9], demands },
    { activity: 3, priority: 1, window: [4, 9], demands },
  ]);
  assert.deepEqual(starts, [null, null, 4]);
});

test("timelines survive JSON", () => {
  const timeline = battery({ impacts: [{ activity: 3, ...step(2, -90) }] });
  timeline.addTarget({ at: 9, min: 50 });
  const copy = new rt.Timeline(JSON.parse(JSON.stringify(timeline)));
  assert.deepEqual(copy.toJSON(), timeline.toJSON());
  assert.deepEqual(copy.firstViolation(), timeline.firstViolation());
});

test("copies are independent", () => {
  const timeline = battery();
  const copy = timeline.clone();
  const plan = new rt.Plan();
  plan.addTimeline(timeline);
  const other = plan.clone();
  const envelope = new rt.Envelope(timeline, { activities: [] });

  timeline.add(1, step(0, -1));
  plan.timeline(0).add(1, step(0, -2));
  other.place(1, 0, [{ timeline: 0, ...step(0, -3) }]);
  timeline.free();

  assert.equal(copy.levelAt(0), 100);
  assert.equal(plan.timeline(0).levelAt(0), 100);
  assert.equal(other.timeline(0).levelAt(0), 97);
  assert.equal(envelope.lowerAt(0), 100);
});

test("a placement that fails changes nothing", () => {
  const plan = new rt.Plan();
  const power = plan.addTimeline(battery({ budget: 2 }));
  const demand = { timeline: power, ...step(0, -1) };
  assertCode(() => plan.place(1, 0, [demand, demand, demand]), "budgetExhausted");
  assertCode(() => plan.place(1, 0, [demand, { timeline: 7, ...step(0, -1) }]), "unknownResource");
  assert.deepEqual(plan.timeline(power).impacts(), []);
  plan.place(1, 0, [demand, demand]);
  assert.equal(plan.timeline(power).levelAt(0), 98);
});

test("crews stay out of each other's zone", () => {
  const plan = new rt.Plan();
  plan.addTimeline(battery());
  const zones = plan.addZones([
    [1, 2],
    [2, 3],
  ]);
  assert.deepEqual(zones, [
    { timeline: 1, tasks: [1, 2] },
    { timeline: 2, tasks: [2, 3] },
  ]);
  const demands = (task) =>
    zones
      .filter(({ tasks }) => tasks.includes(task))
      .map(({ timeline }) => rt.occupy(timeline, 0, 8));
  plan.place(1, 0, demands(1));
  plan.place(3, 0, demands(3));
  assert.equal(plan.earliestStart(demands(2), [0, 40]), 8);
  plan.place(2, 4, demands(2));
  const { timeline, at, conflict } = plan.firstViolation();
  assert.deepEqual([timeline, at, conflict], [1, 4, [1, 2]]);
  plan.addTarget(2, { at: 0, min: 0 });
  assertCode(() => plan.addZones([[4, 4]]), "invalidOverlap");
  assertCode(() => plan.addZones([[4, 5], [5, 4]]), "invalidOverlap");
  assert.equal(plan.timelines().length, 3);
});

test("an uncertain duration can drain the battery", () => {
  const timeline = new rt.Timeline({ kind: "depletable", initial: 30, min: 0, max: 100 });
  const activity = { activity: 1, window: [0, 10], impacts: [heat] };
  const safe = new rt.Envelope(timeline, { activities: [{ ...activity, duration: [5, 15] }] });
  assert.deepEqual(safe.samples(0, 25, 2), [
    { at: 0, lower: 30, upper: 30 },
    { at: 25, lower: 0, upper: 20 },
  ]);
  assert.deepEqual(safe.check(), { verdict: "safe" });
  const longer = new rt.Envelope(timeline, { activities: [{ ...activity, duration: [5, 16] }] });
  assert.equal(longer.check().verdict, "possible");
  assert.deepEqual(longer.check().violation.contributors, [1]);
});

test("a precedence is end to start by default", () => {
  const radio = new rt.Timeline({ kind: "claimable", capacity: 1 });
  const impacts = [{ type: "claim", start: 0, end: 10, amount: 1 }];
  const activities = [1, 2].map((activity) => ({ activity, window: [0, 20], impacts }));
  const open = new rt.Envelope(radio, { activities });
  assert.equal(open.check().verdict, "possible");
  const ordered = new rt.Envelope(radio, { activities, precedences: [{ before: 1, after: 2 }] });
  assert.deepEqual(ordered.check(), { verdict: "safe" });
  assert.deepEqual(ordered.window(1), [0, 10]);
  assert.equal(ordered.window(3), null);
});

test("values of the wrong form are a TypeError", () => {
  const timeline = battery();
  const plan = new rt.Plan();
  plan.addTimeline(timeline);
  for (const [call, message] of [
    [() => new rt.Timeline(), /invalid options/],
    [() => new rt.Timeline({ kind: "other" }), /other/],
    [() => battery({ initial: 1.5 }), /1\.5/],
    [() => battery({ initial: big + 1 }), /not a safe integer/],
    [() => battery({ initial: NaN }), /null/],
    [() => battery({ budget: Infinity }), /null/],
    [() => battery({ budget: -1 }), /-1/],
    [() => battery({ bugdet: 1 }), /bugdet/],
    [() => timeline.add(-1, step(0, 1)), /invalid activity/],
    [() => timeline.add(2 ** 32, step(0, 1)), /invalid activity/],
    [() => timeline.add("1", step(0, 1)), /invalid activity/],
    [() => timeline.add(1), /invalid impact/],
    [() => timeline.add(1, { ...step(0, 1), end: 3 }), /end/],
    [() => timeline.add(1, { type: "step", at: 0 }), /delta/],
    [() => timeline.add(1, { type: "step", at: 0n, delta: 1 }), /BigInt/],
    [() => timeline.levelAt(), /invalid at/],
    [() => timeline.levelAt(null), /invalid at/],
    [() => rt.Timeline.decode([1, 2]), /Uint8Array/],
    [() => rt.crc32("abc"), /Uint8Array/],
    [() => new rt.StateTimeline(null), /invalid options/],
    [() => plan.fits([step(0, 1)], 0), /`timeline` or `state`/],
    [() => plan.fits([{ timeline: 0, state: 0, ...step(0, 1) }], 0), /state/],
    [() => plan.fits([{ timeline: -1, ...step(0, 1) }], 0), /timeline/],
    [() => plan.earliestStart([], [0]), /invalid window/],
    [() => plan.earliestStart([], [0, 1], { maxChecks: null }), /null/],
    [() => plan.timeline(0.5), /invalid timeline/],
    [() => new rt.Envelope(timeline), /invalid options/],
    [() => rt.splitShares(1, [1], null), /invalid margin/],
  ]) {
    assert.throws(call, { name: "TypeError", message }, String(call));
  }
  assert.throws(() => plan.addTimeline({}), /expected instance of Timeline/);
  assert.equal(timeline.levelAt(0), 100);
  assert.equal(plan.timeline(0).impacts().length, 0);
});

test("values that do not fit are a RangeError with a code", () => {
  const timeline = battery({ start: 5 });
  const plan = new rt.Plan();
  for (const [call, code] of [
    [() => battery({ min: 121 }), "invalidBounds"],
    [() => new rt.Timeline({ kind: "claimable", capacity: -1 }), "invalidBounds"],
    [() => timeline.levelAt(4), "beforeStart"],
    [() => timeline.samples(5, 0, 1), "invalidStep"],
    [() => rt.Timeline.decode(new Uint8Array(3)), "malformed"],
    [() => rt.LevelProfile.decode(timeline.encode()), "malformed"],
    [() => plan.timeline(0), "unknownResource"],
    [() => plan.state(0), "unknownResource"],
    [() => plan.addTarget(0, { at: 0, min: 0 }), "unknownResource"],
    [() => plan.earliestStart([], [3, 2]), "invalidWindow"],
    [() => rt.splitShares(3, [2, 2]), "oversubscribed"],
  ]) {
    assertCode(call, code);
  }

  const bytes = timeline.encode();
  bytes[10] ^= 1;
  assertCode(() => rt.Timeline.decode(bytes), "checksumMismatch");
  bytes[4] = 9;
  assertCode(() => rt.Timeline.decode(bytes), "unsupportedVersion");

  const activity = { activity: 1, window: [5, 9], duration: [1, 2], impacts: [heat] };
  const envelope = (changes, options) => () =>
    new rt.Envelope(timeline, { activities: [{ ...activity, ...changes }], ...options });
  assertCode(envelope({ duration: [-1, 2] }), "negativeDuration");
  assertCode(envelope({}, { precedences: [{ before: 1, after: 2 }] }), "unknownActivity");
  assertCode(
    envelope({}, { precedences: [{ before: 1, after: 1, gap: 1 }] }),
    "inconsistentPrecedences",
  );
  assert.throws(envelope({ duration: undefined }), /counts from its end, but has no duration/);
  assert.throws(envelope({}, { cutBudget: 4097 }), /cutBudget must be at most 4096/);
  assert.throws(() => timeline.samples(5, 1, 1e6 + 1), /count must be from 0 to 1000000/);
  assert.throws(() => timeline.samples(5, 1, -1), /count must be/);
  assert.throws(() => new rt.LevelProfile([]), { name: "RangeError", message: /breakpoint/ });
  const point = { at: 0, level: 0, slope: 0 };
  assert.throws(() => new rt.LevelProfile([point, point]), /must increase/);
});

test("large numbers are exact or an error", () => {
  const timeline = battery({ initial: big, min: -big, max: big });
  assert.equal(timeline.levelAt(big), big);
  timeline.add(1, step(3, 1));
  assertCode(() => timeline.levelAt(3), "overflow");
  assertCode(() => timeline.breakpoints(), "overflow");
  timeline.add(1, { type: "rate", start: 0, end: big, perTick: big });
  assertCode(() => timeline.firstViolation(), "overflow");
  assert.equal(timeline.remove(1), 2);
  assert.equal(timeline.firstViolation(), null);

  const plan = new rt.Plan();
  plan.addTimeline(timeline);
  const demands = [{ timeline: 0, type: "rate", start: 0, end: big, perTick: -1 }];
  assert.equal(plan.earliestStart(demands, [0, big]), 0);
  assert.deepEqual(timeline.samples(1, big - 1, 2).map(({ at }) => at), [1, big]);
  assertCode(() => timeline.samples(1, big, 2), "overflow");
});

test("large envelopes end with an answer or an error", () => {
  const radio = new rt.Timeline({ kind: "claimable", capacity: 1 });
  const claim = { type: "claim", start: 0, end: { fromEnd: 0 }, amount: 1 };
  const wide = [1, 2].map((activity) => ({
    activity,
    window: [0, big],
    duration: [0, big],
    impacts: [claim],
  }));
  const precedences = [{ before: 1, after: 2 }];
  const envelope = new rt.Envelope(radio, { activities: wide, precedences });
  assert.equal(envelope.check().verdict, "possible");

  // The largest graph that is computed exactly. Each of its nodes can be a call in a recursion.
  const last = 818;
  const deep = wide.map((activity) => ({ ...activity, window: [0, last], duration: [0, last] }));
  const exact = new rt.Envelope(radio, { activities: deep, precedences });
  for (const at of [1, last / 2, last]) {
    assert.deepEqual([exact.lowerAt(at), exact.upperAt(at)], [0, 1]);
  }

  const many = Array.from({ length: 1001 }, (_, activity) => ({ ...wide[0], activity }));
  assert.throws(
    () => new rt.Envelope(radio, { activities: many, precedences }),
    /at most 1000 activities/,
  );
  assert.equal(new rt.Envelope(radio, { activities: many }).lowerAt(0), -1000);

  const sets = Array.from({ length: 1001 }, (_, at) => ({ activity: 1, type: "set", at, value: 1 }));
  const state = new rt.StateTimeline({ impacts: sets });
  assert.throws(() => new rt.StateEnvelope(state, []), /at most 1000 impacts/);
});

test("a broken argument leaves the objects usable", () => {
  const timeline = battery();
  const error = new Error("mine");
  const impact = {
    get type() {
      throw error;
    },
  };
  assert.throws(() => timeline.add(1, impact), (thrown) => thrown === error);
  const nested = { toJSON: () => timeline.add(2, step(0, 1)) };
  assert.throws(() => timeline.add(1, nested), /recursive use/);
  timeline.add(1, step(0, -1));
  assert.equal(timeline.levelAt(0), 99);
});
