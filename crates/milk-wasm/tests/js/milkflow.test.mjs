// Tests of the packed npm package, run with `node --test` (see run.sh).
//
// The reproducibility test feeds the cases of crates/milk/tests/bindings/
// (input and options, as text) to the WebAssembly build and requires the
// very bytes the native library wrote in NAME.out.json.

import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { flowmap, flowmapJson, init, version } from "milkflow";
import { FULL_INPUT, FULL_OPTIONS, FULL_SCHEMATIC, FULL_STYLE } from "./full.ts";

const casesDir = new URL("../../../milk/tests/bindings/", import.meta.url);
const read = (name) => readFileSync(new URL(name, casesDir), "utf8");
const cases = readdirSync(casesDir)
  .filter((f) => f.endsWith(".input.json"))
  .map((f) => f.slice(0, -".input.json".length))
  .sort();

const TRIANGLE = JSON.parse(read("triangulo.input.json"));

test("there are reference cases", () => {
  assert.ok(cases.length >= 5, `cases in ${casesDir}`);
});

test("init resolves in Node and version is the package's", async () => {
  await init();
  const pkg = createRequire(import.meta.url)("milkflow/package.json");
  assert.equal(version(), pkg.version);
  assert.equal(version(), "0.1.0");
});

test("happy path: a spec and an SVG", () => {
  const r = flowmap(TRIANGLE);
  assert.deepEqual(Object.keys(r).sort(), ["html", "schematicError", "schematicSpec", "schematicSvg", "schematicTikz", "spec", "svg", "tikz"]);
  assert.match(r.svg, /^(<\?xml[^>]*>\s*)?<svg/);
  assert.ok(r.svg.trimEnd().endsWith("</svg>"));
  assert.equal(r.spec.meta.accounting.total, 120 + 80 + 15 + 40 + 7.5 + 9);
  assert.equal(r.spec.nodes.length, 4);
  assert.ok(r.spec.segments.length >= 3);
  assert.equal(r.schematicSpec, null);
  assert.equal(r.schematicSvg, null);
  assert.equal(r.schematicError, null);
  // The accounting closes.
  const a = r.spec.meta.accounting;
  assert.ok(Math.abs(a.total - (a.routed + a.internal + a.filtered + a.unroutable)) < 1e-9);
});

test("options change the result and are recorded", () => {
  const r = flowmap(TRIANGLE, { k: 1, mu: 0.5, represent: "design", style: { title: "Um título & <outro>", accent: "#123456" } });
  assert.equal(r.spec.meta.params.k, 1);
  assert.equal(r.spec.meta.params.mu, 0.5);
  assert.equal(r.spec.meta.params.represent, "design");
  assert.ok(r.svg.includes("Um título &amp; &lt;outro&gt;"));
  assert.ok(r.svg.includes("#123456"));
  assert.notEqual(r.svg, flowmap(TRIANGLE).svg);
  // undefined and null options mean the defaults.
  assert.equal(flowmap(TRIANGLE, undefined).svg, flowmap(TRIANGLE, {}).svg);
  assert.equal(flowmap(TRIANGLE, null).svg, flowmap(TRIANGLE).svg);
  assert.equal(flowmap(TRIANGLE, { max_stretch: undefined }).svg, flowmap(TRIANGLE).svg);
});

test("schematic layout", () => {
  const r = flowmap(JSON.parse(read("esquematico.input.json")), { schematic: true, k: 0 });
  assert.ok((r.schematicSvg === null) !== (r.schematicError === null));
  assert.ok(r.schematicSpec !== null && r.schematicSpec.meta.params.schematic.method.length > 0);
});

test("errors are Error exceptions with the library's message", () => {
  const throwsWith = (fn, re) =>
    assert.throws(fn, (e) => {
      assert.ok(e instanceof Error, `not an Error: ${e}`);
      assert.match(e.message, re);
      return true;
    });
  throwsWith(() => flowmap(TRIANGLE, { mu: -1 }), /^option `mu` must be finite and not negative$/);
  throwsWith(() => flowmap(TRIANGLE, { max_stretch: 0 }), /^option `max_stretch` must be finite and positive$/);
  throwsWith(() => flowmap(TRIANGLE, { unknown: 1 }), /^options: unknown field `unknown`/);
  throwsWith(() => flowmap(TRIANGLE, { style: { colour: "red" } }), /unknown field `colour`/);
  throwsWith(() => flowmap(TRIANGLE, { skeleton: "input" }), /the input has no skeleton/);
  throwsWith(() => flowmap({ nodes: TRIANGLE.nodes, flows: [{ origin: "a", destination: "zz", value: 1 }] }), /zz/);
  throwsWith(() => flowmap({ nodes: [] }), /^input: missing field `flows`/);
  throwsWith(() => flowmap({ ...TRIANGLE, nodes: [{ id: "a", x: NaN, y: 0 }] }), /`x` is NaN; numbers must be finite/);
  throwsWith(() => flowmapJson("{", ""), /^input: /);
  assert.throws(() => flowmap("nodes"), TypeError);
  assert.throws(() => flowmap(TRIANGLE, [1]), TypeError);
  assert.throws(() => flowmapJson({}), TypeError);
  // The module survives errors.
  assert.ok(flowmap(TRIANGLE).svg.length > 0);
});

test("deterministic: the same call gives the same result", () => {
  const input = JSON.parse(read("aleatorio.input.json"));
  const options = JSON.parse(read("aleatorio.options.json"));
  const a = flowmap(input, options);
  const b = flowmap(input, options);
  assert.equal(a.svg, b.svg);
  assert.equal(JSON.stringify(a), JSON.stringify(b));
  assert.equal(flowmapJson(read("grupos.input.json"), read("grupos.options.json")), flowmapJson(read("grupos.input.json"), read("grupos.options.json")));
});

for (const name of cases) {
  test(`native = WASM, byte for byte: ${name}`, () => {
    const native = read(`${name}.out.json`);
    const wasm = flowmapJson(read(`${name}.input.json`), read(`${name}.options.json`));
    if (wasm !== native) {
      let i = 0;
      while (i < wasm.length && wasm[i] === native[i]) i++;
      assert.fail(`${name}: differs at byte ${i}: native …${native.slice(i - 40, i + 40)}… wasm …${wasm.slice(i - 40, i + 40)}…`);
    }
    // The same spec and SVG through the idiomatic API (objects in, objects out).
    const ref = JSON.parse(native);
    const r = flowmap(JSON.parse(read(`${name}.input.json`)), JSON.parse(read(`${name}.options.json`)));
    assert.equal(r.svg, ref.svg);
    assert.equal(JSON.stringify(r.spec), JSON.stringify(ref.spec));
    assert.equal(r.schematicSvg, ref.schematic_svg);
    assert.equal(JSON.stringify(r.schematicSpec), JSON.stringify(ref.schematic_spec));
    assert.equal(r.schematicError, ref.schematic_error);
  });
}

// The reproducibility matrix (crates/milk/tests/reproducibility.rs): the
// SHA-256 of the outputs of every case, written natively, checked here on
// the WebAssembly build. `spec` and `schematic_spec` are the slices of the
// raw output, as the native test cuts them.
test("reproducibility matrix: the native checksums hold in WASM", () => {
  const sha = (text) => createHash("sha256").update(text, "utf8").digest("hex");
  const between = (s, start, end) => {
    const i = s.indexOf(start) + start.length;
    return s.slice(i, s.indexOf(end, i));
  };
  const lines = [];
  for (const name of cases) {
    const out = flowmapJson(read(`${name}.input.json`), read(`${name}.options.json`));
    const v = JSON.parse(out);
    lines.push(`${sha(out)}  ${name}.out`);
    lines.push(`${sha(between(out, '{"spec":', ',"svg":'))}  ${name}.spec`);
    lines.push(`${sha(v.svg)}  ${name}.svg`);
    lines.push(`${sha(between(out, ',"schematic_spec":', ',"schematic_svg":'))}  ${name}.schematic_spec`);
    if (typeof v.schematic_svg === "string") lines.push(`${sha(v.schematic_svg)}  ${name}.schematic_svg`);
  }
  const want = read("checksums.sha256").split("\n").map((l) => l.trim()).filter((l) => l.length > 0);
  assert.deepEqual(lines, want);
});

// ---------------------------------------------------------------------------
// The hand-written declarations against reality
// ---------------------------------------------------------------------------

const pkgJson = createRequire(import.meta.url).resolve("milkflow/package.json");
const dts = readFileSync(new URL("milkflow.d.ts", `file://${pkgJson}`), "utf8");

/** interface name -> {key -> optional?} */
function interfaces(text) {
  const out = {};
  for (const m of text.matchAll(/export interface (\w+) \{([\s\S]*?)\n\}/g)) {
    const keys = {};
    const body = m[2].replace(/\/\*[\s\S]*?\*\//g, "").replace(/\/\/.*$/gm, "");
    for (const k of body.matchAll(/^\s*(\w+)(\??):/gm)) keys[k[1]] = k[2] === "?";
    out[m[1]] = keys;
  }
  return out;
}
const decl = interfaces(dts);

// Where each nested object of a FlowSpec is declared.
const CHILD = {
  FlowSpec: { meta: "Meta", nodes: "SpecNode", segments: "SpecSegment", legend: "Legend" },
  Meta: { params: "Params", accounting: "Accounting", metrics: "Metrics" },
  Params: { schematic: "SchematicParams" },
  SchematicParams: { weights: "SchematicWeights" },
  Legend: { width_classes: "WidthClass", categories: "LegendCategory" },
  SpecSegment: { lines: "SpecLine" },
};

function checkAgainst(iface, value, path, seen) {
  const keys = decl[iface];
  assert.ok(keys, `interface ${iface} is not declared`);
  seen.add(iface);
  for (const k of Object.keys(value)) {
    assert.ok(k in keys, `${path}.${k} is in the real output but not in interface ${iface}`);
  }
  for (const [k, optional] of Object.entries(keys)) {
    if (!optional) assert.ok(k in value, `${iface}.${k} is declared but missing from ${path}`);
  }
  for (const [k, child] of Object.entries(CHILD[iface] ?? {})) {
    if (value[k] === undefined) continue;
    if (Array.isArray(value[k])) value[k].forEach((item, i) => checkAgainst(child, item, `${path}.${k}[${i}]`, seen));
    else checkAgainst(child, value[k], `${path}.${k}`, seen);
  }
}

test("FlowSpec declarations match real outputs (every key, both ways)", () => {
  const seen = new Set();
  let schematic = 0;
  for (const name of cases) {
    const out = JSON.parse(read(`${name}.out.json`));
    checkAgainst("FlowSpec", out.spec, `${name}.spec`, seen);
    if (out.schematic_spec) {
      checkAgainst("FlowSpec", out.schematic_spec, `${name}.schematic_spec`, seen);
      schematic++;
    }
  }
  assert.ok(schematic > 0, "no case exercises the schematic spec");
  for (const iface of ["FlowSpec", "Meta", "Params", "SchematicParams", "SchematicWeights", "Accounting", "Metrics", "SpecNode", "SpecSegment", "Legend", "WidthClass", "SpecLine", "LegendCategory"]) {
    assert.ok(seen.has(iface), `${iface} was never checked`);
  }
  // The result object.
  assert.deepEqual(Object.keys(decl.FlowMap).sort(), Object.keys(flowmap(TRIANGLE)).sort());
});

test("Options, Style and Input declarations: the core accepts every declared field", () => {
  assert.deepEqual(Object.keys(FULL_OPTIONS).sort(), Object.keys(decl.Options).sort());
  assert.deepEqual(Object.keys(FULL_STYLE).sort(), Object.keys(decl.Style).sort());
  assert.deepEqual(Object.keys(FULL_INPUT).sort(), Object.keys(decl.Input).sort());
  assert.deepEqual(Object.keys(FULL_INPUT.nodes[0]).sort(), Object.keys(decl.InputNode).sort());
  assert.deepEqual(Object.keys(FULL_INPUT.flows[0]).sort(), Object.keys(decl.InputFlow).sort());
  // Unknown option or style fields are refused by the core, so this run
  // proves that each declared one exists there.
  const r = flowmap(FULL_INPUT, FULL_OPTIONS);
  assert.equal(r.spec.meta.params.skeleton, "input");
  assert.equal(r.spec.crs, "EPSG:31985");
  assert.ok(r.svg.includes("Every option"));
  assert.ok((r.schematicSvg === null) !== (r.schematicError === null));
  assert.ok(r.tikz.includes("\\begin{tikzpicture}"));
  assert.equal(r.schematicTikz === null, r.schematicSvg === null);
  assert.deepEqual(r.spec.meta.params.filter, { kind: "top_k", k: 2 });
  assert.ok(r.html.startsWith("<!DOCTYPE html>"));
});

test("filters, schematic options and the page", () => {
  assert.deepEqual(Object.keys(FULL_SCHEMATIC).sort(), Object.keys(decl.SchematicOptions).sort());
  const plain = flowmap(TRIANGLE);
  assert.equal(plain.html, null);
  assert.equal(plain.spec.meta.params.filter, undefined);
  // `k` alone and the default top_k filter draw the same.
  assert.equal(flowmap(TRIANGLE, { k: 3 }).svg, plain.svg);
  assert.equal(flowmap(TRIANGLE, { filter: { kind: "top_k" } }).svg, plain.svg);
  for (const filter of [{ kind: "dominant" }, { kind: "disparity", alpha: 0.5 }, { kind: "largest", n: 2 }, { kind: "share", share: 0.8 }, { kind: "threshold", min: 10 }]) {
    const r = flowmap(TRIANGLE, { filter, represent: "design" });
    assert.equal(r.spec.meta.params.filter.kind, filter.kind);
    const a = r.spec.meta.accounting;
    assert.ok(Math.abs(a.total - (a.routed + a.internal + a.filtered + a.unroutable)) < 1e-9);
  }
  assert.throws(() => flowmap(TRIANGLE, { filter: { kind: "share", share: 2 } }), /share/);
  assert.throws(() => flowmap(TRIANGLE, { filter: { kind: "dominant" }, k: 5 }), /top_k/);
  assert.throws(() => flowmap(TRIANGLE, { schematic_options: { max_side: 3 } }), /unknown field/);
  assert.throws(() => flowmap(TRIANGLE, { schematic_options: { sector_slack: 7 } }), /sector_slack/);
  const page = flowmap(TRIANGLE, { html: true });
  assert.ok(page.html.includes("</html>"));
  assert.equal(JSON.parse(flowmapJson(JSON.stringify(TRIANGLE), "{}")).html, undefined);
});
