// Tests of the packed npm package, run with `node --test` (see run.sh).
//
// The reproducibility test feeds the cases of crates/milk/tests/bindings/
// (input and options, as text) to the WebAssembly build and requires the
// very bytes the native library wrote in NAME.out.json.

import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync, readdirSync } from "node:fs";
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
  assert.deepEqual(Object.keys(r).sort(), ["geojson", "html", "schematicError", "schematicGeojson", "schematicSpec", "schematicSvg", "schematicTikz", "spec", "svg", "tikz"]);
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

test("automatic aggregation: fewer places, the volume kept, nothing new when nothing merges", () => {
  const plain = flowmap(TRIANGLE);
  const r = flowmap(TRIANGLE, { aggregate: { to: 2, keep: ["a"] } });
  assert.equal(r.spec.nodes.length, 2);
  assert.ok(r.spec.nodes.some((n) => n.id === "a"));
  assert.equal(r.spec.meta.accounting.total, plain.spec.meta.accounting.total);
  assert.deepEqual(r.spec.meta.params.aggregate, { to: 2, keep: ["a"], method: "ward" });
  const g = flowmap(TRIANGLE, { aggregate: { to: 2, method: "gravity" } });
  assert.equal(g.spec.meta.params.aggregate.method, "gravity");
  const members = Object.values(r.spec.meta.aggregation.members).flat().sort();
  assert.ok(members.length >= 2 && members.every((id) => TRIANGLE.nodes.some((n) => n.id === id)));
  // `to` at least the number of places: the bytes of the run without it.
  assert.equal(flowmapJson(JSON.stringify(TRIANGLE), JSON.stringify({ aggregate: { to: 4 } })), flowmapJson(JSON.stringify(TRIANGLE), "{}"));
  assert.throws(() => flowmap(TRIANGLE, { aggregate: { to: 2 }, group: true }), /cannot be combined/);
  assert.throws(() => flowmap(TRIANGLE, { aggregate: { to: 2, keep: ["zz"] } }), /unknown node `zz`/);
  assert.throws(() => flowmap(TRIANGLE, { aggregate: { to: 0 } }), /at least 1/);
  assert.throws(() => flowmap(TRIANGLE, { aggregate: { to: 2, method: "nearest" } }), /nearest/);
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

// The GeoJSON reproducibility cases (crates/milk/tests/geojson/, opt-in):
// the SHA-256 of `geojson` and `schematic_geojson` of every case, written
// natively, checked here on the WebAssembly build.
const geojsonDir = new URL("../../../milk/tests/geojson/", import.meta.url);

test("GeoJSON reproducibility: the native checksums hold in WASM", { skip: !existsSync(geojsonDir) && "no crates/milk/tests/geojson/" }, () => {
  const readG = (name) => readFileSync(new URL(name, geojsonDir), "utf8");
  const sha = (text) => createHash("sha256").update(text, "utf8").digest("hex");
  const names = readdirSync(geojsonDir)
    .filter((f) => f.endsWith(".input.json"))
    .map((f) => f.slice(0, -".input.json".length))
    .sort();
  assert.ok(names.length > 0, `cases in ${geojsonDir}`);
  const lines = [];
  for (const name of names) {
    const v = JSON.parse(flowmapJson(readG(`${name}.input.json`), readG(`${name}.options.json`)));
    assert.equal(typeof v.geojson, "string", `${name}: no geojson (options without "geojson": true?)`);
    lines.push(`${sha(v.geojson)}  ${name}.geojson`);
    if (typeof v.schematic_geojson === "string") lines.push(`${sha(v.schematic_geojson)}  ${name}.schematic_geojson`);
  }
  const want = readG("checksums.sha256").split("\n").map((l) => l.trim()).filter((l) => l.length > 0);
  assert.deepEqual(lines, want);
});

test("GeoJSON: absent by default, a FeatureCollection in paint order on request", () => {
  const plain = flowmap(TRIANGLE);
  assert.equal(plain.geojson, null);
  assert.equal(plain.schematicGeojson, null);
  const raw = JSON.parse(flowmapJson(JSON.stringify(TRIANGLE), "{}"));
  assert.equal(raw.geojson, undefined);
  assert.equal(raw.schematic_geojson, undefined);
  for (const options of [{ geojson: true }, { geojson: true, schematic: true }]) {
    const r = flowmap(TRIANGLE, options);
    const native = JSON.parse(flowmapJson(JSON.stringify(TRIANGLE), JSON.stringify(options)));
    assert.equal(r.geojson, native.geojson);
    assert.equal(r.schematicGeojson, native.schematic_geojson ?? null);
    assert.equal(r.schematicGeojson === null, r.schematicSvg === null);
    for (const text of [r.geojson, r.schematicGeojson]) {
      if (text === null) continue;
      const g = JSON.parse(text);
      assert.equal(g.type, "FeatureCollection");
      assert.equal(g.milkflow_scene, 1);
      assert.ok(g.features.length > 0);
      g.features.forEach((f, i) => {
        assert.equal(f.type, "Feature");
        assert.equal(f.properties.order, i);
      });
    }
    // The rest of the result is the same with or without the option.
    const base = flowmap(TRIANGLE, { ...options, geojson: false });
    assert.equal(r.svg, base.svg);
    assert.equal(base.geojson, null);
  }
  assert.notEqual(flowmap(TRIANGLE, { schematic: true }).schematicSvg, null);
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
  Meta: { params: "Params", accounting: "Accounting", metrics: "Metrics", aggregation: "Aggregation" },
  Params: { schematic: "SchematicParams", aggregate: "Aggregate" },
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
  for (const iface of ["FlowSpec", "Meta", "Params", "SchematicParams", "SchematicWeights", "Accounting", "Metrics", "SpecNode", "SpecSegment", "Legend", "WidthClass", "SpecLine", "LegendCategory", "Aggregation", "Aggregate"]) {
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
  assert.equal(JSON.parse(r.geojson).type, "FeatureCollection");
  assert.equal(r.schematicGeojson === null, r.schematicSvg === null);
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
