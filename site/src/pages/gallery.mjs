// Gallery: the real examples first (public data), then the maps over
// MapLibre GL, then the synthetic city of "How it works"; each example
// with the command that made it and its honesty line.
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const examples = JSON.parse(fs.readFileSync(path.join(here, "..", "..", "gallery.json"), "utf8"));

const FIGS = {
  corredores: { pt: "Corredores", en: "Corridors", es: "Corredores", fr: "Corridors" },
  esquematico: { pt: "Esquemático", en: "Schematic", es: "Esquemático", fr: "Schématique" },
  todas: { pt: "Antes: uma linha reta por par", en: "Before: one straight line per pair", es: "Antes: una línea recta por par", fr: "Avant : une ligne droite par paire" },
};

function shellQuote(a) {
  return a === "" ? '""' : /[^\w./=-]/.test(a) ? `"${a}"` : a;
}

export default function gallery(c) {
  const { t } = c;
  const block = (ex) => {
    // The texts of site/gallery.json, every language required.
    const title = t(ex.title);
    const text = t(ex.text);
    const source = t(ex.source);
    const spec = c.readJson(`gallery/${ex.name}-spec.json`);
    const a = spec.meta.accounting;
    const m = spec.meta.metrics;
    const omitted = a.filtered + a.unroutable;
    const honesty = t(
      `${c.pc(a.routed, a.total)} do volume em ${c.nf(m.segments)} trechos · ${c.pc(a.internal, a.total)} interno · ${c.pc(omitted, a.total)} omitido. ${c.nf(m.places)} lugares, ${c.nf(a.pairs)} pares (${c.nf(a.pairs_routed)} encaminhados); desvio médio ${c.nf(m.stretch_mean, 2)}, máximo ${c.nf(m.stretch_max, 2)}.`,
      `${c.pc(a.routed, a.total)} of the volume in ${c.nf(m.segments)} segments · ${c.pc(a.internal, a.total)} internal · ${c.pc(omitted, a.total)} left out. ${c.nf(m.places)} places, ${c.nf(a.pairs)} pairs (${c.nf(a.pairs_routed)} routed); mean detour ${c.nf(m.stretch_mean, 2)}, largest ${c.nf(m.stretch_max, 2)}.`,
      `${c.pc(a.routed, a.total)} del volumen en ${c.nf(m.segments)} tramos · ${c.pc(a.internal, a.total)} interno · ${c.pc(omitted, a.total)} omitido. ${c.nf(m.places)} lugares, ${c.nf(a.pairs)} pares (${c.nf(a.pairs_routed)} enrutados); rodeo medio ${c.nf(m.stretch_mean, 2)}, máximo ${c.nf(m.stretch_max, 2)}.`,
      `${c.pc(a.routed, a.total)} du volume sur ${c.nf(m.segments)} tronçons · ${c.pc(a.internal, a.total)} interne · ${c.pc(omitted, a.total)} omis. ${c.nf(m.places)} lieux, ${c.nf(a.pairs)} paires (${c.nf(a.pairs_routed)} acheminées) ; détour moyen ${c.nf(m.stretch_mean, 2)}, maximum ${c.nf(m.stretch_max, 2)}.`,
    );
    const dir = c.galleryDir;
    const figs = ex.show
      .filter((k) => c.exists(`${dir}/${ex.name}-${k}.svg`))
      .map((k) => {
        const src = `${dir}/${ex.name}-${k}.svg`;
        const desc = c.desc(src);
        const name = t(FIGS[k]);
        const fig = c.figure({
          src,
          alt: t(
            `${name}: ${title}. Linha de honestidade da figura: ${desc}`,
            `${name}: ${title}. The figure's honesty line: ${desc}`,
            `${name}: ${title}. Línea de honestidad de la figura: ${desc}`,
            `${name} : ${title}. Ligne d’honnêteté de la figure : ${desc}`,
          ),
          caption: `<b>${name}.</b> ${c.esc(desc)}`,
          paper: ex.paper === "dark" ? "paper dark-paper" : "paper",
        });
        // A portrait figure alone in its row would be taller than the screen.
        const [, w, h] = fig.match(/width="(\d+)" height="(\d+)"/) || [];
        return ex.show.length === 1 && Number(h) > Number(w) ? fig.replace("<figure", '<figure style="max-width:34rem"') : fig;
      });
    const missingSchematic = ex.show.includes("esquematico") && !c.exists(`${dir}/${ex.name}-esquematico.svg`);
    const cmd = ["milkflow", ex.data, "--name", ex.name, "--title", "", ...ex.args, ...c.langArgs]
      .map(shellQuote)
      .join(" ");
    const links = [
      ex.args.includes("--html") && `<a href="../${dir}/${ex.name}.html">${t("Página interativa", "Interactive page", "Página interactiva", "Page interactive")}</a>`,
      `<a href="../gallery/${ex.name}-spec.json">FlowSpec (JSON)</a>`,
      `<a href="../gallery/${ex.name}.txt">${t("Resumo do programa", "Program summary", "Resumen del programa (en portugués)", "Résumé du programme (en portugais)")}</a>`,
      `<a href="../data/${ex.data}">${t("Dado de entrada", "Input data", "Datos de entrada", "Données d’entrée")}</a>`,
    ]
      .filter(Boolean)
      .join("");
    return `<section class="example" id="${ex.name}" aria-labelledby="${ex.name}-h">
<h2 id="${ex.name}-h">${title}</h2>
<p>${text}</p>
<div class="row${ex.show.length > 1 ? " two" : ""}">
${figs.join("\n")}
</div>
${missingSchematic ? `<p class="small">${t("Sem desenho esquemático válido para este dado.", "No valid schematic layout for this data.", "No hay un trazado esquemático válido para estos datos.", "Pas de tracé schématique valide pour ces données.")}</p>` : ""}
<p class="honesty">${honesty}</p>
${c.code(cmd)}
<p class="links">${links}</p>
<p class="source">${source}</p>
</section>`;
  };
  const real = examples.filter((ex) => !ex.synthetic);
  const synthetic = examples.filter((ex) => ex.synthetic);
  const item = (ex) => `<li><a href="#${ex.name}">${t(ex.title)}</a></li>`;
  const mapsTitle = t("Sobre um mapa (MapLibre GL)", "Over a map (MapLibre GL)", "Sobre un mapa (MapLibre GL)", "Sur une carte (MapLibre GL)");
  const toc = [...real.map(item), `<li><a href="#maps">${mapsTitle}</a></li>`, ...synthetic.map(item)].join("");
  const body = `
<div class="prose">
<h1>${t("Galeria", "Gallery", "Galería", "Galerie")}</h1>
<p class="lede">${t(
    "Exemplos com dados públicos: a rede de influência das cidades de Pernambuco (REGIC, IBGE) e as viagens entre os municípios da Região Metropolitana do Recife; no fim, a cidade sintética de <a href=\"pipeline.html\">Como funciona</a>. Cada um traz o comando que o gerou, a linha de honestidade (quanto do volume está nos corredores, interno ou omitido) e, quando há, a página interativa: passe o cursor sobre um trecho para ver os pares que passam por ele, clique num lugar para ver só os fluxos dele.",
    "Examples with public data: the network of urban influence in Pernambuco (REGIC, IBGE) and the journeys between the municipalities of the Recife metropolitan region; at the end, the synthetic city of <a href=\"pipeline.html\">How it works</a>. Each one shows the command that made it, its honesty line (how much of the volume is in corridors, internal or left out) and, when there is one, the interactive page: hover a segment to see the pairs that run through it, click a place to see only its flows.",
    "Ejemplos con datos públicos: la red de influencia de las ciudades de Pernambuco (REGIC, IBGE) y los viajes entre los municipios de la Región Metropolitana de Recife; al final, la ciudad sintética de <a href=\"pipeline.html\">Cómo funciona</a>. Cada uno muestra el comando que lo generó, la línea de honestidad (cuánto del volumen está en los corredores, es interno u omitido) y, cuando la hay, la página interactiva: pasa el cursor sobre un tramo para ver los pares que pasan por él, haz clic en un lugar para ver solo sus flujos.",
    "Des exemples avec des données publiques : le réseau d’influence des villes du Pernambouc (REGIC, IBGE) et les déplacements entre les communes de la région métropolitaine de Recife ; à la fin, la ville synthétique de <a href=\"pipeline.html\">Fonctionnement</a>. Chacun donne la commande qui l’a produit, sa ligne d’honnêteté (quelle part du volume est dans les corridors, interne ou omise) et, s’il y en a une, la page interactive : survolez un tronçon pour voir les paires qui y passent, cliquez sur un lieu pour ne voir que ses flux.",
  )}</p>
<p class="small">${t(
    "As figuras são as do programa, sem retoque. As páginas interativas são arquivos HTML autônomos, que abrem direto do disco. Para variações de estilo do mesmo dado, veja <a href=\"styles.html\">Estilos</a>; para linhas por categoria, <a href=\"lines.html\">Linhas</a>; para outros filtros, <a href=\"filters.html\">Filtros</a>.",
    "The figures are the program's own, untouched, drawn with <code>--lang en</code> for this page. The interactive pages are self-contained HTML files that open straight from disk. For style variations of the same data see <a href=\"styles.html\">Styles</a>; for lines by category, <a href=\"lines.html\">Lines</a>; for other filters, <a href=\"filters.html\">Filters</a>.",
    "Las figuras son las del programa, sin retoques, dibujadas con <code>--lang es</code> para esta página. Las páginas interactivas son archivos HTML autónomos que se abren directamente desde el disco. Para variaciones de estilo de los mismos datos, consulta <a href=\"styles.html\">Estilos</a>; para líneas por categoría, <a href=\"lines.html\">Líneas</a>; para otros filtros, <a href=\"filters.html\">Filtros</a>. El resumen que imprime el programa está en portugués.",
    "Les figures sont celles du programme, sans retouche, dessinées avec <code>--lang fr</code> pour cette page. Les pages interactives sont des fichiers HTML autonomes qui s’ouvrent directement depuis le disque. Pour des variantes de style des mêmes données, voir <a href=\"styles.html\">Styles</a> ; pour les lignes par catégorie, <a href=\"lines.html\">Lignes</a> ; pour d’autres filtres, <a href=\"filters.html\">Filtres</a>. Le résumé imprimé par le programme est en portugais.",
  )}</p>
<ul class="toc">${toc}</ul>
</div>
${real.map(block).join("\n")}
<section class="example" id="maps" aria-labelledby="maps-h">
<h2 id="maps-h">${mapsTitle}</h2>
<p>${t(
    "Estes mapas são as únicas páginas do site que usam a rede: carregam o MapLibre GL e o mapa de fundo do OpenFreeMap. São feitos por <code>tools/maplibre.py</code> a partir do FlowSpec que o programa grava; alterne entre o desenho geográfico e o de posições fixas (<code>--pin</code>).",
    "These maps are the only pages of the site that use the network: they load MapLibre GL and the OpenFreeMap base map. They are made by <code>tools/maplibre.py</code> from the FlowSpec the program writes; switch between the geographic drawing and the pinned one (<code>--pin</code>).",
    "Estos mapas son las únicas páginas del sitio que usan la red: cargan MapLibre GL y el mapa base de OpenFreeMap. Los genera <code>tools/maplibre.py</code> a partir del FlowSpec que escribe el programa; alterna entre el dibujo geográfico y el de posiciones fijas (<code>--pin</code>).",
    "Ces cartes sont les seules pages du site qui utilisent le réseau : elles chargent MapLibre GL et le fond de carte OpenFreeMap. Elles sont produites par <code>tools/maplibre.py</code> à partir du FlowSpec écrit par le programme ; basculez entre le dessin géographique et celui à positions fixes (<code>--pin</code>).",
  )}</p>
${[
  ["regic", t("Rede de influência das cidades de Pernambuco (REGIC)", "Network of urban influence in Pernambuco (REGIC)", "Red de influencia de las ciudades de Pernambuco (REGIC)", "Réseau d’influence des villes du Pernambouc (REGIC)")],
  ["rmr", t("Região Metropolitana do Recife, por município", "Recife metropolitan region, by municipality", "Región Metropolitana de Recife, por municipio", "Région métropolitaine de Recife, par commune")],
]
  .map(
    ([name, title]) => `<figure class="map"><iframe src="../${c.galleryDir}/mapa-${name}.html" title="${title}" loading="lazy"></iframe>
<figcaption><b>${title}.</b> <a href="../${c.galleryDir}/mapa-${name}.html">${t("Abrir em tela cheia", "Open full screen", "Abrir a pantalla completa", "Ouvrir en plein écran")}</a></figcaption></figure>`,
  )
  .join("\n")}
</section>
${synthetic.map(block).join("\n")}
`;
  return {
    title: t("Galeria", "Gallery", "Galería", "Galerie"),
    description: t(
      "Exemplos do milkflow com dados públicos: a rede de influência das cidades de Pernambuco e a Região Metropolitana do Recife.",
      "milkflow examples with public data: the network of urban influence in Pernambuco and the Recife metropolitan region.",
      "Ejemplos de milkflow con datos públicos: la red de influencia de las ciudades de Pernambuco y la Región Metropolitana de Recife.",
      "Exemples de milkflow avec des données publiques : le réseau d’influence des villes du Pernambouc et la région métropolitaine de Recife.",
    ),
    body,
  };
}
