// Run the command line for every example of site/gallery.json.
//
//   node site/src/gallery-run.mjs MILKFLOW_BINARY DIST
//
// Inputs are read from DIST/data (copied there by build.sh); outputs go to
// DIST/gallery/NAME-*.svg|json|html, and the program's summary to
// DIST/gallery/NAME.txt. The figures and the interactive page are drawn
// again with `--lang LANG` for every language but Portuguese, in
// DIST/gallery/LANG/, for the pages in that language (the spec and the
// summary are the same and are not repeated).
import fs from "node:fs";
import path from "node:path";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { LANGS } from "./util.mjs";

const here = path.dirname(fileURLToPath(import.meta.url));
const [bin, distArg] = process.argv.slice(2);
const dist = path.resolve(distArg);
const examples = JSON.parse(fs.readFileSync(path.join(here, "..", "gallery.json"), "utf8"));
const out = path.join(dist, "gallery");
fs.mkdirSync(out, { recursive: true });

for (const ex of examples) {
  const args = [path.join(dist, "data", ex.data), "--out", out, "--name", ex.name, "--title", "", ...ex.args];
  const text = execFileSync(bin, args, { encoding: "utf8" });
  // The summary carries the run time: drop that line, so the bytes do not change.
  const summary = text
    .split("\n")
    .filter((l) => !/^\s*tempo\s/.test(l))
    .join("\n");
  fs.writeFileSync(path.join(out, `${ex.name}.txt`), summary);
  // The comparison figures that the page does not show.
  for (const k of ["todas", "filtradas"]) {
    if (!ex.show.includes(k)) fs.rmSync(path.join(out, `${ex.name}-${k}.svg`), { force: true });
  }
  process.stdout.write(summary);

  // The other languages: the figures shown and the interactive page.
  for (const lang of LANGS.filter((l) => l !== "pt")) {
    const dir = path.join(out, lang);
    const tmp = path.join(dir, ".tmp");
    fs.mkdirSync(tmp, { recursive: true });
    execFileSync(bin, [...args.map((a) => (a === out ? tmp : a)), "--lang", lang], { encoding: "utf8" });
    const keep = [`${ex.name}.html`, ...ex.show.map((k) => `${ex.name}-${k}.svg`)];
    for (const f of keep) if (fs.existsSync(path.join(tmp, f))) fs.renameSync(path.join(tmp, f), path.join(dir, f));
    fs.rmSync(tmp, { recursive: true });
  }
}
