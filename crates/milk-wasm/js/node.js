// Entry point for Node (the `node` export condition). The WebAssembly file
// is read and instantiated synchronously when the module is imported, so
// the functions can be called right away; `init()` exists for code shared
// with the browser and resolves at once.

import { readFileSync } from "node:fs";
import { initSync } from "./wasm/milkflow.js";
import { markReady } from "./core.js";

export { flowmap, flowmapJson, version } from "./core.js";

initSync({ module: readFileSync(new URL("./wasm/milkflow_bg.wasm", import.meta.url)) });
markReady();

/** Already loaded in Node: resolves at once. */
export function init() {
  return Promise.resolve();
}
