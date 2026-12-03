// The API shared by the two entry points (`index.js` for browsers and
// bundlers, `node.js` for Node). The entry point loads the WebAssembly
// module and then calls `markReady()`.

import { flowmapJson as rawFlowmapJson, version as rawVersion } from "./wasm/milkflow.js";

let ready = false;

/** @internal Called by the entry point once the module is instantiated. */
export function markReady() {
  ready = true;
}

function check() {
  if (!ready) {
    throw new Error("milkflow: the WebAssembly module is not loaded yet; `await init()` first");
  }
}

/**
 * The raw entry point: input and options as JSON text, the outputs as JSON
 * text (`{spec, svg, schematic_spec, schematic_svg, schematic_error}`, plus
 * `tikz` and `schematic_tikz` with `options.tikz`, `geojson` and
 * `schematic_geojson` with `options.geojson`, `html` with
 * `options.html`), with
 * the very bytes of the native library.
 */
export function flowmapJson(inputJson, optionsJson = "") {
  check();
  if (typeof inputJson !== "string" || typeof optionsJson !== "string") {
    throw new TypeError("milkflow: flowmapJson takes two strings (JSON text)");
  }
  return rawFlowmapJson(inputJson, optionsJson);
}

function toJson(what, value) {
  let text;
  try {
    text = JSON.stringify(value, (key, v) => {
      if (typeof v === "number" && !Number.isFinite(v)) {
        throw new RangeError(`${what}: \`${key}\` is ${v}; numbers must be finite`);
      }
      if (typeof v === "bigint") return Number(v);
      return v;
    });
  } catch (e) {
    if (e instanceof RangeError) throw new Error(`milkflow: ${e.message}`);
    throw e;
  }
  return text;
}

/**
 * Simplify and draw a flow map.
 *
 * @param {import("./milkflow").Input} input
 * @param {import("./milkflow").Options} [options]
 * @returns {import("./milkflow").FlowMap}
 */
export function flowmap(input, options = {}) {
  check();
  if (input === null || typeof input !== "object" || Array.isArray(input)) {
    throw new TypeError("milkflow: `input` must be an object with `nodes` and `flows`");
  }
  if (options === null || options === undefined) options = {};
  if (typeof options !== "object" || Array.isArray(options)) {
    throw new TypeError("milkflow: `options` must be an object");
  }
  const out = JSON.parse(rawFlowmapJson(toJson("input", input), toJson("options", options)));
  return {
    spec: out.spec,
    svg: out.svg,
    schematicSpec: out.schematic_spec,
    schematicSvg: out.schematic_svg,
    schematicError: out.schematic_error,
    tikz: out.tikz ?? null,
    schematicTikz: out.schematic_tikz ?? null,
    geojson: out.geojson ?? null,
    schematicGeojson: out.schematic_geojson ?? null,
    html: out.html ?? null,
  };
}

/** The version of the package. */
export function version() {
  check();
  return rawVersion();
}
