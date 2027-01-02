// The module is part of the JavaScript and loads without `await`. With a separate file,
// every bundler and server would need to know about it, and a worker that imports the
// package would lose the messages that arrive while it loads.
import { initSync } from "./pkg/resource_timeline_wasm.js";
import module from "./pkg/module.js";

initSync({ module: Uint8Array.from(atob(module), (byte) => byte.charCodeAt(0)) });

export {
  Envelope,
  LevelProfile,
  Plan,
  StateEnvelope,
  StateTimeline,
  Timeline,
  crc32,
  splitShares,
} from "./pkg/resource_timeline_wasm.js";

export const occupy = (zone, start, end) => ({
  timeline: zone,
  type: "claim",
  start,
  end,
  amount: 1,
});
