// Prepares pkg/ for index.js, after wasm-pack: writes the WebAssembly module as base64 to
// pkg/module.js, and removes the reference to the separate file from the glue code, which
// bundlers would otherwise follow.
import { readFileSync, writeFileSync } from "node:fs";

const pkg = new URL("../pkg/", import.meta.url);
const module = readFileSync(new URL("resource_timeline_wasm_bg.wasm", pkg)).toString("base64");
writeFileSync(new URL("module.js", pkg), `export default "${module}";\n`);

const glue = new URL("resource_timeline_wasm.js", pkg);
const reference = "new URL('resource_timeline_wasm_bg.wasm', import.meta.url)";
const parts = readFileSync(glue, "utf8").split(reference);
if (parts.length !== 2) {
  throw new Error(`expected one ${reference} in the glue code, found ${parts.length - 1}`);
}

writeFileSync(glue, parts.join("undefined"));
