// "Como funciona" / "How it works": the pipeline, step by step, on one
// synthetic city. Every number quoted here comes from fig/dados.json,
// written by site/tools/figuras from the crate's public functions.
import { directions, bendCost, turn, rules, star, accountingBar } from "./concepts.mjs";
import { grid } from "./cards.mjs";

export default function pipeline(c) {
  const { t, data: d } = c;
  const km = (m, digits = 1) => c.nf(m / 1000, digits);
  const acc = d.accounting_default;
  const g = d.grouped;
  const k = d.topk;
  const [p1, p4, p16] = d.prune;
  const P = d.path;
  const sch = d.schematic;
  const chain = (data, on) => d.chains.find((x) => x.data === data && x.contract === on);
  const chainRows = [
    ["cidade", t("Cidade sintética (agrupada)", "Synthetic city (grouped)", "Ciudad sintética (agrupada)", "Ville synthétique (groupée)")],
    ["regic", "REGIC (PE), <code>k&nbsp;=&nbsp;1</code>"],
  ]
    .map(([key, name]) => {
      const [off, on] = [chain(key, false), chain(key, true)];
      return `<tr><td>${name}</td><td class="n">${on.places}</td><td class="n">${on.chains}</td><td class="n">${off.bends} → ${on.bends}</td><td class="n">×${c.nf(off.length_ratio, 2)} → ×${c.nf(on.length_ratio, 2)}</td><td class="n">${c.nf(off.bend_cost_mean, 2)} → ${c.nf(on.bend_cost_mean, 2)}</td><td class="n">${off.hard} / ${on.hard}</td></tr>`;
    })
    .join("");
  const nb = c.figs["n-bairro"];
  const nr = c.figs["n-regiao"];
  const groups = g.groups
    .map((x) => `<b>${c.esc(x.name)}</b> (${x.members.map(c.esc).join(", ")})`)
    .join(t("; ", "; ", "; ", " ; "));

  const topkRows = (rows, outgoing) =>
    rows
      .map(
        (r) =>
          `<tr${r.design ? ' class="kept"' : ""}><td>${c.esc(r.other)}</td><td class="n">${c.nf(r.value)}</td><td class="n">${r.rank_origin}</td><td class="n">${r.rank_destination}</td><td>${
            r.design ? `<span class="yes">${t("sim", "yes", "sí", "oui")}</span>` : t("não", "no", "no", "non")
          }</td></tr>`,
      )
      .join("");
  const topkTable = (title, rows, outgoing, total) => `
<div class="table"><table>
<caption class="small" style="text-align:left;caption-side:top">${title}</caption>
<thead><tr><th scope="col">${outgoing ? t("destino", "destination", "destino", "destination") : t("origem", "origin", "origen", "origine")}</th><th scope="col" class="n">${t("valor", "value", "valor", "valeur")}</th><th scope="col" class="n">${t("posto na origem", "rank at origin", "puesto en el origen", "rang à l’origine")}</th><th scope="col" class="n">${t("posto no destino", "rank at destination", "puesto en el destino", "rang à la destination")}</th><th scope="col">${t("de projeto?", "design?", "¿de diseño?", "de conception ?")}</th></tr></thead>
<tbody>${topkRows(rows, outgoing)}</tbody></table></div>
<p class="small">${t(`Os 8 maiores de ${total}.`, `The 8 largest of ${total}.`, `Los 8 mayores de ${total}.`, `Les 8 plus grandes sur ${total}.`)}</p>`;

  const ruleBlocks = rules(t)
    .map((r) => `<figure><h4>${r.h}</h4>${r.svg}<figcaption>${r.p}</figcaption></figure>`)
    .join("\n");

  const accVariants = {
    default: t(
      "Padrão (todos os pares representados)",
      "Default (every pair represented)",
      "Por defecto (todos los pares representados)",
      "Par défaut (toutes les paires représentées)",
    ),
    design: t(
      "Só os pares de projeto representados (<code>represent: \"design\"</code>)",
      "Only the design pairs represented (<code>represent: \"design\"</code>)",
      "Solo los pares de diseño representados (<code>represent: \"design\"</code>)",
      "Seules les paires de conception représentées (<code>represent: \"design\"</code>)",
    ),
    user_skeleton: t(
      "Esqueleto do usuário que não alcança Cerro e Mirante (<code>skeleton: \"input\"</code>)",
      "A user skeleton that does not reach Cerro and Mirante (<code>skeleton: \"input\"</code>)",
      "Un esqueleto del usuario que no llega a Cerro ni a Mirante (<code>skeleton: \"input\"</code>)",
      "Un squelette fourni par l’utilisateur qui n’atteint ni Cerro ni Mirante (<code>skeleton: \"input\"</code>)",
    ),
  };
  const bars = d.accounting.map((v) => accountingBar(c, accVariants[v.variant], v.acc)).join("\n");
  const user = d.accounting.find((v) => v.variant === "user_skeleton").acc;
  const des = d.accounting.find((v) => v.variant === "design").acc;

  const classRows = d.classes.classes
    .map(
      (x) =>
        `<tr><td class="n">${x.class}</td><td class="n">${c.nf(x.min)}</td><td class="n">${c.nf(x.max)}</td><td class="n">${c.nf(x.width, 1)}</td><td class="n">${x.segments}</td></tr>`,
    )
    .join("");

  const colon = t(":", ":", ":", " :");
  const hops = P.hops
    .map((h) => `<li>${c.esc(h.from)} – ${c.esc(h.to)}${colon} ${t("carga", "load", "carga", "charge")} ${c.nf(h.flow_ab + h.flow_ba)}</li>`)
    .join("");

  const src = c.example("../tools/figuras/examples/etapas.rs");
  const cut = src.split("// ---8<---");
  const lines = cut[1].split("\n").slice(1).map((l) => l.replace(/^    /, "")).join("\n");
  const steps = c.code(
    `// ${t(
      "O mesmo que pipeline::run (Algoritmo R), etapa por etapa;",
      "The same as pipeline::run (Algorithm R), step by step;",
      "Lo mismo que pipeline::run (Algoritmo R), etapa por etapa;",
      "La même chose que pipeline::run (algorithme R), étape par étape ;",
    )}\n// ${t(
      "conferido em site/tools/figuras/examples/etapas.rs",
      "checked in site/tools/figuras/examples/etapas.rs",
      "comprobado en site/tools/figuras/examples/etapas.rs",
      "vérifié dans site/tools/figuras/examples/etapas.rs",
    )}\n` + lines,
    "wide",
  );
  const designWord = t("de projeto", "design", "de diseño", "de conception");

  const body = `
<div class="prose">
<h1>${t("Como funciona", "How it works", "Cómo funciona", "Fonctionnement")}</h1>
<p class="lede">${t(
    "Uma cidade inventada atravessa o pipeline inteiro, uma etapa por vez. Cada figura abaixo foi gerada pela biblioteca, a partir das suas funções públicas; os números das legendas saem da mesma execução.",
    "An invented city goes through the whole pipeline, one step at a time. Every figure below was generated by the library, from its public functions; the numbers in the captions come from the same run.",
    "Una ciudad inventada recorre todo el pipeline, una etapa a la vez. Cada figura de abajo la generó la biblioteca a partir de sus funciones públicas; los números de las leyendas salen de la misma ejecución.",
    "Une ville inventée traverse tout le pipeline, une étape à la fois. Chaque figure ci-dessous a été produite par la bibliothèque, à partir de ses fonctions publiques ; les nombres des légendes viennent de la même exécution.",
  )}</p>
<p>${t(
    `A cidade tem ${d.city.nodes} lugares e ${c.nf(d.city.flows)} fluxos origem–destino (viagens por dia útil de um modelo gravitacional; volume total ${c.nf(acc.total)}). O dado está em <a href="../data/cidade.json"><code>cidade.json</code></a>; a execução é a padrão com agrupamento e esquemático:`,
    `The city has ${d.city.nodes} places and ${c.nf(d.city.flows)} origin–destination flows (trips per working day from a gravity model; total volume ${c.nf(acc.total)}). The data is in <a href="../data/cidade.json"><code>cidade.json</code></a>; the run is the default one with grouping and the schematic layout:`,
    `La ciudad tiene ${d.city.nodes} lugares y ${c.nf(d.city.flows)} flujos origen–destino (viajes por día hábil de un modelo gravitacional; volumen total ${c.nf(acc.total)}). Los datos están en <a href="../data/cidade.json"><code>cidade.json</code></a>; la ejecución es la de por defecto, con agrupación y esquemático:`,
    `La ville compte ${d.city.nodes} lieux et ${c.nf(d.city.flows)} flux origine–destination (déplacements par jour ouvrable issus d’un modèle gravitaire ; volume total ${c.nf(acc.total)}). Les données sont dans <a href="../data/cidade.json"><code>cidade.json</code></a> ; l’exécution est celle par défaut, avec regroupement et schéma :`,
  )}</p>
${c.code("milkflow cidade.json --group --schematic")}
<p>${t(
    "Em Rust, a mesma coisa com as etapas à mostra:",
    "In Rust, the same with the steps in view:",
    "En Rust, lo mismo con las etapas a la vista:",
    "En Rust, la même chose avec les étapes en clair :",
  )}</p>
</div>
${steps}
<nav class="prose" aria-label="${t("Etapas", "Steps", "Etapas", "Étapes")}"><p class="small">${[
    ["a", t("entrada", "input", "entrada", "entrée")],
    ["b", t("agregação e níveis", "aggregation and levels", "agregación y niveles", "agrégation et niveaux")],
    ["c", t("filtro top-k", "top-k filter", "filtro top-k", "filtre top-k")],
    ["d", "Delaunay"],
    ["e", t("poda", "pruning", "poda", "élagage")],
    ["f", t("encaminhamento", "routing", "enrutamiento", "acheminement")],
    ["g", t("classes de largura", "width classes", "clases de grosor", "classes d’épaisseur")],
    ["h", t("contabilidade", "accounting", "contabilidad", "comptabilité")],
    ["i", t("esquematização", "schematic layout", "esquematización", "schématisation")],
    ["j", t("estilos", "styles", "estilos", "styles")],
    ["k", t("linhas por categoria", "lines by category", "líneas por categoría", "lignes par catégorie")],
  ]
    .map(([id, name]) => `<a href="#step-${id}">(${id}) ${name}</a>`)
    .join(" · ")}</p></nav>

<h2 id="step-a"><span class="step">(a)</span>${t("Entrada: lugares e todos os pares", "Input: places and every pair", "Entrada: lugares y todos los pares", "Entrée : les lieux et toutes les paires")}</h2>
<div class="prose">
<p>${t(
    `A entrada é uma lista de nós (<code>id</code>, <code>x</code>, <code>y</code> em coordenadas planas, <b>y para cima</b>) e uma de fluxos (<code>origin</code>, <code>destination</code>, <code>value</code> ≥ 0). A validação recusa ids desconhecidos, valores não finitos ou negativos e entrada não aditiva; soma pares repetidos, descarta zeros e funde nós no mesmo ponto (com aviso). As coordenadas são arredondadas a 1/1024 da unidade antes de qualquer decisão.`,
    `The input is a list of nodes (<code>id</code>, <code>x</code>, <code>y</code> in planar coordinates, <b>y up</b>) and a list of flows (<code>origin</code>, <code>destination</code>, <code>value</code> ≥ 0). Validation refuses unknown ids, non-finite or negative values and non-additive input; it sums repeated pairs, drops zeros and merges nodes on the same point (with a warning). Coordinates are rounded to 1/1024 of the unit before any decision.`,
    `La entrada es una lista de nodos (<code>id</code>, <code>x</code>, <code>y</code> en coordenadas planas, <b>y hacia arriba</b>) y una de flujos (<code>origin</code>, <code>destination</code>, <code>value</code> ≥ 0). La validación rechaza ids desconocidos, valores no finitos o negativos y entradas no aditivas; suma los pares repetidos, descarta los ceros y fusiona los nodos que caen en el mismo punto (con un aviso). Las coordenadas se redondean a 1/1024 de la unidad antes de cualquier decisión.`,
    `L’entrée est une liste de nœuds (<code>id</code>, <code>x</code>, <code>y</code> en coordonnées planes, <b>y vers le haut</b>) et une liste de flux (<code>origin</code>, <code>destination</code>, <code>value</code> ≥ 0). La validation refuse les ids inconnus, les valeurs non finies ou négatives et les entrées non additives ; elle additionne les paires répétées, écarte les zéros et fusionne les nœuds situés au même point (avec un avertissement). Les coordonnées sont arrondies à 1/1024 de l’unité avant toute décision.`,
  )}</p>
</div>
${c.figure({
    src: "fig/a-entrada.svg",
    alt: t(
      `${c.nf(d.city.pairs_ungrouped)} pares entre ${d.city.nodes} lugares desenhados como linhas retas, com espessura pelo volume do par.`,
      `${c.nf(d.city.pairs_ungrouped)} pairs between ${d.city.nodes} places drawn as straight lines, with widths by the pair's volume.`,
      `${c.nf(d.city.pairs_ungrouped)} pares entre ${d.city.nodes} lugares dibujados como líneas rectas, con grosor según el volumen del par.`,
      `${c.nf(d.city.pairs_ungrouped)} paires entre ${d.city.nodes} lieux dessinées en lignes droites, d’épaisseur proportionnelle au volume de la paire.`,
    ),
    caption: t(
      `Sem agrupar: ${d.city.nodes} lugares e ${c.nf(d.city.pairs_ungrouped)} pares, um traço por par (<code>svg::render_pairs</code>). Os fluxos de um lugar para ele mesmo (${c.nf(d.city.internal_ungrouped)}) viram fluxo interno do lugar.`,
      `Without grouping: ${d.city.nodes} places and ${c.nf(d.city.pairs_ungrouped)} pairs, one stroke per pair (<code>svg::render_pairs</code>). Flows from a place to itself (${c.nf(d.city.internal_ungrouped)}) become the place's internal flow.`,
      `Sin agrupar: ${d.city.nodes} lugares y ${c.nf(d.city.pairs_ungrouped)} pares, un trazo por par (<code>svg::render_pairs</code>). Los flujos de un lugar hacia sí mismo (${c.nf(d.city.internal_ungrouped)}) se convierten en flujo interno del lugar.`,
      `Sans regroupement : ${d.city.nodes} lieux et ${c.nf(d.city.pairs_ungrouped)} paires, un trait par paire (<code>svg::render_pairs</code>). Les flux d’un lieu vers lui-même (${c.nf(d.city.internal_ungrouped)}) deviennent le flux interne du lieu.`,
    ),
  })}

<h2 id="step-b"><span class="step">(b)</span>${t("Agregação por grupo", "Aggregation by group", "Agregación por grupo", "Agrégation par groupe")}</h2>
<div class="prose">
<p>${t(
    `Com <code>group</code> ligado, os nós que têm o mesmo <code>group</code> viram um só lugar, no centroide ponderado dos membros (pelo <code>weight</code> de cada um quando todos o têm; senão, pelo volume que começa ou termina no nó). Aqui: ${groups}. O fluxo entre membros do mesmo grupo vira fluxo <b>interno</b>: um anel em volta do símbolo, nunca um trecho.`,
    `With <code>group</code> on, the nodes that share a <code>group</code> become one place, at the weighted centroid of the members (by each one's <code>weight</code> when all have one; otherwise by the volume that starts or ends at the node). Here: ${groups}. Flow between members of the same group becomes <b>internal</b> flow: a ring around the symbol, never a segment.`,
    `Con <code>group</code> activado, los nodos que comparten el mismo <code>group</code> pasan a ser un solo lugar, en el centroide ponderado de sus miembros (por el <code>weight</code> de cada uno cuando todos lo tienen; si no, por el volumen que empieza o termina en el nodo). Aquí: ${groups}. El flujo entre miembros del mismo grupo pasa a ser flujo <b>interno</b>: un anillo alrededor del símbolo, nunca un tramo.`,
    `Avec <code>group</code> activé, les nœuds qui partagent le même <code>group</code> deviennent un seul lieu, au barycentre pondéré des membres (par le <code>weight</code> de chacun quand tous en ont un ; sinon, par le volume qui part du nœud ou y arrive). Ici : ${groups}. Le flux entre membres d’un même groupe devient un flux <b>interne</b> : un anneau autour du symbole, jamais un tronçon.`,
  )}</p>
</div>
${c.figure({
    src: "fig/b-agregacao.svg",
    alt: t(
      `Os ${d.city.nodes} nós da cidade como pontos cinza; ${g.groups.length} grupos ligados ao seu centroide, onde fica o novo lugar: ${g.groups.map((x) => x.name).join(", ")}.`,
      `The ${d.city.nodes} nodes of the city as grey dots; ${g.groups.length} groups tied to their centroid, where the new place sits: ${g.groups.map((x) => x.name).join(", ")}.`,
      `Los ${d.city.nodes} nodos de la ciudad como puntos grises; ${g.groups.length} grupos unidos a su centroide, donde queda el nuevo lugar: ${g.groups.map((x) => x.name).join(", ")}.`,
      `Les ${d.city.nodes} nœuds de la ville en points gris ; ${g.groups.length} groupes reliés à leur barycentre, où se trouve le nouveau lieu : ${g.groups.map((x) => x.name).join(", ")}.`,
    ),
    caption: t(
      `${d.city.nodes} nós → ${g.places} lugares; ${c.nf(d.city.pairs_ungrouped)} pares → ${c.nf(g.pairs)}. O interno passa a ${c.pc(g.internal, acc.total)} do volume.`,
      `${d.city.nodes} nodes → ${g.places} places; ${c.nf(d.city.pairs_ungrouped)} pairs → ${c.nf(g.pairs)}. Internal flow becomes ${c.pc(g.internal, acc.total)} of the volume.`,
      `${d.city.nodes} nodos → ${g.places} lugares; ${c.nf(d.city.pairs_ungrouped)} pares → ${c.nf(g.pairs)}. El flujo interno pasa a ser el ${c.pc(g.internal, acc.total)} del volumen.`,
      `${d.city.nodes} nœuds → ${g.places} lieux ; ${c.nf(d.city.pairs_ungrouped)} paires → ${c.nf(g.pairs)}. Le flux interne passe à ${c.pc(g.internal, acc.total)} du volume.`,
    ),
  }).replace("<figure", '<figure style="max-width:40rem"')}

<div class="prose">
<h3 id="levels">${t(
    "Níveis: o mesmo arquivo agregado de dois jeitos",
    "Levels: the same file aggregated two ways",
    "Niveles: el mismo archivo agregado de dos maneras",
    "Niveaux : le même fichier agrégé de deux façons",
  )}</h3>
<p>${t(
    `Os nós da cidade também trazem os seus grupos em dois níveis, em <code>groups</code>: <code>bairro</code> (os três grupos acima; quem não tem grupo nesse nível fica sozinho) e <code>regiao</code> (cinco regiões, que contêm os bairros). Com <code>group: "bairro"</code> sai a figura de cima; com <code>group: "regiao"</code>, a das regiões. O mesmo arquivo, nenhuma outra opção: ${nb.metrics.places} lugares e ${c.pc(nb.accounting.internal, nb.accounting.total)} do volume interno no primeiro nível, ${nr.metrics.places} lugares e ${c.pc(nr.accounting.internal, nr.accounting.total)} interno no segundo. Como os níveis se aninham, o interno só cresce; a contabilidade fecha nos dois.`,
    `The city's nodes also carry their groups at two levels, in <code>groups</code>: <code>bairro</code> (the three groups above; a node with no group at that level stays alone) and <code>regiao</code> (five regions, which contain the bairros). With <code>group: "bairro"</code> comes the figure above; with <code>group: "regiao"</code>, that of the regions. The same file, no other option: ${nb.metrics.places} places and ${c.pc(nb.accounting.internal, nb.accounting.total)} of the volume internal at the first level, ${nr.metrics.places} places and ${c.pc(nr.accounting.internal, nr.accounting.total)} internal at the second. Since the levels nest, the internal share can only grow; the accounting closes at both.`,
    `Los nodos de la ciudad también traen sus grupos en dos niveles, en <code>groups</code>: <code>bairro</code> (barrio: los tres grupos de arriba; el nodo sin grupo en ese nivel queda solo) y <code>regiao</code> (región: cinco regiones que contienen los barrios). Con <code>group: "bairro"</code> sale la figura de arriba; con <code>group: "regiao"</code>, la de las regiones. El mismo archivo, ninguna otra opción: ${nb.metrics.places} lugares y ${c.pc(nb.accounting.internal, nb.accounting.total)} del volumen interno en el primer nivel, ${nr.metrics.places} lugares y ${c.pc(nr.accounting.internal, nr.accounting.total)} interno en el segundo. Como los niveles se anidan, el interno solo puede crecer; la contabilidad cuadra en ambos.`,
    `Les nœuds de la ville portent aussi leurs groupes à deux niveaux, dans <code>groups</code> : <code>bairro</code> (quartier : les trois groupes ci-dessus ; un nœud sans groupe à ce niveau reste seul) et <code>regiao</code> (région : cinq régions, qui contiennent les quartiers). Avec <code>group: "bairro"</code>, on obtient la figure ci-dessus ; avec <code>group: "regiao"</code>, celle des régions. Le même fichier, aucune autre option : ${nb.metrics.places} lieux et ${c.pc(nb.accounting.internal, nb.accounting.total)} du volume interne au premier niveau, ${nr.metrics.places} lieux et ${c.pc(nr.accounting.internal, nr.accounting.total)} interne au second. Comme les niveaux s’emboîtent, la part interne ne peut que croître ; la comptabilité est équilibrée aux deux niveaux.`,
  )}</p>
</div>
${grid(c, [
    ["n-bairro", { title: "<code>group: \"bairro\"</code>" }],
    ["n-regiao", { title: "<code>group: \"regiao\"</code>" }],
  ], 2)}
<div class="prose">
<p class="small">${t(
    "Um nível que nenhum nó tem é recusado, em vez de desenhar cada nó sozinho. Que os níveis se aninhem é promessa de quem chama, não é conferido. A entrada está na <a href=\"reference.html#levels\">referência</a>.",
    "A level that no node has is refused, rather than drawing every node alone. That the levels nest is the caller's promise; it is not checked. The input is in the <a href=\"reference.html#levels\">reference</a>.",
    "Un nivel que ningún nodo tiene se rechaza, en lugar de dibujar cada nodo por separado. Que los niveles se aniden es una promesa de quien llama; no se comprueba. La entrada está en la <a href=\"reference.html#levels\">referencia</a>.",
    "Un niveau qu’aucun nœud ne possède est refusé, plutôt que de dessiner chaque nœud seul. L’emboîtement des niveaux est une promesse de l’appelant ; il n’est pas vérifié. L’entrée est décrite dans la <a href=\"reference.html#levels\">référence</a>.",
  )}</p>
</div>

<div class="prose">
<h3 id="aggregate">${t(
    "Agregação automática: sem grupos dados",
    "Automatic aggregation: without given groups",
    "Agregación automática: sin grupos dados",
    "Agrégation automatique : sans groupes donnés",
  )}</h3>
<p>${t(
    `Sem <code>groups</code>, <code>aggregate: {"to": 15}</code> (<code>--aggregate 15</code>) funde lugares vizinhos até restarem 15. Vizinhos são as arestas de Gabriel da triangulação de Delaunay com até 4 vezes a mediana delas, contraídas a cada fusão. Pelo método padrão, <code>ward</code>, cada passo funde o par vizinho de menor <code>m<sub>a</sub>·m<sub>b</sub>/(m<sub>a</sub>+m<sub>b</sub>)·d²</code> (d entre os centroides ponderados pelo volume): grupos compactos e de peso parecido, e Recife e Olinda, pesados e colados, se juntam cedo. Com <code>"method": "gravity"</code>, o grupo de menor volume junta-se ao vizinho de maior <code>volume / distância²</code>, e os lugares pesados resistem até o fim. Cada grupo fica na posição e com o nome do seu lugar mais pesado, e o que corre dentro dele vira o seu anel. Os dois métodos são espaciais e ignoram quem troca fluxo com quem. Um lugar sem vizinho próximo (Fernando de Noronha, Natal, as capitais de outros estados) fica sozinho, fora do quadro, e não conta nos 15; as classes de largura se ajustam aos trechos entre os demais.`,
    `Without <code>groups</code>, <code>aggregate: {"to": 15}</code> (<code>--aggregate 15</code>) merges neighbouring places until 15 remain. Neighbours are the Gabriel edges of the Delaunay triangulation up to 4 times their median, contracted after each merge. With the default method, <code>ward</code>, each step merges the neighbouring pair of least <code>m<sub>a</sub>·m<sub>b</sub>/(m<sub>a</sub>+m<sub>b</sub>)·d²</code> (d between the volume-weighted centroids): compact groups of similar weight, and Recife and Olinda, heavy and side by side, join early. With <code>"method": "gravity"</code>, the group of smallest volume joins the neighbour of largest <code>volume / distance²</code>, and heavy places hold out to the end. Each group sits at the position and takes the name of its heaviest place, and what runs inside it becomes its ring. Both methods are spatial and ignore who exchanges flow with whom. A place without a near neighbour (Fernando de Noronha, Natal, the capitals of other states) stays alone, off the frame, and does not count in the 15; the width classes fit the segments between the others.`,
    `Sin <code>groups</code>, <code>aggregate: {"to": 15}</code> (<code>--aggregate 15</code>) funde lugares vecinos hasta que quedan 15. Los vecinos son las aristas de Gabriel de la triangulación de Delaunay de hasta 4 veces su mediana, contraídas tras cada fusión. Con el método por defecto, <code>ward</code>, cada paso funde el par vecino de menor <code>m<sub>a</sub>·m<sub>b</sub>/(m<sub>a</sub>+m<sub>b</sub>)·d²</code> (d entre los centroides ponderados por el volumen): grupos compactos y de peso parecido, y Recife y Olinda, pesados y pegados, se unen pronto. Con <code>"method": "gravity"</code>, el grupo de menor volumen se une al vecino de mayor <code>volumen / distancia²</code>, y los lugares pesados resisten hasta el final. Cada grupo queda en la posición y con el nombre de su lugar más pesado, y lo que corre dentro de él se convierte en su anillo. Los dos métodos son espaciales e ignoran quién intercambia flujo con quién. Un lugar sin vecino cercano (Fernando de Noronha, Natal, las capitales de otros estados) queda solo, fuera del cuadro, y no cuenta en los 15; las clases de grosor se ajustan a los tramos entre los demás.`,
    `Sans <code>groups</code>, <code>aggregate: {"to": 15}</code> (<code>--aggregate 15</code>) fusionne des lieux voisins jusqu’à en laisser 15. Les voisins sont les arêtes de Gabriel de la triangulation de Delaunay d’au plus 4 fois leur médiane, contractées après chaque fusion. Avec la méthode par défaut, <code>ward</code>, chaque pas fusionne la paire voisine de plus petit <code>m<sub>a</sub>·m<sub>b</sub>/(m<sub>a</sub>+m<sub>b</sub>)·d²</code> (d entre les centroïdes pondérés par le volume) : des groupes compacts et de poids voisin, et Recife et Olinda, lourds et accolés, se réunissent tôt. Avec <code>"method": "gravity"</code>, le groupe de plus petit volume rejoint le voisin de plus grand <code>volume / distance²</code>, et les lieux lourds résistent jusqu’au bout. Chaque groupe prend la position et le nom de son lieu le plus lourd, et ce qui circule à l’intérieur devient son anneau. Les deux méthodes sont spatiales et ignorent qui échange du flux avec qui. Un lieu sans voisin proche (Fernando de Noronha, Natal, les capitales d’autres États) reste seul, hors du cadre, et ne compte pas dans les 15 ; les classes d’épaisseur s’ajustent aux tronçons entre les autres.`,
  )}</p>
</div>
${grid(c, [
    ["fr-boundary", { title: t("REGIC (PE), 214 lugares", "REGIC (PE), 214 places", "REGIC (PE), 214 lugares", "REGIC (PE), 214 lieux") }],
    ["ag-15", { title: "<code>aggregate: {\"to\": 15}</code>" }],
  ], 2)}

<h2 id="step-c"><span class="step">(c)</span>${t("Filtro top-k: os pares de projeto", "Top-k filter: the design pairs", "Filtro top-k: los pares de diseño", "Filtre top-k : les paires de conception")}</h2>
<div class="prose">
<p>${t(
    `O filtro decide quais pares <b>desenham o esqueleto</b> (os pares de projeto). Um par fica se está entre os <code>k</code> maiores que <b>saem</b> da sua origem <b>ou</b> entre os <code>k</code> maiores que <b>chegam</b> ao seu destino (a união). Empates são desfeitos por (valor, origem, destino). Com <code>k = ${k.k}</code>, ${k.design} dos ${k.pairs} pares são de projeto, com ${c.pc(k.design_volume, k.pair_volume)} do volume entre lugares.`,
    `The filter decides which pairs <b>design the skeleton</b> (the design pairs). A pair is kept if it is among the <code>k</code> largest <b>leaving</b> its origin <b>or</b> among the <code>k</code> largest <b>arriving</b> at its destination (the union). Ties are broken by (value, origin, destination). With <code>k = ${k.k}</code>, ${k.design} of the ${k.pairs} pairs are design pairs, with ${c.pc(k.design_volume, k.pair_volume)} of the volume between places.`,
    `El filtro decide qué pares <b>diseñan el esqueleto</b> (los pares de diseño). Un par se queda si está entre los <code>k</code> mayores que <b>salen</b> de su origen <b>o</b> entre los <code>k</code> mayores que <b>llegan</b> a su destino (la unión). Los empates se deshacen por (valor, origen, destino). Con <code>k = ${k.k}</code>, ${k.design} de los ${k.pairs} pares son de diseño, con el ${c.pc(k.design_volume, k.pair_volume)} del volumen entre lugares.`,
    `Le filtre décide quelles paires <b>dessinent le squelette</b> (les paires de conception). Une paire est retenue si elle figure parmi les <code>k</code> plus grandes qui <b>partent</b> de son origine <b>ou</b> parmi les <code>k</code> plus grandes qui <b>arrivent</b> à sa destination (l’union). Les égalités sont départagées par (valeur, origine, destination). Avec <code>k = ${k.k}</code>, ${k.design} des ${k.pairs} paires sont des paires de conception, avec ${c.pc(k.design_volume, k.pair_volume)} du volume entre lieux.`,
  )}</p>
<p>${t(
    "Os demais pares não somem: por padrão (<code>represent: \"all\"</code>) todos são encaminhados pelo esqueleto pronto, só não opinam sobre ele. A união garante a um lugar pequeno os seus maiores vínculos, mas não garante nenhuma parcela do seu volume; isso é medido depois (cobertura por lugar).",
    "The other pairs do not vanish: by default (<code>represent: \"all\"</code>) every pair is routed through the finished skeleton; they just have no say in it. The union guarantees a small place its own largest links, but no share of its volume; that is measured afterwards (coverage per place).",
    "Los demás pares no desaparecen: por defecto (<code>represent: \"all\"</code>) todos se enrutan por el esqueleto ya construido; solo que no opinan sobre él. La unión le garantiza a un lugar pequeño sus vínculos más grandes, pero ninguna parte de su volumen; eso se mide después (cobertura por lugar).",
    "Les autres paires ne disparaissent pas : par défaut (<code>represent: \"all\"</code>), toutes sont acheminées par le squelette une fois construit ; elles n’ont simplement pas voix au chapitre. L’union garantit à un petit lieu ses plus grands liens, mais aucune part de son volume ; celle-ci est mesurée ensuite (couverture par lieu).",
  )}</p>
</div>
${c.figure({
    src: "fig/c-topk.svg",
    alt: t(
      `Todos os pares em cinza claro e os ${k.design} pares de projeto em vermelho; os de projeto ligam cada lugar aos seus vizinhos mais importantes, muitos ao Centro.`,
      `Every pair in light grey and the ${k.design} design pairs in red; the design pairs join each place to its most important partners, many to Centro.`,
      `Todos los pares en gris claro y los ${k.design} pares de diseño en rojo; los de diseño unen cada lugar con sus socios más importantes, muchos con Centro.`,
      `Toutes les paires en gris clair et les ${k.design} paires de conception en rouge ; celles-ci relient chaque lieu à ses partenaires les plus importants, souvent Centro.`,
    ),
    caption: t(
      `Em vermelho, os ${k.design} pares de projeto (k = ${k.k}); em cinza, os demais.`,
      `In red, the ${k.design} design pairs (k = ${k.k}); in grey, the others.`,
      `En rojo, los ${k.design} pares de diseño (k = ${k.k}); en gris, los demás.`,
      `En rouge, les ${k.design} paires de conception (k = ${k.k}) ; en gris, les autres.`,
    ),
  }).replace("<figure", '<figure style="max-width:40rem"')}
<div class="prose">
<h3>${t(
    `Visto de um lugar: ${c.esc(k.example.place)}`,
    `Seen from one place: ${c.esc(k.example.place)}`,
    `Visto desde un lugar: ${c.esc(k.example.place)}`,
    `Vu depuis un lieu : ${c.esc(k.example.place)}`,
  )}</h3>
<div class="row two">
<div>${topkTable(
    t(`Pares que saem de ${c.esc(k.example.place)}`, `Pairs leaving ${c.esc(k.example.place)}`, `Pares que salen de ${c.esc(k.example.place)}`, `Paires qui partent de ${c.esc(k.example.place)}`),
    k.example.out,
    true,
    k.example.out_total,
  )}</div>
<div>${topkTable(
    t(`Pares que chegam a ${c.esc(k.example.place)}`, `Pairs arriving at ${c.esc(k.example.place)}`, `Pares que llegan a ${c.esc(k.example.place)}`, `Paires qui arrivent à ${c.esc(k.example.place)}`),
    k.example.in,
    false,
    k.example.in_total,
  )}</div>
</div>
<p class="small">${t(
    "Um par é de projeto quando o posto na origem ou o posto no destino é no máximo k. Por isso um par pequeno para quem sai pode ficar, por ser grande para quem recebe, e vice-versa.",
    "A pair is a design pair when its rank at the origin or at the destination is at most k. So a pair that is small for the place it leaves can stay because it is large for the place it reaches, and vice versa.",
    "Un par es de diseño cuando su puesto en el origen o en el destino es como máximo k. Por eso un par pequeño para el lugar de donde sale puede quedarse por ser grande para el que lo recibe, y viceversa.",
    "Une paire est de conception quand son rang à l’origine ou à la destination est au plus k. Ainsi, une paire petite pour le lieu qu’elle quitte peut être retenue parce qu’elle est grande pour le lieu où elle arrive, et inversement.",
  )}</p>
<p>${t(
    "O top-k é o filtro padrão. A opção <code>filter</code> troca por outro: fluxo dominante (Nystuen e Dacey), espinha de disparidade (Serrano et al.), os maiores até uma parcela do volume, os <code>n</code> maiores ou um limiar. Os mesmos dados sob cada um estão em <a href=\"filters.html\">Filtros</a>.",
    "Top-k is the default filter. The <code>filter</code> option swaps it for another: dominant flow (Nystuen and Dacey), disparity backbone (Serrano et al.), the largest pairs up to a share of the volume, the <code>n</code> largest or a threshold. The same data under each one is in <a href=\"filters.html\">Filters</a>.",
    "El top-k es el filtro por defecto. La opción <code>filter</code> lo cambia por otro: flujo dominante (Nystuen y Dacey), columna vertebral de disparidad (Serrano et al.), los mayores hasta una fracción del volumen, los <code>n</code> mayores o un umbral. Los mismos datos con cada uno están en <a href=\"filters.html\">Filtros</a>.",
    "Le top-k est le filtre par défaut. L’option <code>filter</code> le remplace par un autre : flux dominant (Nystuen et Dacey), squelette de disparité (Serrano et al.), les plus grandes paires jusqu’à une part du volume, les <code>n</code> plus grandes ou un seuil. Les mêmes données sous chacun d’eux sont dans <a href=\"filters.html\">Filtres</a>.",
  )}</p>
</div>

<h2 id="step-d"><span class="step">(d)</span>${t(
    "Triangulação de Delaunay: o esqueleto inicial",
    "Delaunay triangulation: the starting skeleton",
    "Triangulación de Delaunay: el esqueleto inicial",
    "Triangulation de Delaunay : le squelette de départ",
  )}</h2>
<div class="prose">
<p>${t(
    `Os candidatos a corredor são as arestas da triangulação de Delaunay dos lugares: um grafo planar, sem cruzamentos, que liga cada lugar aos vizinhos próximos. Aqui são ${d.delaunay.edges} arestas. Com menos de três lugares, ou todos alinhados, o esqueleto é o caminho ao longo da linha.`,
    `The candidate corridors are the edges of the Delaunay triangulation of the places: a planar graph, with no crossings, that joins each place to its near neighbours. Here there are ${d.delaunay.edges} edges. With fewer than three places, or all of them on a line, the skeleton is the path along the line.`,
    `Los candidatos a corredor son las aristas de la triangulación de Delaunay de los lugares: un grafo plano, sin cruces, que une cada lugar con sus vecinos cercanos. Aquí son ${d.delaunay.edges} aristas. Con menos de tres lugares, o todos alineados, el esqueleto es el camino a lo largo de la línea.`,
    `Les corridors candidats sont les arêtes de la triangulation de Delaunay des lieux : un graphe planaire, sans croisements, qui relie chaque lieu à ses voisins proches. Ici, il y a ${d.delaunay.edges} arêtes. Avec moins de trois lieux, ou s’ils sont tous alignés, le squelette est le chemin le long de la ligne.`,
  )}</p>
<p class="small">${t(
    "Não garantido: a própria Delaunay pode alongar um caminho em mais de 1,59 vez a distância reta; o teste de cocircularidade não é exato, então para lugares (quase) num mesmo círculo a diagonal escolhida pode diferir da Delaunay exata (sempre a mesma, porém, para as mesmas coordenadas).",
    "Not guaranteed: the Delaunay triangulation itself can stretch a path to more than 1.59 times the straight distance; its in-circle test is not exact, so for (nearly) cocircular places the diagonal chosen may differ from the exact Delaunay one (always the same one, though, for the same coordinates).",
    "No garantizado: la propia triangulación de Delaunay puede alargar un camino a más de 1,59 veces la distancia en línea recta; la prueba de cocircularidad no es exacta, así que para lugares (casi) sobre un mismo círculo la diagonal elegida puede diferir de la de la Delaunay exacta (aunque siempre es la misma para las mismas coordenadas).",
    "Non garanti : la triangulation de Delaunay elle-même peut allonger un chemin à plus de 1,59 fois la distance en ligne droite ; son test de cocircularité n’est pas exact, de sorte que pour des lieux (presque) sur un même cercle, la diagonale choisie peut différer de celle de la Delaunay exacte (toujours la même, toutefois, pour les mêmes coordonnées).",
  )}</p>
</div>
${c.figure({
    src: "fig/d-delaunay.svg",
    alt: t(
      `A triangulação de Delaunay dos ${g.places} lugares: ${d.delaunay.edges} arestas finas, uma malha de triângulos.`,
      `The Delaunay triangulation of the ${g.places} places: ${d.delaunay.edges} thin edges, a mesh of triangles.`,
      `La triangulación de Delaunay de los ${g.places} lugares: ${d.delaunay.edges} aristas finas, una malla de triángulos.`,
      `La triangulation de Delaunay des ${g.places} lieux : ${d.delaunay.edges} arêtes fines, un maillage de triangles.`,
    ),
    caption: t(
      `Triangulação de Delaunay: ${d.delaunay.edges} arestas candidatas.`,
      `Delaunay triangulation: ${d.delaunay.edges} candidate edges.`,
      `Triangulación de Delaunay: ${d.delaunay.edges} aristas candidatas.`,
      `Triangulation de Delaunay : ${d.delaunay.edges} arêtes candidates.`,
    ),
  }).replace("<figure", '<figure style="max-width:40rem"')}

<h2 id="step-e"><span class="step">(e)</span>${t("A poda e o papel de mu", "Pruning, and what mu does", "La poda y el papel de mu", "L’élagage et le rôle de mu")}</h2>
<div class="prose">
<p>${t(
    "A poda troca tinta por desvio. Ela minimiza",
    "Pruning trades ink for detour. It minimizes",
    "La poda cambia tinta por rodeo. Minimiza",
    "L’élagage échange de l’encre contre du détour. Il minimise",
  )}</p>
${c.code("J(G) = Σ_{e ∈ G} len(e)  +  mu · Σ_{p de projeto} f̂_p · d_G(o_p, d_p)".replace("de projeto", designWord))}
<p>${t(
    "a soma dos comprimentos das arestas (a tinta) mais <code>mu</code> vezes o comprimento médio dos caminhos dos pares de projeto, ponderado pelo valor (<code>f̂</code>, normalizado para somar 1). Partindo da Delaunay inteira, remove a cada passo a aresta cuja retirada mais reduz <code>J</code>, calculando a variação exata para todas as candidatas, até nenhuma remoção reduzir <code>J</code>. Uma aresta que desconectaria um par de projeto não sai; uma ponte nunca sai (o esqueleto continua conexo e todo par roteável continua roteável).",
    "the sum of the edge lengths (the ink) plus <code>mu</code> times the mean path length of the design pairs, weighted by value (<code>f̂</code>, normalized to add up to 1). Starting from the whole Delaunay triangulation, each step removes the edge whose removal lowers <code>J</code> the most, with the exact change computed for every candidate, until no removal lowers <code>J</code>. An edge that would disconnect a design pair stays; a bridge never leaves (the skeleton stays connected and every routable pair stays routable).",
    "la suma de las longitudes de las aristas (la tinta) más <code>mu</code> veces la longitud media de los caminos de los pares de diseño, ponderada por el valor (<code>f̂</code>, normalizado para sumar 1). Partiendo de la Delaunay completa, en cada paso quita la arista cuya eliminación más reduce <code>J</code>, calculando la variación exacta para todas las candidatas, hasta que ninguna eliminación reduzca <code>J</code>. Una arista que desconectaría un par de diseño no se quita; un puente nunca se quita (el esqueleto sigue conexo y todo par enrutable sigue siéndolo).",
    "la somme des longueurs des arêtes (l’encre) plus <code>mu</code> fois la longueur moyenne des chemins des paires de conception, pondérée par la valeur (<code>f̂</code>, normalisée pour sommer à 1). En partant de la Delaunay complète, chaque pas retire l’arête dont la suppression fait le plus baisser <code>J</code>, en calculant la variation exacte pour toutes les candidates, jusqu’à ce qu’aucune suppression ne fasse baisser <code>J</code>. Une arête qui déconnecterait une paire de conception reste ; un pont ne part jamais (le squelette reste connexe et toute paire acheminable le reste).",
  )}</p>
<p>${t(
    "<code>mu</code> é medido numa escala de referência (a tinta da árvore geradora mínima dividida pela distância reta média dos pares de projeto), para que o mesmo valor sirva a dados diferentes. Maior <code>mu</code>, mais trechos e menos desvio:",
    "<code>mu</code> is measured on a reference scale (the ink of the minimum spanning tree over the mean straight distance of the design pairs), so that the same value suits different data. Larger <code>mu</code>, more segments and less detour:",
    "<code>mu</code> se mide en una escala de referencia (la tinta del árbol de expansión mínima dividida por la distancia recta media de los pares de diseño), para que el mismo valor sirva para datos distintos. Cuanto mayor es <code>mu</code>, más tramos y menos rodeo:",
    "<code>mu</code> est mesuré sur une échelle de référence (l’encre de l’arbre couvrant minimal divisée par la distance à vol d’oiseau moyenne des paires de conception), pour qu’une même valeur convienne à des données différentes. Plus <code>mu</code> est grand, plus il y a de tronçons et moins de détour :",
  )}</p>
</div>
<div class="row">
${[p1, p4, p16]
    .map((x, i) =>
      c.figure({
        src: `fig/e-poda-mu${["1", "4", "16"][i]}.svg`,
        alt: t(
          `Poda com mu = ${c.nf(x.mu)}: ${x.edges} arestas ficam (traço preto), ${x.removed} saem (tracejado cinza).`,
          `Pruning with mu = ${c.nf(x.mu)}: ${x.edges} edges stay (black), ${x.removed} leave (dashed grey).`,
          `Poda con mu = ${c.nf(x.mu)}: ${x.edges} aristas se quedan (trazo negro), ${x.removed} se quitan (discontinuas grises).`,
          `Élagage avec mu = ${c.nf(x.mu)} : ${x.edges} arêtes restent (trait noir), ${x.removed} sont retirées (tirets gris).`,
        ),
        caption: t(
          `<b>mu = ${c.nf(x.mu)}</b>${x.mu === 4 ? " (padrão)" : ""}: ${x.edges} arestas, ${km(x.length)} km de tinta; desvio médio ${c.nf(x.stretch_mean, 2)}, máximo ${c.nf(x.stretch_max, 2)}.`,
          `<b>mu = ${c.nf(x.mu)}</b>${x.mu === 4 ? " (default)" : ""}: ${x.edges} edges, ${km(x.length)} km of ink; mean detour ${c.nf(x.stretch_mean, 2)}, largest ${c.nf(x.stretch_max, 2)}.`,
          `<b>mu = ${c.nf(x.mu)}</b>${x.mu === 4 ? " (por defecto)" : ""}: ${x.edges} aristas, ${km(x.length)} km de tinta; rodeo medio ${c.nf(x.stretch_mean, 2)}, máximo ${c.nf(x.stretch_max, 2)}.`,
          `<b>mu = ${c.nf(x.mu)}</b>${x.mu === 4 ? " (par défaut)" : ""} : ${x.edges} arêtes, ${km(x.length)} km d’encre ; détour moyen ${c.nf(x.stretch_mean, 2)}, maximal ${c.nf(x.stretch_max, 2)}.`,
        ),
      }),
    )
    .join("\n")}
</div>
<div class="prose">
<p class="small">${t(
    "Desvio de um par = comprimento do caminho no esqueleto ÷ distância reta; a média é ponderada pelo valor dos pares encaminhados. Não garantido: a poda é gulosa, sem razão de aproximação (a distância ao ótimo é medida em instâncias pequenas, não limitada); o desvio só é limitado com <code>max_stretch</code>, e só para pares de projeto; o número de trechos não é necessariamente monótono em <code>mu</code>.",
    "Detour of a pair = path length in the skeleton ÷ straight distance; the mean is weighted by the value of the routed pairs. Not guaranteed: pruning is greedy, with no approximation ratio (the gap to the optimum is measured on small instances, not bounded); the detour is bounded only with <code>max_stretch</code>, and only for design pairs; the number of segments is not necessarily monotone in <code>mu</code>.",
    "Rodeo de un par = longitud del camino en el esqueleto ÷ distancia en línea recta; la media se pondera por el valor de los pares enrutados. No garantizado: la poda es voraz, sin razón de aproximación (la distancia al óptimo se mide en instancias pequeñas, no está acotada); el rodeo solo está acotado con <code>max_stretch</code>, y solo para los pares de diseño; el número de tramos no es necesariamente monótono en <code>mu</code>.",
    "Détour d’une paire = longueur du chemin dans le squelette ÷ distance en ligne droite ; la moyenne est pondérée par la valeur des paires acheminées. Non garanti : l’élagage est glouton, sans facteur d’approximation (l’écart à l’optimum est mesuré sur de petites instances, il n’est pas borné) ; le détour n’est borné qu’avec <code>max_stretch</code>, et seulement pour les paires de conception ; le nombre de tronçons n’est pas forcément monotone en <code>mu</code>.",
  )}</p>
</div>

<h2 id="step-f"><span class="step">(f)</span>${t("Encaminhamento: caminhos e cargas", "Routing: paths and loads", "Enrutamiento: caminos y cargas", "Acheminement : chemins et charges")}</h2>
<div class="prose">
<p>${t(
    `Cada par representado segue o caminho mais curto do esqueleto, em comprimento euclidiano. Entre caminhos de mesmo comprimento, ganha o vizinho de menor índice, de modo que o resultado não depende da ordem de iteração. A carga de um trecho é a soma dos valores dos pares que passam por ele, separada por sentido (<code>flow_ab</code>, <code>flow_ba</code>).`,
    `Every represented pair follows the shortest path of the skeleton, in Euclidean length. Among paths of equal length the neighbour with the smallest index wins, so the result does not depend on the order of iteration. The load of a segment is the sum of the values of the pairs that run through it, kept by direction (<code>flow_ab</code>, <code>flow_ba</code>).`,
    `Cada par representado sigue el camino más corto del esqueleto, en longitud euclidiana. Entre caminos de igual longitud gana el vecino de menor índice, de modo que el resultado no depende del orden de iteración. La carga de un tramo es la suma de los valores de los pares que pasan por él, separada por sentido (<code>flow_ab</code>, <code>flow_ba</code>).`,
    `Chaque paire représentée suit le plus court chemin du squelette, en longueur euclidienne. Entre chemins de même longueur, le voisin de plus petit indice l’emporte, de sorte que le résultat ne dépend pas de l’ordre d’itération. La charge d’un tronçon est la somme des valeurs des paires qui y passent, séparée par sens (<code>flow_ab</code>, <code>flow_ba</code>).`,
  )}</p>
</div>
<div class="row two">
${c.figure({
    src: "fig/f-caminho.svg",
    alt: t(
      `O par ${P.o} → ${P.d} (valor ${c.nf(P.value)}) destacado: em vermelho, o caminho no esqueleto por ${P.places.join(", ")}; tracejada, a linha reta.`,
      `The pair ${P.o} → ${P.d} (value ${c.nf(P.value)}) highlighted: in red, the path in the skeleton through ${P.places.join(", ")}; dashed, the straight line.`,
      `El par ${P.o} → ${P.d} (valor ${c.nf(P.value)}) destacado: en rojo, el camino en el esqueleto por ${P.places.join(", ")}; en línea discontinua, la línea recta.`,
      `La paire ${P.o} → ${P.d} (valeur ${c.nf(P.value)}) mise en évidence : en rouge, le chemin dans le squelette par ${P.places.join(", ")} ; en tirets, la ligne droite.`,
    ),
    caption: t(
      `Um par de projeto: ${c.esc(P.o)} → ${c.esc(P.d)}, valor ${c.nf(P.value)}. O caminho (${P.places.map(c.esc).join(" – ")}) mede ${km(P.length)} km contra ${km(P.straight)} km em linha reta: desvio ${c.nf(P.stretch, 2)}.`,
      `One design pair: ${c.esc(P.o)} → ${c.esc(P.d)}, value ${c.nf(P.value)}. The path (${P.places.map(c.esc).join(" – ")}) is ${km(P.length)} km long against ${km(P.straight)} km in a straight line: detour ${c.nf(P.stretch, 2)}.`,
      `Un par de diseño: ${c.esc(P.o)} → ${c.esc(P.d)}, valor ${c.nf(P.value)}. El camino (${P.places.map(c.esc).join(" – ")}) mide ${km(P.length)} km frente a ${km(P.straight)} km en línea recta: rodeo ${c.nf(P.stretch, 2)}.`,
      `Une paire de conception : ${c.esc(P.o)} → ${c.esc(P.d)}, valeur ${c.nf(P.value)}. Le chemin (${P.places.map(c.esc).join(" – ")}) mesure ${km(P.length)} km contre ${km(P.straight)} km en ligne droite : détour ${c.nf(P.stretch, 2)}.`,
    ),
  })}
${c.figure({
    src: "fig/f-cargas.svg",
    alt: t(
      `O esqueleto podado com a carga total dos 14 trechos mais carregados escrita sobre eles; a maior é ${c.nf(P.largest_load)}.`,
      `The pruned skeleton with the total load of the 14 most loaded segments written on them; the largest is ${c.nf(P.largest_load)}.`,
      `El esqueleto podado con la carga total de los 14 tramos más cargados escrita sobre ellos; la mayor es ${c.nf(P.largest_load)}.`,
      `Le squelette élagué, avec la charge totale des 14 tronçons les plus chargés inscrite dessus ; la plus grande est ${c.nf(P.largest_load)}.`,
    ),
    caption: t(
      `As cargas: os ${c.nf(P.routed_pairs)} pares encaminhados somados por trecho (os dois sentidos juntos; os 14 maiores escritos). Ao longo do caminho ao lado:`,
      `The loads: the ${c.nf(P.routed_pairs)} routed pairs summed per segment (both directions together; the 14 largest written). Along the path on the left:`,
      `Las cargas: los ${c.nf(P.routed_pairs)} pares enrutados sumados por tramo (los dos sentidos juntos; escritas las 14 mayores). A lo largo del camino de al lado:`,
      `Les charges : les ${c.nf(P.routed_pairs)} paires acheminées additionnées par tronçon (les deux sens ensemble ; les 14 plus grandes inscrites). Le long du chemin ci-contre :`,
    ) + `<ul class="small">${hops}</ul>`,
  })}
</div>
<div class="prose">
<h3>${t("O que a carga não diz", "What a load does not say", "Lo que la carga no dice", "Ce que la charge ne dit pas")}</h3>
<p>${t(
    `A carga de ${c.esc(P.hops[P.hops.length - 1].from)} – ${c.esc(P.hops[P.hops.length - 1].to)} soma todos os pares cujo caminho mais curto passa ali, não só ${c.esc(P.o)} → ${c.esc(P.d)}. Depois de somadas, as cargas não permitem voltar aos pares:`,
    `The load of ${c.esc(P.hops[P.hops.length - 1].from)} – ${c.esc(P.hops[P.hops.length - 1].to)} adds up every pair whose shortest path runs there, not only ${c.esc(P.o)} → ${c.esc(P.d)}. Once summed, the loads cannot be taken back to the pairs:`,
    `La carga de ${c.esc(P.hops[P.hops.length - 1].from)} – ${c.esc(P.hops[P.hops.length - 1].to)} suma todos los pares cuyo camino más corto pasa por ahí, no solo ${c.esc(P.o)} → ${c.esc(P.d)}. Una vez sumadas, las cargas no permiten volver a los pares:`,
    `La charge de ${c.esc(P.hops[P.hops.length - 1].from)} – ${c.esc(P.hops[P.hops.length - 1].to)} additionne toutes les paires dont le plus court chemin passe par là, pas seulement ${c.esc(P.o)} → ${c.esc(P.d)}. Une fois additionnées, les charges ne permettent pas de remonter aux paires :`,
  )}</p>
<figure>${star(t)}<figcaption>${t(
    "Numa estrela com junção J, os pares {A→C, B→D} e {A→D, B→C} produzem exatamente as mesmas cargas. Por isso um corredor é agregação gráfica, não rota observada; os pares e seus caminhos ficam no modelo analítico e aparecem na página interativa (passe o cursor sobre um trecho).",
    "In a star with junction J, the pairs {A→C, B→D} and {A→D, B→C} give exactly the same loads. That is why a corridor is a graphical aggregate, not an observed route; the pairs and their paths stay in the analytic model and show in the interactive page (hover a segment).",
    "En una estrella con unión J, los pares {A→C, B→D} y {A→D, B→C} producen exactamente las mismas cargas. Por eso un corredor es una agregación gráfica, no una ruta observada; los pares y sus caminos quedan en el modelo analítico y aparecen en la página interactiva (pasa el cursor sobre un tramo).",
    "Dans une étoile de jonction J, les paires {A→C, B→D} et {A→D, B→C} produisent exactement les mêmes charges. C’est pourquoi un corridor est une agrégation graphique, et non un itinéraire observé ; les paires et leurs chemins restent dans le modèle analytique et apparaissent dans la page interactive (survolez un tronçon).",
  )}</figcaption></figure>
</div>

<h2 id="step-g"><span class="step">(g)</span>${t("Classes de largura e a legenda", "Width classes and the legend", "Clases de grosor y la leyenda", "Classes d’épaisseur et légende")}</h2>
<div class="prose">
<p>${t(
    `A espessura não é contínua: vem em até 5 classes, com quebras em números redondos da série 1, 2, 5 × 10<sup>k</sup> entre a menor e a maior carga (escolhidas a intervalos regulares da série quando há mais candidatas). A classe de uma carga é o número de quebras não acima dela. Aqui as ${d.metrics.segments} cargas caem assim:`,
    `Width is not continuous: it comes in at most 5 classes, with breaks at round numbers of the series 1, 2, 5 × 10<sup>k</sup> between the smallest and the largest load (evenly spaced along the series when there are more candidates). The class of a load is the number of breaks not above it. Here the ${d.metrics.segments} loads fall like this:`,
    `El grosor no es continuo: viene en hasta 5 clases, con cortes en números redondos de la serie 1, 2, 5 × 10<sup>k</sup> entre la menor y la mayor carga (elegidos a intervalos regulares de la serie cuando hay más candidatos). La clase de una carga es el número de cortes que no la superan. Aquí las ${d.metrics.segments} cargas se reparten así:`,
    `L’épaisseur n’est pas continue : elle se répartit en 5 classes au plus, avec des seuils à des nombres ronds de la série 1, 2, 5 × 10<sup>k</sup> entre la plus petite et la plus grande charge (choisis à intervalles réguliers dans la série quand il y a plus de candidats). La classe d’une charge est le nombre de seuils qui ne la dépassent pas. Ici, les ${d.metrics.segments} charges se répartissent ainsi :`,
  )}</p>
</div>
${c.figure({
    src: "fig/g-classes.svg",
    alt: t(
      "Cinco faixas de mesma largura, uma por classe, com as quebras escritas embaixo; cada trecho é um traço vertical na sua classe; embaixo, a espessura de cada classe.",
      "Five bands of equal width, one per class, with the breaks written below; each segment is a vertical tick in its class; below, the stroke width of each class.",
      "Cinco franjas de igual anchura, una por clase, con los cortes escritos debajo; cada tramo es una marca vertical en su clase; debajo, el grosor de cada clase.",
      "Cinq bandes de même largeur, une par classe, avec les seuils inscrits en dessous ; chaque tronçon est un trait vertical dans sa classe ; en dessous, l’épaisseur de chaque classe.",
    ),
    caption: t(
      "Cada traço vertical é um trecho, na sua classe (dentro da classe, em escala logarítmica); embaixo, a espessura da classe na figura.",
      "Each vertical tick is a segment, in its class (within the class, on a logarithmic scale); below, the stroke width of the class in the figure.",
      "Cada marca vertical es un tramo, en su clase (dentro de la clase, en escala logarítmica); debajo, el grosor de la clase en la figura.",
      "Chaque trait vertical est un tronçon, dans sa classe (à l’intérieur de la classe, en échelle logarithmique) ; en dessous, l’épaisseur de la classe dans la figure.",
    ),
  })}
<div class="prose">
<div class="table"><table>
<thead><tr><th class="n" scope="col">${t("classe", "class", "clase", "classe")}</th><th class="n" scope="col">${t("de", "from", "desde", "de")}</th><th class="n" scope="col">${t("até", "to", "hasta", "à")}</th><th class="n" scope="col">${t("espessura (px)", "width (px)", "grosor (px)", "épaisseur (px)")}</th><th class="n" scope="col">${t("trechos", "segments", "tramos", "tronçons")}</th></tr></thead>
<tbody>${classRows}</tbody></table></div>
<p>${t(
    "Na figura final, a legenda mostra as classes (“Espessura = volume”), o símbolo de lugar (origem e destino) e o de fluxo interno (anel). O <b>tamanho</b> de um lugar mede o volume encaminhado que começa ou termina nele, nunca o que passa por ele. Uma única cor, o destaque, carrega os corredores; volume nunca é codificado por cor.",
    "In the final figure the legend shows the classes (“Width = volume”), the place symbol (origin and destination) and the internal-flow ring. The <b>size</b> of a place measures the routed volume that starts or ends there, never what passes through it. A single colour, the accent, carries the corridors; volume is never coded by colour.",
    "En la figura final, la leyenda muestra las clases (“Grosor = volumen”), el símbolo de lugar (origen y destino) y el de flujo interno (anillo). El <b>tamaño</b> de un lugar mide el volumen enrutado que empieza o termina en él, nunca el que pasa por él. Un único color, el de acento, lleva los corredores; el volumen nunca se codifica por color.",
    "Dans la figure finale, la légende montre les classes (« Épaisseur = volume »), le symbole de lieu (origine et destination) et celui du flux interne (anneau). La <b>taille</b> d’un lieu mesure le volume acheminé qui y commence ou y finit, jamais celui qui y passe. Une seule couleur, celle d’accent, porte les corridors ; le volume n’est jamais codé par la couleur.",
  )}</p>
<p class="small">${t(
    "Não garantido: as quebras dependem dos dados da própria figura; duas figuras só são comparáveis desenhadas com a mesma legenda, e hoje não há opção para fixar as quebras. Classes escondem diferenças dentro da classe.",
    "Not guaranteed: the breaks depend on the figure's own data; two figures are comparable only if drawn with the same legend, and there is no option yet to fix the breaks. Classes hide differences within a class.",
    "No garantizado: los cortes dependen de los datos de la propia figura; dos figuras solo son comparables si se dibujan con la misma leyenda, y por ahora no hay opción para fijar los cortes. Las clases ocultan las diferencias dentro de cada clase.",
    "Non garanti : les seuils dépendent des données de la figure elle-même ; deux figures ne sont comparables que dessinées avec la même légende, et aucune option ne permet encore de fixer les seuils. Les classes masquent les différences à l’intérieur d’une classe.",
  )}</p>
</div>
${c.figure({
    src: "fig/corredores.svg",
    alt: t(
      `A figura de corredores da cidade: ${d.metrics.segments} trechos vermelhos com espessura por classe, lugares como círculos brancos, legenda e linha de honestidade embaixo.`,
      `The corridor figure of the city: ${d.metrics.segments} red segments with widths by class, places as white circles, legend and honesty line at the bottom.`,
      `La figura de corredores de la ciudad: ${d.metrics.segments} tramos rojos con grosor por clase, lugares como círculos blancos, leyenda y línea de honestidad debajo.`,
      `La figure des corridors de la ville : ${d.metrics.segments} tronçons rouges d’épaisseur selon la classe, les lieux en cercles blancs, la légende et la ligne d’honnêteté en bas.`,
    ),
    caption: t(
      "A figura de corredores (<code>svg::render</code>). A legenda e a linha de honestidade são escritas pela biblioteca, na língua de <code>style.lang</code> (português por padrão).",
      "The corridor figure (<code>svg::render</code>). The legend and the honesty line are written by the library, in the language of <code>style.lang</code> (here <code>\"en\"</code>; Portuguese by default).",
      "La figura de corredores (<code>svg::render</code>). La leyenda y la línea de honestidad las escribe la biblioteca, en el idioma de <code>style.lang</code> (aquí <code>\"es\"</code>; portugués por defecto).",
      "La figure des corridors (<code>svg::render</code>). La légende et la ligne d’honnêteté sont écrites par la bibliothèque, dans la langue de <code>style.lang</code> (ici <code>\"fr\"</code> ; portugais par défaut).",
    ),
  })}

<h2 id="step-h"><span class="step">(h)</span>${t(
    "Contabilidade: para onde foi cada unidade de volume",
    "Accounting: where every unit of volume went",
    "Contabilidad: adónde fue cada unidad de volumen",
    "Comptabilité : où est allée chaque unité de volume",
  )}</h2>
<div class="prose">
<p>${t(
    "Cada par cai em exatamente uma categoria: <b>em corredores</b> (representado e com caminho), <b>interno</b> (dentro de um lugar ou grupo), <b>filtrado</b> (não representado) ou <b>sem caminho</b> (representado, mas o esqueleto não o alcança). Os quatro somam o total, e isso é conferido. A cobertura é <code>em corredores ÷ total</code>, cada par contado uma vez: a soma das cargas dos trechos <b>não</b> é cobertura, porque um par que passa por três trechos contaria três vezes.",
    "Every pair falls in exactly one bucket: <b>in corridors</b> (represented and with a path), <b>internal</b> (inside a place or group), <b>filtered</b> (not represented) or <b>without a path</b> (represented, but the skeleton does not reach it). The four add up to the total, and that is checked. Coverage is <code>in corridors ÷ total</code>, each pair counted once: the sum of the segment loads is <b>not</b> a coverage, since a pair that runs through three segments would count three times.",
    "Cada par cae exactamente en una categoría: <b>en corredores</b> (representado y con camino), <b>interno</b> (dentro de un lugar o grupo), <b>filtrado</b> (no representado) o <b>sin camino</b> (representado, pero el esqueleto no lo alcanza). Las cuatro suman el total, y eso se comprueba. La cobertura es <code>en corredores ÷ total</code>, cada par contado una vez: la suma de las cargas de los tramos <b>no</b> es una cobertura, porque un par que pasa por tres tramos contaría tres veces.",
    "Chaque paire tombe dans exactement une catégorie : <b>dans les corridors</b> (représentée et avec un chemin), <b>interne</b> (à l’intérieur d’un lieu ou d’un groupe), <b>filtrée</b> (non représentée) ou <b>sans chemin</b> (représentée, mais le squelette ne l’atteint pas). Les quatre totalisent le volume total, et c’est vérifié. La couverture vaut <code>dans les corridors ÷ total</code>, chaque paire comptée une fois : la somme des charges des tronçons n’est <b>pas</b> une couverture, car une paire qui passe par trois tronçons compterait trois fois.",
  )}</p>
</div>
${bars}
<div class="prose">
<p class="small">${t(
    `Com o esqueleto podado padrão nada fica sem caminho (a poda não remove pontes). Com <code>represent: "design"</code>, ${c.nf(k.pairs - k.design)} pares (${c.pc(des.filtered, des.total, 1)} do volume) são filtrados. Com o esqueleto do usuário sem as arestas de Cerro e Mirante, ${c.nf(user.unroutable)} unidades (${c.nf(user.pairs - user.pairs_routed)} pares) ficam sem caminho. A figura resume isso na linha de honestidade (“${c.esc(c.desc("fig/corredores.svg"))}”), e o que foi omitido aparece como um toco cinza no lugar de origem ou destino.`,
    `With the default pruned skeleton nothing is left without a path (pruning keeps bridges). With <code>represent: "design"</code>, ${c.nf(k.pairs - k.design)} pairs (${c.pc(des.filtered, des.total, 1)} of the volume) are filtered. With the user skeleton lacking the edges of Cerro and Mirante, ${c.nf(user.unroutable)} units (${c.nf(user.pairs - user.pairs_routed)} pairs) have no path. The figure sums this up in its honesty line (“${c.esc(c.desc("fig/corredores.svg"))}”: ${c.pc(acc.routed, acc.total)} of the volume in ${d.metrics.segments} segments, ${c.pc(acc.internal, acc.total)} internal to the groups), and what was left out shows as a grey stub at the place of origin or destination.`,
    `Con el esqueleto podado por defecto nada queda sin camino (la poda no quita puentes). Con <code>represent: "design"</code>, ${c.nf(k.pairs - k.design)} pares (${c.pc(des.filtered, des.total, 1)} del volumen) quedan filtrados. Con el esqueleto del usuario sin las aristas de Cerro y Mirante, ${c.nf(user.unroutable)} unidades (${c.nf(user.pairs - user.pairs_routed)} pares) quedan sin camino. La figura lo resume en la línea de honestidad (“${c.esc(c.desc("fig/corredores.svg"))}”), y lo omitido aparece como un muñón gris en el lugar de origen o de destino.`,
    `Avec le squelette élagué par défaut, rien ne reste sans chemin (l’élagage ne retire pas les ponts). Avec <code>represent: "design"</code>, ${c.nf(k.pairs - k.design)} paires (${c.pc(des.filtered, des.total, 1)} du volume) sont filtrées. Avec le squelette de l’utilisateur privé des arêtes de Cerro et Mirante, ${c.nf(user.unroutable)} unités (${c.nf(user.pairs - user.pairs_routed)} paires) restent sans chemin. La figure résume cela dans sa ligne d’honnêteté (« ${c.esc(c.desc("fig/corredores.svg"))} »), et ce qui a été omis apparaît comme un moignon gris au lieu d’origine ou de destination.`,
  )}</p>
</div>

<h2 id="step-i"><span class="step">(i)</span>${t(
    "Esquematização: do geográfico ao octilinear",
    "Schematic layout: from geographic to octilinear",
    "Esquematización: de lo geográfico a lo octilineal",
    "Schématisation : du géographique à l’octilinéaire",
  )}</h2>
<div class="prose">
<p>${t(
    "O modo esquemático redesenha o mesmo <code>FlowSpec</code> como um mapa de metrô: só mudam as posições desenhadas (<code>pos</code>) e os traçados (<code>path</code>); ids, geografia, cargas e classes ficam. O método é roteamento numa grade octilinear (Bast, Brosi e Storandt, 2020) com as restrições de porta de Nöllenburg e Wolff (2006) e dobras ponderadas pelo fluxo que continua:",
    "The schematic mode redraws the same <code>FlowSpec</code> as a metro map: only the drawn positions (<code>pos</code>) and the paths (<code>path</code>) change; ids, geography, loads and classes stay. The method is routing on an octilinear grid (Bast, Brosi and Storandt, 2020) with Nöllenburg and Wolff's (2006) port constraints and bends weighted by the flow that continues:",
    "El modo esquemático redibuja el mismo <code>FlowSpec</code> como un mapa de metro: solo cambian las posiciones dibujadas (<code>pos</code>) y los trazados (<code>path</code>); los ids, la geografía, las cargas y las clases se mantienen. El método es un enrutamiento sobre una cuadrícula octilineal (Bast, Brosi y Storandt, 2020) con las restricciones de puerto de Nöllenburg y Wolff (2006) y quiebres ponderados por el flujo que continúa:",
    "Le mode schématique redessine le même <code>FlowSpec</code> comme un plan de métro : seuls changent les positions dessinées (<code>pos</code>) et les tracés (<code>path</code>) ; les ids, la géographie, les charges et les classes restent. La méthode est un routage sur une grille octilinéaire (Bast, Brosi et Storandt, 2020) avec les contraintes de port de Nöllenburg et Wolff (2006) et des coudes pondérés par le flux qui continue :",
  )}</p>
<ol>
<li>${t(
    "<b>Alvos.</b> Pontes muito longas são encurtadas (destinos distantes deixam de ditar o enquadramento) e o centro denso é aberto por uma tensão de proximidade, mantendo o enquadramento e a direção de cada trecho.",
    "<b>Targets.</b> Very long bridges are shortened (far destinations stop dictating the frame) and the dense centre is opened by a proximity stress, keeping the frame and the direction of every segment.",
    "<b>Objetivos.</b> Los puentes muy largos se acortan (los destinos lejanos dejan de dictar el encuadre) y el centro denso se abre mediante una tensión de proximidad, manteniendo el encuadre y la dirección de cada tramo.",
    "<b>Cibles.</b> Les ponts très longs sont raccourcis (les destinations lointaines cessent d’imposer le cadrage) et le centre dense est desserré par une tension de proximité, en conservant le cadrage et la direction de chaque tronçon.",
  )}</li>
<li>${t(
    "<b>Grade e roteamento.</b> Numa grade octilinear, os trechos são roteados um a um, os mais carregados primeiro, por Dijkstra sobre (célula, direção de chegada, dobras); células ocupadas e diagonais cruzadas são proibidas. Sem caminho, a ordem muda e recomeça; depois a grade cresce.",
    "<b>Grid and routing.</b> On an octilinear grid the segments are routed one by one, heaviest first, by Dijkstra over (cell, direction of arrival, bends); occupied cells and crossing diagonals are forbidden. With no path the order changes and it restarts; then the grid grows.",
    "<b>Cuadrícula y enrutamiento.</b> Sobre una cuadrícula octilineal, los tramos se enrutan uno a uno, los más cargados primero, con Dijkstra sobre (celda, dirección de llegada, quiebres); las celdas ocupadas y las diagonales que se cruzan están prohibidas. Si no hay camino, el orden cambia y se vuelve a empezar; después, la cuadrícula crece.",
    "<b>Grille et routage.</b> Sur une grille octilinéaire, les tronçons sont routés un par un, les plus chargés d’abord, par Dijkstra sur (cellule, direction d’arrivée, coudes) ; les cellules occupées et les diagonales croisées sont interdites. Faute de chemin, l’ordre change et tout recommence ; ensuite, la grille s’agrandit.",
  )}</li>
<li>${t(
    "<b>Cadeias de grau 2.</b> Um caminho de lugares de grau 2 entre dois nós de outro grau (uma linha de metrô entre duas baldeações) é roteado como um trecho só; depois os lugares são postos sobre o traçado por programação dinâmica exata, cada um onde as portas respeitam H6, de preferência numa dobra e com espaçamento regular. Uma cadeia que não acomoda os seus lugares é cortada ao meio; sem desenho, a grade é refeita sem contração, então a contração nunca torna inviável um caso viável.",
    "<b>Degree-2 chains.</b> A path of degree-2 places between two nodes of another degree (a metro line between two interchanges) is routed as one segment; then the places are set on the path by exact dynamic programming, each where its ports keep H6, on a bend when it can and evenly spaced. A chain that cannot hold its places is cut at its middle; with no layout at all the grid is laid out again without contraction, so contraction never makes a feasible case infeasible.",
    "<b>Cadenas de grado 2.</b> Un camino de lugares de grado 2 entre dos nodos de otro grado (una línea de metro entre dos transbordos) se enruta como un solo tramo; después los lugares se colocan sobre el trazado por programación dinámica exacta, cada uno donde sus puertos respetan H6, de preferencia en un quiebre y con espaciado regular. Una cadena que no puede acomodar sus lugares se corta por la mitad; si no hay dibujo, la cuadrícula se rehace sin contracción, así que la contracción nunca vuelve inviable un caso viable.",
    "<b>Chaînes de degré 2.</b> Un chemin de lieux de degré 2 entre deux nœuds d’un autre degré (une ligne de métro entre deux correspondances) est routé comme un seul tronçon ; puis les lieux sont placés sur le tracé par programmation dynamique exacte, chacun là où ses ports respectent H6, de préférence sur un coude et à intervalles réguliers. Une chaîne qui ne peut pas accueillir ses lieux est coupée en son milieu ; sans aucun dessin, la grille est refaite sans contraction, si bien que la contraction ne rend jamais infaisable un cas faisable.",
  )}</li>
<li>${t(
    "<b>Busca local.</b> Cada nó tenta células próximas e as que alinham o seu trecho mais pesado, e fica onde o custo total cai.",
    "<b>Local search.</b> Each node tries nearby cells and those that align its heaviest segment, and stays where the total cost drops.",
    "<b>Búsqueda local.</b> Cada nodo prueba celdas cercanas y las que alinean su tramo más pesado, y se queda donde baja el costo total.",
    "<b>Recherche locale.</b> Chaque nœud essaie des cellules proches et celles qui alignent son tronçon le plus lourd, et reste là où le coût total baisse.",
  )}</li>
<li>${t(
    "<b>Conferência independente.</b> O resultado só sai se tiver zero violações das regras duras H1–H6; senão, a figura geográfica fica e o motivo é registrado.",
    "<b>Independent check.</b> The result comes out only with zero violations of the hard rules H1–H6; otherwise the geographic figure stands and the reason is recorded.",
    "<b>Comprobación independiente.</b> El resultado solo sale si tiene cero violaciones de las reglas duras H1–H6; si no, se mantiene la figura geográfica y se registra el motivo.",
    "<b>Vérification indépendante.</b> Le résultat n’est produit qu’avec zéro violation des règles strictes H1–H6 ; sinon, la figure géographique est conservée et la raison est consignée.",
  )}</li>
</ol>
</div>
<div class="row two">
${c.figure({
    src: "fig/corredores.svg",
    alt: t("Figura geográfica de corredores.", "Geographic corridor figure.", "Figura geográfica de corredores.", "Figure géographique des corridors."),
    caption: t("Geográfico.", "Geographic.", "Geográfico.", "Géographique."),
  })}
${c.figure({
    src: "fig/esquematico.svg",
    alt: t(
      "Os mesmos corredores em traçado octilinear, com troncos retos pelo Centro.",
      "The same corridors on an octilinear layout, with straight trunks through Centro.",
      "Los mismos corredores en trazado octilineal, con troncos rectos por Centro.",
      "Les mêmes corridors en tracé octilinéaire, avec des troncs droits passant par Centro.",
    ),
    caption: sch.ok
      ? t(
          `Esquemático: ${sch.hard} violações de H1–H6; ${sch.bends} dobras dentro de trechos; dobra média nos nós ${c.nf(sch.bend_cost_mean, 2)} (0 = todo o fluxo segue reto, 3 = tudo a 45°); comprimento relativo ×${c.nf(sch.length_ratio, 2)}; grau máximo ${sch.max_degree}.`,
          `Schematic: ${sch.hard} violations of H1–H6; ${sch.bends} bends inside segments; mean bend at nodes ${c.nf(sch.bend_cost_mean, 2)} (0 = all flow goes straight, 3 = all at 45°); relative length ×${c.nf(sch.length_ratio, 2)}; largest degree ${sch.max_degree}.`,
          `Esquemático: ${sch.hard} violaciones de H1–H6; ${sch.bends} quiebres dentro de tramos; quiebre medio en los nodos ${c.nf(sch.bend_cost_mean, 2)} (0 = todo el flujo sigue recto, 3 = todo a 45°); longitud relativa ×${c.nf(sch.length_ratio, 2)}; grado máximo ${sch.max_degree}.`,
          `Schéma : ${sch.hard} violations de H1–H6 ; ${sch.bends} coudes à l’intérieur des tronçons ; coude moyen aux nœuds ${c.nf(sch.bend_cost_mean, 2)} (0 = tout le flux va tout droit, 3 = tout à 45°) ; longueur relative ×${c.nf(sch.length_ratio, 2)} ; degré maximal ${sch.max_degree}.`,
        )
      : t("Sem desenho esquemático válido.", "No valid schematic layout.", "Sin dibujo esquemático válido.", "Pas de dessin schématique valide."),
  })}
</div>
<div class="prose">
<h3 id="chains">${t(
    "O que a contração das cadeias muda",
    "What contracting the chains changes",
    "Qué cambia la contracción de las cadenas",
    "Ce que change la contraction des chaînes",
  )}</h3>
<p>${t(
    "O mesmo traçado com e sem a contração (opção <code>contract_chains</code> de <code>SchematicOptions</code>, só em Rust; ligada por padrão), medido pela conferência independente (<code>schematize::check</code>) ao gerar este site:",
    "The same layout with and without contraction (option <code>contract_chains</code> of <code>SchematicOptions</code>, Rust only; on by default), measured by the independent check (<code>schematize::check</code>) when this site was built:",
    "El mismo trazado con y sin la contracción (opción <code>contract_chains</code> de <code>SchematicOptions</code>, solo en Rust; activada por defecto), medido por la comprobación independiente (<code>schematize::check</code>) al generar este sitio:",
    "Le même tracé avec et sans la contraction (option <code>contract_chains</code> de <code>SchematicOptions</code>, en Rust seulement ; activée par défaut), mesuré par la vérification indépendante (<code>schematize::check</code>) lors de la génération de ce site :",
  )}</p>
<div class="table"><table>
<thead><tr><th scope="col">${t("dado", "data", "datos", "données")}</th><th scope="col" class="n">${t("lugares", "places", "lugares", "lieux")}</th><th scope="col" class="n">${t("cadeias contraídas", "chains contracted", "cadenas contraídas", "chaînes contractées")}</th><th scope="col" class="n">${t("dobras dentro de trechos", "bends inside segments", "quiebres dentro de tramos", "coudes dans les tronçons")}</th><th scope="col" class="n">${t("comprimento relativo", "relative length", "longitud relativa", "longueur relative")}</th><th scope="col" class="n">${t("dobra média nos nós", "mean bend at nodes", "quiebre medio en los nodos", "coude moyen aux nœuds")}</th><th scope="col" class="n">${t("violações H1–H6", "H1–H6 violations", "violaciones H1–H6", "violations H1–H6")}</th></tr></thead>
<tbody>${chainRows}</tbody></table></div>
<p class="small">${t(
    "Sem → com contração. A contração troca dobras dentro dos trechos por dobras nos lugares (C3 põe o lugar sobre a dobra quando pode): menos quinas desenhadas e, em alguns dados, uma dobra média ponderada pelo fluxo um pouco maior nos nós. A figura geográfica não muda um byte.",
    "Without → with contraction. Contraction trades bends inside segments for bends at the places (C3 puts the place on the bend when it can): fewer drawn kinks and, on some data, a slightly higher flow-weighted mean bend at the nodes. The geographic figure does not change a byte.",
    "Sin → con contracción. La contracción cambia quiebres dentro de los tramos por quiebres en los lugares (C3 pone el lugar sobre el quiebre cuando puede): menos esquinas dibujadas y, en algunos datos, un quiebre medio ponderado por el flujo algo mayor en los nodos. La figura geográfica no cambia ni un byte.",
    "Sans → avec contraction. La contraction échange des coudes à l’intérieur des tronçons contre des coudes aux lieux (C3 place le lieu sur le coude quand il le peut) : moins d’angles dessinés et, sur certaines données, un coude moyen pondéré par le flux un peu plus élevé aux nœuds. La figure géographique ne change pas d’un octet.",
  )}</p>
<h3>${t("Direções, setores e dobras", "Directions, sectors and bends", "Direcciones, sectores y quiebres", "Directions, secteurs et coudes")}</h3>
</div>
<div class="rules">
<figure>${directions(t)}<figcaption>${t(
    "Oito direções, numeradas a partir do leste no sentido anti-horário (y para cima). O <b>setor</b> de um vetor é a direção mais próxima; as fronteiras ficam a 22,5° + k·45°, decididas com tan 22,5° = √2 − 1, sem trigonometria.",
    "Eight directions, numbered counter-clockwise from east (y up). The <b>sector</b> of a vector is its nearest direction; the boundaries lie at 22.5° + k·45°, decided with tan 22.5° = √2 − 1, without trigonometry.",
    "Ocho direcciones, numeradas a partir del este en sentido antihorario (y hacia arriba). El <b>sector</b> de un vector es la dirección más cercana; las fronteras están a 22,5° + k·45°, decididas con tan 22,5° = √2 − 1, sin trigonometría.",
    "Huit directions, numérotées à partir de l’est dans le sens antihoraire (y vers le haut). Le <b>secteur</b> d’un vecteur est la direction la plus proche ; les frontières sont à 22,5° + k·45°, tranchées avec tan 22,5° = √2 − 1, sans trigonométrie.",
  )}</figcaption></figure>
<figure>${bendCost(t)}<figcaption>${t(
    "Custo de dobra β entre duas portas de um nó: 0, 1, 2, 3 para 180°, 135°, 90°, 45°.",
    "Bend cost β between two ports of a node: 0, 1, 2, 3 for 180°, 135°, 90°, 45°.",
    "Costo de quiebre β entre dos puertos de un nodo: 0, 1, 2, 3 para 180°, 135°, 90°, 45°.",
    "Coût de coude β entre deux ports d’un nœud : 0, 1, 2, 3 pour 180°, 135°, 90°, 45°.",
  )}</figcaption></figure>
<figure>${turn(t)}<figcaption>${t(
    "Um <i>turn</i> (v, a, b) soma o volume dos pares que continuam por v de {a, v} para {v, b}. O custo de dobra em v é ponderado por ele: os troncos ficam retos, quem dobra é o que carrega pouco.",
    "A <i>turn</i> (v, a, b) adds up the volume of the pairs that continue through v from {a, v} to {v, b}. The bend cost at v is weighted by it: trunks stay straight, what bends is what carries little.",
    "Un <i>turn</i> (v, a, b) suma el volumen de los pares que continúan por v de {a, v} a {v, b}. El costo de quiebre en v se pondera por él: los troncos quedan rectos y lo que se quiebra es lo que lleva poco.",
    "Un <i>turn</i> (v, a, b) additionne le volume des paires qui continuent par v de {a, v} vers {v, b}. Le coût de coude en v est pondéré par lui : les troncs restent droits, ce qui tourne est ce qui porte peu.",
  )}</figcaption></figure>
</div>
<div class="prose"><h3>${t("As regras duras", "The hard rules", "Las reglas duras", "Les règles strictes")}</h3></div>
<div class="rules">
${ruleBlocks}
</div>
<div class="prose">
<p class="small">${t(
    "Não garantido: o resultado é um ótimo heurístico, não o mínimo do custo; um desenho pode existir e não ser encontrado; larguras e rótulos não entram no cálculo (um caminho pode passar a um passo de um nó alheio); a posição relativa de dois nós não adjacentes pode mudar; os lugares de uma cadeia contraída mantêm a ordem ao longo dela, não a distância a nós alheios; o contorno não é deformado (sai vazio no esquemático).",
    "Not guaranteed: the result is a heuristic optimum, not the minimum cost; a layout may exist and not be found; widths and labels are not part of the computation (a path may pass one step from an unrelated node); the relative position of two non-adjacent nodes may change; the places of a contracted chain keep their order along it, not their distance to unrelated nodes; the boundary is not deformed (it is left out of the schematic figure).",
    "No garantizado: el resultado es un óptimo heurístico, no el costo mínimo; un dibujo puede existir y no encontrarse; los grosores y los rótulos no entran en el cálculo (un camino puede pasar a un paso de un nodo ajeno); la posición relativa de dos nodos no adyacentes puede cambiar; los lugares de una cadena contraída mantienen su orden a lo largo de ella, no su distancia a nodos ajenos; el contorno no se deforma (queda fuera del esquemático).",
    "Non garanti : le résultat est un optimum heuristique, pas le coût minimal ; un dessin peut exister sans être trouvé ; épaisseurs et étiquettes n’entrent pas dans le calcul (un chemin peut passer à un pas d’un nœud étranger) ; la position relative de deux nœuds non adjacents peut changer ; les lieux d’une chaîne contractée gardent leur ordre le long de celle-ci, pas leur distance aux nœuds étrangers ; le contour n’est pas déformé (il est absent du schéma).",
  )}</p>
</div>

<h2 id="step-j"><span class="step">(j)</span>${t("Estilos", "Styles", "Estilos", "Styles")}</h2>
<div class="prose">
<p>${t(
    "O mesmo <code>FlowSpec</code>, desenhado com outros estilos (<code>Style</code>). O SVG é função pura do spec e do estilo: mudar o estilo não refaz nenhum cálculo.",
    "The same <code>FlowSpec</code>, drawn with other styles (<code>Style</code>). The SVG is a pure function of the spec and the style: changing the style redoes no computation.",
    "El mismo <code>FlowSpec</code>, dibujado con otros estilos (<code>Style</code>). El SVG es función pura del spec y del estilo: cambiar el estilo no rehace ningún cálculo.",
    "Le même <code>FlowSpec</code>, dessiné avec d’autres styles (<code>Style</code>). Le SVG est une fonction pure du spec et du style : changer de style ne refait aucun calcul.",
  )}</p>
</div>
<div class="row two">
${[
    ["light", "", t(
      "<code>theme: \"light\"</code> (padrão): papel claro, corredores vermelhos.",
      "<code>theme: \"light\"</code> (default): light paper, red corridors.",
      "<code>theme: \"light\"</code> (por defecto): papel claro, corredores rojos.",
      "<code>theme: \"light\"</code> (par défaut) : papier clair, corridors rouges.",
    )],
    ["dark", "paper dark-paper", t(
      "<code>theme: \"dark\"</code>: papel escuro, corredores coral.",
      "<code>theme: \"dark\"</code>: dark paper, coral corridors.",
      "<code>theme: \"dark\"</code>: papel oscuro, corredores color coral.",
      "<code>theme: \"dark\"</code> : papier sombre, corridors corail.",
    )],
    ["print", "", t(
      "<code>theme: \"print\"</code>: só tons de cinza, para impressão em preto e branco.",
      "<code>theme: \"print\"</code>: greys only, for black-and-white printing.",
      "<code>theme: \"print\"</code>: solo tonos de gris, para imprimir en blanco y negro.",
      "<code>theme: \"print\"</code> : niveaux de gris seulement, pour l’impression en noir et blanc.",
    )],
    ["basemap", "checker", t(
      "<code>theme: \"basemap\"</code>: sem fundo e sem terra preenchida, halos brancos, corredores a 0,85 de opacidade, para sobrepor a um mapa base (aqui, sobre um xadrez).",
      "<code>theme: \"basemap\"</code>: no background, land not filled, white halos, corridors at 0.85 opacity, to lay over a base map (here, over a checkerboard).",
      "<code>theme: \"basemap\"</code>: sin fondo ni tierra rellena, halos blancos, corredores con 0,85 de opacidad, para superponer a un mapa base (aquí, sobre un damero).",
      "<code>theme: \"basemap\"</code> : sans fond ni terre remplie, halos blancs, corridors à 0,85 d’opacité, à superposer à un fond de carte (ici, sur un damier).",
    )],
    ["rails", "", t(
      "<code>stroke: \"rails\"</code>: a classe c vira c + 1 trilhos finos paralelos.",
      "<code>stroke: \"rails\"</code>: class c becomes c + 1 thin parallel rails.",
      "<code>stroke: \"rails\"</code>: la clase c se convierte en c + 1 rieles finos paralelos.",
      "<code>stroke: \"rails\"</code> : la classe c devient c + 1 rails fins parallèles.",
    )],
    ["split", "", t(
      "<code>directions: \"split\"</code>: uma faixa por sentido, mão direita, cada uma com a classe do seu volume. Ainda fraco em centro denso.",
      "<code>directions: \"split\"</code>: one lane per direction, keeping right, each with the class of its own volume. Still weak in a dense centre.",
      "<code>directions: \"split\"</code>: un carril por sentido, por la derecha, cada uno con la clase de su propio volumen. Todavía flojo en un centro denso.",
      "<code>directions: \"split\"</code> : une voie par sens, circulation à droite, chacune avec la classe de son propre volume. Encore faible dans un centre dense.",
    )],
  ]
    .map(([name, paper, cap]) =>
      c.figure({
        src: `fig/j-${name}.svg`,
        alt: t(
          `A figura de corredores da cidade no estilo ${name}.`,
          `The corridor figure of the city in the ${name} style.`,
          `La figura de corredores de la ciudad en el estilo ${name}.`,
          `La figure des corridors de la ville dans le style ${name}.`,
        ),
        caption: cap,
        paper: paper || "paper",
      }),
    )
    .join("\n")}
</div>
<div class="prose">
<p>${t(
    `Na linha de comando: <code>--theme light|dark|print|basemap</code>, <code>--stroke solid|rails</code>, <code>--directions sum|split</code>, <code>--opacity X</code>. Trilhos e dois sentidos não se combinam (o programa recusa; a biblioteca desenha as faixas sólidas). Há também paletas, cantos em esquadria ou suaves, lugares quadrados, trilhos com parâmetros, uma cor por sentido e a língua dos textos: <a href="styles.html">Estilos</a> mostra cada um com as opções que o geram, e a <a href="reference.html#style">referência</a> lista todos.`,
    `On the command line: <code>--theme light|dark|print|basemap</code>, <code>--stroke solid|rails</code>, <code>--directions sum|split</code>, <code>--opacity X</code>. Rails and split directions do not combine (the program refuses; the library draws the lanes solid). There are also palettes, mitred or smooth corners, square places, rails with parameters, one colour per direction and the language of the texts: <a href="styles.html">Styles</a> shows each one with the options that make it, and the <a href="reference.html#style">reference</a> lists them all.`,
    `En la línea de comandos: <code>--theme light|dark|print|basemap</code>, <code>--stroke solid|rails</code>, <code>--directions sum|split</code>, <code>--opacity X</code>. Los rieles y los dos sentidos no se combinan (el programa lo rechaza; la biblioteca dibuja los carriles sólidos). También hay paletas, esquinas en inglete o suavizadas, lugares cuadrados, rieles con parámetros, un color por sentido y el idioma de los textos: <a href="styles.html">Estilos</a> muestra cada uno con las opciones que lo generan, y la <a href="reference.html#style">referencia</a> los enumera todos.`,
    `En ligne de commande : <code>--theme light|dark|print|basemap</code>, <code>--stroke solid|rails</code>, <code>--directions sum|split</code>, <code>--opacity X</code>. Rails et sens séparés ne se combinent pas (le programme refuse ; la bibliothèque dessine les voies pleines). Il existe aussi des palettes, des angles en onglet ou adoucis, des lieux carrés, des rails paramétrables, une couleur par sens et la langue des textes : <a href="styles.html">Styles</a> montre chacun avec les options qui le produisent, et la <a href="reference.html#style">référence</a> les liste tous.`,
  )}</p>
</div>

<h2 id="step-k"><span class="step">(k)</span>${t(
    "Linhas por categoria (quando os fluxos têm categoria)",
    "Lines by category (when the flows have a category)",
    "Líneas por categoría (cuando los flujos tienen categoría)",
    "Lignes par catégorie (quand les flux ont une catégorie)",
  )}</h2>
<div class="prose">
<p>${t(
    "Esta cidade não tem categorias. Quando os fluxos trazem <code>category</code> (e <code>lines</code> é <code>\"auto\"</code>, o padrão), o pipeline faz cinco passos a mais, sem mudar o esqueleto nem as cargas totais:",
    "This city has no categories. When the flows carry a <code>category</code> (and <code>lines</code> is <code>\"auto\"</code>, the default), the pipeline takes five more steps, without changing the skeleton or the total loads:",
    "Esta ciudad no tiene categorías. Cuando los flujos traen <code>category</code> (y <code>lines</code> es <code>\"auto\"</code>, el valor por defecto), el pipeline da cinco pasos más, sin cambiar el esqueleto ni las cargas totales:",
    "Cette ville n’a pas de catégories. Quand les flux portent une <code>category</code> (et que <code>lines</code> vaut <code>\"auto\"</code>, la valeur par défaut), le pipeline fait cinq étapes de plus, sans changer le squelette ni les charges totales :",
  )}</p>
<ol>
<li>${t(
    "<code>problem::build_categorized</code>: as categorias em ordem canônica, no máximo <code>max_categories</code>; as menores e os fluxos sem categoria viram “other”.",
    "<code>problem::build_categorized</code>: the categories in canonical order, at most <code>max_categories</code>; the smallest ones and the flows without a category become “other”.",
    "<code>problem::build_categorized</code>: las categorías en orden canónico, como máximo <code>max_categories</code>; las más pequeñas y los flujos sin categoría pasan a “other”.",
    "<code>problem::build_categorized</code> : les catégories dans l’ordre canonique, au plus <code>max_categories</code> ; les plus petites et les flux sans catégorie deviennent « other ».",
  )}</li>
<li>${t(
    "<code>route::loads_by_category</code>: a carga de cada trecho, por categoria e por sentido, nos mesmos caminhos de (f).",
    "<code>route::loads_by_category</code>: each segment's load by category and direction, on the same paths as (f).",
    "<code>route::loads_by_category</code>: la carga de cada tramo, por categoría y por sentido, sobre los mismos caminos de (f).",
    "<code>route::loads_by_category</code> : la charge de chaque tronçon, par catégorie et par sens, sur les mêmes chemins qu’en (f).",
  )}</li>
<li>${t(
    "<code>spec::add_lines</code>: as linhas de cada trecho (<code>segments[].lines</code>) e as categorias da legenda; as linhas de um trecho somam exatamente a sua carga.",
    "<code>spec::add_lines</code>: the lines of each segment (<code>segments[].lines</code>) and the legend's categories; a segment's lines add up exactly to its load.",
    "<code>spec::add_lines</code>: las líneas de cada tramo (<code>segments[].lines</code>) y las categorías de la leyenda; las líneas de un tramo suman exactamente su carga.",
    "<code>spec::add_lines</code> : les lignes de chaque tronçon (<code>segments[].lines</code>) et les catégories de la légende ; les lignes d’un tronçon totalisent exactement sa charge.",
  )}</li>
<li>${t(
    "<code>flowmodel::category_turns</code> e <code>lanes::connect</code>: onde cada linha continua em cada nó (<code>next_a</code>, <code>next_b</code>).",
    "<code>flowmodel::category_turns</code> and <code>lanes::connect</code>: where each line continues at each node (<code>next_a</code>, <code>next_b</code>).",
    "<code>flowmodel::category_turns</code> y <code>lanes::connect</code>: por dónde continúa cada línea en cada nodo (<code>next_a</code>, <code>next_b</code>).",
    "<code>flowmodel::category_turns</code> et <code>lanes::connect</code> : où chaque ligne continue à chaque nœud (<code>next_a</code>, <code>next_b</code>).",
  )}</li>
<li>${t(
    "<code>lanes::apply</code>: a ordem das linhas em cada trecho que minimiza os cruzamentos nos nós (por heurística), registrada em <code>meta.metrics.line_crossings</code>.",
    "<code>lanes::apply</code>: the order of the lines on each segment that minimizes the crossings at the nodes (by a heuristic), recorded in <code>meta.metrics.line_crossings</code>.",
    "<code>lanes::apply</code>: el orden de las líneas en cada tramo que minimiza los cruces en los nodos (por heurística), registrado en <code>meta.metrics.line_crossings</code>.",
    "<code>lanes::apply</code> : l’ordre des lignes sur chaque tronçon qui minimise les croisements aux nœuds (par heuristique), consigné dans <code>meta.metrics.line_crossings</code>.",
  )}</li>
</ol>
<p>${t(
    "O desenho então mostra uma linha colorida por categoria, com conectores nos nós. Tudo isso está em <a href=\"lines.html\">Linhas</a>, com dados reais: a rede de influência das cidades de Pernambuco, uma linha por rede regional.",
    "The drawing then shows one coloured line per category, with connectors at the nodes. All of it is in <a href=\"lines.html\">Lines</a>, with real data: the network of urban influence in Pernambuco, one line per regional network.",
    "El dibujo muestra entonces una línea de color por categoría, con conectores en los nodos. Todo esto está en <a href=\"lines.html\">Líneas</a>, con datos reales: la red de influencia de las ciudades de Pernambuco, una línea por red regional.",
    "Le dessin montre alors une ligne colorée par catégorie, avec des connecteurs aux nœuds. Tout cela se trouve dans <a href=\"lines.html\">Lignes</a>, avec des données réelles : le réseau d’influence des villes du Pernambouc, une ligne par réseau régional.",
  )}</p>
</div>
${c.figure({
    src: "fig/s/l-esq." + c.lang + ".svg",
    alt: t(
      "A rede de influência das cidades de Pernambuco com uma linha colorida por rede regional, lado a lado nos corredores, com posições fixas.",
      "The network of urban influence in Pernambuco with one coloured line per regional network, side by side along the corridors, pinned.",
      "La red de influencia de las ciudades de Pernambuco con una línea de color por red regional, lado a lado en los corredores, con posiciones fijas.",
      "Le réseau d’influence des villes du Pernambouc avec une ligne colorée par réseau régional, côte à côte le long des corridors, à positions fixes.",
    ),
    caption: t(
      "Uma linha por rede regional da REGIC em Pernambuco, com posições fixas (de <a href=\"lines.html#maps\">Linhas</a>).",
      "One line per regional network of REGIC in Pernambuco, pinned (from <a href=\"lines.html#maps\">Lines</a>).",
      "Una línea por red regional de la REGIC en Pernambuco, con posiciones fijas (de <a href=\"lines.html#maps\">Líneas</a>).",
      "Une ligne par réseau régional de la REGIC au Pernambouc, à positions fixes (tiré de <a href=\"lines.html#maps\">Lignes</a>).",
    ),
    lazy: true,
  })}
`;
  return {
    title: t("Como funciona", "How it works", "Cómo funciona", "Fonctionnement"),
    description: t(
      "O pipeline do milkflow passo a passo numa cidade sintética: agregação, filtro, Delaunay, poda, encaminhamento, classes, contabilidade, esquematização, estilos e linhas por categoria.",
      "The milkflow pipeline step by step on a synthetic city: aggregation, filter, Delaunay, pruning, routing, classes, accounting, schematic layout, styles and lines by category.",
      "El pipeline de milkflow paso a paso en una ciudad sintética: agregación, filtro, Delaunay, poda, enrutamiento, clases, contabilidad, esquematización, estilos y líneas por categoría.",
      "Le pipeline de milkflow pas à pas sur une ville synthétique : agrégation, filtre, Delaunay, élagage, acheminement, classes, comptabilité, schématisation, styles et lignes par catégorie.",
    ),
    body,
  };
}
