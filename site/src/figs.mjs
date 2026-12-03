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
  redes: "regic_pe_redes.json", // REGIC, each flow with its regional network as `category`
};

const S = (style, extra = {}) => ({ group: true, ...extra, style });

// REGIC in Pernambuco framed on the state (the places in other states fall
// off the canvas and their segments leave through the edge).
const RG = (extra = {}, style = {}) => ({ ...extra, style: { frame_on_boundary: true, max_labels: 40, ...style } });
// The metropolitan region of Recife, between municipalities.
const RM = (style = {}, extra = {}) => ({ ...extra, ...(Object.keys(style).length ? { style } : {}) });
// The same region with every place at its point of the map (pinned schematic).
const PIN = { schematic: true, schematic_options: { pin: true } };
// One colour per regional network: the colours of the gallery's figure.
export const NETWORK_COLOURS = ["#1F77B4", "#E66100", "#7F7F7F", "#9C2A6B", "#3F2B96", "#D45FB3", "#8C5A00", "#1D1E20", "#17A2B8", "#C9372C", "#2CA02C"];
const RD = (extra = {}, style = {}) => ({
  k: 1,
  max_categories: 12,
  ...extra,
  style: { frame_on_boundary: true, max_labels: 30, line_colours: NETWORK_COLOURS, ...style },
});

/** id → { data, view: "geo" | "esq", opts }. */
export const FIGS = {
  // ---- Styles: the four themes on REGIC (k = 1, framed on the state).
  "th-dark": { data: "regic", view: "geo", opts: RG({ k: 1 }, { theme: "dark" }) },
  "th-print": { data: "regic", view: "geo", opts: RG({ k: 1 }, { theme: "print" }) },
  "th-basemap": { data: "regic", view: "geo", opts: RG({ k: 1 }, { theme: "basemap", palette: "blue" }) },

  // ---- Styles: the whole catalogue of themes × palettes (the RMR, in a closed <details>).
  "t-light": { data: "rmr", view: "geo", opts: RM() },
  "t-light-blue": { data: "rmr", view: "geo", opts: RM({ palette: "blue" }) },
  "t-light-green": { data: "rmr", view: "geo", opts: RM({ palette: "green" }) },
  "t-light-amber": { data: "rmr", view: "geo", opts: RM({ palette: "amber" }) },
  "t-light-purple": { data: "rmr", view: "geo", opts: RM({ palette: "purple" }) },
  "t-light-graphite": { data: "rmr", view: "geo", opts: RM({ palette: "graphite" }) },
  "t-dark": { data: "rmr", view: "geo", opts: RM({ theme: "dark" }) },
  "t-dark-blue": { data: "rmr", view: "geo", opts: RM({ theme: "dark", palette: "blue" }) },
  "t-dark-green": { data: "rmr", view: "geo", opts: RM({ theme: "dark", palette: "green" }) },
  "t-dark-amber": { data: "rmr", view: "geo", opts: RM({ theme: "dark", palette: "amber" }) },
  "t-dark-purple": { data: "rmr", view: "geo", opts: RM({ theme: "dark", palette: "purple" }) },
  "t-dark-graphite": { data: "rmr", view: "geo", opts: RM({ theme: "dark", palette: "graphite" }) },
  "t-print": { data: "rmr", view: "geo", opts: RM({ theme: "print" }) },
  "t-print-blue": { data: "rmr", view: "geo", opts: RM({ theme: "print", palette: "blue" }) },
  "t-basemap": { data: "rmr", view: "geo", opts: RM({ theme: "basemap" }) },
  "t-basemap-blue": { data: "rmr", view: "geo", opts: RM({ theme: "basemap", palette: "blue" }) },

  // ---- Styles: stroke and directions (the RMR).
  "s-rails": { data: "rmr", view: "geo", opts: RM({ stroke: "rails" }) },
  "s-split-colours": { data: "rmr", view: "geo", opts: RM({ directions: "split", direction_colours: true }) },

  // ---- Styles: corners and the place symbol (the RMR pinned: the bends are inside the segments there).
  "c-round": { data: "rmr", view: "esq", opts: { ...PIN } },
  "c-smooth-16": { data: "rmr", view: "esq", opts: RM({ corners: "smooth", corner_radius: 16 }, PIN) },
  "c-bevel": { data: "rmr", view: "esq", opts: RM({ corners: "bevel", corner_radius: 12 }, PIN) },
  "c-mitre-square": { data: "rmr", view: "esq", opts: RM({ corners: "mitre", place_shape: "square" }, PIN) },

  // ---- Levels: the same file aggregated at two levels of `groups` (How it works).
  "n-bairro": { data: "cidade", view: "geo", opts: { group: "bairro" } },
  "n-regiao": { data: "cidade", view: "geo", opts: { group: "regiao" } },
  // ---- Automatic aggregation (How it works): REGIC down to 30 places; the
  // "before" is fr-boundary.
  "ag-15": { data: "regic", view: "geo", opts: RG({ k: 1, aggregate: { to: 15 } }) },

  // ---- Framing on the boundary (REGIC, k = 1): the whole frame, then the state.
  // fr-boundary is also the light theme and k = 1 on "Styles".
  "fr-all": { data: "regic", view: "geo", opts: { k: 1, style: { max_labels: 40 } } },
  "fr-boundary": { data: "regic", view: "geo", opts: RG({ k: 1 }) },

  // ---- Lines by category: REGIC, one line per regional network.
  "l-off": { data: "redes", view: "geo", opts: { k: 1, lines: "off", style: { frame_on_boundary: true, max_labels: 30 } } },
  "l-geo": { data: "redes", view: "geo", opts: RD() },
  "l-esq": { data: "redes", view: "esq", opts: RD(PIN, { corners: "smooth", corner_radius: 10 }) },
  "l-flow-esq": { data: "redes", view: "esq", opts: RD(PIN, { corners: "smooth", corner_radius: 10, line_width: "flow" }) },
  "l-max4": {
    data: "redes",
    view: "esq",
    opts: { k: 1, max_categories: 4, ...PIN, style: { frame_on_boundary: true, max_labels: 30, corners: "smooth", corner_radius: 10 } },
  },

  // ---- Filters: REGIC under four filters (k = 3 for top_k, the default), then the
  // dominant flow with the design pairs alone. f-top_k is also k = 3 on "Styles".
  "f-top_k": { data: "regic", view: "geo", opts: RG() },
  "f-dominant": { data: "regic", view: "geo", opts: RG({ filter: { kind: "dominant" } }) },
  "f-disparity": { data: "regic", view: "geo", opts: RG({ filter: { kind: "disparity", alpha: 0.05 } }) },
  "f-share": { data: "regic", view: "geo", opts: RG({ filter: { kind: "share", share: 0.8 } }) },
  "f-dominant-design": { data: "regic", view: "geo", opts: RG({ filter: { kind: "dominant" }, represent: "design" }) },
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
  exits: (v) => ["--exits", v],
  rail_width: (v) => ["--rail-width", String(v)],
  rail_gap: (v) => ["--rail-gap", String(v)],
  max_rails: (v) => ["--max-rails", String(v)],
  line_width: (v) => ["--line-width", v],
  line_colours: (v) => ["--line-colours", v.join(",")],
  fade: (v) => ["--fade", String(v)],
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
  if (o.aggregate) {
    a.push("--aggregate", String(o.aggregate.to));
    if (o.aggregate.keep?.length) a.push("--aggregate-keep", o.aggregate.keep.join(","));
    if (o.aggregate.method) a.push("--aggregate-method", o.aggregate.method);
  }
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
  const so = o.schematic_options || {};
  // --pin and --ortho turn the schematic layout on by themselves.
  if (so.orthogonal) a.push("--ortho");
  else if (so.pin) a.push("--pin");
  else if (o.schematic) a.push("--schematic");
  for (const k of Object.keys(so)) {
    if (!["pin", "orthogonal"].includes(k)) throw new Error(`schematic_options.${k} has no command-line flag here`);
  }
  if (o.html) a.push("--html");
  for (const [k, v] of Object.entries(o.style || {})) {
    if (!STYLE_FLAGS[k]) throw new Error(`style.${k} has no command-line flag`);
    a.push(...STYLE_FLAGS[k](v));
  }
  for (const k of Object.keys(o)) {
    if (!["group", "aggregate", "filter", "k", "mu", "max_stretch", "skeleton", "represent", "lines", "max_categories", "schematic", "schematic_options", "html", "style"].includes(k)) {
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
