// Assemble the static site: one HTML file per page and language.
//
//   node site/src/gen.mjs DIST
//
// Reads site/config.json, DIST/fig/dados.json (written by the figures
// tool), DIST/gallery/*-spec.json (written by the command line) and the
// example sources in site/examples. Pure: no clock, no network, no
// randomness; the same inputs give the same bytes.
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

import home from "./pages/home.mjs";
import pipeline from "./pages/pipeline.mjs";
import gallery from "./pages/gallery.mjs";
import reference from "./pages/reference.mjs";
import { rust, javascript, python, r } from "./pages/api.mjs";
import playground from "./pages/playground.mjs";
import limits from "./pages/limits.mjs";
import styles from "./pages/styles.mjs";
import lines from "./pages/lines.mjs";
import filters from "./pages/filters.mjs";
import { esc, nf, pc, code, LANGS, LANG_NAMES, HTML_LANG, translator, pick } from "./util.mjs";

const here = path.dirname(fileURLToPath(import.meta.url));
const site = path.resolve(here, "..");
const dist = path.resolve(process.argv[2] || path.join(site, "dist"));
const cfg = JSON.parse(fs.readFileSync(path.join(site, "config.json"), "utf8"));
const data = JSON.parse(fs.readFileSync(path.join(dist, "fig", "dados.json"), "utf8"));
const figs = JSON.parse(fs.readFileSync(path.join(dist, "fig", "s", "figs.json"), "utf8"));

export { LANGS };

const PAGES = [
  { slug: "index", nav: true, make: home, label: { pt: "Início", en: "Home", es: "Inicio", fr: "Accueil" } },
  { slug: "pipeline", nav: true, make: pipeline, label: { pt: "Como funciona", en: "How it works", es: "Cómo funciona", fr: "Fonctionnement" } },
  { slug: "styles", nav: true, make: styles, label: { pt: "Estilos", en: "Styles", es: "Estilos", fr: "Styles" } },
  { slug: "lines", nav: true, make: lines, label: { pt: "Linhas", en: "Lines", es: "Líneas", fr: "Lignes" } },
  { slug: "filters", nav: true, make: filters, label: { pt: "Filtros", en: "Filters", es: "Filtros", fr: "Filtres" } },
  { slug: "gallery", nav: true, make: gallery, label: { pt: "Galeria", en: "Gallery", es: "Galería", fr: "Galerie" } },
  { slug: "reference", nav: true, make: reference, label: { pt: "Referência", en: "Reference", es: "Referencia", fr: "Référence" } },
  { slug: "rust", nav: false, parent: "reference", make: rust },
  { slug: "javascript", nav: false, parent: "reference", make: javascript },
  { slug: "python", nav: false, parent: "reference", make: python },
  { slug: "r", nav: false, parent: "reference", make: r },
  { slug: "playground", nav: true, make: playground, label: { pt: "Experimente", en: "Playground", es: "Pruébalo", fr: "Essayer" } },
  { slug: "limits", nav: true, make: limits, label: { pt: "Limites", en: "Limits", es: "Límites", fr: "Limites" } },
];

// ------------------------------------------------------------- helpers

/** The size of an SVG or PNG file, for width/height attributes. */
function svgSize(file) {
  if (file.endsWith(".png")) {
    const b = fs.readFileSync(file);
    return [b.readUInt32BE(16), b.readUInt32BE(20)];
  }
  const head = fs.readFileSync(file, "utf8").slice(0, 600);
  const wh = head.match(/^<svg [^>]*?width="([\d.]+)" height="([\d.]+)"/);
  if (wh) return [Math.round(+wh[1]), Math.round(+wh[2])];
  const m = head.match(/viewBox="0 0 ([\d.]+) ([\d.]+)"/);
  return m ? [Math.round(+m[1]), Math.round(+m[2])] : [800, 600];
}

/**
 * The file of a figure for the page's language: `NAME.LANG.svg` next to
 * `NAME.svg` (the Portuguese one), when the figure has per-language files.
 * A figure that has them (`NAME.en.svg` exists) but lacks the page's
 * language is a build error, not a Portuguese figure on another page.
 */
function localized(ctx, src) {
  if (ctx.lang === "pt" || !/\.svg$/.test(src) || /\.(pt|en|es|fr)\.svg$/.test(src)) return src;
  const mine = src.replace(/\.svg$/, `.${ctx.lang}.svg`);
  if (fs.existsSync(path.join(dist, mine))) return mine;
  if (fs.existsSync(path.join(dist, src.replace(/\.svg$/, ".en.svg")))) throw new Error(`${src}: no ${mine}`);
  return src;
}

/**
 * A figure: an <img> of an SVG under DIST (`src` relative to DIST),
 * with alternative text and a caption.
 */
function figure(ctx, { src, alt, caption = "", paper = "paper", id = "", lazy = false, scale = 1 }) {
  src = localized(ctx, src);
  const [w, h] = svgSize(path.join(dist, src)).map((v) => Math.round(v * scale));
  const idAttr = id ? ` id="${id}"` : "";
  return `<figure${idAttr}><img class="${paper}" src="${ctx.root}${src}" alt="${esc(alt)}" width="${w}" height="${h}" decoding="async"${lazy ? ' loading="lazy"' : ""}>${
    caption ? `<figcaption>${caption}</figcaption>` : ""
  }</figure>`;
}

/** Tabs; without script every panel shows, each with its heading. */
function tabs(ctx, id, items) {
  const list = items
    .map(
      (it, i) =>
        `<button role="tab" type="button" id="${id}-tab-${it.key}" aria-controls="${id}-${it.key}" aria-selected="${i === 0}" tabindex="${i === 0 ? 0 : -1}">${it.label}</button>`,
    )
    .join("");
  const panels = items
    .map(
      (it) =>
        `<div role="tabpanel" id="${id}-${it.key}" aria-labelledby="${id}-tab-${it.key}" tabindex="0"><h3 class="nojs-title">${it.label}</h3>${it.html}</div>`,
    )
    .join("\n");
  return `<div class="tabs"><div role="tablist" aria-label="${esc(ctx.t("Linguagem", "Language", "Lenguaje", "Langage"))}">${list}</div>\n${panels}</div>`;
}

function example(name) {
  return fs.readFileSync(path.join(site, "examples", name), "utf8");
}

function readJson(rel) {
  return JSON.parse(fs.readFileSync(path.join(dist, rel), "utf8"));
}

function exists(rel) {
  return fs.existsSync(path.join(dist, rel));
}

// -------------------------------------------------------------- layout

function layout(ctx, page, out) {
  const { lang, t } = ctx;
  const navItems = PAGES.filter((p) => p.nav)
    .map((p) => {
      const current = p.slug === page.slug || p.slug === page.parent;
      return `<li><a href="${p.slug}.html"${current ? ' aria-current="page"' : ""}>${pick(p.label, lang, `label of ${p.slug}`)}</a></li>`;
    })
    .join("");
  // Short labels (PT EN ES FR); the full name of each language, in that
  // language, is the accessible name.
  const langItem = (code) =>
    lang === code
      ? `<span aria-current="true"><abbr title="${LANG_NAMES[code]}" lang="${HTML_LANG[code]}">${code.toUpperCase()}</abbr></span>`
      : `<span><a href="../${code}/${page.slug}.html" hreflang="${HTML_LANG[code]}" lang="${HTML_LANG[code]}" aria-label="${LANG_NAMES[code]}">${code.toUpperCase()}</a></span>`;
  const langSwitch = `<nav class="lang" aria-label="${t("Idioma", "Language", "Idioma", "Langue")}">${LANGS.map(langItem).join('<span class="sep"> · </span>')}</nav>`;
  const alternates = LANGS.map((l) => `<link rel="alternate" hreflang="${HTML_LANG[l]}" href="../${l}/${page.slug}.html">`)
    .concat(page.slug === "index" ? [`<link rel="alternate" hreflang="x-default" href="../index.html">`] : [])
    .join("\n");
  const current = page.parent ? PAGES.find((p) => p.slug === page.parent) : page;
  const head =
    page.slug === "index"
      ? ""
      : `<div class="page-head"><p class="eyebrow">◆ ${esc(pick(current.label, lang))}${page.parent ? ` · ${esc(out.title)}` : ""}</p></div>\n`;
  const footLinks = PAGES.filter((p) => p.nav && p.slug !== "index")
    .map((p) => `<li><a href="${p.slug}.html">${pick(p.label, lang)}</a></li>`)
    .join("");
  const notice = cfg.published
    ? ""
    : `<div class="notice"><p>${t(
        "Pré-lançamento: versão " + esc(cfg.version) + ", experimental. Os pacotes ainda não estão nos registros (crates.io, npm, PyPI, CRAN); os comandos de instalação valem a partir da publicação.",
        "Pre-release: version " + esc(cfg.version) + ", experimental. The packages are not on the registries yet (crates.io, npm, PyPI, CRAN); the install commands apply once they are published.",
        "Prelanzamiento: versión " + esc(cfg.version) + ", experimental. Los paquetes todavía no están en los registros (crates.io, npm, PyPI, CRAN); los comandos de instalación valdrán a partir de su publicación.",
        "Préversion : version " + esc(cfg.version) + ", expérimentale. Les paquets ne sont pas encore dans les registres (crates.io, npm, PyPI, CRAN) ; les commandes d’installation vaudront une fois qu’ils seront publiés.",
      )}</p></div>`;
  const repo = repoLink(ctx);
  return `<!doctype html>
<html lang="${HTML_LANG[lang]}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${esc(out.title)} · milkflow</title>
<meta name="description" content="${esc(out.description)}">
<meta name="referrer" content="no-referrer">
${alternates}
<link rel="stylesheet" href="${ctx.root}assets/site.css">
<link rel="icon" href="${ctx.root}assets/icon.svg" type="image/svg+xml">
${out.head || ""}
</head>
<body>
<a class="skip" href="#content">${t("Pular para o conteúdo", "Skip to content", "Saltar al contenido", "Aller au contenu")}</a>
<header class="nav site"><div class="wrap nav-inner">
<a class="brand" href="index.html"><img class="logo" src="${ctx.root}assets/icon.svg" alt="" width="28" height="28">milkflow<span class="dot" aria-hidden="true">.</span></a>
<nav class="main" aria-label="${t("Seções", "Sections", "Secciones", "Sections")}"><ul>${navItems}</ul></nav>
${langSwitch}
</div></header>
${notice}
<main id="content">
${out.full ? out.body : `<div class="wrap page">\n${head}${out.body}\n</div>`}
</main>
<footer class="site"><div class="wrap foot-inner">
<div>
<p><strong>milkflow</strong> ${esc(cfg.version)} · ${t("licença", "license", "licencia", "licence")} MIT OR Apache-2.0 · ${t("código-fonte", "source code", "código fuente", "code source")}${t(":", ":", ":", "\u00a0:")} ${repo}</p>
<p>${t(
    "Site estático, sem rastreadores, sem fontes nem scripts de terceiros. As figuras foram geradas pela própria biblioteca.",
    "Static site: no trackers, no third-party fonts or scripts. The figures were generated by the library itself.",
    "Sitio estático, sin rastreadores ni fuentes o scripts de terceros. Las figuras las generó la propia biblioteca.",
    "Site statique, sans traceurs, sans polices ni scripts tiers. Les figures ont été produites par la bibliothèque elle-même.",
  )}</p>
</div>
<nav aria-label="${t("Rodapé", "Footer", "Pie de página", "Pied de page")}"><ul class="foot-links">${footLinks}</ul></nav>
</div></footer>
<script src="${ctx.root}assets/site.js"></script>
${out.tail || ""}
</body>
</html>
`;
}

function repoLink(ctx) {
  const url = cfg.repo_url;
  if (!url || url === "REPO_URL") return `<code>REPO_URL</code>`;
  return `<a href="${esc(url)}">${esc(url)}</a>`;
}

// ---------------------------------------------------------------- write

function write(rel, text) {
  const file = path.join(dist, rel);
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, text);
}

for (const lang of LANGS) {
  const t = translator(lang);
  for (const page of PAGES) {
    const ctx = {
      lang,
      langs: LANGS,
      t,
      /** `obj[lang]` of an object with every language (gallery.json), or a build error. */
      pick: (obj, what) => pick(obj, lang, what),
      /** Where the gallery's figures and interactive pages in this language are. */
      galleryDir: lang === "pt" ? "gallery" : `gallery/${lang}`,
      /** The command-line flag that gives this language's figures (none for Portuguese). */
      langArgs: lang === "pt" ? [] : ["--lang", lang],
      cfg,
      data,
      figs,
      root: "../",
      nf: (v, d) => nf(lang, v, d),
      pc: (a, b, d) => pc(lang, a, b, d),
      figure: (o) => figure(ctx, o),
      tabs: (id, items) => tabs(ctx, id, items),
      code,
      esc,
      example,
      readJson,
      exists,
      repo: () => repoLink(ctx),
      desc: (rel) => {
        const m = fs.readFileSync(path.join(dist, localized(ctx, rel)), "utf8").match(/<desc>([^<]*)<\/desc>/);
        return m ? m[1].replace(/&amp;/g, "&").replace(/&lt;/g, "<").replace(/&gt;/g, ">") : "";
      },
      page: (slug) => `${slug}.html`,
    };
    const out = page.make(ctx);
    write(`${lang}/${page.slug}.html`, layout(ctx, page, out));
  }
}

// The root: Portuguese first, the other languages one click away.
const ROOT_LINKS = {
  pt: "Documentação em português",
  en: "Documentation in English",
  es: "Documentación en español",
  fr: "Documentation en français",
};
write(
  "index.html",
  `<!doctype html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<script>
// The reader's language: the first of the browser's that the site has,
// else English.
(function () {
  var have = ${JSON.stringify(LANGS)};
  var want = (navigator.languages && navigator.languages.length ? navigator.languages : [navigator.language || "en"])
    .map(function (l) { return String(l).toLowerCase().split("-")[0]; });
  var lang = want.filter(function (l) { return have.indexOf(l) >= 0; })[0] || "en";
  location.replace(lang + "/index.html" + location.hash);
})();
</script>
<noscript><meta http-equiv="refresh" content="0; url=pt/index.html"></noscript>
<title>milkflow</title>
${LANGS.map((l) => `<link rel="alternate" hreflang="${HTML_LANG[l]}" href="${l}/index.html">`).join("\n")}
<link rel="alternate" hreflang="x-default" href="index.html">
<link rel="stylesheet" href="assets/site.css">
</head>
<body>
<main id="content" class="prose">
<h1>milkflow</h1>
${LANGS.map((l) => `<p${l === "pt" ? "" : ` lang="${HTML_LANG[l]}"`}><a href="${l}/index.html" hreflang="${HTML_LANG[l]}">${pick(ROOT_LINKS, l)}</a></p>`).join("\n")}
</main>
</body>
</html>
`,
);
