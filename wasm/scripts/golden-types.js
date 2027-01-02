// Writes target/golden.ts from target/golden.json: every case as a typed call and a typed
// result, so that `tsc` fails when index.d.ts does not describe what the package takes and
// returns.
import { readFileSync, writeFileSync } from "node:fs";

const target = new URL("../target/", import.meta.url);
const cases = JSON.parse(readFileSync(new URL("golden.json", target)));

/** A value as code. */
const code = (value) => {
  const [name, content] = Object.entries(value ?? {})[0] ?? [];
  if (name === "$bytes") {
    return `new Uint8Array(${JSON.stringify(content)})`;
  }

  return name?.startsWith("$")
    ? `new rt.${name.slice(1)}(${JSON.stringify(content)})`
    : JSON.stringify(value);
};
const list = (values) => values.map(code).join(", ");

/** What turns the object that a call returns into the plain data of the case. */
const plain = {
  clone: ".toJSON()",
  decode: ".toJSON()",
  profile: ".toJSON()",
  state: ".toJSON()",
  states: ".map((item) => item.toJSON())",
  timeline: ".toJSON()",
  timelines: ".map((item) => item.toJSON())",
};
const getters = new Set(["start", "initial", "min", "max", "budget", "kind"]);

/** Code that takes the value of `call`, and that assigns `value` to its type. */
const typed = (call, value) =>
  value === null || value.$error
    ? `${call};`
    : `{ let result = ${call}; result = ${code(value)}; }`;

const lines = cases.map(({ name, arguments: args, expected, calls }) => {
  if (!calls) {
    const isClass = /^[A-Z]\w+$/.test(name);
    const call = `${isClass ? "new " : ""}rt.${name}(${list(args)})`;
    return typed(call + (name.endsWith(".decode") ? plain.decode : ""), expected);
  }

  const steps = calls.map(([method, methodArgs, value]) =>
    getters.has(method)
      ? typed(`object.${method}`, value)
      : typed(`object.${method}(${list(methodArgs)})${plain[method] ?? ""}`, value),
  );

  return `{ const object = new rt.${name}(${list(args)}); ${steps.join(" ")} }`;
});

writeFileSync(
  new URL("golden.ts", target),
  `import * as rt from "@sunsided/resource-timeline";\n${lines.join("\n")}\n`,
);
