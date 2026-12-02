// The catalogue of the figures that the pages "Estilos", "Linhas" and
// "Filtros" show: each one is a data file of site/data (or the synthetic
// city of the figures tool) and the exact options that draw it. The same
// list drives figs-run.mjs (which draws every figure in every language with
// the WebAssembly package and checks the bytes against the command line)
// and the pages (which print the options and the command next to each
// figure). Options are written without `lang`: it is added per page.

export const DATA = {
  cidade: "cidade.json", // the synthetic city of "How it works" (site/tools/figuras)
  linhas: "cidade_linhas.json", // a synthetic city with a mode per flow (exemplos/cidade.json)
  rmr: "rmr_municipios.json",
  regic: "regic_pe.json",
};

const G = { group: true };
const S = (style, extra = {}) => ({ group: true, ...extra, style });

/** id → { data, view: "geo" | "esq", opts }. */
export const FIGS = {
  // ---- Styles: themes and palettes (geographic, the grouped city).
  "t-light": { data: "cidade", view: "geo", opts: { ...G } },
  "t-light-blue": { data: "cidade", view: "geo", opts: S({ palette: "blue" }) },
  "t-light-green": { data: "cidade", view: "geo", opts: S({ palette: "green" }) },
  "t-light-amber": { data: "cidade", view: "geo", opts: S({ palette: "amber" }) },
  "t-light-purple": { data: "cidade", view: "geo", opts: S({ palette: "purple" }) },
  "t-light-graphite": { data: "cidade", view: "geo", opts: S({ palette: "graphite" }) },
  "t-dark": { data: "cidade", view: "geo", opts: S({ theme: "dark" }) },
  "t-dark-blue": { data: "cidade", view: "geo", opts: S({ theme: "dark", palette: "blue" }) },
  "t-dark-green": { data: "cidade", view: "geo", opts: S({ theme: "dark", palette: "green" }) },
  "t-dark-amber": { data: "cidade", view: "geo", opts: S({ theme: "dark", palette: "amber" }) },
  "t-dark-purple": { data: "cidade", view: "geo", opts: S({ theme: "dark", palette: "purple" }) },
  "t-dark-graphite": { data: "cidade", view: "geo", opts: S({ theme: "dark", palette: "graphite" }) },
  "t-print": { data: "cidade", view: "geo", opts: S({ theme: "print" }) },
  "t-print-blue": { data: "cidade", view: "geo", opts: S({ theme: "print", palette: "blue" }) },
  "t-basemap": { data: "cidade", view: "geo", opts: S({ theme: "basemap" }) },
  "t-basemap-blue": { data: "cidade", view: "geo", opts: S({ theme: "basemap", palette: "blue" }) },

  // ---- Styles: stroke and directions.
  "s-rails": { data: "cidade", view: "geo", opts: S({ stroke: "rails" }) },
  "s-rails-wide": { data: "cidade", view: "geo", opts: S({ stroke: "rails", rail_width: 2.5, rail_gap: 1, max_rails: 3 }) },
  "s-split": { data: "cidade", view: "geo", opts: S({ directions: "split" }) },
  "s-split-colours": { data: "cidade", view: "geo", opts: S({ directions: "split", direction_colours: true }) },
  "s-rmr-split-colours": { data: "rmr", view: "geo", opts: { style: { directions: "split", direction_colours: true } } },

  // ---- Styles: corners and the place symbol (schematic: the bends are inside the paths there).
  "c-round": { data: "cidade", view: "esq", opts: { group: true, schematic: true } },
  "c-mitre": { data: "cidade", view: "esq", opts: S({ corners: "mitre" }, { schematic: true }) },
  "c-smooth-6": { data: "cidade", view: "esq", opts: S({ corners: "smooth", corner_radius: 6 }, { schematic: true }) },
  "c-smooth-16": { data: "cidade", view: "esq", opts: S({ corners: "smooth", corner_radius: 16 }, { schematic: true }) },
  "c-smooth-40": { data: "cidade", view: "esq", opts: S({ corners: "smooth", corner_radius: 40 }, { schematic: true }) },
  "c-square": { data: "cidade", view: "esq", opts: S({ place_shape: "square" }, { schematic: true }) },
  "c-mitre-square": { data: "cidade", view: "esq", opts: S({ corners: "mitre", place_shape: "square" }, { schematic: true }) },
  "c-smooth-rails": { data: "cidade", view: "esq", opts: S({ corners: "smooth", corner_radius: 24, stroke: "rails" }, { schematic: true }) },

  // ---- Styles: the parameters of the computation.
  "p-mu-1": { data: "cidade", view: "geo", opts: { group: true, mu: 1 } },
  "p-mu-4": { data: "cidade", view: "geo", opts: { group: true, mu: 4 } },
  "p-mu-16": { data: "cidade", view: "geo", opts: { group: true, mu: 16 } },
  "p-k-1": { data: "cidade", view: "geo", opts: { group: true, k: 1 } },
  "p-k-3": { data: "cidade", view: "geo", opts: { group: true, k: 3 } },
  "p-k-0": { data: "cidade", view: "geo", opts: { group: true, k: 0 } },
  "p-stretch-2": { data: "cidade", view: "geo", opts: { group: true, max_stretch: 2 } },
  "p-stretch-1.3": { data: "cidade", view: "geo", opts: { group: true, max_stretch: 1.3 } },

  // ---- Levels: the same file aggregated at two levels of `groups`.
  "n-bairro": { data: "cidade", view: "geo", opts: { group: "bairro" } },
  "n-regiao": { data: "cidade", view: "geo", opts: { group: "regiao" } },

  // ---- Framing on the boundary (REGIC, k = 1): the whole frame, then the state.
  "fr-all": { data: "regic", view: "geo", opts: { k: 1, style: { max_labels: 40 } } },
  "fr-boundary": { data: "regic", view: "geo", opts: { k: 1, style: { frame_on_boundary: true, max_labels: 40 } } },

  // ---- Lines by category (the city with a mode per flow).
  "l-off": { data: "linhas", view: "geo", opts: { lines: "off" } },
  "l-geo": { data: "linhas", view: "geo", opts: {} },
  "l-esq": { data: "linhas", view: "esq", opts: { schematic: true } },
  "l-flow-geo": { data: "linhas", view: "geo", opts: { style: { line_width: "flow" } } },
  "l-flow-esq": { data: "linhas", view: "esq", opts: { schematic: true, style: { line_width: "flow" } } },
  "l-max3": { data: "linhas", view: "esq", opts: { schematic: true, max_categories: 3 } },
  "l-colours": { data: "linhas", view: "esq", opts: { schematic: true, style: { line_colours: ["#1D1E20", "#C9372C", "#1F5FAD", "#A86200"] } } },
  "l-dark": { data: "linhas", view: "esq", opts: { schematic: true, style: { theme: "dark" } } },
  "l-smooth": { data: "linhas", view: "esq", opts: { schematic: true, style: { corners: "smooth", corner_radius: 16 } } },
  "l-mitre": { data: "linhas", view: "esq", opts: { schematic: true, style: { corners: "mitre" } } },

  // ---- Filters (the grouped city), then the urban hierarchy of REGIC.
  "f-top_k": { data: "cidade", view: "geo", opts: { group: true, filter: { kind: "top_k", k: 3 } } },
  "f-dominant": { data: "cidade", view: "geo", opts: { group: true, filter: { kind: "dominant" } } },
  "f-disparity": { data: "cidade", view: "geo", opts: { group: true, filter: { kind: "disparity", alpha: 0.05 } } },
  "f-share": { data: "cidade", view: "geo", opts: { group: true, filter: { kind: "share", share: 0.8 } } },
  "f-dominant-design": { data: "cidade", view: "geo", opts: { group: true, filter: { kind: "dominant" }, represent: "design" } },
  "f-regic-dominant": {
    data: "regic",
    view: "geo",
    opts: { filter: { kind: "dominant" }, represent: "design", style: { frame_on_boundary: true, max_labels: 40 } },
  },
  "f-regic-dominant-all": {
    data: "regic",
    view: "geo",
    opts: { filter: { kind: "dominant" }, style: { frame_on_boundary: true, max_labels: 40 } },
  },
};

/**
 * The figures drawn a second time as TikZ (site/src/tikz-run.mjs): the
 * command line writes the SVG and the standalone TikZ document of the same
 * run; pdflatex and pdftoppm, when on PATH, turn the document into a PDF and
 * a PNG to show next to the SVG.
 */
export const TIKZ = {
  "tk-linhas": { data: "linhas", view: "esq", opts: { schematic: true } },
  "tk-trilhos": { data: "cidade", view: "geo", opts: S({ stroke: "rails" }) },
  "tk-escuro": { data: "cidade", view: "esq", opts: S({ theme: "dark", corners: "smooth", corner_radius: 16 }, { schematic: true }) },
  "tk-sentidos": { data: "cidade", view: "geo", opts: S({ directions: "split", direction_colours: true, place_shape: "square" }) },
};

/**
 * The options of a figure on a page of language `lang`: `style.lang` is
 * added for every language but Portuguese, the default.
 */
export function optsFor(opts, lang) {
  const o = JSON.parse(JSON.stringify(opts));
  if (lang !== "pt") o.style = { ...(o.style || {}), lang };
  return o;
}

/** JSON on one line, with a space after `:` and `,` (outside strings). */
export function jsonLine(v) {
  let out = "";
  let inStr = false;
  const s = JSON.stringify(v);
  for (let i = 0; i < s.length; i++) {
    const ch = s[i];
    out += ch;
    if (ch === '"' && s[i - 1] !== "\\") inStr = !inStr;
    if (!inStr && (ch === ":" || ch === ",")) out += " ";
  }
  return out;
}

const STYLE_FLAGS = {
  title: (v) => ["--title", v],
  max_labels: (v) => ["--labels", String(v)],
  frame_on_boundary: (v) => (v ? ["--frame", "boundary"] : []),
  theme: (v) => ["--theme", v],
  directions: (v) => ["--directions", v],
  stroke: (v) => ["--stroke", v],
  corridor_opacity: (v) => ["--opacity", String(v)],
  palette: (v) => ["--palette", v],
  direction_colours: (v) => (v ? ["--direction-colours"] : []),
  corners: (v) => ["--corners", v],
  corner_radius: (v) => ["--corner-radius", String(v)],
  place_shape: (v) => ["--place-shape", v],
  rail_width: (v) => ["--rail-width", String(v)],
  rail_gap: (v) => ["--rail-gap", String(v)],
  max_rails: (v) => ["--max-rails", String(v)],
  line_width: (v) => ["--line-width", v],
  line_colours: (v) => ["--line-colours", v.join(",")],
  lang: (v) => ["--lang", v],
};

/**
 * The command-line arguments (after the input file) that give the same
 * figure as `opts` through the JSON door. Throws for an option the command
 * line does not have.
 */
export function cliArgs(opts) {
  const a = ["--title", ""];
  const o = opts;
  if (typeof o.group === "string") a.push("--group", o.group);
  else if (o.group) a.push("--group");
  if (o.filter) {
    a.push("--filter", o.filter.kind);
    if (o.filter.kind === "top_k" && o.filter.k !== undefined) a.push("--k", String(o.filter.k));
    if (o.filter.alpha !== undefined) a.push("--alpha", String(o.filter.alpha));
    if (o.filter.n !== undefined) a.push("--n", String(o.filter.n));
    if (o.filter.share !== undefined) a.push("--share", String(o.filter.share));
    if (o.filter.min !== undefined) a.push("--min", String(o.filter.min));
  }
  if (o.k !== undefined) a.push("--k", String(o.k));
  if (o.mu !== undefined) a.push("--mu", String(o.mu));
  if (o.max_stretch !== undefined && o.max_stretch !== null) a.push("--max-stretch", String(o.max_stretch));
  if (o.skeleton) a.push("--skeleton", o.skeleton);
  if (o.represent) a.push("--represent", o.represent);
  if (o.lines) a.push("--lines", o.lines);
  if (o.max_categories !== undefined) a.push("--max-categories", String(o.max_categories));
  if (o.schematic) a.push("--schematic");
  if (o.html) a.push("--html");
  for (const [k, v] of Object.entries(o.style || {})) {
    if (!STYLE_FLAGS[k]) throw new Error(`style.${k} has no command-line flag`);
    a.push(...STYLE_FLAGS[k](v));
  }
  for (const k of Object.keys(o)) {
    if (!["group", "filter", "k", "mu", "max_stretch", "skeleton", "represent", "lines", "max_categories", "schematic", "html", "style"].includes(k)) {
      throw new Error(`option ${k} has no command-line flag here`);
    }
  }
  return a;
}

/** A shell line for display. */
export function shellLine(file, args) {
  const q = (s) => (s === "" ? '""' : /[^\w./=,#-]/.test(s) ? `"${s}"` : /#/.test(s) ? `"${s}"` : s);
  return ["milkflow", file, ...args.map(q)].join(" ");
}
