# @sunsided/resource-timeline

Checks schedules against limited resources: a battery, a tank, memory, an instrument that only one
activity can use. Says when a level leaves its limits and because of whom, where an activity still
fits, and whether a schedule is safe while starts and durations are still open. Everything in the
Rust crate [`resource-timeline`](https://crates.io/crates/resource-timeline), compiled to
WebAssembly, with TypeScript declarations.

```js
import { Timeline } from "@sunsided/resource-timeline";

// A battery with 100 units. It must keep 20, and it can hold 120.
const battery = new Timeline({ kind: "depletable", initial: 100, min: 20, max: 120 });
battery.add(1, { type: "step", at: 5, delta: -40 });
battery.add(2, { type: "rate", start: 10, end: 20, perTick: -5 });

battery.firstViolation();
// { at: 19, level: 15, bound: "belowMin", limit: 20, contributors: [1, 2] }

battery.remove(2);
battery.firstViolation(); // null
```

## Installation

The package is on GitHub Packages. Tell npm where the scope is, in `.npmrc`:

```ini
@sunsided:registry=https://npm.pkg.github.com
```

That registry needs a
[token](https://docs.github.com/en/packages/working-with-a-github-packages-registry/working-with-the-npm-registry)
with the scope `read:packages`, even for public packages. Then:

```sh
npm install @sunsided/resource-timeline
```

The package has the version of the crate it was built from.

It works in browsers, Web Workers, Node 20 or newer, Bun and Deno, and with bundlers such as Vite.
The module is embedded in the JavaScript: about 300 kB with gzip.

## Timelines

Time is counted in whole ticks, and levels are whole numbers, both in units of your choice. For
fractions, take a smaller unit. Activities are numbers that you choose.

There are two kinds of timelines:

- `"depletable"` for what gets consumed and produced, such as energy. It has an `initial` level and
  the limits `min` and `max`.
- `"claimable"` for what gets borrowed and returned, such as a transmitter. It has a `capacity`, and
  the level is the number of free units.

| Impact | Effect on the level |
| --- | --- |
| `{ type: "step", at, delta }` | Changes by `delta` at `at` |
| `{ type: "rate", start, end, perTick }` | Changes by `perTick` for each tick from `start` to `end` |
| `{ type: "claim", start, end, amount }` | Is lower by `amount` from `start` until just before `end` |

Claimable timelines take claims only. `addTarget({ at, min })` requires a level at one tick, such as
the charge in the evening.

A `StateTimeline` holds a value instead of a level, such as a mode. Activities set it with
`{ type: "set", at, value }` and rely on it with `{ type: "require", start, end, value }`.

## Drawing a level

`breakpoints()` has the points where the line changes. Between two of them the level is
`level + slope * (t - at)`. This is an SVG path up to the tick `end`:

```js
const points = battery.breakpoints();
const end = 30;
const path = points.map(({ at, level, slope }, i) => {
  const next = points[i + 1]?.at ?? end;
  return `${i ? "L" : "M"}${at},${level} L${next},${level + slope * (next - at)}`;
}).join(" ");
```

`samples(from, step, count)` has the level at regular ticks, and `values()` the changes of a state.
Only the first violation is reported, since later ones often follow from it. To mark all ticks
outside the limits, compare the line with `min` and `max`.

## Plans

An activity mostly needs several resources. A `Plan` has several timelines and places activities on
all of them at once. Its demands are impacts with the index of a timeline, and their ticks count
from the start of the activity:

```js
import { Plan, StateTimeline, Timeline } from "@sunsided/resource-timeline";

const plan = new Plan();
const energy = plan.addTimeline(
  new Timeline({ kind: "depletable", initial: 50, min: 10, max: 100 }),
);
const contact = plan.addState(
  new StateTimeline({
    impacts: [
      { activity: 0, type: "set", at: 30, value: 1 },
      { activity: 0, type: "set", at: 60, value: 0 },
    ],
  }),
);

// Sending takes 10 ticks with contact and 2 units of energy per tick.
const send = [
  { timeline: energy, type: "rate", start: 0, end: 10, perTick: -2 },
  { state: contact, type: "require", start: 0, end: 10, value: 1 },
];
plan.earliestStart(send, [0, 100]); // 30
plan.fits(send, 55); // false: the contact ends at 60
plan.place(1, 30, send);
plan.firstViolation(); // null
```

- To move an activity, `remove` it and `place` it again. `place` does not check the limits, so a
  page can show what goes wrong.
- `timeline(index)` is a copy, for a chart.
- `schedule(requests)` places a list of activities, each at its earliest start, the highest
  `priority` first.
- `addZones([[1, 2], [2, 3]])` keeps pairs of tasks out of each other's workspace. It returns a
  timeline for each pair, and `occupy(timeline, start, end)` is the demand for it. A violation then
  has the two tasks as `conflict`.

## Open starts and durations

An `Envelope` has the lowest and the highest level of all schedules in which activities start
somewhere in their window:

```js
import { Envelope, Timeline } from "@sunsided/resource-timeline";

const battery = new Timeline({ kind: "depletable", initial: 30, min: 0, max: 100 });
const envelope = new Envelope(battery, {
  activities: [
    {
      activity: 1,
      window: [0, 10],
      duration: [5, 16], // it is not known how long the heater runs
      impacts: [{ type: "rate", start: 0, end: { fromEnd: 0 }, perTick: -2 }],
    },
  ],
});
envelope.samples(0, 13, 3);
// [{ at: 0, lower: 30, upper: 30 }, { at: 13, lower: 4, upper: 24 }, { at: 26, lower: -2, upper: 20 }]
envelope.check().verdict; // "possible": some schedules break a limit
```

With `"safe"` no schedule breaks a limit, and with `"certain"` all do. `precedences` order the
activities: `{ before: 1, after: 2 }` starts activity 2 when activity 1 has ended, or later.

Precedences between activities with rates or uncertain durations take time: about the cube of the
lengths of their windows. With four such activities, a `check` took 40 ms with windows of 20 ticks
and 4 seconds with 200 ticks. Use coarser ticks, or a smaller `cutBudget`, which allows false alarms
but never a wrong `"safe"`.

`StateEnvelope` does the same for a `StateTimeline`.

## Shares

Agents that share a resource but cannot see each other get a share each:

```js
import { splitShares } from "@sunsided/resource-timeline";

splitShares(100, [30, 50], 5); // [40, 60]: the need, a margin of 5, and half of the rest
```

What an agent needs from `t` on is the capacity minus `lowestFrom(t)` of its timeline or envelope.

## Saving

Timelines, state timelines and profiles have `encode()` and `decode(bytes)` for a compact binary form
with a checksum, the same as in the Rust crate. Timelines also work with `JSON.stringify`, and
`new Timeline(JSON.parse(text))` restores one. `profile()` is the line of a level without the
impacts.

## Errors

Values of the wrong form, also misspelled options, throw a `TypeError`. Values that do not fit throw
a `RangeError`. Most have a `code`, such as `"beforeStart"` or `"searchExhausted"`.

The objects hold memory of the WebAssembly module. The garbage collector frees it at some time; call
`free()` to do it at once.

A page with a Content Security Policy must allow `'wasm-unsafe-eval'` in `script-src`.

## Differences to the Rust crate

- Ticks and levels must be safe integers, up to 2^53 - 1. A result beyond that is an error with the
  code `"overflow"`.
- All timelines grow as needed. There are none with fixed storage, which JavaScript does not need.
- The number of impacts is not limited unless you set a `budget`. An encoded timeline with a budget
  above 4294967295 cannot be read.
- There can be at most 1000 activities in an envelope with precedences, 1000 impacts in a state
  envelope, and a `cutBudget` of 4096.

## License

MIT OR Apache-2.0
