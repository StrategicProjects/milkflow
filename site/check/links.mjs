// Check every internal link of the built site, and that no page points
// outside it.
//
//   node site/check/links.mjs site/dist
//
// For each HTML file: every href and src must resolve to a file of the
// site, and a #fragment to an id of the target page. External URLs
// (http:, https:, //) are errors: the site makes no network request. The
// one exception is a link (`<a href>`, never a resource) to the project's
// repository, `repo_url` of site/config.json, or to a page under it; the
// other, the map pages of the gallery (`gallery/**/mapa-*.html`), which
// load MapLibre GL and a base map (MAP_HOSTS) and say so.
// Also checks the paths that the scripts import or fetch, and that every
// page of every language exists in all the others, declares its language
// (<html lang>) and links to all of them (hreflang alternates and the
// language switch).
import fs from "node:fs";
import path from "node:path";
import { LANGS, HTML_LANG } from "../src/util.mjs";

const dist = path.resolve(process.argv[2] || "site/dist");
const config = JSON.parse(fs.readFileSync(new URL("../config.json", import.meta.url), "utf8"));
const repo = /^https:\/\//.test(config.repo_url || "") ? config.repo_url.replace(/\/$/, "") : null;
const isRepo = (ref) => repo !== null && (ref === repo || ref.startsWith(repo + "/"));
const MAP_HOSTS = ["https://unpkg.com/maplibre-gl@", "https://tiles.openfreemap.org/"];
const isMap = (f) => f.includes(`${path.sep}gallery${path.sep}`) && path.basename(f).startsWith("mapa-");
// The site of the R package (dist/r) is built by pkgdown after this check
// (site/r.sh): its pages are not walked and links into it are not resolved.
const rSite = path.join(dist, "r");
const files = [];
(function walk(d) {
  for (const e of fs.readdirSync(d, { withFileTypes: true })) {
    const p = path.join(d, e.name);
    if (p === rSite) continue;
    if (e.isDirectory()) walk(p);
    else files.push(p);
  }
})(dist);

const ids = new Map();
function idsOf(file) {
  if (!ids.has(file)) {
    const html = fs.readFileSync(file, "utf8");
    ids.set(file, new Set([...html.matchAll(/\sid="([^"]+)"/g)].map((m) => m[1])));
  }
  return ids.get(file);
}

const errors = [];
let checked = 0;
function check(from, ref, what) {
  if (what === "href" && isRepo(ref)) return;
  if (/^(https?:)?\/\//i.test(ref)) {
    errors.push(`${path.relative(dist, from)}: external ${what} ${ref}`);
    return;
  }
  if (/^(mailto:|data:|blob:|javascript:)/i.test(ref)) return;
  const [p, frag] = ref.split("#");
  const target = p === "" ? from : path.resolve(path.dirname(from), decodeURIComponent(p.split("?")[0]));
  if (target === rSite || target.startsWith(rSite + path.sep)) return;
  checked++;
  if (!target.startsWith(dist) || !fs.existsSync(target) || fs.statSync(target).isDirectory()) {
    errors.push(`${path.relative(dist, from)}: broken ${what} ${ref}`);
    return;
  }
  if (frag && target.endsWith(".html") && !idsOf(target).has(frag)) {
    errors.push(`${path.relative(dist, from)}: missing #${frag} in ${path.relative(dist, target)}`);
  }
}

for (const f of files.filter((f) => f.endsWith(".html"))) {
  const html = fs.readFileSync(f, "utf8");
  // The interactive pages of the gallery are the command line's own output:
  // self-contained, no links; only check that they have no external URL.
  const own = !f.includes(`${path.sep}gallery${path.sep}`);
  if (own) {
    for (const m of html.matchAll(/\s(href|src)="([^"]*)"/g)) check(f, m[2], m[1]);
    for (const m of html.matchAll(/http-equiv="refresh" content="0; url=([^"]+)"/g)) check(f, m[1], "refresh");
  }
  for (const m of html.matchAll(/(href|src)="((?:https?:)?\/\/[^"]+)"/gi)) {
    if (isMap(f) && MAP_HOSTS.some((h) => m[2].startsWith(h))) continue;
    if (m[1].toLowerCase() === "href" && isRepo(m[2]) && !new RegExp(`<link[^>]*href="${m[2].replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}"`, "i").test(html)) continue;
    errors.push(`${path.relative(dist, f)}: external ${m[2]}`);
  }
  for (const m of html.matchAll(/url\((["']?)((?:https?:)?\/\/[^)"']+)\1\)/gi)) errors.push(`${path.relative(dist, f)}: external url() ${m[2]}`);
}
// The site's own scripts and styles (the package in pkg/ is the npm build, as is).
for (const f of files.filter((f) => f.includes(`${path.sep}assets${path.sep}`) && (f.endsWith(".js") || f.endsWith(".css")))) {
  const text = fs.readFileSync(f, "utf8");
  for (const m of text.matchAll(/import\s*\(\s*"([^"]+)"\s*\)|from\s+"([^"]+)"|fetch\(\s*"([^"]+)"/g)) {
    const ref = m[1] || m[2] || m[3];
    if (ref.startsWith(".")) check(f, ref, "import");
  }
  for (const m of text.matchAll(/const PKG = "([^"]+)"/g)) check(f, m[1], "import");
  for (const m of text.matchAll(/data:\s*"(\.\.\/[^"]+)"/g)) {
    // playground examples are fetched relative to the page (dist/xx/).
    check(path.join(dist, "pt", "playground.html"), m[1], "example");
  }
  for (const m of text.matchAll(/url\((["']?)((?:https?:)?\/\/[^)"']+)\1\)/gi)) errors.push(`${path.relative(dist, f)}: external url() ${m[2]}`);
}

// Languages: the same pages in every language, each pointing at all of them.
const pagesOf = (lang) => {
  const dir = path.join(dist, lang);
  return fs.existsSync(dir) ? fs.readdirSync(dir).filter((f) => f.endsWith(".html")).sort() : [];
};
const base = pagesOf(LANGS[0]);
if (!base.length) errors.push(`no pages in ${LANGS[0]}/`);
let alternates = 0;
for (const lang of LANGS) {
  const mine = pagesOf(lang);
  if (mine.join() !== base.join()) errors.push(`${lang}/ has pages [${mine.join(", ")}], ${LANGS[0]}/ has [${base.join(", ")}]`);
  for (const f of mine) {
    const html = fs.readFileSync(path.join(dist, lang, f), "utf8");
    if (!html.includes(`<html lang="${HTML_LANG[lang]}">`)) errors.push(`${lang}/${f}: not <html lang="${HTML_LANG[lang]}">`);
    for (const other of LANGS) {
      const href = `../${other}/${f}`;
      if (!html.includes(`<link rel="alternate" hreflang="${HTML_LANG[other]}" href="${href}">`)) errors.push(`${lang}/${f}: no hreflang alternate for ${other}`);
      else alternates++;
      if (other !== lang && !html.includes(`<a href="${href}" hreflang="${HTML_LANG[other]}"`)) errors.push(`${lang}/${f}: the language switch has no link to ${other}`);
    }
  }
}
const rootHtml = fs.existsSync(path.join(dist, "index.html")) ? fs.readFileSync(path.join(dist, "index.html"), "utf8") : "";
for (const lang of LANGS) if (!rootHtml.includes(`href="${lang}/index.html"`)) errors.push(`index.html: no link to ${lang}/index.html`);

if (errors.length) {
  console.error(errors.join("\n"));
  console.error(`links: ${errors.length} error(s)`);
  process.exit(1);
}
console.log(`links: ${checked} internal references checked, none broken, no external URL but links to the repository; ${base.length} pages × ${LANGS.length} languages (${LANGS.join(", ")}), ${alternates} hreflang alternates`);
