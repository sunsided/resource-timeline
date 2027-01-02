/** A list that the package only reads. */
type List<T> = readonly T[];

/**
 * A point in time: a whole number. You choose the unit. Ticks and levels must be safe integers
 * (`Number.isSafeInteger`).
 */
export type Tick = number;

/** An amount of a resource: a whole number in a unit of your choice, such as mWh or KiB. */
export type Level = number;

/** The id of an activity, chosen by you: a whole number from 0 to 4294967295. */
export type ActivityId = number;

/** A value of a state timeline, such as a mode: a whole number from 0 to 4294967295. */
export type StateValue = number;

/** `[first, last]`, both included. */
export type Range = readonly [first: number, last: number];

// Impacts

/** A permanent change of the level: negative to consume, positive to produce. */
export interface Step {
  type: "step";
  at: Tick;
  delta: Level;
}

/** Holds `amount` units from `start` until just before `end`, and then returns them. */
export interface Claim {
  type: "claim";
  start: Tick;
  end: Tick;
  /** More than 0. */
  amount: Level;
}

/** Changes the level by `perTick` for each tick from `start` to `end`. The change stays. */
export interface Rate {
  type: "rate";
  start: Tick;
  end: Tick;
  perTick: Level;
}

/** An effect of an activity on the level of a resource. */
export type Impact = Step | Claim | Rate;

/** The state becomes `value` at `at` and keeps it until the next set. */
export interface SetState {
  type: "set";
  at: Tick;
  value: StateValue;
}

/** The state must be `value` from `start` until just before `end`. */
export interface RequireState {
  type: "require";
  start: Tick;
  end: Tick;
  value: StateValue;
}

/** An effect of an activity on a state. */
export type StateImpact = SetState | RequireState;

/** A minimum level at one tick, such as the charge at the end of a day. */
export interface Target {
  at: Tick;
  min: Level;
}

// Violations

/** The first tick at which a level leaves its bounds or misses a target, and why. */
export interface Violation {
  at: Tick;
  /** The level at `at`. */
  level: Level;
  bound: "belowMin" | "aboveMax" | "belowTarget";
  /** The value of the broken bound. */
  limit: Level;
  /**
   * The activities that push the level towards the bound, in ascending order. Empty if the
   * initial level is wrong.
   */
  contributors: ActivityId[];
}

/** A requirement sees another value. */
export interface StateMismatch {
  type: "mismatch";
  at: Tick;
  required: StateValue;
  actual: StateValue;
  /** The activity with the requirement. */
  requirer: ActivityId;
  /** The activity that set `actual`, or `null` if it is the initial value. */
  setter: ActivityId | null;
}

/** Activities set different values at the same tick. */
export interface StateConflict {
  type: "conflict";
  at: Tick;
  setters: ActivityId[];
}

/** The first tick at which a state timeline is wrong, and why. */
export type StateViolation = StateMismatch | StateConflict;

// Timelines

/** A point where the line of a level changes: it jumps, or its slope changes. */
export interface Breakpoint {
  at: Tick;
  /** The level at `at`, after a jump. */
  level: Level;
  /** The change per tick until the next breakpoint. */
  slope: Level;
}

/** The level at a tick. */
export interface Sample {
  at: Tick;
  level: Level;
}

interface TimelineBase {
  /** The first tick. Default: 0. */
  start?: Tick;
  /** The largest number of impacts, up to 4294967294. Default: no limit. */
  budget?: number;
  /** The first impacts, as `add` takes them. */
  impacts?: List<{ activity: ActivityId } & Impact>;
  /** The first targets, as `addTarget` takes them. */
  targets?: List<Target>;
}

/** A resource that gets consumed and produced, such as energy or memory. */
export interface DepletableOptions extends TimelineBase {
  kind: "depletable";
  /** The level at the start. */
  initial: Level;
  /** The lowest allowed level. */
  min: Level;
  /** The highest allowed level. */
  max: Level;
}

/**
 * A resource that gets borrowed and returned, such as a transmitter. The level is the number of
 * free units. It takes claims only.
 */
export interface ClaimableOptions extends TimelineBase {
  kind: "claimable";
  /** The number of units. */
  capacity: Level;
}

export type TimelineOptions = DepletableOptions | ClaimableOptions;

/** The level of one resource over time. */
export class Timeline {
  constructor(options: TimelineOptions);
  /** Reads what `encode` wrote, also that of the Rust crate. */
  static decode(bytes: Uint8Array): Timeline;

  readonly kind: "depletable" | "claimable";
  readonly start: Tick;
  /** The level at the start, before any impact. */
  readonly initial: Level;
  readonly min: Level;
  readonly max: Level;
  /** The largest number of impacts, or `Infinity`. */
  readonly budget: number;

  /** The impacts in the order in which they were added. */
  impacts(): ({ activity: ActivityId } & Impact)[];
  /** The targets by tick. */
  targets(): Target[];

  /** Adds an impact of `activity`. It may break the bounds: `firstViolation` checks them. */
  add(activity: ActivityId, impact: Impact): void;
  /** Removes all impacts of `activity` and returns how many there were. */
  remove(activity: ActivityId): number;
  /** Requires a minimum level at one tick. */
  addTarget(target: Target): void;
  /** Removes the targets at `at` and returns how many there were. */
  removeTargetsAt(at: Tick): number;

  /** The level at a tick, with all impacts at that tick. */
  levelAt(at: Tick): Level;
  /** The lowest level at `from` or later. */
  lowestFrom(from: Tick): Level;
  /** Whether the level changes linearly somewhere. */
  hasRates(): boolean;
  /** The first violation, or `null` if the level is fine forever. */
  firstViolation(): Violation | null;

  /**
   * The line of the level, for a chart. Between two breakpoints the level is
   * `level + slope * (t - at)`, and after the last one it is constant.
   */
  breakpoints(): Breakpoint[];
  /** The level at `from`, `from + step` and so on. `count` is at most 1000000. */
  samples(from: Tick, step: number, count: number): Sample[];
  /** A copy of the line without the impacts. */
  profile(): LevelProfile;

  /** The timeline in a compact binary form with a checksum. */
  encode(): Uint8Array;
  /** An independent copy. */
  clone(): Timeline;
  /** The options that create an equal timeline. */
  toJSON(): TimelineOptions;
  /** Frees the memory now instead of with the next garbage collection. */
  free(): void;
}

/** The line of a level without the impacts behind it. */
export class LevelProfile {
  /** Creates a profile from at least one breakpoint. Their ticks must increase. */
  constructor(breakpoints: List<Breakpoint>);
  /** Reads what `encode` wrote, also that of the Rust crate. */
  static decode(bytes: Uint8Array): LevelProfile;

  readonly start: Tick;
  breakpoints(): Breakpoint[];
  levelAt(at: Tick): Level;

  /** The profile in a compact binary form with a checksum. */
  encode(): Uint8Array;
  /** The breakpoints. */
  toJSON(): Breakpoint[];
  /** Frees the memory now instead of with the next garbage collection. */
  free(): void;
}

export interface StateTimelineOptions {
  /** The first tick. Default: 0. */
  start?: Tick;
  /** The value until the first set. Default: 0. */
  initial?: StateValue;
  /** The largest number of impacts, up to 4294967294. Default: no limit. */
  budget?: number;
  /** The first impacts, as `add` takes them. */
  impacts?: List<{ activity: ActivityId } & StateImpact>;
}

/** A value over time, such as a mode, and what activities require of it. */
export class StateTimeline {
  constructor(options?: StateTimelineOptions);
  /** Reads what `encode` wrote, also that of the Rust crate. */
  static decode(bytes: Uint8Array): StateTimeline;

  readonly start: Tick;
  readonly initial: StateValue;
  /** The largest number of impacts, or `Infinity`. */
  readonly budget: number;

  /** The impacts in the order in which they were added. */
  impacts(): ({ activity: ActivityId } & StateImpact)[];
  add(activity: ActivityId, impact: StateImpact): void;
  /** Removes all impacts of `activity` and returns how many there were. */
  remove(activity: ActivityId): number;

  /** The value at a tick, or `null` where activities set different ones. */
  valueAt(at: Tick): StateValue | null;
  /** The changes of the value, for a chart. The first one is the value at the start. */
  values(): { at: Tick; value: StateValue | null }[];
  /** The first violation, or `null` if there is none. */
  firstViolation(): StateViolation | null;

  /** The timeline in a compact binary form with a checksum. */
  encode(): Uint8Array;
  /** An independent copy. */
  clone(): StateTimeline;
  /** The options that create an equal timeline. */
  toJSON(): StateTimelineOptions;
  /** Frees the memory now instead of with the next garbage collection. */
  free(): void;
}

// Plans

/**
 * An effect of an activity on one timeline of a plan, with ticks that count from the start of the
 * activity. `timeline` is an index from `addTimeline`, `state` one from `addState`.
 */
export type Demand = ({ timeline: number } & Impact) | ({ state: number } & StateImpact);

/** The first violation of a plan, with the index of the timeline. */
export type PlanViolation =
  | ({
      timeline: number;
      /**
       * Two activities that are in the same zone: there if the timeline is claimable with one
       * unit and at least two activities hold it at `at`.
       */
      conflict?: [ActivityId, ActivityId];
    } & Violation)
  | ({ state: number } & StateViolation);

export interface SearchOptions {
  /**
   * The largest number of pieces of the window to examine, for each activity. A search that
   * needs more throws an error with the code `searchExhausted`. Default: no limit.
   */
  maxChecks?: number;
}

/** An activity that `schedule` places. */
export interface Request {
  activity: ActivityId;
  /** Higher ones go first, then lower ids. A whole number from 0. Default: 0. */
  priority?: number;
  /** The allowed starts. */
  window: Range;
  demands: List<Demand>;
}

/** A zone that two tasks share. */
export interface Zone {
  /** The index of its timeline. */
  timeline: number;
  tasks: [ActivityId, ActivityId];
}

/** Several timelines that are checked together. */
export class Plan {
  constructor();

  /** Adds a copy of `timeline` and returns its index. */
  addTimeline(timeline: Timeline): number;
  /** Adds a copy of `timeline` and returns its index. State timelines count separately. */
  addState(timeline: StateTimeline): number;
  /**
   * Adds a zone for each pair of tasks that must not work at the same time: a claimable timeline
   * with one unit. `occupy` creates the demand for it.
   */
  addZones(
    overlaps: List<readonly [ActivityId, ActivityId]>,
    options?: { start?: Tick; budget?: number },
  ): Zone[];
  /** Requires a minimum level of a timeline at one tick. */
  addTarget(timeline: number, target: Target): void;

  /** A copy of the timeline with this index. Changes of the copy do not change the plan. */
  timeline(index: number): Timeline;
  /** A copy of the state timeline with this index. */
  state(index: number): StateTimeline;
  /** Copies of all timelines. */
  timelines(): Timeline[];
  /** Copies of all state timelines. */
  states(): StateTimeline[];

  /**
   * Adds the demands of an activity that starts at `start`: all of them, or none if it throws.
   * They may break the bounds: ask `fits` before, or `firstViolation` after.
   */
  place(activity: ActivityId, start: Tick, demands: List<Demand>): void;
  /** Removes an activity from all timelines and returns how many impacts it had. */
  remove(activity: ActivityId): number;

  /** The first violation of all timelines, or `null` if there is none. */
  firstViolation(): PlanViolation | null;
  /**
   * Whether the timelines that `demands` touch have no violation with an activity that starts at
   * `start`. A timeline that has one already fits nothing.
   */
  fits(demands: List<Demand>, start: Tick): boolean;
  /** The first start in `window` that `fits`, or `null` if there is none. */
  earliestStart(demands: List<Demand>, window: Range, options?: SearchOptions): Tick | null;
  /**
   * Places each activity at its earliest start, the highest priority first. Returns the start of
   * each, or `null` for one that does not fit. If it throws, the activities placed before stay.
   */
  schedule(requests: List<Request>, options?: SearchOptions): (Tick | null)[];

  /** An independent copy, to try something out. */
  clone(): Plan;
  /** Frees the memory now instead of with the next garbage collection. */
  free(): void;
}

/** The demand of a task that is in a zone from `start` to `end`, counted from its own start. */
export function occupy(zone: number, start: Tick, end: Tick): { timeline: number } & Claim;

// Envelopes

/** A tick of an activity: a number counts from its start, `fromEnd` from its end. */
export type Anchor = Tick | { fromEnd: Tick };

/** An impact of an activity with an uncertain duration. */
export type UncertainImpact =
  | { type: "step"; at: Anchor; delta: Level }
  | { type: "claim"; start: Anchor; end: Anchor; amount: Level }
  | { type: "rate"; start: Anchor; end: Anchor; perTick: Level };

/** An activity that may start anywhere in a window. */
export interface FlexibleActivity {
  activity: ActivityId;
  /** The possible starts. */
  window: Range;
  duration?: undefined;
  /** The impacts, with ticks that count from the start. */
  impacts: List<Impact>;
}

/** An activity that may start anywhere in a window, and that takes an uncertain time. */
export interface ContingentActivity {
  activity: ActivityId;
  /** The possible starts. */
  window: Range;
  /** The possible durations, from 0. */
  duration: Range;
  impacts: List<UncertainImpact>;
}

/** The start or the end of an activity. Without a duration, the last impact is the end. */
export type Endpoint = "start" | "end";

/**
 * An order of two activities: there are at least `gap` ticks between the time `from` of `before`
 * and the time `to` of `after`. By default `after` starts when `before` has ended, or later.
 */
export interface Precedence {
  before: ActivityId;
  /** Default: `"end"`. */
  from?: Endpoint;
  after: ActivityId;
  /** Default: `"start"`. */
  to?: Endpoint;
  /** May be negative. Default: 0. */
  gap?: number;
}

export interface EnvelopeOptions {
  /** With precedences, at most 1000. */
  activities: List<FlexibleActivity | ContingentActivity>;
  precedences?: List<Precedence>;
  /**
   * The size up to which rates and uncertain durations that precedences link are computed
   * exactly: the sum of the lengths of their windows and durations. The time grows about with its
   * cube. Above it, `"possible"` may be a false alarm, but `"safe"` is always right. At most
   * 4096, the default.
   */
  cutBudget?: number;
}

/**
 * What an envelope says about all schedules:
 * - `"safe"`: none has a violation;
 * - `"possible"`: some have one at `violation.at`. It is not known that all do;
 * - `"certain"`: all have one at `violation.at`.
 */
export type Verdict<V> =
  | { verdict: "safe"; violation?: undefined }
  | { verdict: "possible" | "certain"; violation: V };

/** The lowest and the highest level of all schedules at a tick. */
export interface EnvelopeSample {
  at: Tick;
  lower: Level;
  upper: Level;
}

/** The levels that a timeline can have while the starts of some activities are open. */
export class Envelope {
  /** The impacts of `timeline` are fixed. The envelope keeps a copy. */
  constructor(timeline: Timeline, options: EnvelopeOptions);

  /** The possible starts of an activity after the precedences, or `null` if it is unknown. */
  window(activity: ActivityId): [first: Tick, last: Tick] | null;
  /** The possible durations of an activity after the precedences, or `null`. */
  duration(activity: ActivityId): [first: Tick, last: Tick] | null;
  /** The lowest level of any schedule at a tick. */
  lowerAt(at: Tick): Level;
  /** The highest level of any schedule at a tick. */
  upperAt(at: Tick): Level;
  /** The lowest level of any schedule at `from` or later. */
  lowestFrom(from: Tick): Level;
  /** Both levels at `from`, `from + step` and so on, for a chart. `count` is at most 1000000. */
  samples(from: Tick, step: number, count: number): EnvelopeSample[];
  /** Checks all schedules against the bounds and targets of the timeline. */
  check(): Verdict<Violation>;

  /** Frees the memory now instead of with the next garbage collection. */
  free(): void;
}

/** An activity that may start anywhere in a window, with impacts on a state. */
export interface FlexibleStateActivity {
  activity: ActivityId;
  /** The possible starts. */
  window: Range;
  /** The impacts, with ticks that count from the start. */
  impacts: List<StateImpact>;
}

/** What can go wrong with a state while the starts of some activities are open. */
export type StateEnvelopeViolation =
  | { type: "mismatch"; at: Tick; required: StateValue; requirer: ActivityId }
  | StateConflict;

/** The values that a state can have while the starts of some activities are open. */
export class StateEnvelope {
  /**
   * The impacts of `timeline` are fixed. The envelope keeps a copy. There can be at most 1000
   * impacts, fixed ones included.
   */
  constructor(timeline: StateTimeline, activities: List<FlexibleStateActivity>);

  /** Checks all schedules for failed requirements and conflicts. */
  check(): Verdict<StateEnvelopeViolation>;

  /** Frees the memory now instead of with the next garbage collection. */
  free(): void;
}

// Shares

/**
 * Splits `pool` among agents that cannot see what the others use. Each gets its need and
 * `margin`, and the rest is split evenly. The shares add up to `pool`. Throws an error with the
 * code `oversubscribed` if that is not enough.
 */
export function splitShares(pool: Level, needs: List<Level>, margin?: Level): Level[];

/** The CRC-32 checksum at the end of every binary form, as in zlib. */
export function crc32(bytes: Uint8Array): number;

// Errors

/** What is wrong, as the `code` of a `ResourceError`. */
export type ErrorCode =
  | "beforeStart"
  | "budgetExhausted"
  | "checksumMismatch"
  | "emptyInterval"
  | "inconsistentPrecedences"
  | "invalidBounds"
  | "invalidOverlap"
  | "invalidStep"
  | "invalidWindow"
  | "kindMismatch"
  | "malformed"
  | "negativeAmount"
  | "negativeDuration"
  | "nonPositiveAmount"
  | "outOfMemory"
  | "overflow"
  | "oversubscribed"
  | "searchExhausted"
  | "unknownActivity"
  | "unknownResource"
  | "unsupportedVersion";

/**
 * The type of errors for values that have the right form but do not fit. They are of the class
 * `RangeError`.
 */
export interface ResourceError extends RangeError {
  code: ErrorCode;
}
