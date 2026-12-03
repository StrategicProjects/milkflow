// Home page: a real example as the hero (REGIC, one line per regional
// network), a few more real examples, the map, what the tool does, install,
// a minimal example per language, the limit of the thesis.
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const examples = JSON.parse(fs.readFileSync(path.join(here, "..", "..", "gallery.json"), "utf8"));
export default function home(c) {
  const { t } = c;

  const install = c.tabs("install", [
    {
      key: "rust",
      label: "Rust",
      html: c.code("cargo add milkflow serde_json") +
        `<p class="small">${t(
          "A biblioteca. O programa de linha de comando <code>milkflow</code> é o crate <code>milkflow-cli</code>: veja a aba Linha de comando.",
          "The library. The command-line program <code>milkflow</code> is the crate <code>milkflow-cli</code>: see the Command line tab.",
          "La biblioteca. El programa de línea de comandos <code>milkflow</code> es el crate <code>milkflow-cli</code>: véase la pestaña Línea de comandos.",
          "La bibliothèque. Le programme en ligne de commande <code>milkflow</code> est le crate <code>milkflow-cli</code> : voir l’onglet Ligne de commande.",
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
          "Por enquanto, da fonte: exige Rust (rustc e cargo) 1.85 ou mais novo. CRAN ou r-universe estão previstos. Ajuda e vinheta: <a href='../r/index.html'>site do pacote R</a>.",
          "For now, from source: needs Rust (rustc and cargo) 1.85 or later. CRAN or r-universe are planned. Help pages and vignette: <a href='../r/index.html'>the R package site</a>.",
          "Por ahora, desde el código fuente: requiere Rust (rustc y cargo) 1.85 o posterior. Están previstos CRAN o r-universe. Ayuda y viñeta: <a href='../r/index.html'>sitio del paquete R</a>.",
          "Pour l’instant, depuis les sources : il faut Rust (rustc et cargo) 1.85 ou plus récent. CRAN ou r-universe sont prévus. Aide et vignette : <a href='../r/index.html'>site du paquet R</a>.",
        )}</p>`,
    },
    {
      key: "cli",
      label: t("Linha de comando", "Command line", "Línea de comandos", "Ligne de commande"),
      html: c.code("brew install strategicprojects/tap/milkflow") +
        `<p class="small">${t(
          "Homebrew, no macOS e no Linux. Ou, com Rust 1.85 ou mais novo: <code>cargo install milkflow-cli</code>. Os dois compilam da fonte e instalam o programa <code>milkflow</code>.",
          "Homebrew, on macOS and Linux. Or, with Rust 1.85 or later: <code>cargo install milkflow-cli</code>. Both build from source and install the program <code>milkflow</code>.",
          "Homebrew, en macOS y Linux. O, con Rust 1.85 o posterior: <code>cargo install milkflow-cli</code>. Los dos compilan desde el código fuente e instalan el programa <code>milkflow</code>.",
          "Homebrew, sous macOS et Linux. Ou, avec Rust 1.85 ou plus récent : <code>cargo install milkflow-cli</code>. Les deux compilent depuis les sources et installent le programme <code>milkflow</code>.",
        )}</p>`,
    },
  ]);

  const ex = c.tabs("example", [
    { key: "rust", label: "Rust", html: c.code(c.example("../tools/figuras/examples/minimo.rs")) },
    { key: "js", label: "JavaScript", html: c.code(c.example("minimo.mjs")) },
    { key: "py", label: "Python", html: c.code(c.example("minimo.py")) },
    { key: "r", label: "R", html: c.code(c.example("minimo.R")) },
  ]);

  // The hero: the gallery's own run of REGIC with one line per regional
  // network (site/gallery.json), its command in a terminal and the figure
  // it wrote, full width under it.
  const hero = examples.find((e) => e.name === "regic-redes");
  const heroFig = `${c.galleryDir}/regic-redes-esquematico.svg`;
  const heroDesc = c.desc(heroFig);
  const flag = (s) => `<span class="c-flag">${s}</span>`;
  const q = (a) => (/^#/.test(a) ? `<span class="c-str">"${a}"</span>` : a);
  // The arguments as flag–value pairs, a few per line.
  const pairs = [];
  for (let i = 0; i < hero.args.length; i++) {
    const a = hero.args[i];
    const v = hero.args[i + 1];
    if (v !== undefined && !v.startsWith("--")) {
      pairs.push(`${flag(a)} ${q(v)}`);
      i++;
    } else pairs.push(flag(a));
  }
  if (c.langArgs.length) pairs.push(`${flag("--lang")} ${c.lang}`);
  const lines = [];
  for (const p of pairs) {
    const last = lines[lines.length - 1];
    const len = (x) => x.replace(/<[^>]+>/g, "").length;
    if (last && len(last) + len(p) < 44 && !p.includes("line-colours")) lines[lines.length - 1] = `${last} ${p}`;
    else lines.push(p);
  }
  const term = `<div class="term">
<div class="term-bar"><span class="d r" aria-hidden="true"></span><span class="d y" aria-hidden="true"></span><span class="d g" aria-hidden="true"></span><span class="term-title">${t("terminal", "terminal", "terminal", "terminal")}</span></div>
<pre><code><span class="c-cmt"># ${t(
    "da fonte, enquanto os pacotes não estão publicados",
    "from source, until the packages are published",
    "desde el código fuente, mientras los paquetes no estén publicados",
    "depuis les sources, tant que les paquets ne sont pas publiés",
  )}</span>
<span class="c-prompt">$</span> <span class="c-cmd">cargo</span> install ${flag("--path")} crates/milk-cli
<span class="c-prompt">$</span> <span class="c-cmd">milkflow</span> ${hero.data} ${flag("--name")} ${hero.name} ${flag("--title")} <span class="c-str">""</span> \\
${lines.map((l) => `    ${l}`).join(" \\\n")}
<span class="c-ok">✓</span> out/${hero.name}-corredores.svg
<span class="c-ok">✓</span> out/${hero.name}-esquematico.svg  <span class="c-cmt"># ${t("e mais 4 arquivos", "and 4 more files", "y 4 archivos más", "et 4 autres fichiers")}</span></code></pre>
</div>`;
  const heroFigure = c.figure({
    src: heroFig,
    alt: t(
      `Saída do comando: a rede de influência das cidades de Pernambuco, com uma linha colorida por rede regional, como um mapa de metrô sobre o contorno do estado. ${heroDesc}.`,
      `Output of the command: the network of urban influence in Pernambuco, one coloured line per regional network, as a metro map over the state outline. ${heroDesc}.`,
      `Salida del comando: la red de influencia de las ciudades de Pernambuco, con una línea de color por red regional, como un mapa de metro sobre el contorno del estado. ${heroDesc}.`,
      `Sortie de la commande : le réseau d’influence des villes du Pernambouc, une ligne colorée par réseau régional, comme un plan de métro sur le contour de l’État. ${heroDesc}.`,
    ),
    caption: t(
      `<b>Rede de influência das cidades de Pernambuco (REGIC 2018, IBGE), uma linha por rede regional.</b> ${c.esc(heroDesc)}. <a href="gallery.html#regic-redes">Na galeria</a>, com a fonte e a página dos dados.`,
      `<b>Network of urban influence in Pernambuco (REGIC 2018, IBGE), one line per regional network.</b> ${c.esc(heroDesc)}. <a href="gallery.html#regic-redes">In the gallery</a>, with the source and the data.`,
      `<b>Red de influencia de las ciudades de Pernambuco (REGIC 2018, IBGE), una línea por red regional.</b> ${c.esc(heroDesc)}. <a href="gallery.html#regic-redes">En la galería</a>, con la fuente y los datos.`,
      `<b>Réseau d’influence des villes du Pernambouc (REGIC 2018, IBGE), une ligne par réseau régional.</b> ${c.esc(heroDesc)}. <a href="gallery.html#regic-redes">Dans la galerie</a>, avec la source et les données.`,
    ),
  }).replace("<figure", '<figure class="hero-fig"');

  // A few more real examples, each linking to its gallery entry.
  const show = (name, view, cls, title) => {
    const src = `${c.galleryDir}/${name}-${view}.svg`;
    const desc = c.desc(src);
    const dark = examples.find((e) => e.name === name).paper === "dark";
    return c.figure({
      src,
      alt: `${title.replace(/<[^>]+>/g, "")}. ${desc}`,
      caption: `<b>${title}</b> <a href="gallery.html#${name}">${t("Na galeria →", "In the gallery →", "En la galería →", "Dans la galerie →")}</a>`,
      paper: dark ? "paper dark-paper" : "paper",
      lazy: true,
    }).replace("<figure", `<figure class="${cls}"`);
  };
  const showcase = `<div class="showcase">
${show("regic-redes-orto", "esquematico", "wide", t(
    "A mesma rede só com trechos horizontais e verticais, cantos chanfrados e lugares quadrados.",
    "The same network with horizontal and vertical pieces alone, bevelled corners and square places.",
    "La misma red solo con tramos horizontales y verticales, esquinas biseladas y lugares cuadrados.",
    "Le même réseau uniquement à l’horizontale et à la verticale, coins biseautés et lieux carrés.",
  ))}
${show("rmr-linhas", "esquematico", "", t(
    "Região Metropolitana do Recife: viagens por dia útil no transporte público, uma linha por parte da região onde a viagem começa (Recife, Norte, Oeste, Sul).",
    "Recife metropolitan region: public-transport journeys per working day, one line per part of the region where the journey starts (Recife, north, west, south).",
    "Región Metropolitana de Recife: viajes por día laborable en transporte público, una línea por parte de la región donde empieza el viaje (Recife, norte, oeste, sur).",
    "Région métropolitaine de Recife : déplacements en transports en commun par jour ouvrable, une ligne par partie de la région où commence le déplacement (Recife, nord, ouest, sud).",
  ))}
${show("rmr-linhas-orto", "esquematico", "", t(
    "As mesmas linhas só com horizontais e verticais.",
    "The same lines with horizontal and vertical pieces alone.",
    "Las mismas líneas solo con horizontales y verticales.",
    "Les mêmes lignes uniquement à l’horizontale et à la verticale.",
  ))}
${show("rmr-linhas-escuro", "esquematico", "", t(
    "As mesmas linhas no tema escuro.",
    "The same lines on the dark theme.",
    "Las mismas líneas con tema oscuro.",
    "Les mêmes lignes sur thème sombre.",
  ))}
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
</div>
<div class="wrap">${heroFigure}</div>
</section>

<section class="band alt" aria-labelledby="h-examples"><div class="wrap">
<h2 id="h-examples">${t("Exemplos com dados reais", "Examples with real data", "Ejemplos con datos reales", "Exemples avec des données réelles")}</h2>
<p class="sub">${t(
    "Dados públicos de Pernambuco, desenhados pela linha de comando; o comando de cada figura está na galeria.",
    "Public data from Pernambuco, drawn by the command line; the command of each figure is in the gallery.",
    "Datos públicos de Pernambuco, dibujados por la línea de comandos; el comando de cada figura está en la galería.",
    "Des données publiques du Pernambouc, dessinées par la ligne de commande ; la commande de chaque figure est dans la galerie.",
  )}</p>
${showcase}
<p>${t(
    `Como uma tabela origem–destino vira esses corredores, passo a passo e numa cidade sintética, do emaranhado de linhas retas ao mapa de metrô: <a href="pipeline.html">Como funciona</a>.`,
    `How an origin–destination table becomes these corridors, step by step on a synthetic city, from the tangle of straight lines to the metro map: <a href="pipeline.html">How it works</a>.`,
    `Cómo una tabla origen–destino se convierte en estos corredores, paso a paso y en una ciudad sintética, de la maraña de líneas rectas al mapa de metro: <a href="pipeline.html">Cómo funciona</a>.`,
    `Comment une table origine–destination devient ces corridors, étape par étape et sur une ville synthétique, de l’écheveau de lignes droites au plan de métro : <a href="pipeline.html">Fonctionnement</a>.`,
  )}</p>
</div></section>

<section class="band" aria-labelledby="h-map"><div class="wrap">
<h2 id="h-map">${t("Sobre um mapa", "Over a map", "Sobre un mapa", "Sur une carte")}</h2>
<p class="lede">${t(
    "Os corredores também saem como camadas de um mapa MapLibre GL: a rede de influência das cidades de Pernambuco (REGIC), uma linha por rede regional (passe o mouse numa cidade para ver os caminhos das ligações dela), e as viagens entre os municípios da Região Metropolitana do Recife, no desenho geográfico e no de posições fixas. Estes mapas carregam o MapLibre GL e o fundo do OpenFreeMap; o resto do site não usa a rede.",
    "The corridors can also be layers of a MapLibre GL map: the network of urban influence in Pernambuco (REGIC), one line per regional network (hover over a town to see the paths of its own flows), and the journeys between the municipalities of the Recife metropolitan region, in the geographic drawing and the pinned one. These maps load MapLibre GL and the OpenFreeMap base map; the rest of the site does not use the network.",
    "Los corredores también pueden ser capas de un mapa MapLibre GL: la red de influencia de las ciudades de Pernambuco (REGIC), una línea por red regional (pasa el cursor por una ciudad para ver los caminos de sus flujos), y los viajes entre los municipios de la Región Metropolitana de Recife, en el dibujo geográfico y en el de posiciones fijas. Estos mapas cargan MapLibre GL y el mapa base de OpenFreeMap; el resto del sitio no usa la red.",
    "Les corridors peuvent aussi être des couches d’une carte MapLibre GL : le réseau d’influence des villes du Pernambouc (REGIC), une ligne par réseau régional (survolez une ville pour voir les chemins de ses flux), et les déplacements entre les communes de la région métropolitaine de Recife, en dessin géographique et à positions fixes. Ces cartes chargent MapLibre GL et le fond OpenFreeMap ; le reste du site n’utilise pas le réseau.",
  )}</p>
<figure class="map"><iframe src="../${c.galleryDir}/mapa-regic.html" title="${t("REGIC, Pernambuco, sobre um mapa", "REGIC, Pernambuco, over a map", "REGIC, Pernambuco, sobre un mapa", "REGIC, Pernambouc, sur une carte")}" loading="lazy"></iframe>
<figcaption><a href="../${c.galleryDir}/mapa-regic.html">${t("Abrir em tela cheia", "Open full screen", "Abrir a pantalla completa", "Ouvrir en plein écran")}</a> · <a href="gallery.html#maps">${t("Mais mapas na galeria", "More maps in the gallery", "Más mapas en la galería", "Plus de cartes dans la galerie")}</a></figcaption></figure>
<figure class="map"><iframe src="../${c.galleryDir}/mapa-rmr.html" title="${t("Região Metropolitana do Recife, sobre um mapa", "Recife metropolitan region, over a map", "Región Metropolitana de Recife, sobre un mapa", "Région métropolitaine de Recife, sur une carte")}" loading="lazy"></iframe>
<figcaption><a href="../${c.galleryDir}/mapa-rmr.html">${t("Abrir em tela cheia", "Open full screen", "Abrir a pantalla completa", "Ouvrir en plein écran")}</a> · <a href="gallery.html#maps">${t("Mais mapas na galeria", "More maps in the gallery", "Más mapas en la galería", "Plus de cartes dans la galerie")}</a></figcaption></figure>
</div></section>

<section class="band alt" aria-labelledby="h-what"><div class="wrap">
<h2 id="h-what">${t("O que a ferramenta faz", "What it does", "Qué hace la herramienta", "Ce que fait l’outil")}</h2>
<ol class="cards3 grid f2">
<li class="card">${t(
    "<b>Simplifica antes de desenhar:</b> agrega lugares por grupo (num nível ou em vários, do mesmo arquivo) e escolhe, para cada lugar, os pares que desenham os corredores.",
    "<b>Simplifies before drawing:</b> merges places by group (at one level or several, from the same file) and picks, for each place, the pairs that design the corridors.",
    "<b>Simplifica antes de dibujar:</b> agrega lugares por grupo (en un nivel o en varios, desde el mismo archivo) y elige, para cada lugar, los pares que trazan los corredores.",
    "<b>Simplifie avant de dessiner :</b> regroupe les lieux par groupe (à un niveau ou à plusieurs, à partir du même fichier) et choisit, pour chaque lieu, les paires qui dessinent les corridors.",
  )}</li>
<li class="card">${t(
    "<b>Encaminha todos os fluxos</b> por um esqueleto de poucos corredores (uma triangulação podada), com a espessura de cada trecho em classes de volume ou uma linha colorida por categoria.",
    "<b>Routes every flow</b> through a skeleton of a few corridors (a pruned triangulation), each segment's width in volume classes or one coloured line per category.",
    "<b>Enruta todos los flujos</b> por un esqueleto de pocos corredores (una triangulación podada), con el grosor de cada tramo en clases de volumen o una línea de color por categoría.",
    "<b>Achemine tous les flux</b> par un squelette de quelques corridors (une triangulation élaguée), avec l’épaisseur de chaque tronçon en classes de volume ou une ligne colorée par catégorie.",
  )}</li>
<li class="card">${t(
    "<b>Presta contas:</b> cada unidade de volume cai em corredores, interno, filtrado ou sem caminho, e a soma fecha. Toda figura traz uma linha que diz quanto do volume ela mostra e quanto ficou de fora.",
    "<b>Keeps the books:</b> every unit of volume falls in corridors, internal, filtered or without a path, and the sum closes. Every figure carries a line that says how much of the volume it shows and how much was left out.",
    "<b>Rinde cuentas:</b> cada unidad de volumen cae en corredores, interno, filtrado o sin camino, y la suma cuadra. Cada figura lleva una línea que dice cuánto del volumen muestra y cuánto quedó fuera.",
    "<b>Tient les comptes :</b> chaque unité de volume tombe dans les corridors, en interne, filtrée ou sans chemin, et la somme est juste. Chaque figure porte une ligne qui dit quelle part du volume elle montre et quelle part reste dehors.",
  )}</li>
<li class="card">${t(
    "<b>Redesenha como mapa de metrô:</b> numa grade octilinear ou com cada lugar fixo no seu ponto do mapa, com dobras em 45° ou só horizontais e verticais. A mesma figura sai em SVG, numa página interativa ou em TikZ para LaTeX.",
    "<b>Redraws as a metro map:</b> on an octilinear grid or with every place pinned at its point of the map, with bends at 45° or horizontal and vertical pieces alone. The same figure comes out as SVG, as an interactive page or as TikZ for LaTeX.",
    "<b>Redibuja como mapa de metro:</b> en una cuadrícula octolineal o con cada lugar fijo en su punto del mapa, con quiebres a 45° o solo horizontales y verticales. La misma figura sale en SVG, en una página interactiva o en TikZ para LaTeX.",
    "<b>Redessine en plan de métro :</b> sur une grille octolinéaire ou avec chaque lieu fixé à son point de la carte, avec des coudes à 45° ou uniquement à l’horizontale et à la verticale. La même figure sort en SVG, en page interactive ou en TikZ pour LaTeX.",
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
    "Dados públicos de Pernambuco, com o comando de cada figura.",
    "Public data from Pernambuco, with the command of each figure.",
    "Datos públicos de Pernambuco, con el comando de cada figura.",
    "Données publiques du Pernambouc, avec la commande de chaque figure.",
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
