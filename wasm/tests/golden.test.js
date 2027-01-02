// The package must return exactly what the Rust crate returns natively.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import * as rt from "@sunsided/resource-timeline";

/** Puts the objects in the places where the cases describe one. */
const revive = (_key, value) => {
  const [name, content] = Object.entries(value ?? {})[0] ?? [];
  if (name === "$bytes") {
    return new Uint8Array(content);
  }

  return name === "$Timeline" || name === "$StateTimeline" ? new rt[name.slice(1)](content) : value;
};
const cases = JSON.parse(readFileSync(new URL("../target/golden.json", import.meta.url)), revive);

/** The plain data of `value`. Binary data stays. */
const plain = (value) =>
  value instanceof Uint8Array ? value : JSON.parse(JSON.stringify(value ?? null));

/** Compares the result of `call`, or the code of its error. */
function check(call, expected, message) {
  if (expected?.$error) {
    assert.throws(call, { name: "RangeError", code: expected.$error }, message);
  } else {
    assert.deepEqual(plain(call()), expected, message);
  }
}

for (const [index, { name, arguments: args, expected, calls }] of cases.entries()) {
  test(`${index}: ${name}`, () => {
    const [item, method] = name.split(".");
    if (!calls) {
      const isClass = /^[A-Z]\w+$/.test(name);
      const call = () =>
        isClass ? new rt[name](...args) : method ? rt[item][method](...args) : rt[item](...args);
      check(call, expected);
      return;
    }

    const object = new rt[name](...args);
    for (const [step, [member, memberArgs, value]] of calls.entries()) {
      const call = () =>
        typeof object[member] === "function" ? object[member](...memberArgs) : object[member];
      check(call, value, `call ${step}: ${member}`);
    }
    object.free();
  });
}
