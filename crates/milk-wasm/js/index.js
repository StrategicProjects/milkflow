// Entry point for browsers and bundlers (the `default` export condition).
//
// The WebAssembly file is located with `new URL("milkflow_bg.wasm",
// import.meta.url)` inside the generated glue, a pattern that Vite,
// webpack 5, Parcel and Rollup (with its URL plugin) resolve and copy by
// themselves, and that plain browsers fetch next to the script. It is
// fetched and compiled asynchronously, so `await init()` once before the
// first call. To load it from somewhere else, pass a URL, a `Response`,
// bytes or a compiled `WebAssembly.Module` to `init`.

import initWasm from "./wasm/milkflow.js";
import { markReady } from "./core.js";

export { flowmap, flowmapJson, version } from "./core.js";

let loading = null;

/**
 * Load the WebAssembly module. Idempotent: later calls return the same
 * promise.
 *
 * @param {RequestInfo | URL | Response | BufferSource | WebAssembly.Module} [source]
 */
export function init(source) {
  if (loading === null) {
    const arg = source === undefined ? undefined : { module_or_path: source };
    loading = initWasm(arg).then(
      () => markReady(),
      (e) => {
        loading = null;
        throw e;
      },
    );
  }
  return loading;
}
