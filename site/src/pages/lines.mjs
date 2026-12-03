// "Linhas" / "Lines": the lines mode (chapter 11, lanes.rs, and chapter 7,
// "The lines mode"). Concept diagrams drawn here (inline SVG that follows
// the page's colour scheme); every map comes from figs.mjs, with its
// options.
import { esc } from "../util.mjs";
import { card, grid } from "./cards.mjs";
import { jsonLine } from "../figs.mjs";

const f = (v) => (Math.round(v * 10) / 10).toString();
function svg(w, h, title, body, cls = "") {
  return `<svg class="concept${cls ? " " + cls : ""}" viewBox="0 0 ${w} ${h}" role="img" aria-label="${esc(title)}"><title>${esc(title)}</title>${body}</svg>`;
}
const text = (x, y, s, cls = "", anchor = "middle", size = 12) =>
  `<text x="${f(x)}" y="${f(y)}" text-anchor="${anchor}" font-size="${size}"${cls ? ` class="${cls}"` : ""}>${esc(s)}</text>`;
const line = (x1, y1, x2, y2, cls, w, extra = "") =>
  `<line x1="${f(x1)}" y1="${f(y1)}" x2="${f(x2)}" y2="${f(y2)}" class="${cls}" stroke-width="${w}" stroke-linecap="butt"${extra}/>`;
const path = (d, cls, w, extra = "") => `<path d="${d}" fill="none" class="${cls}" stroke-width="${w}" stroke-linecap="butt" stroke-linejoin="round"${extra}/>`;
const station = (x, y, r = 6) => `<circle cx="${f(x)}" cy="${f(y)}" r="${r + 2}" class="fill-paper"/><circle cx="${f(x)}" cy="${f(y)}" r="${r}" class="ink fill-paper" stroke-width="1.6"/>`;
const mark = (x, y, ok) => text(x, y + 2, ok ? "✓" : "✗", ok ? "" : "acc", "middle", 22);
const CAT = ["cat1", "cat2", "cat3"];

/** One segment with its lines, left to right for a traveller from a to b. */
function segmentDiagram(t, seg) {
  const n = seg.lines.length;
  const W = 520;
  const gap = 14;
  const half = ((n - 1) * gap) / 2;
  const y0 = 46 + half;
  const xa = 92;
  const xb = 300;
  let b = "";
  // Arrow of travel a → b above the bundle.
  b += line(xa + 30, 24, xb - 30, 24, "soft", 1.2);
  b += `<path d="M${xb - 30} 24 l-7 -4 v8 z" class="fill-ink"/>`;
  b += text((xa + xb) / 2, 14, t("sentido a → b", "direction a → b", "sentido a → b", "sens a → b"), "soft", "middle", 11);
  seg.lines.forEach((l, i) => {
    const y = y0 + (i - (n - 1) / 2) * gap;
    b += line(xa, y, xb, y, CAT[i % 3], 8);
    b += text(xb + 16, y + 4, `${i + 1}. ${l.label}`, "", "start", 11);
  });
  b += text(xa - 14, y0 - (n - 1) * gap * 0.5 + 3, t("esquerda", "left", "izquierda", "gauche"), "soft", "end", 10);
  b += text(xa - 14, y0 + (n - 1) * gap * 0.5 + 3, t("direita", "right", "derecha", "droite"), "soft", "end", 10);
  b += station(xa, y0, 7) + station(xb, y0, 7);
  b += text(xa, y0 + half + 26, "a: " + seg.a, "", "middle", 11) + text(xb, y0 + half + 26, "b: " + seg.b, "", "middle", 11);
  return svg(
    W,
    y0 + half + 40,
    t(
      `O trecho ${seg.a} – ${seg.b} com ${n} linhas, na ordem de lines: a primeira à esquerda de quem vai de a para b.`,
      `The segment ${seg.a} – ${seg.b} with ${n} lines, in the order of lines: the first one on the left of a traveller from a to b.`,
      `El tramo ${seg.a} – ${seg.b} con ${n} líneas, en el orden de lines: la primera, a la izquierda de quien va de a a b.`,
      `Le tronçon ${seg.a} – ${seg.b} avec ${n} lignes, dans l’ordre de lines : la première à gauche de qui va de a vers b.`,
    ),
    b,
    "wide-concept",
  );
}

/** Ports on a circle around v and the chords of the continuations: nested, or crossing. */
function chordsDiagram(t) {
  const panel = (ox, ok) => {
    const v = [ox + 120, 80];
    const R = 34;
    let b = `<circle cx="${v[0]}" cy="${v[1]}" r="${R}" fill="none" class="soft" stroke-width="1" stroke-dasharray="3 3"/>`;
    // s from the west with two lines; t1 to the north-east, t2 to the south-east.
    const dy = 5;
    const top = ok ? 0 : 1; // which category runs on the north side of s
    const yC = v[1] + (top === 0 ? -dy : dy); // category 0 (goes to t1)
    const yD = v[1] + (top === 0 ? dy : -dy); // category 1 (goes to t2)
    const xs = v[0] - Math.sqrt(R * R - dy * dy);
    b += line(ox + 10, yC, xs, yC, "cat1", 6) + line(ox + 10, yD, xs, yD, "cat2", 6);
    const d1 = [Math.SQRT1_2, -Math.SQRT1_2];
    const d2 = [Math.SQRT1_2, Math.SQRT1_2];
    const p1 = [v[0] + R * d1[0], v[1] + R * d1[1]];
    const p2 = [v[0] + R * d2[0], v[1] + R * d2[1]];
    b += line(p1[0], p1[1], p1[0] + 60 * d1[0], p1[1] + 60 * d1[1], "cat1", 6);
    b += line(p2[0], p2[1], p2[0] + 60 * d2[0], p2[1] + 60 * d2[1], "cat2", 6);
    // Chords: from the port on s to the port on t.
    b += line(xs, yC, p1[0], p1[1], "cat1", 2.2, '');
    b += line(xs, yD, p2[0], p2[1], "cat2", 2.2);
    for (const p of [[xs, yC], [xs, yD], p1, p2]) b += `<circle cx="${f(p[0])}" cy="${f(p[1])}" r="2.6" class="fill-ink"/>`;
    b += text(v[0], v[1] + 4, "v", "soft", "middle", 11);
    b += text(ox + 18, v[1] - 14, "s", "", "middle", 12);
    b += text(p1[0] + 58 * d1[0] + 10, p1[1] + 58 * d1[1], "t₁", "", "start", 12);
    b += text(p2[0] + 58 * d2[0] + 10, p2[1] + 58 * d2[1] + 8, "t₂", "", "start", 12);
    b += mark(ox + 20, 26, ok);
    return b;
  };
  const b = panel(0, true) + `<line x1="262" y1="12" x2="262" y2="150" class="soft" stroke-width="1" stroke-dasharray="2 3"/>` + panel(262, false);
  return svg(
    524,
    160,
    t(
      "Duas linhas chegam juntas por s e se separam em v: uma segue para t₁, a outra para t₂. As pontas das linhas num círculo em volta de v são as portas; cada continuação é uma corda entre duas portas. À esquerda as cordas não se cruzam: a linha que vai para t₁, o lado de cima, chega por cima. À direita a ordem em s está trocada e as cordas se cruzam.",
      "Two lines arrive together along s and part at v: one continues to t₁, the other to t₂. The ends of the lines on a circle around v are the ports; each continuation is a chord between two ports. On the left the chords do not cross: the line bound to t₁, the upper side, arrives on top. On the right the order on s is swapped and the chords cross.",
      "Dos líneas llegan juntas por s y se separan en v: una sigue hacia t₁, la otra hacia t₂. Los extremos de las líneas sobre un círculo alrededor de v son los puertos; cada continuación es una cuerda entre dos puertos. A la izquierda las cuerdas no se cruzan: la línea que va hacia t₁, el lado de arriba, llega por arriba. A la derecha el orden en s está invertido y las cuerdas se cruzan.",
      "Deux lignes arrivent ensemble par s et se séparent en v : l’une continue vers t₁, l’autre vers t₂. Les extrémités des lignes sur un cercle autour de v sont les ports ; chaque continuation est une corde entre deux ports. À gauche, les cordes ne se croisent pas : la ligne qui va vers t₁, du côté du haut, arrive par le haut. À droite, l’ordre sur s est inversé et les cordes se croisent.",
    ),
    b,
    "wide-concept",
  );
}

/** Connectors at a node: Bézier (round, smooth) or a corner (mitre). */
function connectorDiagram(t) {
  const panel = (ox, mitre) => {
    // Screen coordinates (y down). s runs east into v; t leaves v to the
    // north-east. The left of a traveller heading (dx, dy) on screen is (dy, -dx).
    const v = [ox + 112, 100];
    const u = [Math.SQRT1_2, -Math.SQRT1_2];
    const leftS = [0, -1];
    const leftT = [u[1], -u[0]];
    const trim = 22;
    let b = "";
    [6, 0, -6].forEach((L, i) => {
      // Lane i, L px to the left of the centre line; the first is leftmost on both.
      const a0 = [ox + 10 + L * leftS[0], v[1] + L * leftS[1]];
      const a1 = [v[0] - trim, a0[1]];
      const b0 = [v[0] + trim * u[0] + L * leftT[0], v[1] + trim * u[1] + L * leftT[1]];
      const b1 = [v[0] + 110 * u[0] + L * leftT[0], v[1] + 110 * u[1] + L * leftT[1]];
      b += line(a0[0], a0[1], a1[0], a1[1], CAT[i], 5);
      b += line(b0[0], b0[1], b1[0], b1[1], CAT[i], 5);
      if (mitre) {
        // Where the lane line of s meets the lane line of t.
        const s = (a1[1] - v[1] - L * leftT[1]) / u[1];
        const x = v[0] + L * leftT[0] + s * u[0];
        b += path(`M${f(a1[0])} ${f(a1[1])} L${f(x)} ${f(a1[1])} L${f(b0[0])} ${f(b0[1])}`, CAT[i], 5, ' stroke-linejoin="miter"');
      } else {
        const ch = Math.hypot(b0[0] - a1[0], b0[1] - a1[1]) * 0.4;
        b += path(
          `M${f(a1[0])} ${f(a1[1])} C${f(a1[0] + ch)} ${f(a1[1])} ${f(b0[0] - ch * u[0])} ${f(b0[1] - ch * u[1])} ${f(b0[0])} ${f(b0[1])}`,
          CAT[i],
          5,
        );
      }
    });
    b += station(v[0], v[1], 5);
    b += text(ox + 112, 150, mitre ? t("esquadria: o canto", "mitre: the corner", "inglete: la esquina", "onglet : l’angle") : t("redondo: curva de Bézier", "round: a Bézier curve", "redondo: curva de Bézier", "arrondi : courbe de Bézier"), "soft", "middle", 11);
    return b;
  };
  const b = panel(0, false) + `<line x1="236" y1="12" x2="236" y2="150" class="soft" stroke-width="1" stroke-dasharray="2 3"/>` + panel(236, true);
  return svg(
    472,
    160,
    t(
      "Três linhas dobram num lugar. Cada faixa é recuada antes do nó e um conector liga a ponta de uma à ponta da mesma categoria no trecho seguinte: uma curva de Bézier tangente às duas faixas ou, com cantos em esquadria, o canto onde as duas se encontram. O símbolo do lugar é desenhado por cima.",
      "Three lines turn at a place. Each lane is trimmed back before the node and a connector joins its end to the end of the same category on the next segment: a Bézier curve tangent to both lanes or, with mitred corners, the corner where the two meet. The place symbol is drawn on top.",
      "Tres líneas giran en un lugar. Cada carril se recorta antes del nodo y un conector une su extremo con el de la misma categoría en el tramo siguiente: una curva de Bézier tangente a los dos carriles o, con esquinas en inglete, la esquina donde ambos se encuentran. El símbolo del lugar se dibuja encima.",
      "Trois lignes tournent en un lieu. Chaque voie est raccourcie avant le nœud et un connecteur relie son extrémité à celle de la même catégorie sur le tronçon suivant : une courbe de Bézier tangente aux deux voies ou, avec des angles en onglet, l’angle où les deux se rejoignent. Le symbole du lieu est dessiné par-dessus.",
    ),
    b,
    "wide-concept",
  );
}

export default function lines(c) {
  const { t } = c;
  const geo = c.figs["l-geo"];
  const esq = c.figs["l-esq"];
  const cats = geo.categories;
  const totalRouted = cats.reduce((s, x) => s + x.total, 0);
  const seg = geo.sample_segment;
  const catRows = cats
    .map(
      (x) =>
        `<tr><td><code>${c.esc(x.id)}</code></td><td class="n">${c.nf(x.total)}</td><td class="n">${c.pc(x.total, totalRouted)}</td></tr>`,
    )
    .join("");
  const segRows = seg.lines
    .map(
      (l, i) =>
        `<tr><td class="n">${i + 1}</td><td>${c.esc(l.label)}</td><td class="n">${c.nf(l.flow_ab)}</td><td class="n">${c.nf(l.flow_ba)}</td><td class="n">${l.next_a}</td><td class="n">${l.next_b}</td></tr>`,
    )
    .join("");
  const sum = (k) => seg.lines.reduce((s, l) => s + l[k], 0);
  // The segment as the spec has it, one line per entry of `lines`; the
  // sums of three-decimal values are shown with three decimals.
  const segJson = (() => {
    const o = JSON.parse(seg.json);
    const r = (v) => (typeof v === "number" ? Number(v.toFixed(3)) : v);
    const one = (x) => jsonLine(Object.fromEntries(Object.entries(x).map(([k, v]) => [k, r(v)])));
    const head = ["id", "a", "b", "flow_ab", "flow_ba", "class"].map((k) => `"${k}": ${JSON.stringify(r(o[k]))}`).join(", ");
    return `{\n  ${head},\n  "lines": [\n${o.lines.map((l) => `    ${one(l)}`).join(",\n")}\n  ]\n}`;
  })();

  const body = `
<div class="prose">
<h1>${t("Linhas por categoria", "Lines by category", "Líneas por categoría", "Lignes par catégorie")}</h1>
<p class="lede">${t(
    "Quando cada fluxo tem uma categoria (o modo de transporte, o motivo da viagem), cada categoria vira uma linha colorida ao longo dos corredores, lado a lado com as outras, como as linhas de um mapa de metrô. Os corredores não mudam: as linhas repartem a carga deles.",
    "When every flow has a category (the mode of transport, the purpose of the trip), each category becomes a coloured line along the corridors, side by side with the others, like the lines of a metro map. The corridors do not change: the lines share out their load.",
    "Cuando cada flujo tiene una categoría (el modo de transporte, el motivo del viaje), cada categoría se convierte en una línea de color a lo largo de los corredores, junto a las demás, como las líneas de un mapa de metro. Los corredores no cambian: las líneas se reparten su carga.",
    "Lorsque chaque flux a une catégorie (le mode de transport, le motif du déplacement), chaque catégorie devient une ligne de couleur le long des corridors, à côté des autres, comme les lignes d’un plan de métro. Les corridors ne changent pas : les lignes se partagent leur charge.",
  )}</p>
<nav aria-label="${t("Nesta página", "On this page", "En esta página", "Sur cette page")}"><p class="small">
<a href="#input">1. ${t("Entrada", "Input", "Entrada", "Entrée")}</a> ·
<a href="#loads">2. ${t("Carga por categoria", "Load by category", "Carga por categoría", "Charge par catégorie")}</a> ·
<a href="#order">3. ${t("Ordem e cruzamentos", "Order and crossings", "Orden y cruces", "Ordre et croisements")}</a> ·
<a href="#connectors">4. ${t("Conectores", "Connectors", "Conectores", "Connecteurs")}</a> ·
<a href="#maps">5. ${t("Geográfico e esquemático", "Geographic and schematic", "Geográfico y esquemático", "Géographique et schématique")}</a> ·
<a href="#width">6. ${t("Largura", "Width", "Ancho", "Largeur")}</a> ·
<a href="#categories">7. ${t("Categorias e cores", "Categories and colours", "Categorías y colores", "Catégories et couleurs")}</a> ·
<a href="#limits">8. ${t("Limites", "Limits", "Límites", "Limites")}</a></p></nav>

<h2 id="input">1. ${t("A entrada: uma categoria por fluxo", "The input: one category per flow", "La entrada: una categoría por flujo", "L’entrée : une catégorie par flux")}</h2>
<p>${t(
    "Basta o campo <code>category</code> nos fluxos. Com <code>lines: \"auto\"</code> (o padrão) e pelo menos um fluxo com categoria, o modo linhas liga sozinho; <code>lines: \"off\"</code> ignora as categorias e devolve exatamente o desenho sem elas. O mesmo par origem–destino pode aparecer uma vez por categoria; repetido com a mesma categoria, é somado e o spec avisa.",
    "The <code>category</code> field of the flows is enough. With <code>lines: \"auto\"</code> (the default) and at least one flow with a category, the lines mode turns itself on; <code>lines: \"off\"</code> ignores the categories and gives exactly the drawing without them. The same origin–destination pair may appear once per category; repeated with the same category, it is summed and the spec warns.",
    "Basta el campo <code>category</code> en los flujos. Con <code>lines: \"auto\"</code> (el predeterminado) y al menos un flujo con categoría, el modo líneas se activa solo; <code>lines: \"off\"</code> ignora las categorías y devuelve exactamente el dibujo sin ellas. El mismo par origen–destino puede aparecer una vez por categoría; repetido con la misma categoría, se suma y el spec lo advierte.",
    "Le champ <code>category</code> des flux suffit. Avec <code>lines: \"auto\"</code> (la valeur par défaut) et au moins un flux doté d’une catégorie, le mode lignes s’active de lui-même ; <code>lines: \"off\"</code> ignore les catégories et rend exactement le dessin sans elles. Une même paire origine–destination peut apparaître une fois par catégorie ; répétée avec la même catégorie, elle est additionnée et le spec le signale.",
  )}</p>
${c.code(`{
  "nodes": [ { "id": "2600054", "x": 952274, "y": 9124131, "label": "Abreu e Lima" }, … ],
  "flows": [
    { "origin": "2600054", "destination": "2609600", "value": 11815.44, "category": "Recife" },
    { "origin": "2600302", "destination": "2604106", "value": 14719.201, "category": "Caruaru" },
    …
  ]
}`)}
<p>${t(
    `O dado desta página é a rede de influência das cidades de Pernambuco (REGIC 2018, IBGE), a mesma da <a href="gallery.html#regic-redes">galeria</a>, com uma categoria por ligação (<a href="../data/regic_pe_redes.json"><code>regic_pe_redes.json</code></a>): o centro regional a que o município de origem pertence na hierarquia da REGIC. São ${geo.metrics.places} lugares, ${c.nf(geo.accounting.pairs)} pares e ${cats.length} redes. As figuras usam <code>k = 1</code>, o enquadramento no contorno do estado e <code>max_categories: 12</code>, para que nenhuma rede vá para “other”. O volume encaminhado de cada categoria, em pessoas-equivalentes, como a legenda o conta (cada par uma vez):`,
    `The data of this page is the network of urban influence in Pernambuco (REGIC 2018, IBGE), the same as in the <a href="gallery.html#regic-redes">gallery</a>, with one category per link (<a href="../data/regic_pe_redes.json"><code>regic_pe_redes.json</code></a>): the regional centre that the origin municipality belongs to in the REGIC hierarchy. That is ${geo.metrics.places} places, ${c.nf(geo.accounting.pairs)} pairs and ${cats.length} networks. The figures use <code>k = 1</code>, the frame on the state outline and <code>max_categories: 12</code>, so that no network goes to “other”. The routed volume of each category, in person-equivalents, as the legend counts it (each pair once):`,
    `Los datos de esta página son la red de influencia de las ciudades de Pernambuco (REGIC 2018, IBGE), la misma de la <a href="gallery.html#regic-redes">galería</a>, con una categoría por vínculo (<a href="../data/regic_pe_redes.json"><code>regic_pe_redes.json</code></a>): el centro regional al que pertenece el municipio de origen en la jerarquía de la REGIC. Son ${geo.metrics.places} lugares, ${c.nf(geo.accounting.pairs)} pares y ${cats.length} redes. Las figuras usan <code>k = 1</code>, el encuadre en el contorno del estado y <code>max_categories: 12</code>, para que ninguna red vaya a «otros». El volumen enrutado de cada categoría, en personas equivalentes, tal como lo cuenta la leyenda (cada par una vez):`,
    `Les données de cette page sont le réseau d’influence des villes du Pernambouc (REGIC 2018, IBGE), le même que dans la <a href="gallery.html#regic-redes">galerie</a>, avec une catégorie par lien (<a href="../data/regic_pe_redes.json"><code>regic_pe_redes.json</code></a>) : le centre régional auquel la commune d’origine appartient dans la hiérarchie de la REGIC. Cela fait ${geo.metrics.places} lieux, ${c.nf(geo.accounting.pairs)} paires et ${cats.length} réseaux. Les figures utilisent <code>k = 1</code>, le cadrage sur le contour de l’État et <code>max_categories: 12</code>, pour qu’aucun réseau ne passe dans « autres ». Le volume acheminé de chaque catégorie, en équivalents-personnes, tel que la légende le compte (chaque paire une fois) :`,
  )}</p>
<div class="table"><table>
<thead><tr><th scope="col"><code>legend.categories[].id</code></th><th scope="col" class="n">total</th><th scope="col" class="n">${t("parcela", "share", "fracción", "part")}</th></tr></thead>
<tbody>${catRows}</tbody></table></div>
<p class="small">${t(
    "“Centros de outros estados” junta as ligações de municípios cujo centro regional fica fora de Pernambuco. As cores das figuras são as da galeria (<code>line_colours</code>, uma por rede); a seção 7 mostra a paleta padrão.",
    "“Centros de outros estados” (centres in other states) gathers the links of municipalities whose regional centre lies outside Pernambuco. The colours of the figures are the gallery's (<code>line_colours</code>, one per network); section 7 shows the default palette.",
    "«Centros de outros estados» (centros de otros estados) reúne los vínculos de municipios cuyo centro regional queda fuera de Pernambuco. Los colores de las figuras son los de la galería (<code>line_colours</code>, uno por red); la sección 7 muestra la paleta predeterminada.",
    "« Centros de outros estados » (centres d’autres États) regroupe les liens des communes dont le centre régional se trouve hors du Pernambouc. Les couleurs des figures sont celles de la galerie (<code>line_colours</code>, une par réseau) ; la section 7 montre la palette par défaut.",
  )}</p>
</div>
${grid(c, [
    ["l-off", { title: t("<code>lines: \"off\"</code>: os corredores", "<code>lines: \"off\"</code>: the corridors", "<code>lines: \"off\"</code>: los corredores", "<code>lines: \"off\"</code> : les corridors") }],
    ["l-geo", { title: t("<code>lines: \"auto\"</code> (padrão): as linhas", "<code>lines: \"auto\"</code> (default): the lines", "<code>lines: \"auto\"</code> (predeterminado): las líneas", "<code>lines: \"auto\"</code> (par défaut) : les lignes"), lines: true }],
  ], 2)}

<div class="prose">
<h2 id="loads">2. ${t("A carga por categoria", "The load by category", "La carga por categoría", "La charge par catégorie")}</h2>
<p>${t(
    "O encaminhamento é o de sempre: cada par segue o caminho mais curto do esqueleto. A diferença é que a carga de cada trecho é guardada também por categoria. Cada trecho do <code>FlowSpec</code> ganha <code>lines</code>: uma entrada por categoria que passa por ele, com a carga em cada sentido. As cargas das linhas de um trecho somam exatamente <code>flow_ab</code> e <code>flow_ba</code> do trecho.",
    "Routing is the usual one: every pair follows the shortest path of the skeleton. The difference is that each segment's load is also kept by category. Every segment of the <code>FlowSpec</code> gets <code>lines</code>: one entry per category that runs on it, with the load each way. The loads of a segment's lines add up exactly to the segment's <code>flow_ab</code> and <code>flow_ba</code>.",
    "El enrutamiento es el de siempre: cada par sigue el camino más corto del esqueleto. La diferencia es que la carga de cada tramo se guarda también por categoría. Cada tramo del <code>FlowSpec</code> recibe <code>lines</code>: una entrada por cada categoría que pasa por él, con la carga en cada sentido. Las cargas de las líneas de un tramo suman exactamente el <code>flow_ab</code> y el <code>flow_ba</code> del tramo.",
    "L’acheminement est le même que d’habitude : chaque paire suit le plus court chemin du squelette. La différence est que la charge de chaque tronçon est aussi conservée par catégorie. Chaque tronçon du <code>FlowSpec</code> reçoit <code>lines</code> : une entrée par catégorie qui l’emprunte, avec la charge dans chaque sens. Les charges des lignes d’un tronçon totalisent exactement les <code>flow_ab</code> et <code>flow_ba</code> du tronçon.",
  )}</p>
<p>${t(
    `O trecho mais carregado entre os que têm mais linhas nesta rede, ${c.esc(seg.a)} – ${c.esc(seg.b)}:`,
    `The most loaded of the segments with the most lines in this network, ${c.esc(seg.a)} – ${c.esc(seg.b)}:`,
    `El más cargado de los tramos con más líneas en esta red, ${c.esc(seg.a)} – ${c.esc(seg.b)}:`,
    `Le plus chargé des tronçons qui ont le plus de lignes dans ce réseau, ${c.esc(seg.a)} – ${c.esc(seg.b)} :`,
  )}</p>
<figure>${segmentDiagram(t, seg)}<figcaption>${t(
    "A ordem de <code>lines</code> é <b>da esquerda para a direita de quem vai de <code>a</code> para <code>b</code></b> (coordenadas com y para cima). Num trecho desenhado de oeste para leste, a primeira linha é a de cima.",
    "The order of <code>lines</code> is <b>left to right for a traveller going from <code>a</code> to <code>b</code></b> (coordinates y up). On a segment drawn west to east, the first line is the northernmost.",
    "El orden de <code>lines</code> es <b>de izquierda a derecha para quien va de <code>a</code> a <code>b</code></b> (coordenadas con y hacia arriba). En un tramo dibujado de oeste a este, la primera línea es la de arriba.",
    "L’ordre de <code>lines</code> va <b>de gauche à droite pour qui va de <code>a</code> vers <code>b</code></b> (coordonnées avec y vers le haut). Sur un tronçon dessiné d’ouest en est, la première ligne est celle du haut.",
  )}</figcaption></figure>
<div class="table"><table>
<thead><tr><th scope="col" class="n">#</th><th scope="col">${t("categoria", "category", "categoría", "catégorie")}</th><th scope="col" class="n">flow_ab</th><th scope="col" class="n">flow_ba</th><th scope="col" class="n">next_a</th><th scope="col" class="n">next_b</th></tr></thead>
<tbody>${segRows}<tr><td></td><td><b>${t("trecho", "segment", "tramo", "tronçon")}</b></td><td class="n"><b>${c.nf(seg.flow_ab)}</b></td><td class="n"><b>${c.nf(seg.flow_ba)}</b></td><td></td><td></td></tr></tbody></table></div>
<p class="small">${t(
    `Soma das linhas: ${c.nf(sum("flow_ab"))} e ${c.nf(sum("flow_ba"))}. <code>next_a</code> e <code>next_b</code> contam os trechos em que a linha continua em cada ponta (as listas estão no JSON abaixo); onde a linha termina, o campo não aparece.`,
    `Sum of the lines: ${c.nf(sum("flow_ab"))} and ${c.nf(sum("flow_ba"))}. <code>next_a</code> and <code>next_b</code> count the segments into which the line continues at each end (the lists are in the JSON below); where the line ends, the field is absent.`,
    `Suma de las líneas: ${c.nf(sum("flow_ab"))} y ${c.nf(sum("flow_ba"))}. <code>next_a</code> y <code>next_b</code> cuentan los tramos en los que la línea continúa en cada extremo (las listas están en el JSON de abajo); donde la línea termina, el campo no aparece.`,
    `Somme des lignes : ${c.nf(sum("flow_ab"))} et ${c.nf(sum("flow_ba"))}. <code>next_a</code> et <code>next_b</code> comptent les tronçons dans lesquels la ligne continue à chaque extrémité (les listes sont dans le JSON ci-dessous) ; là où la ligne s’arrête, le champ est absent.`,
  )}</p>
${c.code(segJson)}
<p>${t(
    "A legenda ganha <code>legend.categories</code> (<code>id</code>, <code>label</code>, <code>total</code>) e as métricas, <code>line_crossings</code>. As categorias além de <code>max_categories</code> (8 por padrão, “outros” incluído) e os fluxos sem categoria vão para a categoria de <code>id</code> vazio, “other”.",
    "The legend gets <code>legend.categories</code> (<code>id</code>, <code>label</code>, <code>total</code>) and the metrics, <code>line_crossings</code>. The categories beyond <code>max_categories</code> (8 by default, “other” included) and the flows without a category go to the category with an empty <code>id</code>, “other”.",
    "La leyenda recibe <code>legend.categories</code> (<code>id</code>, <code>label</code>, <code>total</code>) y las métricas, <code>line_crossings</code>. Las categorías que superan <code>max_categories</code> (8 por defecto, «otros» incluido) y los flujos sin categoría van a la categoría de <code>id</code> vacío, «otros».",
    "La légende reçoit <code>legend.categories</code> (<code>id</code>, <code>label</code>, <code>total</code>) et les métriques, <code>line_crossings</code>. Les catégories au-delà de <code>max_categories</code> (8 par défaut, « autres » compris) et les flux sans catégorie vont dans la catégorie à <code>id</code> vide, « autres ».",
  )}</p>

<h2 id="order">3. ${t("A ordem das linhas e o que é um cruzamento", "The order of the lines, and what a crossing is", "El orden de las líneas y qué es un cruce", "L’ordre des lignes, et ce qu’est un croisement")}</h2>
<p>${t(
    "Em cada trecho as linhas podem ir em qualquer ordem; a biblioteca escolhe a que faz as linhas se cruzarem o menos possível nos nós (o problema de minimizar cruzamentos de linhas de metrô, MLCM, com a condição de periferia). As definições são exatas e se leem no spec:",
    "On each segment the lines may go in any order; the library chooses the one that makes the lines cross as little as possible at the nodes (the metro-line crossing minimization problem, MLCM, with the periphery condition). The definitions are exact and can be read from the spec:",
    "En cada tramo las líneas pueden ir en cualquier orden; la biblioteca elige el que hace que las líneas se crucen lo menos posible en los nodos (el problema de minimizar cruces de líneas de metro, MLCM, con la condición de periferia). Las definiciones son exactas y se leen en el spec:",
    "Sur chaque tronçon, les lignes peuvent aller dans n’importe quel ordre ; la bibliothèque choisit celui qui fait se croiser les lignes le moins possible aux nœuds (le problème de minimisation des croisements de lignes de métro, MLCM, avec la condition de périphérie). Les définitions sont exactes et se lisent dans le spec :",
  )}</p>
<ul>
<li>${t(
    "Uma linha <b>continua</b> por um nó <code>v</code> entre os trechos <code>s</code> e <code>t</code> quando algum par encaminhado daquela categoria passa por <code>s</code>, <code>v</code>, <code>t</code>. É o que <code>next_a</code> e <code>next_b</code> registram.",
    "A line <b>continues</b> through a node <code>v</code> between the segments <code>s</code> and <code>t</code> when some routed pair of that category runs through <code>s</code>, <code>v</code>, <code>t</code>. That is what <code>next_a</code> and <code>next_b</code> record.",
    "Una línea <b>continúa</b> por un nodo <code>v</code> entre los tramos <code>s</code> y <code>t</code> cuando algún par enrutado de esa categoría pasa por <code>s</code>, <code>v</code>, <code>t</code>. Es lo que registran <code>next_a</code> y <code>next_b</code>.",
    "Une ligne <b>continue</b> à travers un nœud <code>v</code> entre les tronçons <code>s</code> et <code>t</code> lorsqu’une paire acheminée de cette catégorie passe par <code>s</code>, <code>v</code>, <code>t</code>. C’est ce qu’enregistrent <code>next_a</code> et <code>next_b</code>.",
  )}</li>
<li>${t(
    "Num círculo pequeno em volta de <code>v</code>, as pontas das linhas são as <b>portas</b>, na ordem dos trechos em volta do nó. Cada continuação é uma <b>corda</b> entre duas portas. Duas cordas <b>se cruzam</b> quando as suas quatro portas são distintas e se alternam no círculo. O número de cruzamentos é a soma, em todos os nós, dos pares de cordas que se cruzam.",
    "On a small circle around <code>v</code>, the ends of the lines are the <b>ports</b>, in the order of the segments around the node. Each continuation is a <b>chord</b> between two ports. Two chords <b>cross</b> when their four ports are distinct and alternate around the circle. The number of crossings is the sum, over every node, of the pairs of chords that cross.",
    "En un círculo pequeño alrededor de <code>v</code>, los extremos de las líneas son los <b>puertos</b>, en el orden de los tramos alrededor del nodo. Cada continuación es una <b>cuerda</b> entre dos puertos. Dos cuerdas <b>se cruzan</b> cuando sus cuatro puertos son distintos y se alternan en el círculo. El número de cruces es la suma, en todos los nodos, de los pares de cuerdas que se cruzan.",
    "Sur un petit cercle autour de <code>v</code>, les extrémités des lignes sont les <b>ports</b>, dans l’ordre des tronçons autour du nœud. Chaque continuation est une <b>corde</b> entre deux ports. Deux cordes <b>se croisent</b> lorsque leurs quatre ports sont distincts et alternent sur le cercle. Le nombre de croisements est la somme, sur tous les nœuds, des couples de cordes qui se croisent.",
  )}</li>
</ul>
<figure>${chordsDiagram(t)}<figcaption>${t(
    "A condição de periferia: quem vai sair do feixe para um lado deve vir por esse lado. Há também cruzamentos forçados, entre cordas de quatro trechos diferentes, que nenhuma ordem evita.",
    "The periphery condition: a line that is going to leave the bundle on one side should arrive on that side. There are also forced crossings, between chords on four different segments, that no order avoids.",
    "La condición de periferia: la línea que va a salir del haz por un lado debe llegar por ese lado. También hay cruces forzados, entre cuerdas de cuatro tramos distintos, que ningún orden evita.",
    "La condition de périphérie : une ligne qui va quitter le faisceau d’un côté doit arriver de ce côté. Il existe aussi des croisements forcés, entre cordes de quatre tronçons différents, qu’aucun ordre n’évite.",
  )}</figcaption></figure>
<p>${t(
    `O algoritmo parte de duas ordens iniciais (uma trivial e uma por travessia das cadeias de trechos, das mais carregadas às menos), melhora cada uma por descida em blocos (a melhor ordem de um trecho, com todo o resto fixo, é resolvida exatamente) e por trocas de duas linhas ao longo de um feixe inteiro, e fica com a de menos cruzamentos. Nos testes, em instâncias minúsculas aleatórias, chega ao ótimo em 99% dos casos. Nesta rede: <b>${c.nf(geo.metrics.line_crossings)} cruzamentos</b> com ${geo.lines} linhas em ${geo.metrics.segments} trechos; o desenho de posições fixas da seção 5 herda a mesma ordem e aqui tem os mesmos ${c.nf(esq.metrics.line_crossings)}.`,
    `The algorithm starts from two orders (a trivial one and a traversal of the chains of segments, from the most to the least loaded), improves each one by block descent (the best order of one segment, with everything else fixed, is solved exactly) and by swapping two lines along a whole bundle, and keeps the one with fewer crossings. In the tests, on tiny random instances, it reaches the optimum in 99% of the cases. In this network: <b>${c.nf(geo.metrics.line_crossings)} crossings</b> with ${geo.lines} lines on ${geo.metrics.segments} segments; the pinned drawing of section 5 inherits the same order and here has the same ${c.nf(esq.metrics.line_crossings)}.`,
    `El algoritmo parte de dos órdenes iniciales (uno trivial y otro por recorrido de las cadenas de tramos, de las más cargadas a las menos), mejora cada uno por descenso por bloques (el mejor orden de un tramo, con todo lo demás fijo, se resuelve de forma exacta) y por intercambios de dos líneas a lo largo de todo un haz, y se queda con el de menos cruces. En las pruebas, con instancias minúsculas aleatorias, alcanza el óptimo en el 99% de los casos. En esta red: <b>${c.nf(geo.metrics.line_crossings)} cruces</b> con ${geo.lines} líneas en ${geo.metrics.segments} tramos; el dibujo de posiciones fijas de la sección 5 hereda el mismo orden y aquí tiene los mismos ${c.nf(esq.metrics.line_crossings)}.`,
    `L’algorithme part de deux ordres initiaux (un ordre trivial et un parcours des chaînes de tronçons, des plus chargées aux moins chargées), améliore chacun par descente par blocs (le meilleur ordre d’un tronçon, tout le reste étant fixé, est résolu exactement) et par échanges de deux lignes le long d’un faisceau entier, puis garde celui qui a le moins de croisements. Dans les tests, sur de minuscules instances aléatoires, il atteint l’optimum dans 99% des cas. Dans ce réseau : <b>${c.nf(geo.metrics.line_crossings)} croisements</b> avec ${geo.lines} lignes sur ${geo.metrics.segments} tronçons ; le dessin à positions fixes de la section 5 hérite du même ordre et en a ici les mêmes ${c.nf(esq.metrics.line_crossings)}.`,
  )}</p>

<h2 id="connectors">4. ${t("Conectores nos nós", "Connectors at the nodes", "Conectores en los nodos", "Connecteurs aux nœuds")}</h2>
<p>${t(
    "Para a linha parecer contínua, cada faixa que continua é recuada antes do nó, para além do feixe mais largo ali, e um conector a liga à mesma categoria no trecho seguinte. O conector fica sobre um contorno da cor do papel, de modo que uma linha que cruza outra num nó aparece cortada com limpeza, e passa por baixo do símbolo do lugar. Uma linha que termina num lugar converge numa curva até o centro do símbolo. Uma linha que para num lugar e também segue ganha ali um ramo até o centro quando o que para é ao menos 5% do seu volume no trecho; é um ramo só por linha e lugar, o do trecho em que ela mais para (no empate, o trecho de menor índice).",
    "For a line to look continuous, every lane that continues is trimmed back before the node, past the widest bundle there, and a connector joins it to the same category on the next segment. The connector lies on a casing of paper colour, so that a line crossing another at a node shows a clean cut, and it runs under the place symbol. A line that ends at a place converges in a curve to the centre of the symbol. A line that stops at a place and also goes on gets a branch into the centre there when what stops is at least 5% of its volume on the segment; there is one branch per line and place, from the segment where it stops the most (on a tie, the segment with the lowest index).",
    "Para que la línea parezca continua, cada carril que continúa se recorta antes del nodo, más allá del haz más ancho que llega allí, y un conector lo une a la misma categoría en el tramo siguiente. El conector va sobre un contorno del color del papel, de modo que una línea que cruza otra en un nodo aparece cortada con limpieza, y pasa por debajo del símbolo del lugar. Una línea que termina en un lugar converge en una curva hasta el centro del símbolo. Una línea que se detiene en un lugar y también sigue recibe allí un ramal hasta el centro cuando lo que se detiene es al menos el 5% de su volumen en el tramo; hay un solo ramal por línea y lugar, el del tramo en que más se detiene (en caso de empate, el tramo de menor índice).",
    "Pour qu’une ligne paraisse continue, chaque voie qui continue est raccourcie avant le nœud, au-delà du faisceau le plus large qui y arrive, et un connecteur la relie à la même catégorie sur le tronçon suivant. Le connecteur repose sur un liseré couleur papier, de sorte qu’une ligne qui en croise une autre à un nœud apparaît nettement coupée, et il passe sous le symbole du lieu. Une ligne qui se termine en un lieu converge en courbe jusqu’au centre du symbole. Une ligne qui s’arrête en un lieu et continue aussi y reçoit une branche jusqu’au centre lorsque ce qui s’arrête fait au moins 5 % de son volume sur le tronçon ; il y a une seule branche par ligne et par lieu, celle du tronçon où elle s’arrête le plus (en cas d’égalité, le tronçon d’indice le plus petit).",
  )}</p>
<figure>${connectorDiagram(t)}<figcaption>${t(
    "Com <code>corners: \"mitre\"</code> o conector é o canto em que as duas faixas se encontram; nos demais, uma curva tangente às duas.",
    "With <code>corners: \"mitre\"</code> the connector is the corner where the two lanes meet; otherwise a curve tangent to both.",
    "Con <code>corners: \"mitre\"</code> el conector es la esquina donde se encuentran los dos carriles; en los demás casos, una curva tangente a ambos.",
    "Avec <code>corners: \"mitre\"</code>, le connecteur est l’angle où les deux voies se rejoignent ; sinon, une courbe tangente aux deux.",
  )}</figcaption></figure>
</div>
<div class="prose">
<p class="small">${t(
    "Os cantos (<code>corners</code>) valem também para as linhas; as figuras de <a href=\"styles.html#corners\">Estilos</a> mostram cada um.",
    "The corners (<code>corners</code>) apply to the lines too; the figures of <a href=\"styles.html#corners\">Styles</a> show each one.",
    "Las esquinas (<code>corners</code>) valen también para las líneas; las figuras de <a href=\"styles.html#corners\">Estilos</a> muestran cada una.",
    "Les angles (<code>corners</code>) valent aussi pour les lignes ; les figures de <a href=\"styles.html#corners\">Styles</a> les montrent un par un.",
  )}</p>
</div>

<div class="prose">
<h2 id="maps">5. ${t("Geográfico e esquemático", "Geographic and schematic", "Geográfico y esquemático", "Géographique et schématique")}</h2>
<p>${t(
    "As mesmas linhas da seção 1, agora com posições fixas (<code>schematic_options: {pin: true}</code>, <code>--pin</code>): cada município fica no seu ponto do mapa e os trechos dobram em 0°, 45° e 90°, com cantos suaves. O desenho esquemático é uma cópia do spec geográfico com outras posições: herda as linhas na mesma ordem, que continua certa porque o traçado preserva a ordem dos trechos em volta de cada nó. É a figura da <a href=\"gallery.html#regic-redes\">galeria</a>.",
    "The same lines as in section 1, now pinned (<code>schematic_options: {pin: true}</code>, <code>--pin</code>): every municipality stays at its point of the map and the segments bend at 0°, 45° and 90°, with smooth corners. The schematic spec is a copy of the geographic one with other positions: it inherits the lines in the same order, which stays right because the layout keeps the order of the segments around every node. It is the figure of the <a href=\"gallery.html#regic-redes\">gallery</a>.",
    "Las mismas líneas de la sección 1, ahora con posiciones fijas (<code>schematic_options: {pin: true}</code>, <code>--pin</code>): cada municipio queda en su punto del mapa y los tramos se quiebran a 0°, 45° y 90°, con esquinas suaves. El esquemático es una copia del spec geográfico con otras posiciones: hereda las líneas en el mismo orden, que sigue siendo correcto porque el trazado conserva el orden de los tramos alrededor de cada nodo. Es la figura de la <a href=\"gallery.html#regic-redes\">galería</a>.",
    "Les mêmes lignes qu’à la section 1, cette fois à positions fixes (<code>schematic_options: {pin: true}</code>, <code>--pin</code>) : chaque commune reste à son point de la carte et les tronçons coudent à 0°, 45° et 90°, avec des angles adoucis. Le spec schématique est une copie du spec géographique avec d’autres positions : il hérite des lignes dans le même ordre, qui reste juste parce que le tracé conserve l’ordre des tronçons autour de chaque nœud. C’est la figure de la <a href=\"gallery.html#regic-redes\">galerie</a>.",
  )}</p>
</div>
${card(c, "l-esq", { title: t("Posições fixas, cantos suaves", "Pinned, smooth corners", "Posiciones fijas, esquinas suaves", "Positions fixes, angles adoucis"), lines: true })}

<div class="prose">
<h2 id="width">6. ${t("Largura: fixa ou pelo volume", "Width: fixed or by volume", "Ancho: fijo o según el volumen", "Largeur : fixe ou selon le volume")}</h2>
<p>${t(
    "<code>line_width: \"fixed\"</code> (padrão): toda linha tem a largura da classe 1, como num mapa de metrô; o feixe engorda com o número de linhas, e o volume se lê nas dicas da página interativa, não na largura. <code>line_width: \"flow\"</code>: a largura da classe do trecho é repartida entre as linhas pelo volume de cada uma, nenhuma abaixo de 0,8 px, e a legenda mantém as classes. O padrão é <code>fixed</code> porque, em <code>flow</code>, três ou quatro linhas numa classe fina viram filetes cuja cor não se distingue.",
    "<code>line_width: \"fixed\"</code> (default): every line is as wide as class 1, as on a metro map; the bundle grows with the number of lines, and the volume is read in the interactive page's tooltips, not in the width. <code>line_width: \"flow\"</code>: the class width of the segment is shared among its lines by their volumes, none below 0.8 px, and the legend keeps the classes. The default is <code>fixed</code> because, in <code>flow</code>, three or four lines in a thin class become slivers whose colour cannot be told.",
    "<code>line_width: \"fixed\"</code> (predeterminado): todas las líneas tienen el ancho de la clase 1, como en un mapa de metro; el haz engorda con el número de líneas, y el volumen se lee en las ventanas emergentes de la página interactiva, no en el ancho. <code>line_width: \"flow\"</code>: el ancho de la clase del tramo se reparte entre sus líneas según el volumen de cada una, ninguna por debajo de 0,8 px, y la leyenda mantiene las clases. El predeterminado es <code>fixed</code> porque, con <code>flow</code>, tres o cuatro líneas en una clase fina se vuelven hilos cuyo color no se distingue.",
    "<code>line_width: \"fixed\"</code> (par défaut) : chaque ligne a la largeur de la classe 1, comme sur un plan de métro ; le faisceau s’élargit avec le nombre de lignes, et le volume se lit dans les infobulles de la page interactive, pas dans la largeur. <code>line_width: \"flow\"</code> : la largeur de classe du tronçon est répartie entre ses lignes selon leur volume, aucune sous 0,8 px, et la légende garde les classes. La valeur par défaut est <code>fixed</code> car, avec <code>flow</code>, trois ou quatre lignes dans une classe fine deviennent des filets dont on ne distingue plus la couleur.",
  )}</p>
</div>
${card(c, "l-flow-esq", { title: t("<code>line_width: \"flow\"</code>, posições fixas", "<code>line_width: \"flow\"</code>, pinned", "<code>line_width: \"flow\"</code>, posiciones fijas", "<code>line_width: \"flow\"</code>, positions fixes"), numbers: false })}

<div class="prose">
<h2 id="categories">7. ${t("Quantas categorias, e as cores", "How many categories, and the colours", "Cuántas categorías, y los colores", "Combien de catégories, et les couleurs")}</h2>
<p>${t(
    "<code>max_categories</code> (1 a 64, padrão 8) limita as categorias, “outros” incluído: as menores além do limite se fundem em “other”, desenhada em cinza. As cores vêm de uma paleta categórica segura para daltônicos, uma para o papel claro e outra para o escuro, na ordem de <code>legend.categories</code>; <code>line_colours</code> as troca, por índice (<code>#RGB</code> ou <code>#RRGGBB</code>; as categorias além da lista ficam com a paleta).",
    "<code>max_categories</code> (1 to 64, default 8) bounds the categories, “other” included: the smallest ones beyond the bound merge into “other”, drawn in grey. Colours come from a categorical palette safe for colour-blind readers, one for light paper and one for dark, in the order of <code>legend.categories</code>; <code>line_colours</code> replaces them, by index (<code>#RGB</code> or <code>#RRGGBB</code>; the categories beyond the list keep the palette).",
    "<code>max_categories</code> (de 1 a 64, 8 por defecto) limita las categorías, «otros» incluido: las menores más allá del límite se funden en «otros», dibujada en gris. Los colores vienen de una paleta categórica apta para daltónicos, una para el papel claro y otra para el oscuro, en el orden de <code>legend.categories</code>; <code>line_colours</code> los sustituye, por índice (<code>#RGB</code> o <code>#RRGGBB</code>; las categorías que exceden la lista conservan la paleta).",
    "<code>max_categories</code> (de 1 à 64, 8 par défaut) limite les catégories, « autres » compris : les plus petites au-delà de la limite fusionnent dans « autres », dessinée en gris. Les couleurs viennent d’une palette catégorielle adaptée aux daltoniens, une pour le papier clair et une pour le sombre, dans l’ordre de <code>legend.categories</code> ; <code>line_colours</code> les remplace, par indice (<code>#RGB</code> ou <code>#RRGGBB</code> ; les catégories au-delà de la liste gardent la palette).",
  )}</p>
</div>
<div class="table"><table class="palette">
<caption class="small">${t("A paleta das linhas (capítulo 7, “The lines mode”).", "The palette of the lines (chapter 7, “The lines mode”).", "La paleta de las líneas (capítulo 7, «The lines mode»).", "La palette des lignes (chapitre 7, « The lines mode »).")}</caption>
<thead><tr><th scope="col">${t("papel", "paper", "papel", "papier")}</th>${[1, 2, 3, 4, 5, 6, 7, 8].map((i) => `<th scope="col">${i}</th>`).join("")}<th scope="col">other</th></tr></thead>
<tbody>
<tr><td>${t("claro", "light", "claro", "clair")}</td>${["#0072B2", "#D55E00", "#009E73", "#882255", "#332288", "#AA4499", "#7A5500", "#1D1E20", "#80868D"].map((h) => `<td><span class="swatch" style="--c:${h}" aria-hidden="true"></span><code>${h}</code></td>`).join("")}</tr>
<tr><td>${t("escuro", "dark", "oscuro", "sombre")}</td>${["#56B4E9", "#E69F00", "#00B486", "#E08AC0", "#F0E442", "#F26B1D", "#7C83F0", "#F4F1EA", "#6B737B"].map((h) => `<td><span class="swatch on-dark" style="--c:${h}" aria-hidden="true"></span><code>${h}</code></td>`).join("")}</tr>
</tbody></table></div>
${card(c, "l-max4", {
    title: t("<code>max_categories: 4</code>, paleta padrão", "<code>max_categories: 4</code>, the default palette", "<code>max_categories: 4</code>, paleta predeterminada", "<code>max_categories: 4</code>, palette par défaut"),
    note: t(
      "Recife, Caruaru, Petrolina e “other”: as outras oito redes, em cinza.",
      "Recife, Caruaru, Petrolina and “other”: the other eight networks, in grey.",
      "Recife, Caruaru, Petrolina y «otros»: las otras ocho redes, en gris.",
      "Recife, Caruaru, Petrolina et « autres » : les huit autres réseaux, en gris.",
    ),
    lines: true,
  })}

<div class="prose">
<h2 id="limits">8. ${t("O que as linhas não dizem", "What the lines do not say", "Lo que las líneas no dicen", "Ce que les lignes ne disent pas")}</h2>
<ul>
<li>${t(
    "<b>Uma linha não é uma rota observada.</b> A linha laranja num corredor diz que pares daquela categoria foram encaminhados por ali pelo caminho mais curto do esqueleto, não que exista um serviço, uma linha de ônibus ou uma viagem real por aquele trecho. É a mesma agregação gráfica dos corredores, só que repartida.",
    "<b>A line is not an observed route.</b> The orange line on a corridor says that pairs of that category were routed there by the shortest path of the skeleton, not that a service, a bus line or a real trip runs along that segment. It is the same graphical aggregate as the corridors, only shared out.",
    "<b>Una línea no es una ruta observada.</b> La línea naranja en un corredor dice que pares de esa categoría se enrutaron por ahí por el camino más corto del esqueleto, no que exista un servicio, una línea de autobús o un viaje real por ese tramo. Es la misma agregación gráfica de los corredores, solo que repartida.",
    "<b>Une ligne n’est pas un itinéraire observé.</b> La ligne orange sur un corridor dit que des paires de cette catégorie y ont été acheminées par le plus court chemin du squelette, pas qu’un service, une ligne de bus ou un déplacement réel emprunte ce tronçon. C’est la même agrégation graphique que les corridors, simplement répartie.",
  )}</li>
<li>${t(
    "<b>A ordem minimiza cruzamentos por heurística.</b> O problema é NP-difícil em geral; o resultado não tem garantia de ótimo, só de não ser pior que a ordem inicial trivial. Cruzamentos forçados (cordas em quatro trechos diferentes) são contados e não podem ser removidos. O peso das linhas não entra: todo cruzamento conta 1.",
    "<b>The order minimizes crossings by a heuristic.</b> The problem is NP-hard in general; the result is not guaranteed optimal, only no worse than the trivial starting order. Forced crossings (chords on four different segments) are counted and cannot be removed. The weight of the lines plays no role: every crossing counts 1.",
    "<b>El orden minimiza los cruces mediante una heurística.</b> El problema es NP-difícil en general; no se garantiza que el resultado sea óptimo, solo que no sea peor que el orden inicial trivial. Los cruces forzados (cuerdas en cuatro tramos distintos) se cuentan y no pueden eliminarse. El peso de las líneas no interviene: todo cruce cuenta 1.",
    "<b>L’ordre minimise les croisements par une heuristique.</b> Le problème est NP-difficile en général ; le résultat n’est pas garanti optimal, seulement pas pire que l’ordre initial trivial. Les croisements forcés (cordes sur quatre tronçons différents) sont comptés et ne peuvent pas être supprimés. Le poids des lignes n’intervient pas : tout croisement compte pour 1.",
  )}</li>
<li>${t(
    "Onde muitas linhas se cruzam num nó (quatro trechos ou mais, com várias linhas cada), os conectores se emaranham sob o símbolo; a continuidade existe, mas o olho só a segue com o destaque de uma linha na página interativa. Num centro geográfico denso, trechos curtos podem ficar escondidos sob os símbolos. Rótulos não caem sobre um feixe nem sobre um conector (regra L3 do capítulo 7): o lugar sem posição livre ao lado tenta uma linha de chamada, e, sem nenhuma, fica sem rótulo (contado na linha de honestidade).",
    "Where many lines cross at one node (four segments or more, several lines each), the connectors tangle under the symbol; continuity is there, but the eye only follows it with the line highlight of the interactive page. In a dense geographic centre, short segments can hide under the symbols. Labels never sit on a bundle or a connector (rule L3 of chapter 7): a place with no free position beside it tries a leader line and, with none, goes unlabelled (counted in the honesty line).",
    "Donde muchas líneas se cruzan en un nodo (cuatro tramos o más, con varias líneas cada uno), los conectores se enredan bajo el símbolo; la continuidad existe, pero el ojo solo la sigue resaltando una línea en la página interactiva. En un centro geográfico denso, los tramos cortos pueden quedar ocultos bajo los símbolos. Los rótulos nunca caen sobre un haz ni sobre un conector (regla L3 del capítulo 7): el lugar sin posición libre al lado prueba una línea de referencia y, si no hay ninguna, se queda sin rótulo (contado en la línea de honestidad).",
    "Là où beaucoup de lignes se croisent en un nœud (quatre tronçons ou plus, avec plusieurs lignes chacun), les connecteurs s’enchevêtrent sous le symbole ; la continuité existe, mais l’œil ne la suit qu’avec la mise en évidence d’une ligne dans la page interactive. Dans un centre géographique dense, des tronçons courts peuvent se cacher sous les symboles. Les étiquettes ne se posent jamais sur un faisceau ni sur un connecteur (règle L3 du chapitre 7) : un lieu sans position libre à côté essaie une ligne de rappel et, à défaut, reste sans étiquette (compté dans la ligne d’honnêteté).",
  )}</li>
<li>${t(
    "As linhas ocupam a largura do corredor: com linhas desenhadas, <code>directions: \"split\"</code>, <code>direction_colours</code> e <code>stroke: \"rails\"</code> são ignorados (a linha de comando recusa a combinação e pede <code>--lines off</code>). A saída TikZ desenha as linhas como o SVG, da mesma cena (<a href=\"reference.html#tikz-compare\">comparação</a>).",
    "The lines take the width of the corridor: with lines drawn, <code>directions: \"split\"</code>, <code>direction_colours</code> and <code>stroke: \"rails\"</code> are ignored (the command line refuses the combination and asks for <code>--lines off</code>). The TikZ output draws the lines as the SVG does, from the same scene (<a href=\"reference.html#tikz-compare\">comparison</a>).",
    "Las líneas ocupan el ancho del corredor: con líneas dibujadas, <code>directions: \"split\"</code>, <code>direction_colours</code> y <code>stroke: \"rails\"</code> se ignoran (la línea de comandos rechaza la combinación y pide <code>--lines off</code>). La salida TikZ dibuja las líneas igual que el SVG, a partir de la misma escena (<a href=\"reference.html#tikz-compare\">comparación</a>).",
    "Les lignes occupent la largeur du corridor : quand des lignes sont dessinées, <code>directions: \"split\"</code>, <code>direction_colours</code> et <code>stroke: \"rails\"</code> sont ignorés (la ligne de commande refuse la combinaison et demande <code>--lines off</code>). La sortie TikZ dessine les lignes comme le SVG, à partir de la même scène (<a href=\"reference.html#tikz-compare\">comparaison</a>).",
  )}</li>
</ul>
<p>${t(
    "Na página interativa (<code>html: true</code>), a dica de cada trecho lista as categorias e um clique numa categoria da legenda destaca a linha na rede toda. Experimente no <a href=\"playground.html\">navegador</a>, com o exemplo “cidade com modos”.",
    "In the interactive page (<code>html: true</code>), each segment's tooltip lists the categories and a click on a category of the legend highlights the line across the network. Try it in the <a href=\"playground.html\">browser</a>, with the example “city with modes”.",
    "En la página interactiva (<code>html: true</code>), la descripción emergente de cada tramo enumera las categorías y un clic en una categoría de la leyenda resalta la línea en toda la red. Pruébalo en el <a href=\"playground.html\">navegador</a>, con el ejemplo «ciudad con modos».",
    "Dans la page interactive (<code>html: true</code>), l’infobulle de chaque tronçon énumère les catégories, et un clic sur une catégorie de la légende met la ligne en évidence dans tout le réseau. Essayez-le dans le <a href=\"playground.html\">navigateur</a>, avec l’exemple « ville avec modes ».",
  )}</p>
</div>
`;
  return {
    title: t("Linhas por categoria", "Lines by category", "Líneas por categoría", "Lignes par catégorie"),
    description: t(
      "O modo linhas do milkflow: uma linha por categoria ao longo dos corredores, a ordem que minimiza cruzamentos, conectores, larguras e cores.",
      "The lines mode of milkflow: one line per category along the corridors, the order that minimizes crossings, connectors, widths and colours.",
      "El modo líneas de milkflow: una línea por categoría a lo largo de los corredores, el orden que minimiza los cruces, conectores, anchos y colores.",
      "Le mode lignes de milkflow : une ligne par catégorie le long des corridors, l’ordre qui minimise les croisements, les connecteurs, les largeurs et les couleurs.",
    ),
    body,
  };
}
