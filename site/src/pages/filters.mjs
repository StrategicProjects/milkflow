// "Filtros" / "Filters": the filters of the design pairs (chapter 3,
// crates/milk/src/filter.rs) on one data set, the warning about sparse
// filters with `represent: all`, and the urban hierarchy of REGIC with
// the dominant flow. Numbers from fig/s/figs.json.
import { card, grid } from "./cards.mjs";

export default function filters(c) {
  const { t } = c;
  const F = c.figs;
  const tk = F["f-top_k"];
  const dom = F["f-dominant"];
  const dis = F["f-disparity"];
  const sh = F["f-share"];
  const domD = F["f-dominant-design"];
  const rg = F["f-regic-dominant"];
  const rgAll = F["f-regic-dominant-all"];
  const pairs = tk.accounting.pairs;
  const m = (e) => e.metrics;
  const filt = (e) => c.pc(e.accounting.filtered, e.accounting.total);
  // The warning the pipeline adds for a sparse design with every pair represented.
  const sparseWarning = (e) => (e.warnings || []).find((w) => /represent/.test(w));
  const ws = sparseWarning(dom) || sparseWarning(rgAll);
  if (!ws) throw new Error("filters: no sparse-filter warning in f-regic-dominant-all nor f-dominant");

  const kinds = `<div class="table"><table>
<thead><tr><th scope="col"><code>filter</code></th><th scope="col">${t("regra", "rule", "regla", "règle")}</th><th scope="col">${t("quando usar", "when to use it", "cuándo usarlo", "quand l’utiliser")}</th></tr></thead>
<tbody>
<tr><td><code>{"kind": "top_k", "k": 3}</code><br><span class="small">${t(
    "o padrão; <code>k</code> ausente: o <code>k</code> das opções",
    "the default; <code>k</code> absent: the options' <code>k</code>",
    "el predeterminado; sin <code>k</code>: el <code>k</code> de las opciones",
    "le filtre par défaut ; sans <code>k</code> : le <code>k</code> des options",
  )}</span></td><td>${t(
    "Os <code>k</code> maiores pares que saem de cada lugar <b>ou</b> que chegam a ele (a união). <code>k = 0</code>: todos.",
    "The <code>k</code> largest pairs leaving each place <b>or</b> arriving at it (the union). <code>k = 0</code>: all.",
    "Los <code>k</code> mayores pares que salen de cada lugar <b>o</b> que llegan a él (la unión). <code>k = 0</code>: todos.",
    "Les <code>k</code> plus grandes paires qui partent de chaque lieu <b>ou</b> qui y arrivent (l’union). <code>k = 0</code> : toutes.",
  )}</td><td>${t(
    "Quase sempre: garante a cada lugar, mesmo pequeno, os seus maiores vínculos.",
    "Nearly always: it gives every place, however small, its largest links.",
    "Casi siempre: garantiza a cada lugar, por pequeño que sea, sus mayores vínculos.",
    "Presque toujours : il garantit à chaque lieu, même petit, ses liens les plus forts.",
  )}</td></tr>
<tr><td><code>{"kind": "dominant"}</code></td><td>${t(
    "Nystuen e Dacey (1961): o maior fluxo que sai de cada lugar, quando vai para um lugar que recebe mais. Os lugares sem fluxo dominante são os <b>terminais</b>, centros das regiões nodais.",
    "Nystuen and Dacey (1961): each place's largest outflow, when it goes to a place that receives more. The places with no dominant flow are the <b>terminals</b>, the centres of the nodal regions.",
    "Nystuen y Dacey (1961): el mayor flujo que sale de cada lugar, cuando va hacia un lugar que recibe más. Los lugares sin flujo dominante son los <b>terminales</b>, centros de las regiones nodales.",
    "Nystuen et Dacey (1961) : le plus grand flux sortant de chaque lieu, lorsqu’il va vers un lieu qui reçoit davantage. Les lieux sans flux dominant sont les <b>terminaux</b>, centres des régions nodales.",
  )}</td><td>${t(
    "Hierarquia: quem se subordina a quem. Use com <code>represent: \"design\"</code>.",
    "Hierarchy: who depends on whom. Use with <code>represent: \"design\"</code>.",
    "Jerarquía: quién depende de quién. Úsalo con <code>represent: \"design\"</code>.",
    "Hiérarchie : qui dépend de qui. À utiliser avec <code>represent: \"design\"</code>.",
  )}</td></tr>
<tr><td><code>{"kind": "disparity", "alpha": 0.05}</code></td><td>${t(
    "Serrano, Boguñá e Vespignani (2009), dirigido: o par fica quando é significativo, ao nível <code>alpha</code>, para a origem ou para o destino, contra a hipótese de que a força de um lugar se reparte ao acaso entre os seus vínculos.",
    "Serrano, Boguñá and Vespignani (2009), directed: the pair stays when it is significant, at level <code>alpha</code>, for its origin or its destination, against the hypothesis that a place's strength is split at random among its links.",
    "Serrano, Boguñá y Vespignani (2009), en versión dirigida: el par se queda cuando es significativo, al nivel <code>alpha</code>, para su origen o para su destino, frente a la hipótesis de que la fuerza de un lugar se reparte al azar entre sus vínculos.",
    "Serrano, Boguñá et Vespignani (2009), en version orientée : la paire est retenue lorsqu’elle est significative, au niveau <code>alpha</code>, pour son origine ou pour sa destination, contre l’hypothèse selon laquelle la force d’un lieu se répartit au hasard entre ses liens.",
  )}</td><td>${t(
    "Redes com forças muito desiguais, onde um corte por valor apagaria os lugares pequenos. Significância não é relevância: um par pode ser significativo e pequeno.",
    "Networks with very unequal strengths, where a cut by value would wipe out the small places. Significance is not relevance: a pair can be significant and small.",
    "Redes con fuerzas muy desiguales, donde un corte por valor borraría los lugares pequeños. Significancia no es relevancia: un par puede ser significativo y pequeño.",
    "Réseaux aux forces très inégales, où un seuil sur la valeur effacerait les petits lieux. Significativité n’est pas pertinence : une paire peut être significative et petite.",
  )}</td></tr>
<tr><td><code>{"kind": "share", "share": 0.8}</code></td><td>${t(
    "Os maiores pares, do maior para o menor, até cobrirem a parcela <code>share</code> do volume entre lugares.",
    "The largest pairs, largest first, until they cover the share <code>share</code> of the volume between places.",
    "Los mayores pares, de mayor a menor, hasta cubrir la fracción <code>share</code> del volumen entre lugares.",
    "Les plus grandes paires, de la plus grande à la plus petite, jusqu’à couvrir la part <code>share</code> du volume entre lieux.",
  )}</td><td>${t(
    "Quando a pergunta é “os fluxos que somam 80%”.",
    "When the question is “the flows that make up 80%”.",
    "Cuando la pregunta es «los flujos que suman el 80%».",
    "Quand la question est « les flux qui font 80% ».",
  )}</td></tr>
<tr><td><code>{"kind": "largest", "n": 50}</code></td><td>${t(
    "Os <code>n</code> maiores pares.",
    "The <code>n</code> largest pairs.",
    "Los <code>n</code> mayores pares.",
    "Les <code>n</code> plus grandes paires.",
  )}</td><td>${t("Um orçamento fixo de pares.", "A fixed budget of pairs.", "Un presupuesto fijo de pares.", "Un budget fixe de paires.")}</td></tr>
<tr><td><code>{"kind": "threshold", "min": 100}</code></td><td>${t(
    "Os pares com valor de pelo menos <code>min</code>.",
    "The pairs with a value of at least <code>min</code>.",
    "Los pares con un valor de al menos <code>min</code>.",
    "Les paires dont la valeur est d’au moins <code>min</code>.",
  )}</td><td>${t(
    "Um corte com sentido próprio (por exemplo, “mais de 100 viagens por dia”).",
    "A cut with a meaning of its own (for example, “more than 100 trips a day”).",
    "Un corte con sentido propio (por ejemplo, «más de 100 viajes al día»).",
    "Un seuil qui a un sens en soi (par exemple, « plus de 100 déplacements par jour »).",
  )}</td></tr>
</tbody></table></div>`;

  const body = `
<div class="prose">
<h1>${t("Filtros", "Filters", "Filtros", "Filtres")}</h1>
<p class="lede">${t(
    "O filtro escolhe os <b>pares de projeto</b>: os que desenham o esqueleto de corredores. Ele não muda nenhum valor, só diz sim ou não a cada par, e por isso a contabilidade sempre fecha. Com <code>represent: \"all\"</code> (o padrão) os demais pares continuam sendo encaminhados pelos corredores que o filtro escolheu.",
    "The filter chooses the <b>design pairs</b>: those that design the skeleton of corridors. It changes no value, it only says yes or no to each pair, and so the accounting always closes. With <code>represent: \"all\"</code> (the default) the other pairs are still routed through the corridors the filter chose.",
    "El filtro elige los <b>pares de diseño</b>: los que trazan el esqueleto de corredores. No cambia ningún valor, solo dice sí o no a cada par, y por eso la contabilidad siempre cuadra. Con <code>represent: \"all\"</code> (el predeterminado) los demás pares se siguen enrutando por los corredores que eligió el filtro.",
    "Le filtre choisit les <b>paires de conception</b> : celles qui dessinent le squelette de corridors. Il ne modifie aucune valeur, il dit seulement oui ou non à chaque paire, si bien que la comptabilité tombe toujours juste. Avec <code>represent: \"all\"</code> (la valeur par défaut), les autres paires restent acheminées par les corridors que le filtre a choisis.",
  )}</p>
<p>${t(
    "Empates são desfeitos sempre pela mesma ordem total: maior valor, depois menor origem, depois menor destino. Opção JSON <code>filter</code>; na linha de comando, <code>--filter</code> com <code>--k</code>, <code>--alpha</code>, <code>--share</code>, <code>--n</code> ou <code>--min</code>. <code>k</code> só vale para <code>top_k</code>: um <code>k</code> diferente do padrão ao lado de outro filtro é recusado, não ignorado.",
    "Ties are always broken by the same total order: larger value, then smaller origin, then smaller destination. JSON option <code>filter</code>; on the command line, <code>--filter</code> with <code>--k</code>, <code>--alpha</code>, <code>--share</code>, <code>--n</code> or <code>--min</code>. <code>k</code> only applies to <code>top_k</code>: a <code>k</code> other than the default next to another filter is refused, not ignored.",
    "Los empates se deshacen siempre con el mismo orden total: mayor valor, luego menor origen, luego menor destino. Opción JSON <code>filter</code>; en la línea de comandos, <code>--filter</code> con <code>--k</code>, <code>--alpha</code>, <code>--share</code>, <code>--n</code> o <code>--min</code>. <code>k</code> solo vale para <code>top_k</code>: un <code>k</code> distinto del predeterminado junto a otro filtro se rechaza, no se ignora.",
    "Les égalités sont toujours départagées par le même ordre total : plus grande valeur, puis plus petite origine, puis plus petite destination. Option JSON <code>filter</code> ; en ligne de commande, <code>--filter</code> avec <code>--k</code>, <code>--alpha</code>, <code>--share</code>, <code>--n</code> ou <code>--min</code>. <code>k</code> ne vaut que pour <code>top_k</code> : un <code>k</code> différent de la valeur par défaut à côté d’un autre filtre est refusé, pas ignoré.",
  )}</p>
</div>
${kinds}

<div class="prose">
<h2 id="same-data">${t("O mesmo dado sob quatro filtros", "The same data under four filters", "Los mismos datos con cuatro filtros", "Les mêmes données sous quatre filtres")}</h2>
<p>${t(
    `A cidade sintética de <a href="pipeline.html">Como funciona</a>, agrupada: ${tk.metrics.places} lugares e ${c.nf(pairs)} pares. Todos os pares são encaminhados em todas as figuras (o volume nos corredores é o mesmo, ${c.pc(tk.accounting.routed, tk.accounting.total)}; o resto é interno aos grupos); o filtro só decide o esqueleto. Pares de projeto: top-k ${tk.design}, dominante ${dom.design}, disparidade ${dis.design}, parcela de 80% ${sh.design}.`,
    `The synthetic city of <a href="pipeline.html">How it works</a>, grouped: ${tk.metrics.places} places and ${c.nf(pairs)} pairs. Every pair is routed in every figure (the volume in corridors is the same, ${c.pc(tk.accounting.routed, tk.accounting.total)}; the rest is internal to the groups); the filter only decides the skeleton. Design pairs: top-k ${tk.design}, dominant ${dom.design}, disparity ${dis.design}, 80% share ${sh.design}.`,
    `La ciudad sintética de <a href="pipeline.html">Cómo funciona</a>, agrupada: ${tk.metrics.places} lugares y ${c.nf(pairs)} pares. Todos los pares se enrutan en todas las figuras (el volumen en los corredores es el mismo, ${c.pc(tk.accounting.routed, tk.accounting.total)}; el resto es interno a los grupos); el filtro solo decide el esqueleto. Pares de diseño: top-k ${tk.design}, dominante ${dom.design}, disparidad ${dis.design}, fracción del 80% ${sh.design}.`,
    `La ville synthétique de <a href="pipeline.html">Fonctionnement</a>, regroupée : ${tk.metrics.places} lieux et ${c.nf(pairs)} paires. Toutes les paires sont acheminées dans toutes les figures (le volume dans les corridors est le même, ${c.pc(tk.accounting.routed, tk.accounting.total)} ; le reste est interne aux groupes) ; le filtre ne décide que du squelette. Paires de conception : top-k ${tk.design}, dominant ${dom.design}, disparité ${dis.design}, part de 80% ${sh.design}.`,
  )}</p>
</div>
${grid(c, [
    ["f-top_k", { title: t(`<code>top_k</code>, k = 3 (padrão): ${tk.design} pares de projeto`, `<code>top_k</code>, k = 3 (default): ${tk.design} design pairs`, `<code>top_k</code>, k = 3 (predeterminado): ${tk.design} pares de diseño`, `<code>top_k</code>, k = 3 (par défaut) : ${tk.design} paires de conception`) }],
    ["f-dominant", { title: t(`<code>dominant</code>: ${dom.design} pares de projeto`, `<code>dominant</code>: ${dom.design} design pairs`, `<code>dominant</code>: ${dom.design} pares de diseño`, `<code>dominant</code> : ${dom.design} paires de conception`) }],
    ["f-disparity", { title: t(`<code>disparity</code>, alpha = 0,05: ${dis.design} pares de projeto`, `<code>disparity</code>, alpha = 0.05: ${dis.design} design pairs`, `<code>disparity</code>, alpha = 0,05: ${dis.design} pares de diseño`, `<code>disparity</code>, alpha = 0,05 : ${dis.design} paires de conception`) }],
    ["f-share", { title: t(`<code>share</code> = 0,8: ${sh.design} pares de projeto`, `<code>share</code> = 0.8: ${sh.design} design pairs`, `<code>share</code> = 0,8: ${sh.design} pares de diseño`, `<code>share</code> = 0,8 : ${sh.design} paires de conception`) }],
  ], 2)}

<div class="prose">
<div class="callout" role="note" id="sparse">
<p><strong class="k">${t(
    "Filtro esparso com <code>represent: \"all\"</code>.",
    "A sparse filter with <code>represent: \"all\"</code>.",
    "Filtro disperso con <code>represent: \"all\"</code>.",
    "Filtre clairsemé avec <code>represent: \"all\"</code>.",
  )}</strong> ${t(
    `O fluxo dominante dá a cada lugar no máximo um par de projeto: o esqueleto vira uma árvore (aqui ${m(dom).segments} trechos para ${dom.metrics.places} lugares). Com <code>represent: "all"</code>, todos os ${c.nf(pairs)} pares são então encaminhados por essa árvore, e os que não estão nela fazem voltas longas: desvio médio ${c.nf(m(dom).stretch_mean, 2)} e máximo ${c.nf(m(dom).stretch_max, 2)}, contra ${c.nf(m(tk).stretch_mean, 2)} e ${c.nf(m(tk).stretch_max, 2)} com o top-k. Na REGIC o máximo chega a ${c.nf(m(rgAll).stretch_max, 1)}. As cargas dos troncos ficam infladas por pares que, na realidade, não passariam por ali. Com um filtro esparso, use <code>represent: "design"</code>: só os pares de projeto são desenhados, os demais ficam contados como filtrados na linha de honestidade. Quando o desvio máximo passa de 4 com um filtro que não é o top-k e <code>represent: "all"</code>, o próprio spec avisa, em <code>meta.warnings</code>${sparseWarning(dom) ? "" : " (aqui só na REGIC)"} (os avisos do núcleo são em inglês): <q lang="en">${c.esc(ws)}</q>.`,
    `The dominant flow gives each place at most one design pair: the skeleton becomes a tree (here ${m(dom).segments} segments for ${dom.metrics.places} places). With <code>represent: "all"</code>, all ${c.nf(pairs)} pairs are then routed through that tree, and those not on it take long detours: mean detour ${c.nf(m(dom).stretch_mean, 2)} and largest ${c.nf(m(dom).stretch_max, 2)}, against ${c.nf(m(tk).stretch_mean, 2)} and ${c.nf(m(tk).stretch_max, 2)} with top-k. On REGIC the largest reaches ${c.nf(m(rgAll).stretch_max, 1)}. The loads of the trunks are inflated by pairs that would not, in reality, go that way. With a sparse filter, use <code>represent: "design"</code>: only the design pairs are drawn, the others are counted as filtered in the honesty line. When the largest detour is above 4 with a filter other than top-k and <code>represent: "all"</code>, the spec itself warns, in <code>meta.warnings</code>${sparseWarning(dom) ? "" : " (here only on REGIC)"}: <q>${c.esc(ws)}</q>.`,
    `El flujo dominante da a cada lugar como mucho un par de diseño: el esqueleto se convierte en un árbol (aquí ${m(dom).segments} tramos para ${dom.metrics.places} lugares). Con <code>represent: "all"</code>, los ${c.nf(pairs)} pares se enrutan entonces por ese árbol, y los que no están en él dan grandes rodeos: rodeo medio ${c.nf(m(dom).stretch_mean, 2)} y máximo ${c.nf(m(dom).stretch_max, 2)}, frente a ${c.nf(m(tk).stretch_mean, 2)} y ${c.nf(m(tk).stretch_max, 2)} con el top-k. En la REGIC el máximo llega a ${c.nf(m(rgAll).stretch_max, 1)}. Las cargas de los troncos quedan infladas por pares que, en realidad, no pasarían por ahí. Con un filtro disperso, usa <code>represent: "design"</code>: solo se dibujan los pares de diseño, y los demás se cuentan como filtrados en la línea de honestidad. Cuando el rodeo máximo supera 4 con un filtro que no es el top-k y <code>represent: "all"</code>, el propio spec lo advierte, en <code>meta.warnings</code>${sparseWarning(dom) ? "" : " (aquí solo en la REGIC)"} (los avisos del núcleo están en inglés): <q lang="en">${c.esc(ws)}</q>.`,
    `Le flux dominant donne à chaque lieu au plus une paire de conception : le squelette devient un arbre (ici ${m(dom).segments} tronçons pour ${dom.metrics.places} lieux). Avec <code>represent: "all"</code>, les ${c.nf(pairs)} paires sont alors toutes acheminées par cet arbre, et celles qui n’en font pas partie font de longs détours : détour moyen ${c.nf(m(dom).stretch_mean, 2)} et maximal ${c.nf(m(dom).stretch_max, 2)}, contre ${c.nf(m(tk).stretch_mean, 2)} et ${c.nf(m(tk).stretch_max, 2)} avec le top-k. Sur la REGIC, le maximum atteint ${c.nf(m(rgAll).stretch_max, 1)}. Les charges des troncs sont gonflées par des paires qui, en réalité, ne passeraient pas par là. Avec un filtre clairsemé, utilisez <code>represent: "design"</code> : seules les paires de conception sont dessinées, les autres sont comptées comme filtrées dans la ligne d’honnêteté. Quand le détour maximal dépasse 4 avec un filtre autre que le top-k et <code>represent: "all"</code>, le spec lui-même avertit, dans <code>meta.warnings</code>${sparseWarning(dom) ? "" : " (ici seulement sur la REGIC)"} (les avertissements du noyau sont en anglais) : <q lang="en">${c.esc(ws)}</q>.`,
  )}</p>
</div>
</div>
${grid(c, [
    ["f-dominant", { title: t("Dominante, <code>represent: \"all\"</code>", "Dominant, <code>represent: \"all\"</code>", "Dominante, <code>represent: \"all\"</code>", "Dominant, <code>represent: \"all\"</code>") }],
    [
      "f-dominant-design",
      {
        title: t("Dominante, <code>represent: \"design\"</code>", "Dominant, <code>represent: \"design\"</code>", "Dominante, <code>represent: \"design\"</code>", "Dominant, <code>represent: \"design\"</code>"),
        note: t(
          `Só os ${domD.design} fluxos dominantes; ${filt(domD)} do volume fica como filtrado.`,
          `Only the ${domD.design} dominant flows; ${filt(domD)} of the volume is counted as filtered.`,
          `Solo los ${domD.design} flujos dominantes; el ${filt(domD)} del volumen queda como filtrado.`,
          `Seulement les ${domD.design} flux dominants ; ${filt(domD)} du volume est compté comme filtré.`,
        ),
      },
    ],
  ], 2)}

<div class="prose">
<h2 id="regic">${t(
    "A hierarquia urbana: REGIC com fluxo dominante",
    "The urban hierarchy: REGIC with the dominant flow",
    "La jerarquía urbana: REGIC con el flujo dominante",
    "La hiérarchie urbaine : la REGIC avec le flux dominant",
  )}</h2>
<p>${t(
    `As ligações do questionário da REGIC 2018 (IBGE) com origem nos municípios de Pernambuco (<a href="../data/regic_pe.json"><code>regic_pe.json</code></a>, a mesma da <a href="gallery.html#regic">galeria</a>). Com o fluxo dominante e <code>represent: "design"</code>, cada município desenha só a sua ligação principal para um lugar maior, e o que se vê é a rede de subordinação: ${rg.design} fluxos dominantes em ${m(rg).segments} trechos. Os ${rg.terminals.count} lugares sem fluxo dominante são os topos da hierarquia (os de fora do estado entram porque o dado não tem ligações saindo deles); os maiores, por chegadas: ${c.esc(rg.terminals.names)}`,
    `The links of the REGIC 2018 survey (IBGE) that start in the municipalities of Pernambuco (<a href="../data/regic_pe.json"><code>regic_pe.json</code></a>, the same as in the <a href="gallery.html#regic">gallery</a>). With the dominant flow and <code>represent: "design"</code>, each municipality draws only its main link to a larger place, and what shows is the network of dependence: ${rg.design} dominant flows on ${m(rg).segments} segments. The ${rg.terminals.count} places without a dominant flow are the tops of the hierarchy (those outside the state are among them because the data has no links leaving them); the largest, by arrivals: ${c.esc(rg.terminals.names)}`,
    `Los vínculos del cuestionario de la REGIC 2018 (IBGE) con origen en los municipios de Pernambuco (<a href="../data/regic_pe.json"><code>regic_pe.json</code></a>, los mismos de la <a href="gallery.html#regic">galería</a>). Con el flujo dominante y <code>represent: "design"</code>, cada municipio dibuja solo su vínculo principal hacia un lugar mayor, y lo que se ve es la red de subordinación: ${rg.design} flujos dominantes en ${m(rg).segments} tramos. Los ${rg.terminals.count} lugares sin flujo dominante son las cimas de la jerarquía (los de fuera del estado aparecen porque los datos no tienen vínculos que salgan de ellos); los mayores, por llegadas: ${c.esc(rg.terminals.names)}`,
    `Les liens de l’enquête REGIC 2018 (IBGE) qui partent des communes du Pernambouc (<a href="../data/regic_pe.json"><code>regic_pe.json</code></a>, les mêmes que dans la <a href="gallery.html#regic">galerie</a>). Avec le flux dominant et <code>represent: "design"</code>, chaque commune ne dessine que son lien principal vers un lieu plus grand, et ce qui apparaît est le réseau de subordination : ${rg.design} flux dominants sur ${m(rg).segments} tronçons. Les ${rg.terminals.count} lieux sans flux dominant sont les sommets de la hiérarchie (ceux situés hors de l’État en font partie parce que les données n’ont aucun lien qui en part) ; les plus grands, par arrivées : ${c.esc(rg.terminals.names)}`,
  )}</p>
</div>
${card(c, "f-regic-dominant", {
    title: t(
      "REGIC em Pernambuco, fluxo dominante, só os pares de projeto",
      "REGIC in Pernambuco, dominant flow, design pairs only",
      "REGIC en Pernambuco, flujo dominante, solo los pares de diseño",
      "REGIC au Pernambouc, flux dominant, paires de conception seulement",
    ),
  })}
<div class="prose">
<p class="small">${t(
    `Os lugares fora do estado ficam fora da moldura (<code>frame_on_boundary</code>) e os trechos até eles saem pela borda. ${filt(rg)} do volume (os vínculos que não são o principal de cada lugar) está fora da figura e assim declarado na linha de honestidade. Fonte: IBGE, REGIC 2018; percentuais convertidos em pessoas-equivalentes pela população da origem (IBGE 2022).`,
    `Places outside the state fall outside the frame (<code>frame_on_boundary</code>) and the segments towards them leave through the edge. ${filt(rg)} of the volume (the links that are not each place's main one) is left out of the figure and declared so in the honesty line. Source: IBGE, REGIC 2018; percentages converted into person-equivalents by the population of the origin (IBGE 2022).`,
    `Los lugares fuera del estado quedan fuera del marco (<code>frame_on_boundary</code>) y los tramos hacia ellos salen por el borde. El ${filt(rg)} del volumen (los vínculos que no son el principal de cada lugar) queda fuera de la figura, y así se declara en la línea de honestidad. Fuente: IBGE, REGIC 2018; porcentajes convertidos en personas equivalentes según la población del origen (IBGE 2022).`,
    `Les lieux situés hors de l’État restent hors du cadre (<code>frame_on_boundary</code>) et les tronçons qui y mènent sortent par le bord. ${filt(rg)} du volume (les liens qui ne sont pas le lien principal de chaque lieu) est hors de la figure, et déclaré comme tel dans la ligne d’honnêteté. Source : IBGE, REGIC 2018 ; pourcentages convertis en équivalents-personnes d’après la population de l’origine (IBGE 2022).`,
  )}</p>

<h2 id="notes">${t("O que nenhum filtro garante", "What no filter guarantees", "Lo que ningún filtro garantiza", "Ce qu’aucun filtre ne garantit")}</h2>
<ul>
<li>${t(
    "Conectividade, cobertura por lugar ou um número de trechos: a cobertura é medida depois (<code>place_coverage_min</code>), não imposta.",
    "Connectivity, coverage per place or a number of segments: coverage is measured afterwards (<code>place_coverage_min</code>), not imposed.",
    "Conectividad, cobertura por lugar o un número de tramos: la cobertura se mide después (<code>place_coverage_min</code>), no se impone.",
    "La connexité, la couverture par lieu ou un nombre de tronçons : la couverture est mesurée après coup (<code>place_coverage_min</code>), pas imposée.",
  )}</li>
<li>${t(
    "A dominância ignora a distância e o fluxo interno: um lugar cujo maior fluxo vai para um lugar maior e distante fica ligado a ele.",
    "Dominance ignores distance and internal flow: a place whose largest flow goes to a larger, distant place is attached to it.",
    "La dominancia ignora la distancia y el flujo interno: un lugar cuyo mayor flujo va a un lugar mayor y lejano queda ligado a él.",
    "La dominance ignore la distance et le flux interne : un lieu dont le plus grand flux va vers un lieu plus grand et lointain y reste rattaché.",
  )}</li>
<li>${t(
    "Na disparidade, <code>alpha</code> é um botão, não um nível de teste com correção para comparações múltiplas; o p-valor de um lugar com muitíssimos vínculos pode chegar a 0.",
    "In the disparity filter, <code>alpha</code> is a knob, not a test level with a correction for multiple comparisons; the p-value of a place with very many links can reach 0.",
    "En el filtro de disparidad, <code>alpha</code> es un mando de ajuste, no un nivel de prueba con corrección por comparaciones múltiples; el p-valor de un lugar con muchísimos vínculos puede llegar a 0.",
    "Dans le filtre de disparité, <code>alpha</code> est un bouton de réglage, pas un niveau de test corrigé pour les comparaisons multiples ; la p-valeur d’un lieu qui a de très nombreux liens peut atteindre 0.",
  )}</li>
<li>${t(
    "<b>Fluxo líquido não existe.</b> Trocar cada par de sentidos opostos pela diferença muda valores, não é uma máscara: exigiria um quinto termo na contabilidade (o volume cancelado) e não tem categoria definida no modo linhas. Foi examinado e deixado de fora.",
    "<b>There is no net flow.</b> Replacing each couple of opposite pairs by their difference changes values, it is not a mask: it would need a fifth term in the accounting (the cancelled volume) and has no defined category in the lines mode. It was examined and left out.",
    "<b>No existe flujo neto.</b> Sustituir cada pareja de pares de sentidos opuestos por su diferencia cambia valores, no es una máscara: exigiría un quinto término en la contabilidad (el volumen cancelado) y no tiene categoría definida en el modo líneas. Se examinó y se dejó fuera.",
    "<b>Le flux net n’existe pas.</b> Remplacer chaque couple de paires de sens opposés par leur différence modifie des valeurs, ce n’est pas un masque : il faudrait un cinquième terme dans la comptabilité (le volume annulé), et il n’a pas de catégorie définie en mode lignes. Cela a été examiné et écarté.",
  )}</li>
</ul>
</div>
`;
  return {
    title: t("Filtros", "Filters", "Filtros", "Filtres"),
    description: t(
      "Os filtros do milkflow (top-k, fluxo dominante, disparidade, parcela, maiores, limiar) no mesmo dado, e a hierarquia da REGIC.",
      "The milkflow filters (top-k, dominant flow, disparity, share, largest, threshold) on the same data, and the REGIC hierarchy.",
      "Los filtros de milkflow (top-k, flujo dominante, disparidad, fracción, mayores, umbral) sobre los mismos datos, y la jerarquía de la REGIC.",
      "Les filtres de milkflow (top-k, flux dominant, disparité, part, plus grandes, seuil) sur les mêmes données, et la hiérarchie de la REGIC.",
    ),
    body,
  };
}
