// "Experimente" / "Playground": the WebAssembly package in the page.
import { LANGS, LANG_NAMES } from "../util.mjs";

export default function playground(c) {
  const { t } = c;
  // The language of the figure: the page's, by default.
  const langOptions = LANGS.map((l) => `<option value="${l}"${c.lang === l ? " selected" : ""}>${l} · ${LANG_NAMES[l]}</option>`).join("");
  const body = `
<div class="prose">
<h1>${t("Experimente", "Playground", "Pruébalo", "Essayer")}</h1>
<p class="lede">${t(
    "O pacote WebAssembly roda aqui, no seu navegador: cole ou edite uma entrada JSON, mexa nas opções e veja a figura mudar. Nada sai da página.",
    "The WebAssembly package runs here, in your browser: paste or edit a JSON input, change the options and watch the figure change. Nothing leaves the page.",
    "El paquete WebAssembly se ejecuta aquí, en tu navegador: pega o edita una entrada JSON, cambia las opciones y mira cómo cambia la figura. Nada sale de la página.",
    "Le paquet WebAssembly s’exécute ici, dans votre navigateur : collez ou modifiez une entrée JSON, changez les options et regardez la figure changer. Rien ne quitte la page.",
  )}</p>
<div class="callout" id="pg-file" role="note">
<p>${t(
    "Esta página precisa de um servidor estático: módulos ES e WebAssembly não carregam por <code>file://</code>. Na pasta do site (<code>site/dist</code>):",
    "This page needs a static server: ES modules and WebAssembly do not load over <code>file://</code>. In the site folder (<code>site/dist</code>):",
    "Esta página necesita un servidor estático: los módulos ES y WebAssembly no se cargan por <code>file://</code>. En la carpeta del sitio (<code>site/dist</code>):",
    "Cette page a besoin d’un serveur statique : les modules ES et WebAssembly ne se chargent pas via <code>file://</code>. Dans le dossier du site (<code>site/dist</code>) :",
  )}</p>
${c.code("python3 -m http.server 8765")}
<p>${t(
    `e abra <code>http://localhost:8765/${c.lang}/playground.html</code>.`,
    `and open <code>http://localhost:8765/${c.lang}/playground.html</code>.`,
    `y abre <code>http://localhost:8765/${c.lang}/playground.html</code>.`,
    `puis ouvrez <code>http://localhost:8765/${c.lang}/playground.html</code>.`,
  )}</p>
</div>
</div>

<div class="pg" id="pg" data-lang="${c.lang}">
<form id="pg-form" aria-describedby="pg-status">
<fieldset>
<legend>${t("Entrada", "Input", "Entrada", "Entrée")}</legend>
<label for="pg-example">${t("Exemplo", "Example", "Ejemplo", "Exemple")}</label>
<select id="pg-example">
<option value="minimo">${t("Mínimo: quatro lugares", "Minimal: four places", "Mínimo: cuatro lugares", "Minimal : quatre lieux")}</option>
<option value="cidade" selected>${t(
    "Cidade sintética (36 lugares, com grupos)",
    "Synthetic city (36 places, with groups)",
    "Ciudad sintética (36 lugares, con grupos)",
    "Ville synthétique (36 lieux, avec groupes)",
  )}</option>
<option value="linhas">${t(
    "Cidade com modos (40 lugares, fluxos com categoria)",
    "City with modes (40 places, flows with a category)",
    "Ciudad con modos (40 lugares, flujos con categoría)",
    "Ville avec modes (40 lieux, flux avec catégorie)",
  )}</option>
<option value="rmr">${t(
    "Região Metropolitana do Recife, entre municípios",
    "Recife metropolitan region, between municipalities",
    "Región Metropolitana de Recife, entre municipios",
    "Région métropolitaine de Recife, entre communes",
  )}</option>
<option value="regic">${t("REGIC 2018, Pernambuco (214 lugares)", "REGIC 2018, Pernambuco (214 places)", "REGIC 2018, Pernambuco (214 lugares)", "REGIC 2018, Pernambouc (214 lieux)")}</option>
</select>
<label for="pg-input">${t("JSON de entrada", "Input JSON", "JSON de entrada", "JSON d’entrée")}</label>
<textarea id="pg-input" spellcheck="false" autocomplete="off"></textarea>
<button type="button" id="pg-run">${t("Desenhar", "Draw", "Dibujar", "Dessiner")}</button>
<button type="button" id="pg-format" class="secondary">${t("Formatar", "Format", "Formatear", "Mettre en forme")}</button>
</fieldset>
<fieldset>
<legend>${t("Esqueleto e filtro", "Skeleton and filter", "Esqueleto y filtro", "Squelette et filtre")}</legend>
<label for="pg-filter">${t("Filtro dos pares de projeto", "Filter of the design pairs", "Filtro de los pares de diseño", "Filtre des paires de conception")} (<a href="filters.html">?</a>)</label>
<select id="pg-filter">
<option value="top_k">top_k</option><option value="dominant">dominant</option><option value="disparity">disparity</option><option value="share">share</option><option value="largest">largest</option><option value="threshold">threshold</option>
</select>
<label for="pg-k" id="pg-k-label">k ${t(
    "(pares de projeto por lugar; 0 = todos)",
    "(design pairs per place; 0 = all)",
    "(pares de diseño por lugar; 0 = todos)",
    "(paires de conception par lieu ; 0 = toutes)",
  )}</label>
<input type="number" id="pg-k" min="0" max="50" step="1" value="3">
<label for="pg-param" id="pg-param-label" hidden>alpha</label>
<input type="number" id="pg-param" step="any" min="0" value="0.05" hidden>
<label for="pg-represent">${t("Pares desenhados", "Pairs drawn", "Pares dibujados", "Paires dessinées")}</label>
<select id="pg-represent"><option value="all">${t("all (todos)", "all", "all (todos)", "all (toutes)")}</option><option value="design">${t(
    "design (só os de projeto)",
    "design (design pairs only)",
    "design (solo los de diseño)",
    "design (seulement celles de conception)",
  )}</option></select>
<label for="pg-mu">mu <output id="pg-mu-out" for="pg-mu">4</output> ${t("(desvio contra tinta)", "(detour against ink)", "(rodeo frente a tinta)", "(détour contre encre)")}</label>
<input type="range" id="pg-mu" min="0" max="12" step="1" value="6" aria-describedby="pg-mu-help">
<p class="small" id="pg-mu-help">${t("Escala logarítmica: 0,25 a 64.", "Logarithmic scale: 0.25 to 64.", "Escala logarítmica: de 0,25 a 64.", "Échelle logarithmique : de 0,25 à 64.")}</p>
<label for="pg-group">${t("Agregação (<code>group</code>)", "Aggregation (<code>group</code>)", "Agregación (<code>group</code>)", "Agrégation (<code>group</code>)")} (<a href="pipeline.html#levels">?</a>)</label>
<select id="pg-group"><option value="">${t("nenhuma (false)", "none (false)", "ninguna (false)", "aucune (false)")}</option><option value="true">${t(
    "pelo group de cada nó (true)",
    "by each node's group (true)",
    "por el group de cada nodo (true)",
    "selon le group de chaque nœud (true)",
  )}</option></select>
<p class="small" id="pg-group-help">${t(
    "Os níveis de <code>groups</code> da entrada aparecem na lista (a cidade sintética tem <code>bairro</code> e <code>regiao</code>).",
    "The levels of the input's <code>groups</code> appear in the list (the synthetic city has <code>bairro</code> and <code>regiao</code>).",
    "Los niveles de <code>groups</code> de la entrada aparecen en la lista (la ciudad sintética tiene <code>bairro</code> y <code>regiao</code>).",
    "Les niveaux de <code>groups</code> de l’entrée apparaissent dans la liste (la ville synthétique a <code>bairro</code> et <code>regiao</code>).",
  )}</p>
<label class="inline"><input type="checkbox" id="pg-schematic"> ${t("esquemático (octilinear)", "schematic (octilinear)", "esquemático (octolineal)", "schématique (octolinéaire)")}</label>
<label class="inline"><input type="checkbox" id="pg-frame"> ${t("enquadrar no contorno", "frame on the boundary", "encuadrar en el contorno", "cadrer sur le contour")}</label>
</fieldset>
<fieldset>
<legend>${t("Estilo", "Style", "Estilo", "Style")} (<a href="styles.html">?</a>)</legend>
<div class="pg-pair">
<div><label for="pg-theme">${t("Tema", "Theme", "Tema", "Thème")}</label>
<select id="pg-theme"><option value="light">light</option><option value="dark">dark</option><option value="print">print</option><option value="basemap">basemap</option></select></div>
<div><label for="pg-palette">${t("Paleta", "Palette", "Paleta", "Palette")}</label>
<select id="pg-palette"><option value="">${t("(do tema)", "(theme's)", "(la del tema)", "(celle du thème)")}</option><option value="red">red</option><option value="blue">blue</option><option value="green">green</option><option value="amber">amber</option><option value="purple">purple</option><option value="graphite">graphite</option></select></div>
<div><label for="pg-stroke">${t("Traço", "Stroke", "Trazo", "Trait")}</label>
<select id="pg-stroke"><option value="solid">solid</option><option value="rails">rails</option></select></div>
<div><label for="pg-directions">${t("Sentidos", "Directions", "Sentidos", "Sens")}</label>
<select id="pg-directions"><option value="sum">sum</option><option value="split">split</option></select></div>
<div><label for="pg-corners">${t("Cantos", "Corners", "Esquinas", "Angles")}</label>
<select id="pg-corners"><option value="round">round</option><option value="mitre">mitre</option><option value="smooth">smooth</option><option value="bevel">bevel</option></select></div>
<div><label for="pg-radius">${t("Raio (smooth, bevel), px", "Radius (smooth, bevel), px", "Radio (smooth, bevel), px", "Rayon (smooth, bevel), px")}</label>
<input type="number" id="pg-radius" min="0" max="80" step="2" value="12" disabled></div>
<div><label for="pg-shape">${t("Lugares", "Places", "Lugares", "Lieux")}</label>
<select id="pg-shape"><option value="circle">circle</option><option value="square">square</option></select></div>
<div><label for="pg-lang">${t("Língua da figura", "Figure language", "Idioma de la figura", "Langue de la figure")}</label>
<select id="pg-lang">${langOptions}</select></div>
</div>
<label class="inline"><input type="checkbox" id="pg-dircol" disabled> ${t(
    "uma cor por sentido (com <code>split</code>)",
    "one colour per direction (with <code>split</code>)",
    "un color por sentido (con <code>split</code>)",
    "une couleur par sens (avec <code>split</code>)",
  )}</label>
<p class="small" id="pg-style-note" hidden></p>
</fieldset>
<fieldset>
<legend>${t("Linhas por categoria", "Lines by category", "Líneas por categoría", "Lignes par catégorie")} (<a href="lines.html">?</a>)</legend>
<div class="pg-pair">
<div><label for="pg-lines">${t("Linhas", "Lines", "Líneas", "Lignes")}</label>
<select id="pg-lines"><option value="auto">auto</option><option value="off">off</option></select></div>
<div><label for="pg-linewidth">${t("Largura", "Width", "Grosor", "Épaisseur")}</label>
<select id="pg-linewidth"><option value="fixed">fixed</option><option value="flow">flow</option></select></div>
<div><label for="pg-maxcat">max_categories</label>
<input type="number" id="pg-maxcat" min="1" max="64" step="1" value="8"></div>
</div>
<p class="small" id="pg-lines-note">${t(
    "Só valem quando os fluxos têm <code>category</code> (o exemplo “cidade com modos”).",
    "Only apply when the flows have a <code>category</code> (the “city with modes” example).",
    "Solo se aplican cuando los flujos tienen <code>category</code> (el ejemplo «ciudad con modos»).",
    "Ne s’appliquent que si les flux ont une <code>category</code> (l’exemple « ville avec modes »).",
  )}</p>
</fieldset>
<fieldset>
<legend>${t("Página interativa", "Interactive page", "Página interactiva", "Page interactive")}</legend>
<label class="inline"><input type="checkbox" id="pg-html"> ${t(
    "mostrar a página interativa (<code>html: true</code>)",
    "show the interactive page (<code>html: true</code>)",
    "mostrar la página interactiva (<code>html: true</code>)",
    "afficher la page interactive (<code>html: true</code>)",
  )}</label>
</fieldset>
<fieldset>
<legend>${t("Opções usadas (JSON)", "Options used (JSON)", "Opciones usadas (JSON)", "Options utilisées (JSON)")}</legend>
<pre><code id="pg-options">{}</code></pre>
</fieldset>
</form>
<div class="out">
<p id="pg-status" class="status" role="status" aria-live="polite">${t("Carregando o WebAssembly…", "Loading the WebAssembly…", "Cargando el WebAssembly…", "Chargement du WebAssembly…")}</p>
<p id="pg-honesty" class="honesty" hidden></p>
<figure id="pg-geo-fig" hidden><img id="pg-geo" alt=""><figcaption>${t("Corredores (geográfico).", "Corridors (geographic).", "Corredores (geográfico).", "Corridors (géographique).")}</figcaption></figure>
<figure id="pg-esq-fig" hidden><img id="pg-esq" alt=""><figcaption>${t("Esquemático.", "Schematic.", "Esquemático.", "Schématique.")}</figcaption></figure>
<figure id="pg-html-fig" hidden><iframe id="pg-html-frame" sandbox="allow-scripts" title="${t(
    "Página interativa do milkflow",
    "milkflow interactive page",
    "Página interactiva de milkflow",
    "Page interactive de milkflow",
  )}"></iframe><figcaption>${t(
    "A página interativa, como <code>--html</code> a grava, num <code>iframe</code> isolado: passe o mouse nos trechos e lugares, clique para focar.",
    "The interactive page, as <code>--html</code> writes it, in a sandboxed <code>iframe</code>: hover over segments and places, click to focus.",
    "La página interactiva, tal como la escribe <code>--html</code>, en un <code>iframe</code> aislado: pasa el cursor por los tramos y los lugares, haz clic para resaltar uno.",
    "La page interactive, telle que <code>--html</code> l’écrit, dans un <code>iframe</code> isolé : survolez les tronçons et les lieux, cliquez pour en mettre un en évidence.",
  )}</figcaption></figure>
</div>
</div>
<div class="prose">
<p class="small">${t(
    "O mesmo cálculo que a linha de comando e os pacotes Python e R: a mesma entrada e as mesmas opções dão os mesmos bytes. O REGIC é maior e o esquemático dele leva alguns segundos.",
    "The same computation as the command line and the Python and R packages: the same input and options give the same bytes. REGIC is larger and its schematic layout takes a few seconds.",
    "El mismo cálculo que la línea de comandos y los paquetes de Python y R: la misma entrada y las mismas opciones dan los mismos bytes. La REGIC es más grande y su esquemático tarda unos segundos.",
    "Le même calcul que la ligne de commande et les paquets Python et R : la même entrée et les mêmes options donnent les mêmes octets. La REGIC est plus grande et son tracé schématique prend quelques secondes.",
  )}</p>
</div>
`;
  return {
    title: t("Experimente", "Playground", "Pruébalo", "Essayer"),
    description: t(
      "Experimente o milkflow no navegador, com WebAssembly.",
      "Try milkflow in the browser, with WebAssembly.",
      "Prueba milkflow en el navegador, con WebAssembly.",
      "Essayez milkflow dans le navigateur, avec WebAssembly.",
    ),
    body,
    tail: `<script src="${c.root}assets/playground.js"></script>`,
  };
}
