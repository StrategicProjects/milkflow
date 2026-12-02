// Home page: the problem in one figure, three sentences, install, a minimal
// example per language, the limit of the thesis.
export default function home(c) {
  const { t, data } = c;
  const acc = data.accounting_default;
  const m = data.metrics;
  const grouped = data.grouped;
  const routedPct = c.pc(acc.routed, acc.total);
  const internalPct = c.pc(acc.internal, acc.total);
  const cmpPct = c.pc(data.comparator.volume, acc.total);
  const trunks = data.top_segments.slice(0, 3).map((x) => `${x.a}–${x.b}`).join(", ");

  const install = c.tabs("install", [
    {
      key: "rust",
      label: "Rust",
      html: c.code("cargo add milkflow serde_json") +
        `<p class="small">${t(
          "A biblioteca. O programa de linha de comando <code>milkflow</code> compila-se da fonte: <code>cargo install --path crates/milk-cli</code>.",
          "The library. The command-line program <code>milkflow</code> builds from source: <code>cargo install --path crates/milk-cli</code>.",
          "La biblioteca. El programa de línea de comandos <code>milkflow</code> se compila desde el código fuente: <code>cargo install --path crates/milk-cli</code>.",
          "La bibliothèque. Le programme en ligne de commande <code>milkflow</code> se compile depuis les sources : <code>cargo install --path crates/milk-cli</code>.",
        )}</p>`,
    },
    {
      key: "js",
      label: "JavaScript",
      html: c.code("npm install milkflow") +
        `<p class="small">${t(
          "WebAssembly; Node ≥ 18 e navegadores (direto ou por empacotador).",
          "WebAssembly; Node ≥ 18 and browsers (directly or through a bundler).",
          "WebAssembly; Node ≥ 18 y navegadores (directamente o mediante un empaquetador).",
          "WebAssembly ; Node ≥ 18 et navigateurs (directement ou via un bundler).",
        )}</p>`,
    },
    {
      key: "py",
      label: "Python",
      html: c.code("pip install milkflow") +
        `<p class="small">${t(
          "CPython ≥ 3.9, uma roda <code>abi3</code> por plataforma; sem dependências.",
          "CPython ≥ 3.9, one <code>abi3</code> wheel per platform; no dependencies.",
          "CPython ≥ 3.9, una <i>wheel</i> <code>abi3</code> por plataforma; sin dependencias.",
          "CPython ≥ 3.9, une <i>wheel</i> <code>abi3</code> par plateforme ; aucune dépendance.",
        )}</p>`,
    },
    {
      key: "r",
      label: "R",
      html: c.code('install.packages("milkflow_0.1.0.tar.gz", repos = NULL, type = "source")') +
        `<p class="small">${t(
          "Por enquanto, da fonte: exige Rust (rustc e cargo) 1.85 ou mais novo. CRAN ou r-universe estão previstos.",
          "For now, from source: needs Rust (rustc and cargo) 1.85 or later. CRAN or r-universe are planned.",
          "Por ahora, desde el código fuente: requiere Rust (rustc y cargo) 1.85 o posterior. Están previstos CRAN o r-universe.",
          "Pour l’instant, depuis les sources : il faut Rust (rustc et cargo) 1.85 ou plus récent. CRAN ou r-universe sont prévus.",
        )}</p>`,
    },
  ]);

  const ex = c.tabs("example", [
    { key: "rust", label: "Rust", html: c.code(c.example("../tools/figuras/examples/minimo.rs")) },
    { key: "js", label: "JavaScript", html: c.code(c.example("minimo.mjs")) },
    { key: "py", label: "Python", html: c.code(c.example("minimo.py")) },
    { key: "r", label: "R", html: c.code(c.example("minimo.R")) },
  ]);

  // The hero's terminal: the gallery's own run of the city (site/gallery.json),
  // without --html, and the figure it wrote.
  const heroFig = `${c.galleryDir}/cidade-esquematico.svg`;
  const heroDesc = c.desc(heroFig);
  const flag = (s) => `<span class="c-flag">${s}</span>`;
  const term = `<div class="term">
<div class="term-bar"><span class="d r" aria-hidden="true"></span><span class="d y" aria-hidden="true"></span><span class="d g" aria-hidden="true"></span><span class="term-title">${t("terminal", "terminal", "terminal", "terminal")}</span></div>
<pre><code><span class="c-cmt"># ${t(
    "da fonte, enquanto os pacotes não estão publicados",
    "from source, until the packages are published",
    "desde el código fuente, mientras los paquetes no estén publicados",
    "depuis les sources, tant que les paquets ne sont pas publiés",
  )}</span>
<span class="c-prompt">$</span> <span class="c-cmd">cargo</span> install ${flag("--path")} crates/milk-cli
<span class="c-prompt">$</span> <span class="c-cmd">milkflow</span> cidade.json ${flag("--name")} cidade ${flag("--title")} <span class="c-str">""</span> \\
    ${flag("--group")} ${flag("--schematic")}${c.langArgs.length ? ` ${flag("--lang")} ${c.lang}` : ""}
<span class="c-ok">✓</span> out/cidade-corredores.svg
<span class="c-ok">✓</span> out/cidade-esquematico.svg  <span class="c-cmt"># ${t("e mais 4 arquivos", "and 4 more files", "y 4 archivos más", "et 4 autres fichiers")}</span>
<span class="c-cmt"># ${c.esc(heroDesc)}</span></code></pre>
${c.figure({
    src: heroFig,
    alt: t(
      `Saída do comando: a cidade sintética como mapa de metrô octilinear. ${heroDesc}.`,
      `Output of the command: the synthetic city as an octilinear metro map. ${heroDesc}.`,
      `Salida del comando: la ciudad sintética como mapa de metro octolineal. ${heroDesc}.`,
      `Sortie de la commande : la ville synthétique en plan de métro octolinéaire. ${heroDesc}.`,
    ),
  }).replace("<figure", '<figure class="term-fig"')}
</div>`;

  const badges = [
    `<li class="pill">v${c.esc(c.cfg.version)}${c.cfg.published ? "" : t(" · pré-lançamento", " · pre-release", " · prelanzamiento", " · préversion")}</li>`,
    `<li class="pill alt2">MIT OR Apache-2.0</li>`,
    `<li class="pill">Rust · WebAssembly · Python · R</li>`,
    `<li class="pill alt3">SVG · HTML · TikZ</li>`,
  ].join("");

  const body = `
<section class="hero"><div class="wrap hero-grid">
<div>
<p class="eyebrow">◆ ${t("Mapas de fluxo origem–destino", "Origin–destination flow maps", "Mapas de flujos origen–destino", "Cartes de flux origine–destination")}</p>
<h1>${t(
    "Mapas de fluxo simplificados, no estilo <span class=\"grad\">mapa de metrô</span>",
    "Simplified flow maps, in the style of a <span class=\"grad\">metro map</span>",
    "Mapas de flujos simplificados, al estilo de un <span class=\"grad\">mapa de metro</span>",
    "Des cartes de flux simplifiées, à la manière d’un <span class=\"grad\">plan de métro</span>",
  )}</h1>
<p class="lead">${t(
    "Com dezenas de lugares, uma linha por par origem–destino vira um novelo. O <b>milkflow</b> desenha poucos corredores compartilhados, com espessura pelo volume, e diz quanto do volume ficou de fora.",
    "With dozens of places, one line per origin–destination pair becomes a tangle. <b>milkflow</b> draws a few shared corridors, with widths by volume, and says how much of the volume was left out.",
    "Con decenas de lugares, una línea por par origen–destino se convierte en una maraña. <b>milkflow</b> dibuja unos pocos corredores compartidos, con un grosor según el volumen, y dice cuánto volumen quedó fuera.",
    "Avec des dizaines de lieux, une ligne par paire origine–destination devient un écheveau. <b>milkflow</b> dessine quelques corridors partagés, d’une épaisseur proportionnée au volume, et indique quelle part du volume est restée de côté.",
  )}</p>
<ul class="badges" aria-label="${t("Resumo", "Summary", "Resumen", "En bref")}">${badges}</ul>
<div class="cta">
<a class="btn primary" href="playground.html">${t("Experimente no navegador →", "Try it in the browser →", "Pruébalo en el navegador →", "Essayez-le dans le navigateur →")}</a>
<a class="btn" href="pipeline.html">${t("Como funciona", "How it works", "Cómo funciona", "Fonctionnement")}</a>
<a class="btn" href="gallery.html">${t("Galeria", "Gallery", "Galería", "Galerie")}</a>
</div>
</div>
${term}
</div></section>

<section class="band alt" aria-labelledby="h-tangle"><div class="wrap">
<h2 id="h-tangle">${t("Do novelo aos corredores", "From tangle to corridors", "De la maraña a los corredores", "De l’écheveau aux corridors")}</h2>
<p class="sub">${t(
    `Dado sintético (uma cidade inventada, a mesma de <a href="pipeline.html">Como funciona</a>). Para comparar com a mesma tinta: as ${m.segments} maiores linhas retas levariam ${cmpPct} do volume.`,
    `Synthetic data (an invented city, the same as in <a href="pipeline.html">How it works</a>). For a comparison with the same ink: the ${m.segments} largest straight lines would carry ${cmpPct} of the volume.`,
    `Datos sintéticos (una ciudad inventada, la misma de <a href="pipeline.html">Cómo funciona</a>). Para comparar con la misma tinta: las ${m.segments} líneas rectas más grandes llevarían el ${cmpPct} del volumen.`,
    `Données synthétiques (une ville inventée, la même que dans <a href="pipeline.html">Fonctionnement</a>). Pour comparer à encre égale : les ${m.segments} plus grandes lignes droites porteraient ${cmpPct} du volume.`,
  )}</p>
<div class="row">
${c.figure({
    src: "fig/todas.svg",
    alt: t(
      `Cidade sintética: ${acc.pairs} pares origem–destino desenhados como linhas retas, um emaranhado em que não se distingue nenhuma estrutura.`,
      `Synthetic city: ${acc.pairs} origin–destination pairs drawn as straight lines, a tangle where no structure can be told apart.`,
      `Ciudad sintética: ${acc.pairs} pares origen–destino dibujados como líneas rectas, una maraña en la que no se distingue ninguna estructura.`,
      `Ville synthétique : ${acc.pairs} paires origine–destination dessinées en lignes droites, un enchevêtrement où l’on ne distingue aucune structure.`,
    ),
    caption: t(
      `<b>Todas as linhas retas.</b> ${c.nf(acc.pairs)} pares entre ${grouped.places} lugares, um traço por par.`,
      `<b>Every straight line.</b> ${c.nf(acc.pairs)} pairs between ${grouped.places} places, one stroke per pair.`,
      `<b>Todas las líneas rectas.</b> ${c.nf(acc.pairs)} pares entre ${grouped.places} lugares, un trazo por par.`,
      `<b>Toutes les lignes droites.</b> ${c.nf(acc.pairs)} paires entre ${grouped.places} lieux, un trait par paire.`,
    ),
  })}
${c.figure({
    src: "fig/corredores.svg",
    alt: t(
      `Os mesmos fluxos em ${m.segments} corredores; os trechos mais carregados são ${trunks}.`,
      `The same flows in ${m.segments} corridors; the most loaded segments are ${trunks}.`,
      `Los mismos flujos en ${m.segments} corredores; los tramos más cargados son ${trunks}.`,
      `Les mêmes flux sur ${m.segments} corridors ; les tronçons les plus chargés sont ${trunks}.`,
    ),
    caption: t(
      `<b>Corredores.</b> ${m.segments} trechos levam ${routedPct} do volume; ${internalPct} é interno aos grupos.`,
      `<b>Corridors.</b> ${m.segments} segments carry ${routedPct} of the volume; ${internalPct} is internal to the groups.`,
      `<b>Corredores.</b> ${m.segments} tramos llevan el ${routedPct} del volumen; el ${internalPct} es interno a los grupos.`,
      `<b>Corridors.</b> ${m.segments} tronçons portent ${routedPct} du volume ; ${internalPct} est interne aux groupes.`,
    ),
  })}
${c.figure({
    src: "fig/esquematico.svg",
    alt: t(
      "Os mesmos corredores redesenhados só com trechos horizontais, verticais e a 45 graus, como um mapa de metrô.",
      "The same corridors redrawn with horizontal, vertical and 45-degree pieces only, as a metro map.",
      "Los mismos corredores redibujados solo con tramos horizontales, verticales y a 45 grados, como un mapa de metro.",
      "Les mêmes corridors redessinés uniquement avec des segments horizontaux, verticaux et à 45 degrés, comme un plan de métro.",
    ),
    caption: t(
      "<b>Esquemático.</b> Os mesmos trechos e larguras, em traçado octilinear.",
      "<b>Schematic.</b> The same segments and widths, on an octilinear layout.",
      "<b>Esquemático.</b> Los mismos tramos y grosores, en trazado octolineal.",
      "<b>Schématique.</b> Les mêmes tronçons et épaisseurs, en tracé octolinéaire.",
    ),
  })}
</div>
</div></section>

<section class="band" aria-labelledby="h-map"><div class="wrap">
<h2 id="h-map">${t("Sobre um mapa", "Over a map", "Sobre un mapa", "Sur une carte")}</h2>
<p class="lede">${t(
    "Os corredores também saem como camadas de um mapa MapLibre GL: a rede de influência das cidades de Pernambuco (REGIC), no desenho geográfico e no de posições fixas. Este mapa carrega o MapLibre GL e o fundo do OpenFreeMap; o resto do site não usa a rede.",
    "The corridors can also be layers of a MapLibre GL map: the network of urban influence in Pernambuco (REGIC), in the geographic drawing and the pinned one. This map loads MapLibre GL and the OpenFreeMap base map; the rest of the site does not use the network.",
    "Los corredores también pueden ser capas de un mapa MapLibre GL: la red de influencia de las ciudades de Pernambuco (REGIC), en el dibujo geográfico y en el de posiciones fijas. Este mapa carga MapLibre GL y el mapa base de OpenFreeMap; el resto del sitio no usa la red.",
    "Les corridors peuvent aussi être des couches d’une carte MapLibre GL : le réseau d’influence des villes du Pernambouc (REGIC), en dessin géographique et à positions fixes. Cette carte charge MapLibre GL et le fond OpenFreeMap ; le reste du site n’utilise pas le réseau.",
  )}</p>
<figure class="map"><iframe src="../${c.galleryDir}/mapa-regic.html" title="${t("REGIC, Pernambuco, sobre um mapa", "REGIC, Pernambuco, over a map", "REGIC, Pernambuco, sobre un mapa", "REGIC, Pernambouc, sur une carte")}" loading="lazy"></iframe>
<figcaption><a href="../${c.galleryDir}/mapa-regic.html">${t("Abrir em tela cheia", "Open full screen", "Abrir a pantalla completa", "Ouvrir en plein écran")}</a> · <a href="gallery.html#maps">${t("Mais mapas na galeria", "More maps in the gallery", "Más mapas en la galería", "Plus de cartes dans la galerie")}</a></figcaption></figure>
</div></section>

<section class="band alt" aria-labelledby="h-what"><div class="wrap">
<h2 id="h-what">${t("O que a ferramenta faz", "What it does", "Qué hace la herramienta", "Ce que fait l’outil")}</h2>
<ol class="cards3 grid f3">
<li class="card">${t(
    "<b>Simplifica antes de desenhar:</b> agrega lugares por grupo (num nível ou em vários, do mesmo arquivo) e escolhe, para cada lugar, os pares que desenham os corredores.",
    "<b>Simplifies before drawing:</b> merges places by group (at one level or several, from the same file) and picks, for each place, the pairs that design the corridors.",
    "<b>Simplifica antes de dibujar:</b> agrega lugares por grupo (en un nivel o en varios, desde el mismo archivo) y elige, para cada lugar, los pares que trazan los corredores.",
    "<b>Simplifie avant de dessiner :</b> regroupe les lieux par groupe (à un niveau ou à plusieurs, à partir du même fichier) et choisit, pour chaque lieu, les paires qui dessinent les corridors.",
  )}</li>
<li class="card">${t(
    "<b>Encaminha todos os fluxos</b> por um esqueleto de poucos corredores (uma triangulação podada), com a espessura de cada trecho em classes de volume.",
    "<b>Routes every flow</b> through a skeleton of a few corridors (a pruned triangulation), each segment's width in volume classes.",
    "<b>Enruta todos los flujos</b> por un esqueleto de pocos corredores (una triangulación podada), con el grosor de cada tramo en clases de volumen.",
    "<b>Achemine tous les flux</b> par un squelette de quelques corridors (une triangulation élaguée), l’épaisseur de chaque tronçon étant donnée en classes de volume.",
  )}</li>
<li class="card">${t(
    "<b>Presta contas</b>: cada unidade de volume cai em corredores, interno, filtrado ou sem caminho, e a soma fecha. Opcionalmente, redesenha tudo como mapa de metrô octilinear, e escreve a mesma figura em SVG, numa página interativa ou em TikZ para LaTeX.",
    "<b>Keeps the books</b>: every unit of volume falls in corridors, internal, filtered or without a path, and the sum closes. Optionally it redraws everything as an octilinear metro map, and writes the same figure as SVG, as an interactive page or as TikZ for LaTeX.",
    "<b>Rinde cuentas</b>: cada unidad de volumen cae en corredores, interno, filtrado o sin camino, y la suma cuadra. Opcionalmente, lo redibuja todo como un mapa de metro octolineal y escribe la misma figura en SVG, en una página interactiva o en TikZ para LaTeX.",
    "<b>Tient les comptes</b> : chaque unité de volume tombe dans les corridors, en interne, filtrée ou sans chemin, et la somme est juste. En option, il redessine le tout en plan de métro octolinéaire, et écrit la même figure en SVG, dans une page interactive ou en TikZ pour LaTeX.",
  )}</li>
</ol>

<div class="callout" role="note">
<p><strong class="k">${t("O limite da tese.", "The limit of the thesis.", "El límite de la tesis.", "La limite de la thèse.")}</strong> ${t(
    "Um corredor é uma <b>agregação gráfica</b>, não uma rota observada. Encaminhar A→C por A–B–C não diz que alguém passou por B, e conjuntos diferentes de pares podem dar exatamente as mesmas cargas. A figura responde “quanto fluxo liga esta região àquela” e “onde estão os troncos”; ela <b>não</b> responde quem se liga a quem, par a par. Os pares originais ficam no modelo e na página interativa.",
    "A corridor is a <b>graphical aggregate</b>, not an observed route. Routing A→C through A–B–C does not say that anyone went through B, and different sets of pairs can give exactly the same loads. The figure answers “how much flow joins this region to that one” and “where the trunks are”; it does <b>not</b> answer who is linked to whom, pair by pair. The original pairs stay in the model and in the interactive page.",
    "Un corredor es una <b>agregación gráfica</b>, no una ruta observada. Enrutar A→C por A–B–C no dice que alguien haya pasado por B, y conjuntos distintos de pares pueden dar exactamente las mismas cargas. La figura responde «cuánto flujo une esta región con aquella» y «dónde están los troncos»; <b>no</b> responde quién se vincula con quién, par por par. Los pares originales se conservan en el modelo y en la página interactiva.",
    "Un corridor est une <b>agrégation graphique</b>, pas un itinéraire observé. Acheminer A→C par A–B–C ne dit pas que quelqu’un est passé par B, et des ensembles de paires différents peuvent donner exactement les mêmes charges. La figure répond à « combien de flux relie cette région à celle-là » et à « où sont les troncs » ; elle ne répond <b>pas</b> à qui est relié à qui, paire par paire. Les paires d’origine restent dans le modèle et dans la page interactive.",
  )} <a href="limits.html">${t("Mais sobre os limites", "More on the limits", "Más sobre los límites", "En savoir plus sur les limites")}</a>.</p>
</div>
</div></section>

<section class="band" aria-labelledby="h-install"><div class="wrap">
<h2 id="h-install">${t("Instalação", "Install", "Instalación", "Installation")}</h2>
${install}
</div></section>

<section class="band alt" aria-labelledby="h-example"><div class="wrap">
<h2 id="h-example">${t("Exemplo mínimo", "Minimal example", "Ejemplo mínimo", "Exemple minimal")}</h2>
<p class="sub">${t(
    "O mesmo dado e as mesmas opções nas quatro linguagens. As coordenadas são planas (projetadas, em metros aqui); longitude e latitude precisam ser projetadas antes.",
    "The same data and options in the four languages. Coordinates are planar (projected, metres here); longitude and latitude must be projected first.",
    "Los mismos datos y las mismas opciones en los cuatro lenguajes. Las coordenadas son planas (proyectadas, aquí en metros); la longitud y la latitud deben proyectarse antes.",
    "Les mêmes données et les mêmes options dans les quatre langages. Les coordonnées sont planes (projetées, ici en mètres) ; longitude et latitude doivent d’abord être projetées.",
  )}</p>
<div class="grid split">
<div>
${ex}
</div>
<div>
<p>${t(
    "Os quatro programas escrevem o mesmo arquivo, byte a byte (conferido ao gerar este site):",
    "The four programs write the same file, byte for byte (checked when this site was built):",
    "Los cuatro programas escriben el mismo archivo, byte a byte (comprobado al generar este sitio):",
    "Les quatre programmes écrivent le même fichier, octet pour octet (vérifié lors de la génération de ce site) :",
  )}</p>
${c.figure({
    src: "fig/minimo.svg",
    alt: t(
      "Resultado do exemplo mínimo: quatro lugares e três corredores, o mais largo entre Serra e Centro.",
      "Result of the minimal example: four places and three corridors, the widest between Serra and Centro.",
      "Resultado del ejemplo mínimo: cuatro lugares y tres corredores, el más ancho entre Serra y Centro.",
      "Résultat de l’exemple minimal : quatre lieux et trois corridors, le plus large entre Serra et Centro.",
    ),
    caption: t(
      "<code>mapa.svg</code> do exemplo mínimo.",
      "<code>mapa.svg</code> of the minimal example, drawn here with <code>style: {lang: \"en\"}</code> added so that the legend and the honesty line are in English (the examples above write them in Portuguese, the default).",
      "<code>mapa.svg</code> del ejemplo mínimo, dibujado aquí con <code>style: {lang: \"es\"}</code> añadido para que la leyenda y la línea de honestidad estén en español (los ejemplos de arriba las escriben en portugués, el idioma por defecto).",
      "<code>mapa.svg</code> de l’exemple minimal, dessiné ici avec <code>style: {lang: \"fr\"}</code> en plus, pour que la légende et la ligne d’honnêteté soient en français (les exemples ci-dessus les écrivent en portugais, la langue par défaut).",
    ),
  }).replace("<figure", '<figure style="max-width:24rem"')}
</div>
</div>
</div></section>

<section class="band" aria-labelledby="h-next"><div class="wrap">
<h2 id="h-next">${t("Para continuar", "Keep going", "Para seguir", "Pour aller plus loin")}</h2>
<p class="sub">${t(
    `Próximos passos: <a href="pipeline.html">como funciona</a>, passo a passo; a <a href="gallery.html">galeria</a>; a <a href="reference.html">referência</a>; ou <a href="playground.html">experimente</a> no navegador.`,
    `Next: <a href="pipeline.html">how it works</a>, step by step; the <a href="gallery.html">gallery</a>; the <a href="reference.html">reference</a>; or <a href="playground.html">try it</a> in the browser.`,
    `Siguientes pasos: <a href="pipeline.html">cómo funciona</a>, paso a paso; la <a href="gallery.html">galería</a>; la <a href="reference.html">referencia</a>; o <a href="playground.html">pruébalo</a> en el navegador.`,
    `Et ensuite : <a href="pipeline.html">le fonctionnement</a>, étape par étape ; la <a href="gallery.html">galerie</a> ; la <a href="reference.html">référence</a> ; ou <a href="playground.html">essayez-le</a> dans le navigateur.`,
  )}</p>
<div class="grid f4">
<a class="card" href="pipeline.html"><h3>${t("Como funciona", "How it works", "Cómo funciona", "Fonctionnement")}</h3><p>${t(
    "A cidade inventada, etapa por etapa.",
    "The invented city, one step at a time.",
    "La ciudad inventada, etapa por etapa.",
    "La ville inventée, étape par étape.",
  )}</p></a>
<a class="card" href="gallery.html"><h3>${t("Galeria", "Gallery", "Galería", "Galerie")}</h3><p>${t(
    "Dados públicos e sintéticos, com o comando de cada figura.",
    "Public and synthetic data, with the command of each figure.",
    "Datos públicos y sintéticos, con el comando de cada figura.",
    "Données publiques et synthétiques, avec la commande de chaque figure.",
  )}</p></a>
<a class="card" href="reference.html"><h3>${t("Referência", "Reference", "Referencia", "Référence")}</h3><p>${t(
    "Todas as opções, a linha de comando e as APIs.",
    "Every option, the command line and the APIs.",
    "Todas las opciones, la línea de comandos y las API.",
    "Toutes les options, la ligne de commande et les API.",
  )}</p></a>
<a class="card" href="playground.html"><h3>${t("Experimente", "Playground", "Pruébalo", "Essayer")}</h3><p>${t(
    "O pacote WebAssembly, no seu navegador.",
    "The WebAssembly package, in your browser.",
    "El paquete WebAssembly, en tu navegador.",
    "Le paquet WebAssembly, dans votre navigateur.",
  )}</p></a>
</div>
</div></section>
`;
  return {
    title: t("Mapas de fluxo simplificados", "Simplified flow maps", "Mapas de flujos simplificados", "Cartes de flux simplifiées"),
    description: t(
      "milkflow: mapas de fluxo origem–destino simplificados no estilo mapa de metrô, em Rust, JavaScript, Python e R.",
      "milkflow: simplified origin–destination flow maps in the style of a metro map, for Rust, JavaScript, Python and R.",
      "milkflow: mapas de flujos origen–destino simplificados al estilo de un mapa de metro, para Rust, JavaScript, Python y R.",
      "milkflow : cartes de flux origine–destination simplifiées à la manière d’un plan de métro, pour Rust, JavaScript, Python et R.",
    ),
    body,
    full: true,
  };
}
