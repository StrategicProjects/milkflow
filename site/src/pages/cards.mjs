// A figure of the catalogue (figs.mjs) as a card: the figure, a title, the
// numbers of the run, and the exact options that draw it, as JSON and as a
// command line (checked byte for byte against each other at build time).
import { DATA, FIGS, optsFor, cliArgs, jsonLine, shellLine } from "../figs.mjs";

/** The options and the command of figure `id` on this page, as text. */
export function optionsText(c, id) {
  const fig = FIGS[id];
  const o = optsFor(fig.opts, c.lang);
  return { json: jsonLine(o), cli: shellLine(DATA[fig.data], cliArgs(o)) };
}

/** The numbers of figure `id` in a short line (segments, detour, volume drawn). */
export function numbersLine(c, id, { lines = false } = {}) {
  const e = c.figs[id];
  const a = e.accounting;
  const m = e.metrics;
  const [mean, max] = [c.nf(m.stretch_mean, 2), c.nf(m.stretch_max, 2)];
  const routed = c.pc(a.routed, a.total);
  const parts = [
    c.t(`${m.segments} trechos`, `${m.segments} segments`, `${m.segments} tramos`, `${m.segments} tronçons`),
    c.t(`desvio médio ${mean}, máx. ${max}`, `mean detour ${mean}, max. ${max}`, `rodeo medio ${mean}, máx. ${max}`, `détour moyen ${mean}, max. ${max}`),
    c.t(`${routed} do volume nos corredores`, `${routed} of the volume in corridors`, `${routed} del volumen en los corredores`, `${routed} du volume dans les corridors`),
  ];
  if (lines && m.line_crossings !== undefined && m.line_crossings !== null) {
    const x = c.nf(m.line_crossings);
    parts.splice(1, 1, c.t(`${e.lines} linhas, ${x} cruzamentos`, `${e.lines} lines, ${x} crossings`, `${e.lines} líneas, ${x} cruces`, `${e.lines} lignes, ${x} croisements`));
  }
  return parts.join(" · ");
}

// The ids already given on each page (a figure shown twice gets one id).
const used = new WeakMap();

/**
 * A card. `title` is HTML; `note` (HTML) goes under it; `numbers`
 * adds the line of numberLine.
 */
export function card(c, id, { title, note = "", numbers = true, lines = false, cls = "" }) {
  const fig = FIGS[id];
  if (!fig) throw new Error(`unknown figure ${id}`);
  const theme = (fig.opts.style && fig.opts.style.theme) || "light";
  const paper = theme === "dark" ? "paper dark-paper" : theme === "basemap" ? "checker" : "paper";
  const src = `fig/s/${id}.${c.lang}.svg`;
  const desc = c.desc(src);
  const { json, cli } = optionsText(c, id);
  const plain = title.replace(/<[^>]+>/g, "");
  const caption = `<b>${title}</b>${note ? ` ${note}` : ""}${numbers ? `<span class="nums">${numbersLine(c, id, { lines })}</span>` : ""}<pre class="opts"><code>${c.esc(json)}\n<span class="cli">${c.esc(cli)}</span></code></pre>`;
  const out = c.figure({
    src,
    alt: `${plain}. ${desc}`,
    caption,
    paper,
    id: firstUse(c, id) ? `fig-${id}` : "",
    lazy: true,
  });
  return cls ? out.replace("<figure", `<figure class="${cls}"`) : out;
}

function firstUse(c, id) {
  if (!used.has(c)) used.set(c, new Set());
  const seen = used.get(c);
  if (seen.has(id)) return false;
  seen.add(id);
  return true;
}

/** A grid of cards. */
export function grid(c, items, cols = 3) {
  return `<div class="cards c${cols}">\n${items.map(([id, o]) => card(c, id, o)).join("\n")}\n</div>`;
}
