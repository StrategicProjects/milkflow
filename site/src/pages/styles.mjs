// "Estilos" / "Styles": themes × palettes, stroke and directions, corners
// and the place symbol, the parameters of the computation, the language.
// Every figure comes from figs.mjs (drawn at build time by the library,
// with the options printed under it); the colour tables are those of
// chapter 7 of crates/milk/src/svg.rs.
import { card, grid } from "./cards.mjs";

const PALETTES = [
  ["red", "#C9372C", "#FF7A5C"],
  ["blue", "#1F5FAD", "#5AAAF0"],
  ["green", "#1D7A45", "#4CC38A"],
  ["amber", "#A86200", "#F2B33D"],
  ["purple", "#7A3F9E", "#B992F2"],
  ["graphite", "#3E444B", "#C3C9CF"],
];

export default function styles(c) {
  const { t } = c;
  const sw = (hex, dark = false) =>
    `<span class="swatch${dark ? " on-dark" : ""}" style="--c:${hex}" aria-hidden="true"></span><code>${hex}</code>`;
  const palettes = `<div class="table"><table>
<caption class="small">${t("As paletas (capítulo 7, “Palettes”): uma cor no papel claro, outra no escuro.", "The palettes (chapter 7, “Palettes”): one colour on light paper, another on dark paper.", "Las paletas (capítulo 7, “Palettes”): un color sobre papel claro y otro sobre papel oscuro.", "Les palettes (chapitre 7, « Palettes ») : une couleur sur papier clair, une autre sur papier sombre.")}</caption>
<thead><tr><th scope="col"><code>palette</code></th><th scope="col">${t("papel claro (<code>light</code>, <code>print</code>, <code>basemap</code>)", "light paper (<code>light</code>, <code>print</code>, <code>basemap</code>)", "papel claro (<code>light</code>, <code>print</code>, <code>basemap</code>)", "papier clair (<code>light</code>, <code>print</code>, <code>basemap</code>)")}</th><th scope="col">${t("papel escuro (<code>dark</code>)", "dark paper (<code>dark</code>)", "papel oscuro (<code>dark</code>)", "papier sombre (<code>dark</code>)")}</th></tr></thead>
<tbody>${PALETTES.map(([n, l, d]) => `<tr><td><code>"${n}"</code>${n === "red" ? t(" (a dos temas claro e escuro)", " (the light and dark themes' own)", " (la de los temas claro y oscuro)", " (celle des thèmes clair et sombre)") : ""}</td><td>${sw(l)}</td><td>${sw(d, true)}</td></tr>`).join("")}</tbody></table></div>`;

  const themes = `<div class="table"><table>
<thead><tr><th scope="col"><code>theme</code></th><th scope="col">${t("papel", "paper", "papel", "papier")}</th><th scope="col">${t("corredores", "corridors", "corredores", "corridors")}</th><th scope="col">${t("para", "for", "para", "usage")}</th></tr></thead>
<tbody>
<tr><td><code>"light"</code> (${t("padrão", "default", "predeterminado", "par défaut")})</td><td>${t("branco quente, terra clara", "warm off-white, light land", "blanco cálido, tierra clara", "blanc cassé chaud, terres claires")}</td><td>${t("vermelho", "red", "rojo", "rouge")} <code>#C9372C</code></td><td>${t("tela", "screen", "pantalla", "écran")}</td></tr>
<tr><td><code>"dark"</code></td><td><code>#16181B</code>, ${t("terra mais escura", "darker land", "tierra más oscura", "terres plus sombres")}</td><td>${t("coral", "coral", "coral", "corail")} <code>#FF7A5C</code></td><td>${t("tela, apresentações", "screen, slides", "pantalla, presentaciones", "écran, présentations")}</td></tr>
<tr><td><code>"print"</code></td><td>${t("branco, terra cinza muito clara", "white, very light grey land", "blanco, tierra gris muy clara", "blanc, terres gris très clair")}</td><td>${t("cinza escuro", "dark grey", "gris oscuro", "gris foncé")}</td><td>${t("impressão em preto e branco: toda cor é um cinza", "black-and-white print: every colour is a grey", "impresión en blanco y negro: todo color es un gris", "impression en noir et blanc : toute couleur est un gris")}</td></tr>
<tr><td><code>"basemap"</code></td><td>${t("nenhum; terra sem preenchimento", "none; land not filled", "ninguno; tierra sin relleno", "aucun ; terres sans remplissage")}</td><td>${t("vermelho a 0,85", "red at 0.85", "rojo a 0,85", "rouge à 0,85")}</td><td>${t("sobrepor a um mapa base", "laying over a base map", "superponer a un mapa base", "superposition à un fond de carte")}</td></tr>
</tbody></table></div>`;

  const T = (pt, en, es, fr) => t(pt, en, es, fr);
  const detail = c.figs._frame_detail;
  // "N lugares fora do quadro", as the figure writes it in its honesty line
  // (the wording of crates/milk/src/svg.rs, singular or plural, per language).
  const frameDesc = c.desc(`fig/s/fr-boundary.${c.lang}.svg`);
  const frameOut = (
    frameDesc.match(/\d+ (lugar(es)? fora do quadro|places? off the map|lugar(es)? fuera del cuadro|lieux? hors cadre)/) || [frameDesc]
  )[0].trim();
  const pal = (p) => `<code>palette: "${p}"</code>`;

  const body = `
<div class="prose">
<h1>${t("Estilos", "Styles", "Estilos", "Styles")}</h1>
<p class="lede">${t(
    "O mesmo cálculo, desenhado de outras maneiras. Cada figura desta página foi gerada pela biblioteca ao montar o site, e traz embaixo as opções exatas que a geram: em JSON (a porta comum a Rust, JavaScript, Python e R) e na linha de comando.",
    "The same computation, drawn in other ways. Every figure on this page was generated by the library when the site was built, and shows below it the exact options that make it: as JSON (the door shared by Rust, JavaScript, Python and R) and on the command line.",
    "El mismo cálculo, dibujado de otras maneras. Cada figura de esta página la generó la biblioteca al construir el sitio, y lleva debajo las opciones exactas que la producen: en JSON (la puerta común a Rust, JavaScript, Python y R) y en la línea de comandos.",
    "Le même calcul, dessiné autrement. Chaque figure de cette page a été produite par la bibliothèque lors de la construction du site, et porte en dessous les options exactes qui la produisent : en JSON (la porte commune à Rust, JavaScript, Python et R) et en ligne de commande.",
  )}</p>
<p>${t(
    `Os dados são reais e públicos: a rede de influência das cidades de Pernambuco (REGIC, <a href="../data/regic_pe.json"><code>regic_pe.json</code></a>), com <code>k = 1</code> e enquadrada no contorno do estado, e as viagens entre os municípios da Região Metropolitana do Recife (<a href="../data/rmr_municipios.json"><code>rmr_municipios.json</code></a>); as fontes estão na <a href="gallery.html">galeria</a>. O comando de cada figura diz qual arquivo ela usa. As duas formas de cada figura foram conferidas byte a byte ao gerar o site: a opção em JSON e a linha de comando dão o mesmo arquivo. <code>--title ""</code> só tira o título, que a linha de comando põe por padrão e a porta JSON não.`,
    `The data are real and public: the network of urban influence in Pernambuco (REGIC, <a href="../data/regic_pe.json"><code>regic_pe.json</code></a>), with <code>k = 1</code> and framed on the state outline, and the journeys between the municipalities of the Recife metropolitan region (<a href="../data/rmr_municipios.json"><code>rmr_municipios.json</code></a>); the sources are in the <a href="gallery.html">gallery</a>. The command of each figure names the file it uses. Both forms of every figure were checked byte for byte when the site was built: the JSON options and the command line give the same file. <code>--title ""</code> only removes the title, which the command line adds by default and the JSON door does not.`,
    `Los datos son reales y públicos: la red de influencia de las ciudades de Pernambuco (REGIC, <a href="../data/regic_pe.json"><code>regic_pe.json</code></a>), con <code>k = 1</code> y encuadrada en el contorno del estado, y los viajes entre los municipios de la Región Metropolitana de Recife (<a href="../data/rmr_municipios.json"><code>rmr_municipios.json</code></a>); las fuentes están en la <a href="gallery.html">galería</a>. El comando de cada figura indica qué archivo usa. Las dos formas de cada figura se compararon byte a byte al construir el sitio: las opciones en JSON y la línea de comandos dan el mismo archivo. <code>--title ""</code> solo quita el título, que la línea de comandos pone por defecto y la puerta JSON no.`,
    `Les données sont réelles et publiques : le réseau d’influence des villes du Pernambouc (REGIC, <a href="../data/regic_pe.json"><code>regic_pe.json</code></a>), avec <code>k = 1</code> et cadré sur le contour de l’État, et les déplacements entre les communes de la région métropolitaine de Recife (<a href="../data/rmr_municipios.json"><code>rmr_municipios.json</code></a>) ; les sources sont dans la <a href="gallery.html">galerie</a>. La commande de chaque figure indique le fichier qu’elle utilise. Les deux formes de chaque figure ont été comparées octet par octet lors de la construction du site : les options JSON et la ligne de commande donnent le même fichier. <code>--title ""</code> retire seulement le titre, que la ligne de commande ajoute par défaut et la porte JSON non.`,
  )}</p>
<p>${t(
    "Nas seções 1 a 3 só o estilo muda: o <code>FlowSpec</code> é o mesmo e o SVG é função pura dele e do estilo. A seção 4 mexe no cálculo.",
    "In sections 1 to 3 only the style changes: the <code>FlowSpec</code> is the same and the SVG is a pure function of it and of the style. Section 4 changes the computation.",
    "En las secciones 1 a 3 solo cambia el estilo: el <code>FlowSpec</code> es el mismo y el SVG es una función pura de él y del estilo. La sección 4 toca el cálculo.",
    "Dans les sections 1 à 3, seul le style change : le <code>FlowSpec</code> est le même et le SVG est une fonction pure de celui-ci et du style. La section 4 modifie le calcul.",
  )}</p>
<nav aria-label="${t("Nesta página", "On this page", "En esta página", "Sur cette page")}"><p class="small">
<a href="#themes">1. ${t("Temas e paletas", "Themes and palettes", "Temas y paletas", "Thèmes et palettes")}</a> ·
<a href="#stroke">2. ${t("Traço e sentidos", "Stroke and directions", "Trazo y sentidos", "Tracé et sens")}</a> ·
<a href="#corners">3. ${t("Cantos e lugares", "Corners and places", "Esquinas y lugares", "Angles et lieux")}</a> ·
<a href="#params">4. mu, k, max_stretch</a> ·
<a href="#lang">5. ${t("Idioma", "Language", "Idioma", "Langue")}</a> ·
<a href="#frame">6. ${t("Enquadramento no contorno", "Framing on the boundary", "Encuadre en el contorno", "Cadrage sur le contour")}</a> ·
<a href="#tikz">7. TikZ</a> ·
<a href="#other">8. ${t("Outras opções", "Other options", "Otras opciones", "Autres options")}</a></p></nav>

<h2 id="themes">1. ${t("Temas e paletas", "Themes and palettes", "Temas y paletas", "Thèmes et palettes")}</h2>
<p>${t(
    "O tema (<code>theme</code>) fixa o papel, os halos, a tinta do texto, o contexto e a cor de destaque. A paleta (<code>palette</code>) troca só a cor dos corredores, afinada para o papel; uma cor explícita (<code>accent</code>) vence as duas. A cor tem um único papel: o destaque dos corredores. O volume nunca é codificado por cor, só pela espessura.",
    "The theme (<code>theme</code>) sets the paper, the halos, the ink of the text, the context and the accent colour. The palette (<code>palette</code>) changes only the colour of the corridors, tuned to the paper; an explicit colour (<code>accent</code>) wins over both. Colour has one role only: the accent of the corridors. Volume is never coded by colour, only by width.",
    "El tema (<code>theme</code>) fija el papel, los halos, la tinta del texto, el contexto y el color de realce. La paleta (<code>palette</code>) cambia solo el color de los corredores, ajustado al papel; un color explícito (<code>accent</code>) prevalece sobre ambos. El color tiene un único papel: el realce de los corredores. El volumen nunca se codifica con color, solo con el grosor.",
    "Le thème (<code>theme</code>) fixe le papier, les halos, l’encre du texte, le contexte et la couleur d’accent. La palette (<code>palette</code>) ne change que la couleur des corridors, ajustée au papier ; une couleur explicite (<code>accent</code>) l’emporte sur les deux. La couleur n’a qu’un rôle : l’accent des corridors. Le volume n’est jamais codé par la couleur, seulement par l’épaisseur.",
  )}</p>
</div>
${themes}
${palettes}
<div class="prose">
<p class="small">${t(
    "Cada cor foi testada com contraste de pelo menos 3:1 (WCAG) contra o halo, o fundo e a terra de cada tema; a mais baixa é âmbar sobre a terra clara, 4,1. Os rótulos nunca usam a cor de destaque.",
    "Each colour is tested at a contrast of at least 3:1 (WCAG) against the halo, the background and the land of every theme; the lowest is amber on the light land, 4.1. Labels never take the accent.",
    "Cada color se probó con un contraste de al menos 3:1 (WCAG) frente al halo, el fondo y la tierra de cada tema; el más bajo es el ámbar sobre la tierra clara, 4,1. Los rótulos nunca usan el color de realce.",
    "Chaque couleur a été testée avec un contraste d’au moins 3:1 (WCAG) par rapport au halo, au fond et aux terres de chaque thème ; le plus faible est l’ambre sur les terres claires, 4,1. Les étiquettes ne prennent jamais la couleur d’accent.",
  )}</p>
<p>${t(
    "Em <code>print</code> tudo é cinza; uma paleta devolve cor só aos corredores, para impressora colorida. Em <code>basemap</code> não há fundo nem terra preenchida, os halos são brancos e os corredores ficam a 0,85 de opacidade, para sobrepor a um mapa: aqui a figura está sobre um xadrez para mostrar a transparência.",
    "In <code>print</code> everything is grey; a palette brings colour back to the corridors only, for a colour printer. In <code>basemap</code> there is no background nor filled land, halos are white and corridors sit at 0.85 opacity, to lay over a map: here the figure sits on a checkerboard to show the transparency.",
    "En <code>print</code> todo es gris; una paleta devuelve el color solo a los corredores, para una impresora a color. En <code>basemap</code> no hay fondo ni tierra rellena, los halos son blancos y los corredores quedan a 0,85 de opacidad, para superponerse a un mapa: aquí la figura está sobre un damero para mostrar la transparencia.",
    "En <code>print</code>, tout est gris ; une palette rend la couleur aux seuls corridors, pour une imprimante couleur. En <code>basemap</code>, il n’y a ni fond ni terres remplies, les halos sont blancs et les corridors sont à 0,85 d’opacité, pour se superposer à une carte : ici, la figure est posée sur un damier pour montrer la transparence.",
  )}</p>
</div>
${grid(c, [
    ["fr-boundary", { title: T("<code>light</code> (padrão)", "<code>light</code> (default)", "<code>light</code> (predeterminado)", "<code>light</code> (par défaut)"), numbers: false }],
    ["th-dark", { title: "<code>dark</code>", numbers: false }],
    ["th-print", { title: "<code>print</code>", numbers: false }],
    ["th-basemap", { title: "<code>basemap</code>, " + pal("blue"), numbers: false }],
  ], 2)}
<details class="catalogue">
<summary>${t(
    "Todas as combinações de tema e paleta (16 figuras, na Região Metropolitana do Recife)",
    "Every combination of theme and palette (16 figures, on the Recife metropolitan region)",
    "Todas las combinaciones de tema y paleta (16 figuras, en la Región Metropolitana de Recife)",
    "Toutes les combinaisons de thème et de palette (16 figures, sur la région métropolitaine de Recife)",
  )}</summary>
<div class="prose"><h3>${t("Tema claro", "Light theme", "Tema claro", "Thème clair")}</h3></div>
${grid(c, [
    ["t-light", { title: T("Claro, cor do tema", "Light, the theme's colour", "Claro, color del tema", "Clair, couleur du thème"), numbers: false }],
    ["t-light-blue", { title: pal("blue"), numbers: false }],
    ["t-light-green", { title: pal("green"), numbers: false }],
    ["t-light-amber", { title: pal("amber"), numbers: false }],
    ["t-light-purple", { title: pal("purple"), numbers: false }],
    ["t-light-graphite", { title: pal("graphite"), numbers: false }],
  ])}
<div class="prose"><h3>${t("Tema escuro", "Dark theme", "Tema oscuro", "Thème sombre")}</h3></div>
${grid(c, [
    ["t-dark", { title: T("Escuro, cor do tema", "Dark, the theme's colour", "Oscuro, color del tema", "Sombre, couleur du thème"), numbers: false }],
    ["t-dark-blue", { title: pal("blue"), numbers: false }],
    ["t-dark-green", { title: pal("green"), numbers: false }],
    ["t-dark-amber", { title: pal("amber"), numbers: false }],
    ["t-dark-purple", { title: pal("purple"), numbers: false }],
    ["t-dark-graphite", { title: pal("graphite"), numbers: false }],
  ])}
<div class="prose"><h3>${t("Impressão e mapa base", "Print and base map", "Impresión y mapa base", "Impression et fond de carte")}</h3></div>
${grid(c, [
    ["t-print", { title: T("Impressão", "Print", "Impresión", "Impression"), numbers: false }],
    ["t-print-blue", { title: T("Impressão, ", "Print, ", "Impresión, ", "Impression, ") + pal("blue"), numbers: false }],
    ["t-basemap", { title: T("Mapa base", "Base map", "Mapa base", "Fond de carte"), numbers: false }],
    ["t-basemap-blue", { title: T("Mapa base, ", "Base map, ", "Mapa base, ", "Fond de carte, ") + pal("blue"), numbers: false }],
  ])}
</details>

<div class="prose">
<h2 id="stroke">2. ${t("Traço e sentidos", "Stroke and directions", "Trazo y sentidos", "Tracé et sens")}</h2>
<p>${t(
    "Uma faixa sólida por trecho (o padrão), um feixe de trilhos finos, ou uma faixa por sentido. Com trilhos (<code>stroke: \"rails\"</code>) a classe <i>c</i> vira <i>c</i> + 1 trilhos de <code>rail_width</code> px separados por <code>rail_gap</code> px, no máximo <code>max_rails</code>. Com <code>directions: \"split\"</code> cada sentido tem a sua faixa, à direita de quem segue (mão direita), com a classe do <b>seu</b> volume nas quebras da legenda; a assimetria entre ida e volta aparece.",
    "One solid band per segment (the default), a bundle of thin rails, or one lane per direction. With rails (<code>stroke: \"rails\"</code>) class <i>c</i> becomes <i>c</i> + 1 rails of <code>rail_width</code> px separated by <code>rail_gap</code> px, at most <code>max_rails</code>. With <code>directions: \"split\"</code> each direction gets its own lane, on the right of the traveller (right-hand traffic), with the class of <b>its own</b> volume on the legend's breaks; the asymmetry between the two directions shows.",
    "Una banda sólida por tramo (lo predeterminado), un haz de rieles finos o un carril por sentido. Con rieles (<code>stroke: \"rails\"</code>) la clase <i>c</i> se convierte en <i>c</i> + 1 rieles de <code>rail_width</code> px separados por <code>rail_gap</code> px, como máximo <code>max_rails</code>. Con <code>directions: \"split\"</code> cada sentido tiene su propio carril, a la derecha de quien circula (mano derecha), con la clase de <b>su propio</b> volumen según los cortes de la leyenda; la asimetría entre ida y vuelta se hace visible.",
    "Une bande pleine par tronçon (par défaut), un faisceau de rails fins, ou une voie par sens. Avec les rails (<code>stroke: \"rails\"</code>), la classe <i>c</i> devient <i>c</i> + 1 rails de <code>rail_width</code> px séparés de <code>rail_gap</code> px, au plus <code>max_rails</code>. Avec <code>directions: \"split\"</code>, chaque sens a sa propre voie, à droite de celui qui circule (circulation à droite), avec la classe de <b>son propre</b> volume selon les seuils de la légende ; l’asymétrie entre l’aller et le retour apparaît.",
  )}</p>
<p>${t(
    "<code>direction_colours: true</code> (só com <code>split</code>) pinta cada faixa com uma de duas cores seguras para daltônicos (azul e laranja, Okabe–Ito): laranja quando a faixa vai rumo ao <b>lugar principal</b> (o de maior volume próprio), azul quando sai dele. Numa cidade com um centro, isso se lê “rumo ao centro” e “saindo do centro” em todo corredor; na RMR, rumo ao Recife.",
    "<code>direction_colours: true</code> (only with <code>split</code>) paints each lane in one of two colours safe for colour-blind readers (blue and orange, Okabe–Ito): orange when the lane heads to the <b>main place</b> (the one with the largest own volume), blue when it leaves it. In a city with one centre that reads “towards the centre” and “away from it” on every corridor; in the Recife region, towards Recife.",
    "<code>direction_colours: true</code> (solo con <code>split</code>) pinta cada carril con uno de dos colores aptos para personas daltónicas (azul y naranja, Okabe–Ito): naranja cuando el carril va hacia el <b>lugar principal</b> (el de mayor volumen propio), azul cuando sale de él. En una ciudad con un centro, eso se lee “hacia el centro” y “saliendo del centro” en cada corredor; en la región metropolitana de Recife, hacia Recife.",
    "<code>direction_colours: true</code> (seulement avec <code>split</code>) peint chaque voie de l’une de deux couleurs sûres pour les personnes daltoniennes (bleu et orange, Okabe–Ito) : orange quand la voie va vers le <b>lieu principal</b> (celui dont le volume propre est le plus grand), bleu quand elle en part. Dans une ville à un seul centre, cela se lit « vers le centre » et « depuis le centre » sur chaque corridor ; dans la région métropolitaine de Recife, vers Recife.",
  )}</p>
</div>
${grid(c, [
    ["t-light", { title: T("Faixa sólida (padrão)", "Solid band (default)", "Banda sólida (predeterminado)", "Bande pleine (par défaut)"), numbers: false }],
    ["s-rails", { title: T("Trilhos", "Rails", "Rieles", "Rails"), note: T("1,6 px, vão de 1,5 px, até 8 (os padrões).", "1.6 px, 1.5 px gap, up to 8 (the defaults).", "1,6 px, separación de 1,5 px, hasta 8 (los valores predeterminados).", "1,6 px, écart de 1,5 px, jusqu’à 8 (les valeurs par défaut)."), numbers: false }],
    ["s-split-colours", { title: T("Uma faixa por sentido, duas cores", "One lane per direction, two colours", "Un carril por sentido, dos colores", "Une voie par sens, deux couleurs"), note: T("Laranja: rumo ao Recife.", "Orange: towards Recife.", "Naranja: hacia Recife.", "Orange : vers Recife."), numbers: false }],
  ])}
<div class="prose">
<p class="small">${t(
    "Trilhos e dois sentidos não se combinam: a biblioteca desenha as faixas sólidas e a linha de comando recusa a combinação. Em centro denso as faixas por sentido são estreitadas (até 45%) e ainda ficam largas. No modo linhas (<a href=\"lines.html\">Linhas</a>) <code>split</code>, <code>direction_colours</code> e <code>rails</code> são ignorados: as linhas ocupam a largura do corredor.",
    "Rails and split directions do not combine: the library draws the lanes solid and the command line refuses the combination. In a dense centre the split lanes are narrowed (down to 45%) and are still wide. In the lines mode (<a href=\"lines.html\">Lines</a>) <code>split</code>, <code>direction_colours</code> and <code>rails</code> are ignored: the lines take the width of the corridor.",
    "Los rieles y los dos sentidos no se combinan: la biblioteca dibuja los carriles sólidos y la línea de comandos rechaza la combinación. En un centro denso los carriles por sentido se estrechan (hasta el 45%) y aun así quedan anchos. En el modo de líneas (<a href=\"lines.html\">Líneas</a>) se ignoran <code>split</code>, <code>direction_colours</code> y <code>rails</code>: las líneas ocupan el ancho del corredor.",
    "Les rails et les deux sens ne se combinent pas : la bibliothèque dessine les voies pleines et la ligne de commande refuse la combinaison. Dans un centre dense, les voies par sens sont rétrécies (jusqu’à 45%) et restent pourtant larges. En mode lignes (<a href=\"lines.html\">Lignes</a>), <code>split</code>, <code>direction_colours</code> et <code>rails</code> sont ignorés : les lignes occupent la largeur du corridor.",
  )}</p>

<h2 id="corners">3. ${t("Cantos e lugares", "Corners and places", "Esquinas y lugares", "Angles et lieux")}</h2>
<p>${t(
    "<code>corners</code> decide como os traços dobram e terminam, para faixas, trilhos e sentidos: <code>\"round\"</code> (padrão), <code>\"mitre\"</code> (juntas em esquadria, pontas retas, junções quadradas: um ar técnico), <code>\"smooth\"</code> (as dobras <b>dentro</b> de um trecho viram arcos de raio <code>corner_radius</code>, 12 px por padrão) ou <code>\"bevel\"</code> (cada dobra é cortada por um pedaço reto que começa <code>corner_radius</code> antes dela). O raio é limitado pela metade do pedaço mais curto ao lado de cada dobra, de modo que dois arcos nunca se sobrepõem. No traçado geográfico os trechos são retos e só dobram nos lugares, que o símbolo cobre; por isso as figuras desta seção usam posições fixas (<code>schematic_options: {pin: true}</code>, <code>--pin</code>): cada município fica no seu ponto e os trechos dobram em 0°, 45° e 90°.",
    "<code>corners</code> sets how strokes turn and end, for bands, rails and lanes: <code>\"round\"</code> (default), <code>\"mitre\"</code> (mitred joins, butt ends, square junctions: a technical look), <code>\"smooth\"</code> (the bends <b>inside</b> a segment become arcs of radius <code>corner_radius</code>, 12 px by default) or <code>\"bevel\"</code> (each bend is cut by a straight piece that starts <code>corner_radius</code> before it). The radius is limited by half the shorter piece next to each bend, so two arcs never overlap. In the geographic layout segments are straight and only bend at places, which the symbol covers; that is why the figures of this section are pinned (<code>schematic_options: {pin: true}</code>, <code>--pin</code>): every municipality stays at its point and the segments bend at 0°, 45° and 90°.",
    "<code>corners</code> decide cómo giran y terminan los trazos, para bandas, rieles y carriles: <code>\"round\"</code> (predeterminado), <code>\"mitre\"</code> (uniones en inglete, extremos rectos, empalmes cuadrados: un aire técnico), <code>\"smooth\"</code> (los quiebres <b>dentro</b> de un tramo se vuelven arcos de radio <code>corner_radius</code>, 12 px por defecto) o <code>\"bevel\"</code> (cada quiebre se corta con un trozo recto que empieza <code>corner_radius</code> antes). El radio queda limitado por la mitad del trozo más corto junto a cada quiebre, de modo que dos arcos nunca se superponen. En el trazado geográfico los tramos son rectos y solo se quiebran en los lugares, que el símbolo cubre; por eso las figuras de esta sección usan posiciones fijas (<code>schematic_options: {pin: true}</code>, <code>--pin</code>): cada municipio queda en su punto y los tramos se quiebran a 0°, 45° y 90°.",
    "<code>corners</code> décide comment les tracés tournent et se terminent, pour les bandes, les rails et les voies : <code>\"round\"</code> (par défaut), <code>\"mitre\"</code> (joints en onglet, extrémités droites, jonctions carrées : un air technique), <code>\"smooth\"</code> (les coudes <b>à l’intérieur</b> d’un tronçon deviennent des arcs de rayon <code>corner_radius</code>, 12 px par défaut) ou <code>\"bevel\"</code> (chaque coude est coupé par un morceau droit qui commence <code>corner_radius</code> avant lui). Le rayon est limité à la moitié du morceau le plus court de part et d’autre de chaque coude, si bien que deux arcs ne se chevauchent jamais. Dans le tracé géographique, les tronçons sont droits et ne coudent qu’aux lieux, que le symbole recouvre ; c’est pourquoi les figures de cette section sont à positions fixes (<code>schematic_options: {pin: true}</code>, <code>--pin</code>) : chaque commune reste à son point et les tronçons coudent à 0°, 45° et 90°.",
  )}</p>
<p>${t(
    "<code>place_shape: \"square\"</code> desenha cada lugar como um quadrado de cantos arredondados com a mesma área do círculo.",
    "<code>place_shape: \"square\"</code> draws each place as a rounded square of the same area as the circle.",
    "<code>place_shape: \"square\"</code> dibuja cada lugar como un cuadrado de esquinas redondeadas con la misma área que el círculo.",
    "<code>place_shape: \"square\"</code> dessine chaque lieu comme un carré aux coins arrondis de même aire que le cercle.",
  )}</p>
</div>
${grid(c, [
    ["c-round", { title: T("Redondo (padrão)", "Round (default)", "Redondo (predeterminado)", "Arrondi (par défaut)"), numbers: false }],
    ["c-smooth-16", { title: T("Suave, raio 16", "Smooth, radius 16", "Suave, radio 16", "Adouci, rayon 16"), numbers: false }],
    ["c-bevel", { title: T("Chanfro, 12 px", "Bevel, 12 px", "Bisel, 12 px", "Biseau, 12 px"), numbers: false }],
    ["c-mitre-square", { title: T("Esquadria, lugares quadrados", "Mitre, square places", "Inglete, lugares cuadrados", "Onglet, lieux carrés"), numbers: false }],
  ], 3).replace('<div class="cards c3">', '<div class="cards c3" style="max-width:46rem">')}
<div class="prose">
<p class="small">${t(
    "O esmaecimento por volume (<code>fade</code>, <code>--fade</code>) clareia cada trecho em direção ao papel conforme o seu volume, para os troncos se destacarem; com cantos chanfrados na REGIC, na <a href=\"gallery.html#regic-orto-chanfro\">galeria</a>.",
    "Fading by volume (<code>fade</code>, <code>--fade</code>) lightens each segment towards the paper by its volume, so that the trunks stand out; with bevelled corners on REGIC, in the <a href=\"gallery.html#regic-orto-chanfro\">gallery</a>.",
    "La atenuación por volumen (<code>fade</code>, <code>--fade</code>) aclara cada tramo hacia el papel según su volumen, para que destaquen los troncos; con esquinas biseladas en la REGIC, en la <a href=\"gallery.html#regic-orto-chanfro\">galería</a>.",
    "L’estompage selon le volume (<code>fade</code>, <code>--fade</code>) éclaircit chaque tronçon vers le papier selon son volume, pour faire ressortir les troncs ; avec des coins biseautés sur la REGIC, dans la <a href=\"gallery.html#regic-orto-chanfro\">galerie</a>.",
  )}</p>
</div>

<div class="prose">
<h2 id="params">4. ${t("Os parâmetros do cálculo: <code>mu</code>, <code>k</code>, <code>max_stretch</code>", "The parameters of the computation: <code>mu</code>, <code>k</code>, <code>max_stretch</code>", "Los parámetros del cálculo: <code>mu</code>, <code>k</code>, <code>max_stretch</code>", "Les paramètres du calcul : <code>mu</code>, <code>k</code>, <code>max_stretch</code>")}</h2>
<p>${t(
    "Estes não são estilo: mudam o esqueleto e, portanto, o <code>FlowSpec</code>. <code>mu</code> pesa o desvio contra a tinta (maior, mais trechos e menos desvio); <code>k</code> é quantos pares por lugar desenham o esqueleto (<code>0</code>: todos); <code>max_stretch</code> limita o desvio de cada par de projeto durante a poda. Todos os pares continuam encaminhados (<code>represent: \"all\"</code>): o volume nos corredores é o mesmo, o que muda é por onde ele passa. O efeito de <code>mu</code> e de <code>k</code>, passo a passo, está em <a href=\"pipeline.html#step-e\">Como funciona</a>. Na REGIC, <code>k</code> muda bastante o desenho:",
    "These are not style: they change the skeleton and so the <code>FlowSpec</code>. <code>mu</code> weighs the detour against the ink (larger, more segments and less detour); <code>k</code> is how many pairs per place design the skeleton (<code>0</code>: all of them); <code>max_stretch</code> bounds the detour of each design pair during pruning. Every pair is still routed (<code>represent: \"all\"</code>): the volume in corridors is the same, what changes is which way it goes. The effect of <code>mu</code> and <code>k</code>, step by step, is in <a href=\"pipeline.html#step-e\">How it works</a>. On REGIC, <code>k</code> changes the drawing a lot:",
    "Estos no son estilo: cambian el esqueleto y, por lo tanto, el <code>FlowSpec</code>. <code>mu</code> pondera el rodeo frente a la tinta (mayor, más tramos y menos rodeo); <code>k</code> es cuántos pares por lugar diseñan el esqueleto (<code>0</code>: todos); <code>max_stretch</code> limita el rodeo de cada par de diseño durante la poda. Todos los pares se siguen enrutando (<code>represent: \"all\"</code>): el volumen en los corredores es el mismo, lo que cambia es por dónde pasa. El efecto de <code>mu</code> y de <code>k</code>, paso a paso, está en <a href=\"pipeline.html#step-e\">Cómo funciona</a>. En la REGIC, <code>k</code> cambia mucho el dibujo:",
    "Ce ne sont pas des styles : ils changent le squelette et donc le <code>FlowSpec</code>. <code>mu</code> pèse le détour contre l’encre (plus grand, plus de tronçons et moins de détour) ; <code>k</code> est le nombre de paires par lieu qui conçoivent le squelette (<code>0</code> : toutes) ; <code>max_stretch</code> borne le détour de chaque paire de conception pendant l’élagage. Toutes les paires restent acheminées (<code>represent: \"all\"</code>) : le volume dans les corridors est le même, ce qui change, c’est par où il passe. L’effet de <code>mu</code> et de <code>k</code>, étape par étape, est dans <a href=\"pipeline.html#step-e\">Fonctionnement</a>. Sur la REGIC, <code>k</code> change beaucoup le dessin :",
  )}</p>
</div>
${grid(c, [
    ["fr-boundary", { title: "k = 1" }],
    ["f-top_k", { title: T("k = 3 (padrão)", "k = 3 (default)", "k = 3 (predeterminado)", "k = 3 (par défaut)") }],
  ], 2)}
<div class="prose">
<p class="small">${t(
    "Com <code>k = 1</code> cada lugar desenha o esqueleto só com o seu maior vínculo, e os troncos regionais aparecem; com <code>k = 3</code> o esqueleto tem mais trechos e os pares desviam menos. O desvio é o comprimento do caminho no esqueleto dividido pela distância reta; a média é ponderada pelo valor dos pares. <code>max_stretch</code> só vale para os pares de projeto: os demais pares, encaminhados depois, podem desviar mais. O número de trechos não é necessariamente monótono em <code>mu</code>.",
    "With <code>k = 1</code> each place designs the skeleton with its largest link alone, and the regional trunks show; with <code>k = 3</code> the skeleton has more segments and the pairs detour less. The detour is the path length in the skeleton over the straight distance; the mean is weighted by the value of the pairs. <code>max_stretch</code> only binds the design pairs: the other pairs, routed afterwards, may detour more. The number of segments is not necessarily monotone in <code>mu</code>.",
    "Con <code>k = 1</code> cada lugar diseña el esqueleto solo con su mayor vínculo, y aparecen los troncos regionales; con <code>k = 3</code> el esqueleto tiene más tramos y los pares dan menos rodeo. El rodeo es la longitud del camino en el esqueleto dividida por la distancia en línea recta; la media se pondera por el valor de los pares. <code>max_stretch</code> solo se aplica a los pares de diseño: los demás pares, enrutados después, pueden dar más rodeo. El número de tramos no es necesariamente monótono en <code>mu</code>.",
    "Avec <code>k = 1</code>, chaque lieu conçoit le squelette avec son seul lien le plus fort, et les troncs régionaux apparaissent ; avec <code>k = 3</code>, le squelette a plus de tronçons et les paires font moins de détour. Le détour est la longueur du chemin dans le squelette divisée par la distance à vol d’oiseau ; la moyenne est pondérée par la valeur des paires. <code>max_stretch</code> ne s’applique qu’aux paires de conception : les autres paires, acheminées ensuite, peuvent faire un plus grand détour. Le nombre de tronçons n’est pas nécessairement monotone en <code>mu</code>.",
  )}</p>

<h2 id="lang">5. ${t("Idioma", "Language", "Idioma", "Langue")}</h2>
<p>${t(
    "<code>lang</code> (<code>\"pt\"</code>, padrão, <code>\"en\"</code>, <code>\"es\"</code> ou <code>\"fr\"</code>) escolhe a língua dos textos fixos: legenda, linha de honestidade, dicas e a página interativa. Os números seguem a língua: <code>12.345</code> e <code>4,5 mil</code> em português e em espanhol, <code>12,345</code> e <code>4.5k</code> em inglês, <code>12 345</code> e <code>4,5 k</code> em francês. As figuras de cada versão deste site foram geradas com o <code>lang</code> da sua língua. O resumo que a linha de comando imprime continua em português.",
    "<code>lang</code> (<code>\"pt\"</code>, the default, <code>\"en\"</code>, <code>\"es\"</code> or <code>\"fr\"</code>) chooses the language of the fixed texts: legend, honesty line, tooltips and the interactive page. Numbers follow the language: <code>12.345</code> and <code>4,5 mil</code> in Portuguese and Spanish, <code>12,345</code> and <code>4.5k</code> in English, <code>12 345</code> and <code>4,5 k</code> in French. The figures of each version of this site were drawn with the <code>lang</code> of its language. The summary that the command line prints stays in Portuguese.",
    "<code>lang</code> (<code>\"pt\"</code>, el predeterminado, <code>\"en\"</code>, <code>\"es\"</code> o <code>\"fr\"</code>) elige el idioma de los textos fijos: leyenda, línea de honestidad, descripciones emergentes y la página interactiva. Los números siguen el idioma: <code>12.345</code> y <code>4,5 mil</code> en portugués y en español, <code>12,345</code> y <code>4.5k</code> en inglés, <code>12 345</code> y <code>4,5 k</code> en francés. Las figuras de cada versión de este sitio se generaron con el <code>lang</code> de su idioma. El resumen que imprime la línea de comandos sigue en portugués.",
    "<code>lang</code> (<code>\"pt\"</code>, par défaut, <code>\"en\"</code>, <code>\"es\"</code> ou <code>\"fr\"</code>) choisit la langue des textes fixes : légende, ligne d’honnêteté, infobulles et page interactive. Les nombres suivent la langue : <code>12.345</code> et <code>4,5 mil</code> en portugais et en espagnol, <code>12,345</code> et <code>4.5k</code> en anglais, <code>12 345</code> et <code>4,5 k</code> en français. Les figures de chaque version de ce site ont été produites avec le <code>lang</code> de sa langue. Le résumé qu’imprime la ligne de commande reste en portugais.",
  )}</p>
</div>
<div class="row two" style="max-width:40rem">
${c.figure({
    src: "fig/s/t-light.pt.svg",
    alt: t("A figura de corredores com a legenda em português.", "The corridor figure with the legend in Portuguese.", "La figura de corredores con la leyenda en portugués.", "La figure de corridors avec la légende en portugais."),
    caption: t("<code>lang: \"pt\"</code> (padrão).", "<code>lang: \"pt\"</code> (default).", "<code>lang: \"pt\"</code> (predeterminado).", "<code>lang: \"pt\"</code> (par défaut)."),
    lazy: true,
  })}
${c.figure({
    // The page's own language (English on the Portuguese page).
    src: `fig/s/t-light.${c.lang === "pt" ? "en" : c.lang}.svg`,
    alt: t("A mesma figura com a legenda em inglês.", "The same figure with the legend in English.", "La misma figura con la leyenda en español.", "La même figure avec la légende en français."),
    caption: `<code>lang: "${c.lang === "pt" ? "en" : c.lang}"</code>.`,
    lazy: true,
  })}
</div>

<div class="prose">
<h2 id="frame">6. ${t("Enquadramento no contorno: <code>frame_on_boundary</code>", "Framing on the boundary: <code>frame_on_boundary</code>", "Encuadre en el contorno: <code>frame_on_boundary</code>", "Cadrage sur le contour : <code>frame_on_boundary</code>")}</h2>
<p>${t(
    `Quando alguns lugares ficam longe da região (um destino em outro estado), o quadro que cabe tudo encolhe a região. <code>frame_on_boundary: true</code> (<code>--frame boundary</code>) enquadra só o contorno, para a região encher a tela. O que fica de fora não é cortado em silêncio: o lugar fora da vista não é desenhado e entra na linha de honestidade (“${c.esc(frameOut)}”), e o trecho até ele é cortado na borda e termina numa seta da cor do traço, com a ponta na borda, apontando para fora ao longo do trecho; a dica da seta é a do trecho. Nada é desenhado fora da tela. O dado é a REGIC de Pernambuco com <code>k = 1</code>, a mesma da <a href="gallery.html#regic">galeria</a>.`,
    `When some places lie far from the region (a destination in another state), the frame that holds everything shrinks the region. <code>frame_on_boundary: true</code> (<code>--frame boundary</code>) frames the boundary alone, so the region fills the canvas. What is left out is not cut in silence: a place outside the view is not drawn and enters the honesty line (“${c.esc(frameOut)}”), and the segment towards it is cut at the edge and ends in an arrow in the stroke colour, its tip on the edge, pointing out along the segment; the arrow's tooltip is the segment's. Nothing is drawn outside the canvas. The data is REGIC in Pernambuco with <code>k = 1</code>, the same as in the <a href="gallery.html#regic">gallery</a>.`,
    `Cuando algunos lugares quedan lejos de la región (un destino en otro estado), el cuadro que lo abarca todo encoge la región. <code>frame_on_boundary: true</code> (<code>--frame boundary</code>) encuadra solo el contorno, para que la región llene el lienzo. Lo que queda fuera no se corta en silencio: el lugar fuera de la vista no se dibuja y entra en la línea de honestidad (“${c.esc(frameOut)}”), y el tramo hacia él se corta en el borde y termina en una flecha del color del trazo, con la punta en el borde, apuntando hacia fuera a lo largo del tramo; la descripción emergente de la flecha es la del tramo. No se dibuja nada fuera del lienzo. El dato es la REGIC de Pernambuco con <code>k = 1</code>, la misma de la <a href="gallery.html#regic">galería</a>.`,
    `Quand certains lieux sont loin de la région (une destination dans un autre État), le cadre qui contient tout rétrécit la région. <code>frame_on_boundary: true</code> (<code>--frame boundary</code>) cadre le seul contour, pour que la région remplisse le canevas. Ce qui reste dehors n’est pas coupé en silence : le lieu hors de la vue n’est pas dessiné et entre dans la ligne d’honnêteté (« ${c.esc(frameOut)} »), et le tronçon qui y mène est coupé au bord et se termine par une flèche de la couleur du tracé, la pointe sur le bord, orientée vers l’extérieur le long du tronçon ; l’infobulle de la flèche est celle du tronçon. Rien n’est dessiné hors du canevas. Les données sont la REGIC du Pernambouc avec <code>k = 1</code>, les mêmes que dans la <a href="gallery.html#regic">galerie</a>.`,
  )}</p>
</div>
${grid(c, [
    ["fr-all", { title: t("<code>frame_on_boundary: false</code> (padrão): tudo no quadro", "<code>frame_on_boundary: false</code> (default): everything in the frame", "<code>frame_on_boundary: false</code> (predeterminado): todo en el cuadro", "<code>frame_on_boundary: false</code> (par défaut) : tout dans le cadre") }],
    ["fr-boundary", { title: t("<code>frame_on_boundary: true</code>: o estado enche a tela", "<code>frame_on_boundary: true</code>: the state fills the canvas", "<code>frame_on_boundary: true</code>: el estado llena el lienzo", "<code>frame_on_boundary: true</code> : l’État remplit le canevas") }],
  ], 2)}
${c.figure({
    src: `fig/s/fr-boundary-detail.${c.lang}.svg`,
    alt: t(`Detalhe ampliado da figura enquadrada: os trechos que saem pela borda de baixo se apagam depois do contorno (${detail.exits.join("; ")}).`, `Enlarged detail of the framed figure: the segments that leave through the bottom edge fade out past the boundary (${detail.exits.join("; ")}).`, `Detalle ampliado de la figura encuadrada: los tramos que salen por el borde inferior se desvanecen tras el contorno (${detail.exits.join("; ")}).`, `Détail agrandi de la figure cadrée : les tronçons qui sortent par le bord inférieur s’effacent après le contour (${detail.exits.join(" ; ")}).`),
    caption: t(
      `Detalhe da figura da direita (o mesmo SVG, recortado e ampliado 1,6 vez): os trechos para fora do estado seguem um pouco além do contorno e se apagam no papel (<code>exits: \"fade\"</code>, o padrão), aqui ${detail.exits.map(c.esc).join(" e ")}.`,
      `Detail of the figure on the right (the same SVG, cropped and enlarged 1.6 times): the segments leaving the state go on a little past the boundary and fade into the paper (<code>exits: \"fade\"</code>, the default), here ${detail.exits.map(c.esc).join(" and ")}.`,
      `Detalle de la figura de la derecha (el mismo SVG, recortado y ampliado 1,6 veces): los tramos que salen del estado siguen un poco más allá del contorno y se desvanecen en el papel (<code>exits: \"fade\"</code>, el predeterminado), aquí ${detail.exits.map(c.esc).join(" y ")}.`,
      `Détail de la figure de droite (le même SVG, recadré et agrandi 1,6 fois) : les tronçons qui quittent l’État continuent un peu au-delà du contour et s’effacent dans le papier (<code>exits: \"fade\"</code>, par défaut), ici ${detail.exits.map(c.esc).join(" et ")}.`,
    ),
    lazy: true,
  }).replace("<figure", '<figure style="max-width:30rem"')}
<div class="prose">
<p class="small">${t(
    "Cada linha sai na sua cor e se apaga: “sai por aqui”, sem sugerir um sentido (o trecho soma os dois). <code>exits: \"dashed\"</code> a continua tracejada e <code>\"arrow\"</code> põe a seta de antes. Para onde vai está no spec e na dica do trecho (e na página interativa). Os rótulos não evitam o contorno.",
    "Each line leaves in its own colour and fades: “leaves this way”, without suggesting a direction (the segment sums both). <code>exits: \"dashed\"</code> continues it dashed and <code>\"arrow\"</code> draws the former arrowhead. Where it goes is in the spec and in the segment's tooltip (and in the interactive page). Labels do not avoid the boundary.",
    "Cada línea sale en su color y se desvanece: “sale por aquí”, sin sugerir un sentido (el tramo suma los dos). <code>exits: \"dashed\"</code> la continúa discontinua y <code>\"arrow\"</code> dibuja la flecha de antes. Adónde va está en el spec y en la descripción emergente del tramo (y en la página interactiva). Los rótulos no evitan el contorno.",
    "Chaque ligne sort dans sa couleur et s’efface : « sort par ici », sans suggérer de sens (le tronçon somme les deux). <code>exits: \"dashed\"</code> la prolonge en tirets et <code>\"arrow\"</code> dessine la flèche d’avant. Où elle va est dans le spec et dans l’infobulle du tronçon (et dans la page interactive). Les étiquettes n’évitent pas le contour.",
  )}</p>

<h2 id="tikz">7. TikZ</h2>
<p>${t(
    "Todos os estilos desta página também valem para a figura TikZ (<code>--tikz</code>, <code>tikz: true</code>), escrita da mesma cena do SVG; a <a href=\"reference.html#tikz-compare\">referência</a> mostra o SVG e o PDF compilado lado a lado com linhas, trilhos, tema escuro e dois sentidos.",
    "Every style on this page also applies to the TikZ figure (<code>--tikz</code>, <code>tikz: true</code>), written from the same scene as the SVG; the <a href=\"reference.html#tikz-compare\">reference</a> shows the SVG and the compiled PDF side by side with lines, rails, the dark theme and two directions.",
    "Todos los estilos de esta página valen también para la figura TikZ (<code>--tikz</code>, <code>tikz: true</code>), escrita a partir de la misma escena que el SVG; la <a href=\"reference.html#tikz-compare\">referencia</a> muestra el SVG y el PDF compilado lado a lado con líneas, rieles, tema oscuro y dos sentidos.",
    "Tous les styles de cette page valent aussi pour la figure TikZ (<code>--tikz</code>, <code>tikz: true</code>), écrite à partir de la même scène que le SVG ; la <a href=\"reference.html#tikz-compare\">référence</a> montre côte à côte le SVG et le PDF compilé avec lignes, rails, thème sombre et deux sens.",
  )}</p>

<h2 id="other">8. ${t("Outras opções de estilo", "Other style options", "Otras opciones de estilo", "Autres options de style")}</h2>
<p>${t(
    "Sem figura aqui, todas na <a href=\"reference.html#style\">referência</a>: a tela de partida (<code>width</code>, <code>height</code>, <code>margin</code>), as espessuras das classes (<code>class_widths</code>), o título (<code>title</code>), quantos rótulos e linhas de chamada (<code>max_labels</code>, <code>key_labels</code>), cores explícitas (<code>accent</code>, <code>background</code>), o corpo da letra (<code>font_size</code>), os raios dos lugares (<code>radius_min</code>, <code>radius_max</code>) e as opacidades (<code>corridor_opacity</code>, <code>context_opacity</code>). As opções das linhas por categoria (<code>lines</code>, <code>line_width</code>, <code>line_colours</code>) estão em <a href=\"lines.html\">Linhas</a>.",
    "Not pictured here, all in the <a href=\"reference.html#style\">reference</a>: the starting canvas (<code>width</code>, <code>height</code>, <code>margin</code>), the class widths (<code>class_widths</code>), the title (<code>title</code>), how many labels and leader lines (<code>max_labels</code>, <code>key_labels</code>), explicit colours (<code>accent</code>, <code>background</code>), the type size (<code>font_size</code>), the radii of the places (<code>radius_min</code>, <code>radius_max</code>) and the opacities (<code>corridor_opacity</code>, <code>context_opacity</code>). The options of the lines by category (<code>lines</code>, <code>line_width</code>, <code>line_colours</code>) are in <a href=\"lines.html\">Lines</a>.",
    "Sin figura aquí, todas en la <a href=\"reference.html#style\">referencia</a>: el lienzo de partida (<code>width</code>, <code>height</code>, <code>margin</code>), los grosores de las clases (<code>class_widths</code>), el título (<code>title</code>), cuántos rótulos y líneas de referencia (<code>max_labels</code>, <code>key_labels</code>), colores explícitos (<code>accent</code>, <code>background</code>), el cuerpo de la letra (<code>font_size</code>), los radios de los lugares (<code>radius_min</code>, <code>radius_max</code>) y las opacidades (<code>corridor_opacity</code>, <code>context_opacity</code>). Las opciones de las líneas por categoría (<code>lines</code>, <code>line_width</code>, <code>line_colours</code>) están en <a href=\"lines.html\">Líneas</a>.",
    "Sans figure ici, toutes dans la <a href=\"reference.html#style\">référence</a> : le canevas de départ (<code>width</code>, <code>height</code>, <code>margin</code>), les épaisseurs des classes (<code>class_widths</code>), le titre (<code>title</code>), le nombre d’étiquettes et de lignes de rappel (<code>max_labels</code>, <code>key_labels</code>), les couleurs explicites (<code>accent</code>, <code>background</code>), le corps du texte (<code>font_size</code>), les rayons des lieux (<code>radius_min</code>, <code>radius_max</code>) et les opacités (<code>corridor_opacity</code>, <code>context_opacity</code>). Les options des lignes par catégorie (<code>lines</code>, <code>line_width</code>, <code>line_colours</code>) sont dans <a href=\"lines.html\">Lignes</a>.",
  )}</p>
<p>${t("Para experimentar as combinações no navegador: <a href=\"playground.html\">Experimente</a>.", "To try the combinations in the browser: <a href=\"playground.html\">Playground</a>.", "Para probar las combinaciones en el navegador: <a href=\"playground.html\">Pruébalo</a>.", "Pour essayer les combinaisons dans le navigateur : <a href=\"playground.html\">Essayer</a>.")}</p>
</div>
`;
  return {
    title: t("Estilos", "Styles", "Estilos", "Styles"),
    description: t(
      "Temas, paletas, trilhos, dois sentidos, cantos e parâmetros do milkflow, cada figura com as opções que a geram.",
      "milkflow themes, palettes, rails, split directions, corners and parameters, each figure with the options that make it.",
      "Temas, paletas, rieles, dos sentidos, esquinas y parámetros de milkflow, cada figura con las opciones que la producen.",
      "Thèmes, palettes, rails, deux sens, angles et paramètres de milkflow, chaque figure avec les options qui la produisent.",
    ),
    body,
  };
}
