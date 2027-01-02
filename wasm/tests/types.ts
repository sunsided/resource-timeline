// Checks the declarations: what must compile, and after `@ts-expect-error` what must not.
import {
  type Demand,
  Envelope,
  type Impact,
  LevelProfile,
  Plan,
  type ResourceError,
  StateEnvelope,
  StateTimeline,
  Timeline,
  type TimelineOptions,
  occupy,
  splitShares,
} from "@sunsided/resource-timeline";

const battery = new Timeline({ kind: "depletable", initial: 100, min: 20, max: 120 });
const impact: Impact = { type: "rate", start: 0, end: 10, perTick: -3 };
battery.add(1, impact);
// @ts-expect-error A step has no start.
battery.add(1, { type: "step", start: 0, delta: 1 });
// @ts-expect-error A claimable timeline has a capacity.
new Timeline({ kind: "claimable", initial: 1, min: 0, max: 1 });

const options: TimelineOptions = battery.toJSON();
const copy: Timeline = new Timeline(options).clone();
const added: number[] = copy.impacts().map(({ activity }) => activity);
const violation = copy.firstViolation();
if (violation?.bound === "belowMin") {
  const text: string = `${violation.at}: ${violation.level} < ${violation.limit}`;
  void text;
}
// @ts-expect-error There may be no violation.
battery.firstViolation().at;
// @ts-expect-error The properties cannot change.
battery.min = 3;

const line: LevelProfile = new LevelProfile(battery.breakpoints());
const level: number = LevelProfile.decode(line.encode()).levelAt(3);

const mode = new StateTimeline({ impacts: [{ activity: 1, type: "set", at: 3, value: 1 }] });
const wrong = mode.firstViolation();
const setters: number[] = wrong?.type === "conflict" ? wrong.setters : [];

const plan = new Plan();
const power = plan.addTimeline(battery);
const state = plan.addState(mode);
const demands: Demand[] = [
  { timeline: power, type: "step", at: 0, delta: -5 },
  { state, type: "require", start: 0, end: 5, value: 1 },
  occupy(power, 0, 3),
];
// @ts-expect-error A state has no level.
demands.push({ state, type: "step", at: 0, delta: -5 });
const start: number | null = plan.earliestStart(demands, [0, 10], { maxChecks: 5 });
// @ts-expect-error The name of an option is misspelled.
plan.earliestStart(demands, [0, 10], { maxCheck: 5 });
const starts: (number | null)[] = plan.schedule([{ activity: 1, window: [0, 9], demands }]);
const first = plan.firstViolation();
if (first !== null && "timeline" in first) {
  const both: [number, number] | undefined = first.conflict;
  void [both, first.contributors];
}

const envelope = new Envelope(battery, {
  activities: [
    { activity: 1, window: [0, 5], impacts: [impact] },
    {
      activity: 2,
      window: [0, 5],
      duration: [1, 5],
      impacts: [{ type: "claim", start: 0, end: { fromEnd: 0 }, amount: 1 }],
    },
  ],
  precedences: [{ before: 1, after: 2 }],
});
new Envelope(battery, {
  activities: [
    // @ts-expect-error Without a duration, nothing can count from the end.
    { activity: 1, window: [0, 5], impacts: [{ type: "step", at: { fromEnd: 0 }, delta: 1 }] },
  ],
});
const verdict = envelope.check();
const at: number = verdict.verdict === "safe" ? 0 : verdict.violation.at;
const stateVerdict = new StateEnvelope(mode, []).check();
const broken: string | undefined = stateVerdict.violation?.type;

const shares: number[] = splitShares(10, [1, 2]);
const code = (error: unknown) => (error as ResourceError).code === "oversubscribed";

void [added, level, setters, start, starts, at, broken, shares, code];
