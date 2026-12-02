// Small helpers shared by the generator and the pages.

/**
 * The languages of the site, in the order of the language switch and of
 * the four arguments of `t` (pages) and `T` (playground.js). Portuguese is
 * the default: the root page leads there, and the figures without a
 * language suffix (`NAME.svg`) are the Portuguese ones.
 */
export const LANGS = ["pt", "en", "es", "fr"];

/** Each language's name in itself (the switch's accessible names). */
export const LANG_NAMES = { pt: "Português", en: "English", es: "Español", fr: "Français" };

/** The `lang` attribute of the pages of each language. */
export const HTML_LANG = { pt: "pt-BR", en: "en", es: "es", fr: "fr" };

export function esc(s) {
  return String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
}

/**
 * The translator of a page in `lang`: `t(pt, en, es, fr)`, or `t({pt, en,
 * es, fr})`. Every call must carry all four texts, whatever the page's
 * language: a missing or non-string translation is a build error, never a
 * silent fallback, so nothing can stay untranslated.
 */
export function translator(lang) {
  const i = LANGS.indexOf(lang);
  if (i < 0) throw new Error(`unknown language ${lang}`);
  return function t(...v) {
    if (v.length === 1 && v[0] && typeof v[0] === "object") v = LANGS.map((l) => v[0][l]);
    if (v.length !== LANGS.length || v.some((x) => typeof x !== "string")) {
      const first = String(v[0]).replace(/\s+/g, " ").slice(0, 90);
      throw new Error(`untranslated text: t() needs ${LANGS.length} strings (${LANGS.join(", ")}), got ${v.filter((x) => typeof x === "string").length}: “${first}”`);
    }
    return lang === "fr" ? frenchSpaces(v[i]) : v[i];
  };
}

/**
 * French typography: the space before `: ; ? ! %` and `»` and after `«`
 * becomes a no-break space, and `12%` becomes `12 %` (as the figures write
 * it), in the text only (not inside tags, `<code>` or `<pre>`). The French
 * texts are written with plain spaces.
 */
export function frenchSpaces(s) {
  return s
    .split(/(<code>[\s\S]*?<\/code>|<pre[\s\S]*?<\/pre>|<[^>]*>)/)
    .map((part, j) => (j % 2 ? part : part.replace(/ ([:;?!»%])/g, "\u00a0$1").replace(/« /g, "«\u00a0").replace(/(\d)%/g, "$1\u00a0%")))
    .join("");
}

/** `obj[lang]` for an object with every language, or a build error. */
export function pick(obj, lang, what = "text") {
  for (const l of LANGS) {
    if (!obj || typeof obj[l] !== "string") throw new Error(`untranslated ${what}: no “${l}” in ${JSON.stringify(obj).slice(0, 120)}`);
  }
  return obj[lang];
}

function locale(lang) {
  return { pt: "pt-BR", en: "en-US", es: "es-ES", fr: "fr-FR" }[lang];
}

/**
 * A number in the page's language. Thousands are always grouped (Spanish
 * leaves 4-digit numbers ungrouped by default; the figures group them).
 */
export function nf(lang, v, digits = 0) {
  return new Intl.NumberFormat(locale(lang), { useGrouping: "always", minimumFractionDigits: digits, maximumFractionDigits: digits }).format(v);
}

/**
 * `part` as a percentage of `whole`, written as the figures write it:
 * `12%`, and `12 %` (no-break space) in French.
 */
export function pc(lang, part, whole, digits = 0) {
  const v = whole > 0 ? (100 * part) / whole : 0;
  return nf(lang, v, digits) + (lang === "fr" ? "\u00a0%" : "%");
}

/** A code block, escaped. */
export function code(text, cls = "") {
  return `<pre${cls ? ` class="${cls}"` : ""}><code>${esc(text.replace(/\s+$/, ""))}</code></pre>`;
}
