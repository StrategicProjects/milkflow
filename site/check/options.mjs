// Every option of the core must be in the reference page, in every
// language of the site. Reads the fields of `Options` (pipeline.rs), `Style` (svg.rs),
// the JSON fields of `SchematicOptions` (schematize.rs, those without
// `#[serde(skip)]`), the kinds and parameters of `Filter` (filter.rs), the
// fields of `Outputs` (pipeline.rs), the interfaces `Options`, `Style` and
// `SchematicOptions` of the TypeScript types (milkflow.d.ts) and the flags
// the command line parses (milk-cli/src/main.rs). Fails when one of them is
// not written as code (`<code>name</code>`, or `<code>--flag…</code>`) in
// DIST/LANG/reference.html, for each LANG of site/src/util.mjs (pt, en, es, fr).
//
//   node site/check/options.mjs DIST
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { LANGS } from "../src/util.mjs";

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, "..", "..");
const dist = path.resolve(process.argv[2] || path.join(here, "..", "dist"));
const read = (p) => fs.readFileSync(path.join(root, p), "utf8");

/** The body of `pub struct NAME { … }` or `pub enum NAME { … }` (to the first line that is `}`). */
function block(src, head, file) {
  const at = src.search(new RegExp(`^pub (struct|enum) ${head}\\b`, "m"));
  if (at < 0) throw new Error(`${file}: no ${head}`);
  const end = src.indexOf("\n}", at);
  return src.slice(src.indexOf("{", at) + 1, end);
}

/** Public fields of a Rust struct, without those under #[serde(skip)]. */
function rustFields(file, name) {
  const body = block(read(file), name, file);
  const out = [];
  let skip = false;
  for (const line of body.split("\n")) {
    const l = line.trim();
    if (/^#\[serde\(skip\)\]/.test(l)) skip = true;
    const m = l.match(/^pub ([a-z_][a-z0-9_]*)\s*:/);
    if (m) {
      if (!skip) out.push(m[1]);
      skip = false;
    }
  }
  if (!out.length) throw new Error(`${file}: ${name} has no fields`);
  return out;
}

/** Fields of a TypeScript interface. */
function tsFields(src, name) {
  const at = src.search(new RegExp(`^export interface ${name}\\s*\\{`, "m"));
  if (at < 0) throw new Error(`milkflow.d.ts: no interface ${name}`);
  const body = src.slice(src.indexOf("{", at) + 1, src.indexOf("\n}", at));
  return [...body.matchAll(/^\s{2}([a-z_][a-z0-9_]*)\??\s*:/gm)].map((m) => m[1]);
}

const want = new Map(); // what → where it comes from
const add = (names, from) => names.forEach((n) => want.set(n, want.has(n) ? want.get(n) : from));

add(rustFields("crates/milk/src/pipeline.rs", "Options"), "Options");
add(rustFields("crates/milk/src/pipeline.rs", "Outputs"), "Outputs");
add(rustFields("crates/milk/src/svg.rs", "Style"), "Style");
add(rustFields("crates/milk/src/schematize.rs", "SchematicOptions"), "SchematicOptions");

// Filter: the kinds (snake_case of the variants) and their parameters.
const filter = block(read("crates/milk/src/filter.rs"), "Filter", "filter.rs");
const snake = (s) => s.replace(/([a-z])([A-Z])/g, "$1_$2").toLowerCase();
const kinds = [...filter.matchAll(/^\s{4}([A-Z][A-Za-z]*)\s*\{/gm)].map((m) => snake(m[1]));
if (kinds.length < 6) throw new Error(`filter.rs: only ${kinds.length} kinds of Filter found`);
add(kinds.map((k) => `"${k}"`), "Filter kind");
add([...filter.matchAll(/^\s+([a-z_]+)\s*:/gm)].map((m) => m[1]), "Filter parameter");

const dts = read("crates/milk-wasm/js/milkflow.d.ts");
for (const i of ["Options", "Style", "SchematicOptions"]) add(tsFields(dts, i), `milkflow.d.ts ${i}`);

const cli = read("crates/milk-cli/src/main.rs");
const flags = [...new Set([...cli.matchAll(/"(--[a-z][a-z-]*)"/g)].map((m) => m[1]))];
if (flags.length < 20) throw new Error(`main.rs: only ${flags.length} flags found`);

let bad = 0;
if (LANGS.length < 4) throw new Error(`only ${LANGS.length} languages`);
for (const lang of LANGS) {
  const file = path.join(dist, lang, "reference.html");
  const html = fs.readFileSync(file, "utf8");
  // Every <code>…</code> of the page, and the names inside them.
  const codes = [...html.matchAll(/<code>([\s\S]*?)<\/code>/g)].map((m) => m[1].replace(/&quot;/g, '"').trim());
  const codeSet = new Set(codes);
  for (const [name, from] of want) {
    if (!codeSet.has(name)) {
      console.error(`options: ${from} \`${name}\` is not in ${lang}/reference.html`);
      bad++;
    }
  }
  for (const f of flags) {
    if (!codes.some((c) => c === f || c.startsWith(f + " ") || c.startsWith(f + " ") || c.split(/,\s*/).some((p) => p === f || p.startsWith(f + " ")))) {
      console.error(`options: the flag ${f} of the command line is not in ${lang}/reference.html`);
      bad++;
    }
  }
}
if (bad) {
  console.error(`options: ${bad} missing from the reference`);
  process.exit(1);
}
console.log(`options: ${want.size} fields and kinds and ${flags.length} command-line flags, all in the reference (${LANGS.join(", ")})`);
