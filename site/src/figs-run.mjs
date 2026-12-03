// Draw every figure of the catalogue (figs.mjs) in every language with the
// WebAssembly package, and check each one against the command line: the
// options printed on the page and the command printed next to them must
// give the same bytes.
//
//   node site/src/figs-run.mjs MILKFLOW_BINARY DIST PKG_DIR
//
// Writes DIST/fig/s/ID.LANG.svg, DIST/fig/s/figs.json (the numbers the
// captions quote, the command line's summary) and DIST/fig/minimo.LANG.svg,
// the minimal example with the texts of each language but Portuguese. Also the TikZ samples of the
// reference page. Deterministic: the same inputs give the same bytes.
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { execFileSync } from "node:child_process";
import { pathToFileURL, fileURLToPath } from "node:url";
import { Worker, isMainThread, parentPort, workerData } from "node:worker_threads";
import { DATA, FIGS, optsFor, cliArgs } from "./figs.mjs";
import { LANGS } from "./util.mjs";

const [bin, distArg, pkgArg] = isMainThread ? process.argv.slice(2) : workerData.argv;
const dist = path.resolve(distArg);
const { flowmap } = await import(pathToFileURL(path.join(path.resolve(pkgArg), "node.js")).href);

const out = path.join(dist, "fig", "s");
fs.mkdirSync(out, { recursive: true });
const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "milkflow-figs-"));
const inputs = {};
const input = (key) => (inputs[key] ??= JSON.parse(fs.readFileSync(path.join(dist, "data", DATA[key]), "utf8")));

function numbers(spec) {
  const m = spec.meta.metrics;
  const a = spec.meta.accounting;
  const lines = spec.segments.reduce((s, x) => s + (x.lines ? x.lines.length : 0), 0);
  return {
    accounting: a,
    metrics: m,
    lines,
    categories: spec.legend.categories || null,
    warnings: spec.meta.warnings,
  };
}

/** Draw and check one figure in every language; its entry of figs.json. */
function draw(id) {
  const fig = FIGS[id];
  const entry = {};
  for (const lang of LANGS) {
      const opts = optsFor(fig.opts, lang);
      const res = flowmap(input(fig.data), opts);
      const svg = fig.view === "esq" ? res.schematicSvg : res.svg;
      if (!svg) throw new Error(`${id}: no ${fig.view} figure (${res.schematicError})`);
      fs.writeFileSync(path.join(out, `${id}.${lang}.svg`), svg);
      // The same figure from the command line.
      const name = `x-${id}-${lang}`;
      const args = [path.join(dist, "data", DATA[fig.data]), "--out", tmp, "--name", name, ...cliArgs(opts)];
      const summary = execFileSync(bin, args, { encoding: "utf8" })
        .split("\n")
        .filter((l) => !/^\s*tempo\s/.test(l))
        .slice(1)
        .join("\n");
      const cli = fs.readFileSync(path.join(tmp, `${name}-${fig.view === "esq" ? "esquematico" : "corredores"}.svg`), "utf8");
      if (cli !== svg) throw new Error(`${id} (${lang}): the command line and the JSON options give different figures`);
      if (lang === "pt") {
        const spec = fig.view === "esq" ? res.schematicSpec : res.spec;
        const design = summary.match(/\((\d+) de projeto\)/);
        const terminals = summary.match(/terminais\s+(\d+) lugares sem fluxo dominante: (.*)/);
        Object.assign(entry, numbers(spec), {
          design: design ? Number(design[1]) : null,
          terminals: terminals ? { count: Number(terminals[1]), names: terminals[2] } : null,
          summary,
          bytes: svg.length,
        });
        if (fig.view === "esq") entry.geo_crossings = res.spec.meta.metrics.line_crossings ?? null;
        // In the lines mode: the most loaded of the segments with the most lines.
        const cats = spec.legend.categories;
        if (cats) {
          const most = Math.max(...spec.segments.map((x) => (x.lines ? x.lines.length : 0)));
          const best = spec.segments
            .filter((x) => x.lines && x.lines.length === most)
            .sort((x, y) => y.flow_ab + y.flow_ba - (x.flow_ab + x.flow_ba) || x.id - y.id)[0];
          if (best) {
            entry.sample_segment = {
              id: best.id,
              a: spec.nodes[best.a].label,
              b: spec.nodes[best.b].label,
              flow_ab: best.flow_ab,
              flow_ba: best.flow_ba,
              class: best.class,
              lines: best.lines.map((l) => ({
                category: l.category,
                label: cats[l.category].label,
                flow_ab: l.flow_ab,
                flow_ba: l.flow_ba,
                next_a: (l.next_a || []).length,
                next_b: (l.next_b || []).length,
              })),
              json: JSON.stringify({ id: best.id, a: best.a, b: best.b, flow_ab: best.flow_ab, flow_ba: best.flow_ba, class: best.class, lines: best.lines }),
            };
          }
        }
      }
  }
  return entry;
}

if (!isMainThread) {
  try {
    const entries = workerData.ids.map((id) => [id, draw(id)]);
    parentPort.postMessage({ entries });
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
} else {
const manifest = {};
const ids = Object.keys(FIGS);
try {
  // The schematic layouts take a second or two each: share the work.
  const n = Math.max(1, Math.min(8, (os.availableParallelism ? os.availableParallelism() : os.cpus().length) - 1));
  const slices = Array.from({ length: n }, (_, i) => ids.filter((_, j) => j % n === i)).filter((x) => x.length);
  const results = await Promise.all(
    slices.map(
      (slice) =>
        new Promise((resolve, reject) => {
          const w = new Worker(fileURLToPath(import.meta.url), { workerData: { argv: [bin, distArg, pkgArg], ids: slice } });
          w.on("message", resolve);
          w.on("error", reject);
          w.on("exit", (code) => code && reject(new Error(`worker exited with ${code}`)));
        }),
    ),
  );
  const byId = new Map(results.flatMap((r) => r.entries));
  for (const id of ids) manifest[id] = byId.get(id); // catalogue order, whatever the workers' order

  // A detail of the map framed on the boundary: the same SVG, its viewBox
  // narrowed to the ends past the boundary (`exits: "fade"`, the default)
  // in the left third of the canvas (the figure's own bytes otherwise), so
  // they can be seen. The far end of each segment's last fading piece, and
  // the segment's tooltip.
  for (const lang of LANGS) {
    const file = path.join(out, `fr-boundary.${lang}.svg`);
    const src = fs.readFileSync(file, "utf8");
    const W = Number(src.match(/viewBox="0 0 ([\d.]+) /)[1]);
    const exits = [];
    for (const g of src.matchAll(/<g class="seg"[^>]*>([\s\S]*?)<\/g>/g)) {
      const ends = [...g[1].matchAll(/<path class="exit" d="([^"]*)"/g)];
      const title = g[1].match(/<title>([^<]*)<\/title>/);
      if (!ends.length || !title) continue;
      const pts = [...ends[ends.length - 1][1].matchAll(/([\d.]+) ([\d.]+)/g)];
      const [x, y] = pts[pts.length - 1].slice(1, 3).map(Number);
      if (x < W / 3) exits.push({ x, y, title: title[1].split("\n")[0].replace(/:[^:]*$/, "") });
    }
    if (!exits.length) throw new Error("fr-boundary: no end past the boundary in the left third");
    const x0 = Math.max(0, Math.min(...exits.map((e) => e.x)) - 140);
    const x1 = Math.max(...exits.map((e) => e.x)) + 200;
    const y1 = Math.max(...exits.map((e) => e.y)) + 8;
    const y0 = y1 - 230;
    const [w, h] = [x1 - x0, y1 - y0].map((v) => Math.round(v));
    const crop = src.replace(/^<svg ([^>]*?)width="[^"]*" height="[^"]*" viewBox="[^"]*"/, `<svg $1width="${w * 1.6}" height="${h * 1.6}" viewBox="${x0.toFixed(1)} ${y0.toFixed(1)} ${w} ${h}"`);
    if (crop === src) throw new Error("fr-boundary: could not narrow the viewBox");
    fs.writeFileSync(path.join(out, `fr-boundary-detail.${lang}.svg`), crop);
    if (lang === "pt") manifest._frame_detail = { exits: exits.map((e) => e.title), box: [x0, y0, w, h] };
  }

  // The minimal example of the home page, with the texts of each language.
  const minimo = {
    nodes: [
      { id: "centro", x: 0, y: 0, label: "Centro" },
      { id: "porto", x: 3200, y: -1400, label: "Porto" },
      { id: "serra", x: -3800, y: 3600, label: "Serra" },
      { id: "olaria", x: -400, y: -3900, label: "Olaria" },
    ],
    flows: [
      { origin: "serra", destination: "centro", value: 410 },
      { origin: "porto", destination: "centro", value: 260 },
      { origin: "olaria", destination: "centro", value: 180 },
      { origin: "centro", destination: "porto", value: 90 },
      { origin: "serra", destination: "porto", value: 35 },
    ],
  };
  const pt = flowmap(minimo, { k: 2 }).svg;
  if (pt !== fs.readFileSync(path.join(dist, "fig", "minimo.svg"), "utf8")) throw new Error("minimo: not the figure of the examples");
  for (const lang of LANGS.filter((l) => l !== "pt")) {
    fs.writeFileSync(path.join(dist, "fig", `minimo.${lang}.svg`), flowmap(minimo, { k: 2, style: { lang } }).svg);
  }

  // TikZ: the bare picture of the minimal example and the preamble of the
  // standalone document, both from the command line.
  fs.writeFileSync(path.join(tmp, "minimo.json"), JSON.stringify(minimo));
  execFileSync(bin, [path.join(tmp, "minimo.json"), "--out", tmp, "--name", "tk", "--k", "2", "--title", "", "--tikz"]);
  const picture = fs.readFileSync(path.join(tmp, "tk.tex"), "utf8");
  const viaJson = flowmap(minimo, { k: 2, tikz: true }).tikz;
  if (viaJson !== picture) throw new Error("tikz: the command line and the JSON door differ");
  execFileSync(bin, [path.join(tmp, "minimo.json"), "--out", tmp, "--name", "tks", "--k", "2", "--title", "", "--tikz", "standalone"]);
  const standalone = fs.readFileSync(path.join(tmp, "tks.tex"), "utf8");
  manifest._tikz = {
    picture_head: picture.split("\n").slice(0, 6).join("\n"),
    picture_lines: picture.split("\n").length,
    picture_bytes: picture.length,
    preamble: standalone.slice(0, standalone.indexOf("\\begin{document}") + "\\begin{document}".length),
  };
  fs.writeFileSync(path.join(dist, "fig", "minimo.tex"), picture);
} finally {
  fs.rmSync(tmp, { recursive: true, force: true });
}

fs.writeFileSync(path.join(out, "figs.json"), JSON.stringify(manifest, null, 1));
console.log(`figures: ${ids.length} × ${LANGS.length} languages drawn with the WebAssembly package, each checked byte for byte against the command line`);
}
