// The TikZ figures of the reference page: each entry of TIKZ (figs.mjs),
// in every language of the site, drawn by the command line as an SVG and as a
// standalone TikZ document of the same run. When pdflatex and pdftoppm are
// on PATH the document is compiled (in a temporary directory, without shell
// escape, with a fixed SOURCE_DATE_EPOCH so the PDF has the same bytes) and
// its page rendered to PNG; otherwise the PNG kept in site/src/tikz/ (made
// by an earlier build with TIKZ_REFRESH=1) is used, and the page says so.
//
//   node site/src/tikz-run.mjs MILKFLOW_BINARY DIST
//
// Writes DIST/fig/tikz/ID.LANG.{svg,tex,png} (and .pdf when compiled) and
// DIST/fig/tikz/tikz.json: how the PNGs were made and the warnings the
// command line printed for each figure (`aviso (tikz): …`).
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { execFileSync, spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { DATA, TIKZ, optsFor, cliArgs } from "./figs.mjs";
import { LANGS } from "./util.mjs";

const here = path.dirname(fileURLToPath(import.meta.url));
const [bin, distArg] = process.argv.slice(2);
const dist = path.resolve(distArg);
const out = path.join(dist, "fig", "tikz");
const kept = path.join(here, "tikz");
fs.mkdirSync(out, { recursive: true });

const has = (cmd) => spawnSync("sh", ["-c", `command -v ${cmd}`], { stdio: "ignore" }).status === 0;
const compile = process.env.SKIP_TEX !== "1" && has("pdflatex") && has("pdftoppm");
const refresh = process.env.TIKZ_REFRESH === "1";
const DPI = 200;

const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "milkflow-tikz-"));
const manifest = { compiled: compile, dpi: DPI, engine: null, figures: {} };
try {
  if (compile) manifest.engine = execFileSync("pdflatex", ["--version"], { encoding: "utf8" }).split("\n")[0];
  for (const [id, fig] of Object.entries(TIKZ)) {
    const entry = (manifest.figures[id] = {});
    for (const lang of LANGS) {
      const opts = optsFor(fig.opts, lang);
      const name = `${id}.${lang}`;
      const args = [path.join(dist, "data", DATA[fig.data]), "--out", tmp, "--name", name, ...cliArgs(opts), "--tikz", "standalone"];
      const r = spawnSync(bin, args, { encoding: "utf8" });
      if (r.status !== 0) throw new Error(`${name}: milkflow failed: ${r.stderr}`);
      const warnings = r.stderr.split("\n").filter((l) => /tikz/i.test(l));
      const esq = fig.view === "esq";
      const svg = path.join(tmp, `${name}-${esq ? "esquematico" : "corredores"}.svg`);
      const tex = path.join(tmp, `${name}${esq ? "-esquematico" : ""}.tex`);
      fs.copyFileSync(svg, path.join(out, `${name}.svg`));
      fs.copyFileSync(tex, path.join(out, `${name}.tex`));
      const source = fs.readFileSync(tex, "utf8");
      entry[lang] = { warnings, notes: source.split("\n").filter((l) => l.startsWith("% Note:")), tex_lines: source.split("\n").length };
      const png = path.join(out, `${name}.png`);
      if (compile) {
        const work = fs.mkdtempSync(path.join(tmp, "tex-"));
        fs.copyFileSync(tex, path.join(work, "figure.tex"));
        const env = { ...process.env, SOURCE_DATE_EPOCH: "0", FORCE_SOURCE_DATE: "1" };
        const c = spawnSync("pdflatex", ["-interaction=nonstopmode", "-halt-on-error", "-no-shell-escape", "figure.tex"], { cwd: work, env, encoding: "utf8" });
        if (c.status !== 0) throw new Error(`${name}: pdflatex failed:\n${c.stdout.split("\n").slice(-30).join("\n")}`);
        execFileSync("pdftoppm", ["-png", "-r", String(DPI), "-singlefile", path.join(work, "figure.pdf"), path.join(work, "figure")]);
        fs.copyFileSync(path.join(work, "figure.pdf"), path.join(out, `${name}.pdf`));
        fs.copyFileSync(path.join(work, "figure.png"), png);
        if (refresh) {
          fs.mkdirSync(kept, { recursive: true });
          fs.copyFileSync(png, path.join(kept, `${name}.png`));
        }
      } else {
        fs.rmSync(path.join(out, `${name}.pdf`), { force: true });
        const old = path.join(kept, `${name}.png`);
        if (!fs.existsSync(old)) throw new Error(`${name}: no pdflatex/pdftoppm and no PNG kept in ${kept}`);
        fs.copyFileSync(old, png);
      }
    }
  }
} finally {
  fs.rmSync(tmp, { recursive: true, force: true });
}
fs.writeFileSync(path.join(out, "tikz.json"), JSON.stringify(manifest, null, 1));
console.log(
  `tikz: ${Object.keys(TIKZ).length} × ${LANGS.length} figures, ${compile ? `compiled with ${manifest.engine} and rendered at ${DPI} dpi` : `PNG kept in site/src/tikz (pdflatex or pdftoppm not on PATH)`}`,
);
