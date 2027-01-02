// Packs the built package as target/npm/*.tgz with the version given as the argument.
// package.json in the repository stays at 0.0.0, since the release tag decides the version.
import { execFileSync } from "node:child_process";
import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const out = `${root}target/npm`;
const manifest = JSON.parse(readFileSync(`${root}package.json`, "utf8"));

rmSync(out, { recursive: true, force: true });
mkdirSync(`${out}/package`, { recursive: true });
// A listed file that was not built fails here; `npm pack` would leave it out silently.
for (const file of [...manifest.files, "README.md"]) {
  cpSync(`${root}${file}`, `${out}/package/${file}`);
}

manifest.version = process.argv[2];
writeFileSync(`${out}/package/package.json`, `${JSON.stringify(manifest, null, 2)}\n`);
execFileSync("npm", ["pack", "./package"], { cwd: out, stdio: "inherit" });
