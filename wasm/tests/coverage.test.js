// The package must offer everything the Rust crate does. These tests fail when the crate gets
// a public item or method, or the module a function, that is not covered.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";
import * as rt from "@sunsided/resource-timeline";

const read = (path) => readFileSync(new URL(path, import.meta.url), "utf8");

const growing = { not: "memory in JavaScript grows; every timeline is on the heap" };

/** The JavaScript counterpart for each public Rust item, or why there is none. */
const items = {
  ActivityId: "ActivityId",
  Bound: "Violation",
  Bounds: "DepletableOptions",
  Breakpoint: "Breakpoint",
  Breakpoints: { not: "an array" },
  Container: { not: "only fixed storage gets full" },
  Demand: "Demand",
  Error: "ResourceError",
  FixedStateTimeline: growing,
  FixedTimeline: growing,
  Impact: "Impact",
  Kind: "TimelineOptions",
  Level: "Level",
  LevelProfile: "LevelProfile",
  Plan: "Plan",
  PlanViolation: "PlanViolation",
  Samples: { not: "an array" },
  SearchScratch: { not: "only saves stack with fixed storage" },
  StateId: { not: "an index" },
  StateImpact: "StateImpact",
  StateTimeline: "StateTimeline",
  StateValue: "StateValue",
  StateViolation: "StateViolation",
  Target: "Target",
  Tick: "Tick",
  Timeline: "Timeline",
  TimelineId: { not: "an index" },
  Violation: "Violation",
  Window: "Range",
  "codec::VERSION": { not: "`encode` writes it, and `decode` checks it" },
  "codec::crc32": "crc32",
  "envelope::Anchor": "Anchor",
  "envelope::Contingent": "ContingentActivity",
  "envelope::Endpoint": "Endpoint",
  "envelope::Envelope": "Envelope",
  "envelope::EnvelopeViolation": "Violation",
  "envelope::Flexible": "FlexibleActivity",
  "envelope::FlexibleState": "FlexibleStateActivity",
  "envelope::Precedence": "Precedence",
  "envelope::StateEnvelope": "StateEnvelope",
  "envelope::StateEnvelopeViolation": "StateEnvelopeViolation",
  "envelope::StateVerdict": "Verdict",
  "envelope::Uncertain": "UncertainImpact",
  "envelope::Verdict": "Verdict",
  "greedy::Request": "Request",
  "greedy::schedule": "Plan",
  "share::split": "splitShares",
  "storage::Buffer": growing,
  "storage::Fixed": growing,
  "storage::FixedPlan": growing,
  "storage::Heap": growing,
  "storage::Inline": growing,
  "storage::PlanStorage": growing,
  "storage::Seq": growing,
  "storage::Slot": growing,
  "storage::Storage": growing,
  "zone::Conflict": "PlanViolation",
  "zone::Overlaps": "Zone",
  "zone::Zones": "Zone",
  "zone::occupy": "occupy",
};

const plain = { not: "a property of plain data" };
const inFixed = { not: "the variant for fixed storage" };

/** For each name of a public Rust method the name in the declarations, or why there is none. */
const methods = {
  add: "add",
  add_state: "addState",
  add_target: "addTarget",
  add_timeline: "addTimeline",
  add_zones: "addZones",
  after_end: { not: "the default of a precedence" },
  at: plain,
  bounds: "min",
  breakpoints: "breakpoints",
  budget: "budget",
  check: "check",
  claimable: "capacity",
  claimable_in: inFixed,
  contains: { not: "compare with the two numbers" },
  decode: "decode",
  decode_in: inFixed,
  depletable: "initial",
  depletable_in: inFixed,
  duration: "duration",
  earliest: { not: "the first number of a range" },
  earliest_start: "earliestStart",
  earliest_start_with: inFixed,
  edge: "tasks",
  edges: { not: "the argument of `addZones`" },
  encode: "encode",
  encoded_len: { not: "the length of the result of `encode`" },
  export: "profile",
  first_tick: plain,
  first_violation: "firstViolation",
  fits: "fits",
  fits_with: inFixed,
  has_rates: "hasRates",
  impacts: "impacts",
  index: { not: "timelines are indices" },
  initial: "initial",
  is_capacity: { not: "`code` tells it" },
  is_empty: { not: "always false" },
  is_lower: { not: "`bound` tells it" },
  is_rate: { not: "`type` tells it" },
  kind: "kind",
  last_tick: plain,
  latest: { not: "the last number of a range" },
  len: { not: "the length of `breakpoints`" },
  level_at: "levelAt",
  lower_at: "lowerAt",
  lowest_from: "lowestFrom",
  max: "max",
  min: "min",
  new: "constructor",
  new_in: inFixed,
  of: "conflict",
  place: "place",
  remove: "remove",
  remove_targets_at: "removeTargetsAt",
  resolve: { not: "`Envelope` does it for every duration" },
  samples: "samples",
  shifted: { not: "`place` does it" },
  start: "start",
  starts: "from",
  state: "state",
  states: "states",
  targets: "targets",
  timeline: "timeline",
  timelines: "timelines",
  upper_at: "upperAt",
  value: "limit",
  value_at: "valueAt",
  values: "values",
  window: "window",
  with_contingent: "activities",
  with_cut_budget: "cutBudget",
  with_precedences: "precedences",
  zone: "timeline",
};

/** Errors that cannot happen in the package. */
const impossible = ["bufferTooSmall", "capacityExceeded"];

/** The names that the `pub use` lines and the definitions in `text` make public. */
function publicNames(text) {
  const uses = [...text.matchAll(/^pub use [\w:]+::(?:\{([^}]*)\}|(\w+));/gm)]
    .flatMap(([, list, single]) => (list ?? single).split(",").map((name) => name.trim()))
    .filter(Boolean);
  const own = text.matchAll(
    /^pub (?:const )?(?:fn|struct|enum|trait|type|const|static) (\w+)/gm,
  );

  return [...uses, ...[...own].map(([, name]) => name)];
}

/** The public items of the crate, by module. */
function rustItems() {
  const root = read("../../src/lib.rs");
  const modules = [...root.matchAll(/^pub mod (\w+);/gm)].map(([, name]) => name);
  const inModules = modules.flatMap((module) =>
    publicNames(read(`../../src/${module}.rs`)).map((name) => `${module}::${name}`),
  );
  const names = publicNames(root);
  assert.ok(names.length > 25 && inModules.length > 25, "the sources were read");

  return [...names, ...inModules];
}

/** The names of the public methods of the crate. */
function rustMethods() {
  const source = new URL("../../src/", import.meta.url);
  const files = readdirSync(source, { recursive: true }).filter((file) => file.endsWith(".rs"));
  const names = files.flatMap((file) =>
    [
      ...readFileSync(new URL(file, source), "utf8").matchAll(/^ +pub (?:const )?fn (\w+)/gm),
    ].map(([, name]) => name),
  );
  assert.ok(names.length > 60, "the sources were read");

  return [...new Set(names)];
}

const declarations = read("../index.d.ts");

/** The declared names with their kinds. */
const declared = [
  ...declarations.matchAll(/^export (?:declare )?(function|class|type|interface) (\w+)/gm),
].map(([, kind, name]) => ({ kind, name }));

/** Fails unless `known` has exactly the names in `names`. */
function assertSame(names, known) {
  assert.deepEqual(names.filter((name) => !(name in known)), []);
  assert.deepEqual(Object.keys(known).filter((name) => !names.includes(name)), []);
}

/** The methods and properties of a class of the package. */
const membersOf = (name) =>
  Object.getOwnPropertyNames(rt[name].prototype)
    .concat("decode" in rt[name] ? "decode" : [])
    .filter((member) => !["constructor", "__destroy_into_raw"].includes(member));
const classes = declared.filter(({ kind }) => kind === "class").map(({ name }) => name);

test("every public Rust item has a counterpart", () => {
  assertSame(rustItems(), items);
  const names = declared.map(({ name }) => name);
  for (const name of Object.values(items).filter((item) => !item.not)) {
    assert.ok(names.includes(name), name);
  }
});

test("every public Rust method has a counterpart", () => {
  assertSame(rustMethods(), methods);
  for (const name of Object.values(methods).filter((method) => !method.not)) {
    assert.match(declarations, new RegExp(`\\b${name}\\b\\??[(:<]`), name);
  }
});

test("every error has its code", () => {
  const [, body] = read("../../src/error.rs").match(/^pub enum Error \{([^]*?)^\}/m);
  const variants = [...body.matchAll(/^ {4}([A-Z]\w+)/gm)].map(
    ([, name]) => name[0].toLowerCase() + name.slice(1),
  );
  const [, union] = declarations.match(/^export type ErrorCode =([^;]*);/m);
  const codes = [...union.matchAll(/"(\w+)"/g)].map(([, code]) => code);
  assert.ok(variants.length > 20, "the sources were read");
  assert.deepEqual([...codes, ...impossible].sort(), variants.sort());
});

test("the declarations match the exports", () => {
  const values = declared.filter(({ kind }) => ["function", "class"].includes(kind));
  assert.deepEqual(values.map(({ name }) => name).sort(), Object.keys(rt).sort());
});

test("the members of every class are declared", () => {
  assert.ok(classes.length === 6, "the declarations were read");
  for (const name of classes) {
    const from = declarations.search(new RegExp(`^export class ${name}\\b`, "m"));
    const body = declarations.slice(from, declarations.indexOf("\n}\n", from));
    for (const member of membersOf(name)) {
      const declaration = new RegExp(`^  (static |readonly )?${member}[(:<]`, "m");
      assert.match(body, declaration, `${name}.${member}`);
    }
  }
});

test("the package exports every function of the module", () => {
  const glue = read("../pkg/resource_timeline_wasm.js");
  const names = [...glue.matchAll(/^export (?:function|class) (\w+)/gm)].map(([, name]) => name);
  assert.ok(names.length > 7, "the glue code was read");
  assert.deepEqual(
    names.filter((name) => !["initSync", "start"].includes(name) && !(name in rt)),
    [],
  );
});

test("every export and member has a golden case", () => {
  const cases = JSON.parse(read("../target/golden.json"));
  const called = new Set(
    cases.flatMap(({ name, calls = [] }) => [
      name,
      ...calls.map(([member]) => `${name}.${member}`),
    ]),
  );
  const expected = Object.keys(rt).concat(
    classes.flatMap((name) => membersOf(name).map((member) => `${name}.${member}`)),
  );
  // The timelines of a cloned plan are compared in the other tests.
  const elsewhere = (name) => name.endsWith(".free") || name === "Plan.clone";
  assert.deepEqual(expected.filter((name) => !called.has(name) && !elsewhere(name)), []);
});
