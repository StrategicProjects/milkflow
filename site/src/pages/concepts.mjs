// Concept diagrams drawn by hand (what the code cannot draw: the eight
// directions, a turn, the rules of the schematic layout, the star whose
// loads hide the pairs). Inline SVG; colours come from the page's CSS
// classes, so they follow the light and dark schemes.
import { esc } from "../util.mjs";

const R2 = Math.SQRT1_2;
const DIRS = [
  [1, 0],
  [R2, -R2],
  [0, -1],
  [-R2, -R2],
  [-1, 0],
  [-R2, R2],
  [0, 1],
  [R2, R2],
]; // screen coordinates, y down; 0 = E, counter-clockwise
const NAMES = ["E", "NE", "N", "NW", "W", "SW", "S", "SE"];

function svg(w, h, title, body) {
  return `<svg class="concept" viewBox="0 0 ${w} ${h}" role="img" aria-label="${esc(title)}"><title>${esc(title)}</title>${body}</svg>`;
}
const f = (v) => (Math.round(v * 10) / 10).toString();
const station = (x, y, r = 5) => `<circle cx="${f(x)}" cy="${f(y)}" r="${r}" class="ink fill-paper" stroke-width="1.6"/>`;
const seg = (x1, y1, x2, y2, cls = "acc", w = 4, extra = "") =>
  `<line x1="${f(x1)}" y1="${f(y1)}" x2="${f(x2)}" y2="${f(y2)}" class="${cls}" stroke-width="${w}" stroke-linecap="round"${extra}/>`;
const poly = (pts, cls = "acc", w = 4, extra = "") =>
  `<polyline points="${pts.map((p) => f(p[0]) + "," + f(p[1])).join(" ")}" fill="none" class="${cls}" stroke-width="${w}" stroke-linejoin="round" stroke-linecap="round"${extra}/>`;
const text = (x, y, s, cls = "", anchor = "middle", size = 12) =>
  `<text x="${f(x)}" y="${f(y)}" text-anchor="${anchor}" font-size="${size}"${cls ? ` class="${cls}"` : ""}>${esc(s)}</text>`;
const mark = (x, y, ok) => text(x, y + 2, ok ? "✓" : "✗", ok ? "" : "acc", "middle", 22);

/** The eight directions and the sector boundaries at 22.5° + k·45°. */
export function directions(t) {
  const cx = 130,
    cy = 120,
    r = 78;
  let b = "";
  for (let k = 0; k < 8; k++) {
    const a = ((22.5 + 45 * k) * Math.PI) / 180;
    b += seg(cx, cy, cx + (r + 18) * Math.cos(a), cy - (r + 18) * Math.sin(a), "soft", 1, ' stroke-dasharray="3 3"');
  }
  DIRS.forEach(([dx, dy], i) => {
    b += seg(cx, cy, cx + r * dx, cy + r * dy, i === 0 ? "acc" : "ink", i === 0 ? 3.5 : 2);
    b += text(cx + (r + 16) * dx, cy + (r + 16) * dy + 4, `${i} ${NAMES[i]}`, "", "middle", 11);
  });
  b += station(cx, cy, 6);
  return svg(
    260,
    240,
    t(
      "As oito direções, numeradas no sentido anti-horário a partir do leste; as linhas tracejadas separam os setores, a 22,5° + k·45°.",
      "The eight directions, numbered counter-clockwise from east; the dashed lines separate the sectors, at 22.5° + k·45°.",
      "Las ocho direcciones, numeradas en sentido antihorario a partir del este; las líneas discontinuas separan los sectores, a 22,5° + k·45°.",
      "Les huit directions, numérotées dans le sens antihoraire à partir de l’est ; les tirets séparent les secteurs, à 22,5° + k·45°.",
    ),
    b,
  );
}

/** The bend cost β at a node: 0, 1, 2, 3 for 180°, 135°, 90°, 45°. */
export function bendCost(t) {
  let b = "";
  [4, 3, 2, 1].forEach((d, i) => {
    const cx = 40 + i * 75,
      cy = 52;
    const [ax, ay] = DIRS[4];
    const [bx, by] = DIRS[(4 + d) % 8];
    b += seg(cx, cy, cx + 30 * ax, cy + 30 * ay, "acc", 4);
    b += seg(cx, cy, cx + 30 * bx, cy + 30 * by, "acc", 4);
    b += station(cx, cy, 4.5);
    b += text(cx, 108, `${45 * d}°`, "soft", "middle", 11);
    b += text(cx, 126, `β = ${4 - d}`, "", "middle", 12);
  });
  return svg(
    300,
    135,
    t(
      "Custo de dobra num nó: 0 para trechos alinhados (180°), 1 para 135°, 2 para 90°, 3 para 45°.",
      "Bend cost at a node: 0 for aligned segments (180°), 1 for 135°, 2 for 90°, 3 for 45°.",
      "Costo de quiebre en un nodo: 0 para tramos alineados (180°), 1 para 135°, 2 para 90°, 3 para 45°.",
      "Coût de coude en un nœud : 0 pour des tronçons alignés (180°), 1 pour 135°, 2 pour 90°, 3 pour 45°.",
    ),
    b,
  );
}

/** A turn: the volume that continues through v from {a, v} to {v, b}. */
export function turn(t) {
  const v = [130, 80],
    a = [30, 120],
    bb = [235, 40],
    c = [150, 170];
  let s = "";
  s += seg(v[0], v[1], c[0], c[1], "soft", 3);
  s += poly([a, v, bb], "acc", 6);
  s += station(...a) + station(...bb) + station(...c) + station(v[0], v[1], 6);
  s += text(a[0], a[1] + 22, "a") + text(bb[0], bb[1] - 12, "b") + text(c[0] + 14, c[1] + 4, "c", "", "start") + text(v[0] - 6, v[1] - 12, "v");
  s += text(185, 112, "turn (v, a, b)", "acc", "start", 12);
  return svg(
    270,
    190,
    t(
      "Um turn: o volume dos pares cujo caminho passa por a, v, b em sequência, nos dois sentidos. Turns pesados ficam retos no esquemático.",
      "A turn: the volume of the pairs whose path runs through a, v, b in sequence, in both directions. Heavy turns are kept straight in the schematic layout.",
      "Un turn: el volumen de los pares cuyo camino pasa por a, v, b en secuencia, en los dos sentidos. Los turns pesados quedan rectos en el esquemático.",
      "Un turn : le volume des paires dont le chemin passe par a, v, b dans cet ordre, dans les deux sens. Les turns lourds restent droits dans le schéma.",
    ),
    s,
  );
}

/** A pair of small panels: the rule kept (left) and broken (right). */
function pair(title, okBody, badBody) {
  const b =
    `<g>${okBody}</g><g transform="translate(150 0)">${badBody}</g>` +
    seg(145, 10, 145, 120, "soft", 1, ' stroke-dasharray="2 3"') +
    mark(130, 22, true) +
    mark(280, 22, false);
  return svg(295, 128, title, b);
}

export function rules(t) {
  const out = [];
  // H1: octilinear pieces, at most three.
  out.push({
    h: t("H1 · peças octilineares, no máximo 3", "H1 · octilinear pieces, at most 3", "H1 · piezas octilineales, como máximo 3", "H1 · segments octilinéaires, 3 au plus"),
    svg: pair(
      t("H1: à esquerda, um caminho de três peças a 0° e 45°; à direita, uma peça a 30°, proibida.", "H1: left, a path of three pieces at 0° and 45°; right, a piece at 30°, forbidden.", "H1: a la izquierda, un camino de tres piezas a 0° y 45°; a la derecha, una pieza a 30°, prohibida.", "H1 : à gauche, un chemin de trois segments à 0° et 45° ; à droite, un segment à 30°, interdit."),
      poly([[15, 95], [55, 95], [95, 55], [125, 55]]) + station(15, 95) + station(125, 55),
      poly([[15, 100], [125, 37]]) + station(15, 100) + station(125, 37),
    ),
    p: t(
      "Cada peça é horizontal, vertical ou diagonal; um trecho tem no máximo duas dobras.",
      "Every piece is horizontal, vertical or diagonal; a segment has at most two bends.",
      "Cada pieza es horizontal, vertical o diagonal; un tramo tiene como máximo dos quiebres.",
      "Chaque segment est horizontal, vertical ou diagonal ; un tronçon a au plus deux coudes.",
    ),
  });
  // H2: cyclic order; no two ports in the same direction.
  const hub = (order) => {
    const cx = 70,
      cy = 68;
    const pos = [
      [cx + 50, cy],
      [cx, cy - 45],
      [cx - 50, cy],
    ];
    let s = "";
    order.forEach((k, i) => {
      s += seg(cx, cy, pos[i][0], pos[i][1], "acc", 3.5);
    });
    order.forEach((k, i) => {
      s += station(pos[i][0], pos[i][1], 4.5) + text(pos[i][0], pos[i][1] + (i === 1 ? -10 : 20), k);
    });
    return s + station(cx, cy, 5.5);
  };
  out.push({
    h: t("H2 · a ordem circular dos vizinhos", "H2 · the circular order of the neighbours", "H2 · el orden circular de los vecinos", "H2 · l’ordre circulaire des voisins"),
    svg: pair(
      t("H2: à esquerda, os vizinhos A, B, C ficam na ordem geográfica; à direita, B e C trocaram de lugar, proibido.", "H2: left, neighbours A, B, C keep their geographic order; right, B and C swapped places, forbidden.", "H2: a la izquierda, los vecinos A, B, C conservan el orden geográfico; a la derecha, B y C intercambiaron sus posiciones, prohibido.", "H2 : à gauche, les voisins A, B, C gardent leur ordre géographique ; à droite, B et C ont échangé leurs places, interdit."),
      hub(["A", "B", "C"]),
      hub(["A", "C", "B"]),
    ),
    p: t(
      "Em volta de cada nó, os trechos mantêm a ordem geográfica, e dois trechos nunca saem na mesma direção.",
      "Around every node the segments keep their geographic order, and no two leave in the same direction.",
      "Alrededor de cada nodo, los tramos conservan el orden geográfico, y nunca salen dos tramos en la misma dirección.",
      "Autour de chaque nœud, les tronçons gardent leur ordre géographique, et deux tronçons ne partent jamais dans la même direction.",
    ),
  });
  // H3: no crossing, no line over a node.
  out.push({
    h: t("H3 · sem cruzamentos", "H3 · no crossings", "H3 · sin cruces", "H3 · pas de croisements"),
    svg: pair(
      t("H3: à esquerda, dois trechos que só se tocam no nó comum; à direita, linhas que se cruzam fora de um nó e uma que passa por cima de outro nó, proibidas.", "H3: left, two segments that only meet at their common node; right, lines crossing away from a node and one passing over another node, forbidden.", "H3: a la izquierda, dos tramos que solo se tocan en el nodo común; a la derecha, líneas que se cruzan fuera de un nodo y una que pasa por encima de otro nodo, prohibidas.", "H3 : à gauche, deux tronçons qui ne se touchent qu’en leur nœud commun ; à droite, des lignes qui se croisent hors d’un nœud et une qui passe sur un autre nœud, interdites."),
      poly([[15, 100], [65, 50], [125, 50]]) + poly([[65, 50], [65, 110]]) + station(15, 100) + station(125, 50) + station(65, 110) + station(65, 50, 5.5),
      seg(15, 100, 125, 40) + seg(15, 40, 125, 100) + station(15, 100) + station(125, 40) + station(15, 40) + station(125, 100) + station(70, 112, 4.5) + seg(30, 112, 110, 112, "acc", 3),
    ),
    p: t(
      "Linhas centrais de trechos diferentes só se encontram no nó comum, e nenhuma linha passa sobre um nó que não é o seu.",
      "Centre lines of different segments only meet at their common node, and no line passes over a node that is not its end.",
      "Las líneas centrales de tramos distintos solo se encuentran en el nodo común, y ninguna línea pasa sobre un nodo que no sea el suyo.",
      "Les axes de tronçons différents ne se rencontrent qu’en leur nœud commun, et aucune ligne ne passe sur un nœud qui n’est pas l’une de ses extrémités.",
    ),
  });
  // H4: least gaps.
  out.push({
    h: t("H4 · distâncias mínimas", "H4 · least distances", "H4 · distancias mínimas", "H4 · distances minimales"),
    svg: pair(
      t("H4: à esquerda, nós afastados; à direita, dois nós quase sobrepostos, proibido.", "H4: left, nodes apart; right, two nodes almost on top of each other, forbidden.", "H4: a la izquierda, nodos separados; a la derecha, dos nodos casi superpuestos, prohibido.", "H4 : à gauche, des nœuds espacés ; à droite, deux nœuds presque superposés, interdit."),
      seg(25, 70, 115, 70) + station(25, 70) + station(115, 70),
      seg(25, 70, 115, 70) + station(66, 70) + station(76, 70) + station(25, 70) + station(115, 70),
    ),
    p: t(
      "Nós ficam a pelo menos <code>min_node_gap · D</code> uns dos outros e todo trecho mede pelo menos <code>min_segment · D</code> (D: diagonal da caixa geográfica).",
      "Nodes stay at least <code>min_node_gap · D</code> apart and every segment is at least <code>min_segment · D</code> long (D: diagonal of the geographic box).",
      "Los nodos quedan a por lo menos <code>min_node_gap · D</code> unos de otros y todo tramo mide por lo menos <code>min_segment · D</code> (D: diagonal de la caja geográfica).",
      "Les nœuds restent à au moins <code>min_node_gap · D</code> les uns des autres et chaque tronçon mesure au moins <code>min_segment · D</code> (D : diagonale de l’emprise géographique).",
    ),
  });
  // H5: degree at most 8.
  const spokes = (n) => {
    const cx = 70,
      cy = 66;
    let s = "";
    for (let i = 0; i < n; i++) {
      const a = (2 * Math.PI * i) / n;
      s += seg(cx, cy, cx + 42 * Math.cos(a), cy - 42 * Math.sin(a), "acc", 2.5);
    }
    return s + station(cx, cy, 5);
  };
  out.push({
    h: t("H5 · grau no máximo 8", "H5 · degree at most 8", "H5 · grado como máximo 8", "H5 · degré 8 au plus"),
    svg: pair(
      t("H5: à esquerda, um nó com oito trechos, um por direção; à direita, nove trechos não cabem em oito direções.", "H5: left, a node with eight segments, one per direction; right, nine segments do not fit in eight directions.", "H5: a la izquierda, un nodo con ocho tramos, uno por dirección; a la derecha, nueve tramos no caben en ocho direcciones.", "H5 : à gauche, un nœud avec huit tronçons, un par direction ; à droite, neuf tronçons ne tiennent pas dans huit directions."),
      spokes(8),
      spokes(9),
    ),
    p: t(
      "Só há oito direções: um nó de grau acima de 8 torna o problema inviável (erro), antes de qualquer busca.",
      "There are only eight directions: a node of degree above 8 makes the problem infeasible (an error), before any search.",
      "Solo hay ocho direcciones: un nodo de grado mayor que 8 vuelve inviable el problema (error), antes de cualquier búsqueda.",
      "Il n’y a que huit directions : un nœud de degré supérieur à 8 rend le problème infaisable (erreur), avant toute recherche.",
    ),
  });
  // H6: port within one sector of the geographic direction.
  const port = (deg) => {
    const cx = 25,
      cy = 90;
    const g = (30 * Math.PI) / 180;
    const p = (deg * Math.PI) / 180;
    return (
      seg(cx, cy, cx + 110 * Math.cos(g), cy - 110 * Math.sin(g), "soft", 1.2, ' stroke-dasharray="4 3"') +
      seg(cx, cy, cx + 70 * Math.cos(p), cy - 70 * Math.sin(p), "acc", 4) +
      station(cx, cy, 5)
    );
  };
  out.push({
    h: t("H6 · no máximo 45° da direção real", "H6 · at most 45° from the real direction", "H6 · como máximo 45° de la dirección real", "H6 · 45° au plus de la direction réelle"),
    svg: pair(
      t("H6: a direção geográfica tracejada; à esquerda, a porta escolhida está no setor vizinho, permitido; à direita, a dois setores, proibido.", "H6: the geographic direction dashed; left, the chosen port is in the neighbouring sector, allowed; right, two sectors away, forbidden.", "H6: la dirección geográfica en línea discontinua; a la izquierda, el puerto elegido está en el sector vecino, permitido; a la derecha, a dos sectores, prohibido.", "H6 : la direction géographique en tirets ; à gauche, le port choisi est dans le secteur voisin, autorisé ; à droite, à deux secteurs, interdit."),
      port(0),
      port(90),
    ),
    p: t(
      "A porta de cada trecho fica a no máximo um setor (45°) do setor geográfico (<code>sector_slack</code> = 1). É a “deformação controlada”.",
      "Each segment's port is at most one sector (45°) from its geographic sector (<code>sector_slack</code> = 1). It is the “controlled deformation”.",
      "El puerto de cada tramo queda como máximo a un sector (45°) de su sector geográfico (<code>sector_slack</code> = 1). Es la “deformación controlada”.",
      "Le port de chaque tronçon est à au plus un secteur (45°) de son secteur géographique (<code>sector_slack</code> = 1). C’est la « déformation contrôlée ».",
    ),
  });
  return out;
}

/** The star: two different sets of pairs, the same loads. */
export function star(t) {
  const panel = (dx, pairs, label) => {
    const J = [dx + 90, 80];
    const P = { A: [dx + 20, 80], B: [dx + 90, 150], C: [dx + 160, 80], D: [dx + 90, 10] };
    let s = "";
    for (const k of Object.keys(P)) s += seg(J[0], J[1], P[k][0], P[k][1], "acc", 5);
    for (const k of Object.keys(P)) {
      const [x, y] = P[k];
      s += station(x, y, 5.5);
      const off = k === "A" ? [-14, 4] : k === "C" ? [14, 4] : k === "D" ? [14, 4] : [14, 4];
      s += text(x + off[0], y + off[1], k, "", k === "A" ? "end" : "start", 13);
    }
    s += `<circle cx="${J[0]}" cy="${J[1]}" r="3.5" class="fill-acc"/>` + text(J[0] + 10, J[1] - 8, "J", "soft", "start", 11);
    s += text(dx + 90, 178, label, "", "middle", 12);
    s += text(dx + 90, 196, pairs, "soft", "middle", 11);
    return s;
  };
  const b =
    panel(24, "A→C, B→D", t("pares 1", "pairs 1", "pares 1", "paires 1")) +
    panel(244, "A→D, B→C", t("pares 2", "pairs 2", "pares 2", "paires 2")) +
    text(224, 88, "=", "", "middle", 24);
  return svg(
    430,
    205,
    t(
      "Uma estrela com junção J. Os pares A→C e B→D, ou os pares A→D e B→C, de valor 1 cada, dão exatamente as mesmas cargas: uma unidade entrando em J por A e por B e uma saindo por C e por D.",
      "A star with junction J. The pairs A→C and B→D, or the pairs A→D and B→C, of value 1 each, give exactly the same loads: one unit into J from A and from B, one out through C and through D.",
      "Una estrella con unión J. Los pares A→C y B→D, o los pares A→D y B→C, de valor 1 cada uno, dan exactamente las mismas cargas: una unidad entra en J por A y por B y una sale por C y por D.",
      "Une étoile de jonction J. Les paires A→C et B→D, ou les paires A→D et B→C, de valeur 1 chacune, donnent exactement les mêmes charges : une unité entre dans J par A et par B, une en sort par C et par D.",
    ),
    b,
  ).replace('class="concept"', 'class="concept star"');
}

/** A horizontal stacked bar of the accounting, with its legend. */
export function accountingBar(c, label, acc) {
  const { t } = c;
  const parts = [
    { key: "routed", v: acc.routed, fill: "#C9372C", name: t("em corredores", "in corridors", "en corredores", "dans les corridors") },
    { key: "internal", v: acc.internal, fill: "#9AA0A6", name: t("interno", "internal", "interno", "interne") },
    { key: "filtered", v: acc.filtered, fill: "#E4C9A8", name: t("filtrado", "filtered", "filtrado", "filtré") },
    { key: "unroutable", v: acc.unroutable, fill: "#1D1E20", name: t("sem caminho", "without a path", "sin camino", "sans chemin") },
  ];
  const W = 600;
  let x = 0;
  let rects = "";
  for (const p of parts) {
    const w = acc.total > 0 ? (W * p.v) / acc.total : 0;
    if (w > 0) rects += `<rect x="${f(x)}" y="0" width="${f(Math.max(w, 1.5))}" height="22" fill="${p.fill}"/>`;
    x += w;
  }
  const colon = t(": ", ": ", ": ", " : ");
  const desc = parts.map((p) => `${p.name}${colon}${c.nf(p.v)} (${c.pc(p.v, acc.total, 1)})`).join("; ");
  const items = parts
    .map((p) => `<li><span class="sw" style="background:${p.fill}"></span>${p.name} ${c.nf(p.v)} · ${c.pc(p.v, acc.total, 1)}</li>`)
    .join("");
  return `<div class="acc"><div class="label">${label}</div><svg viewBox="0 0 ${W} 22" role="img" aria-label="${esc(label.replace(/<[^>]+>/g, "") + colon + desc)}" preserveAspectRatio="none" height="22">${rects}</svg><ul>${items}<li>total ${c.nf(acc.total)}</li></ul></div>`;
}
