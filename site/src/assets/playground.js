// The playground: the npm package's browser entry, unchanged, from ../pkg/.
// A classic script (not a module), so that over file:// it still runs and
// says why the WebAssembly cannot load; the package is imported dynamically.
// The figures are shown through <img src="blob:..."> so that their ids
// (clip paths) cannot clash and nothing in them runs as script.
const PKG = "../pkg/index.js"; // relative to this script
const BASE = document.currentScript ? document.currentScript.src : location.href;
const $ = (id) => document.getElementById(id);
const root = $("pg");
// The texts written from here, in the page's language: T(pt, en, es, fr).
// Every call carries the four; a missing one is an error, not a fallback.
const LANGS = ["pt", "en", "es", "fr"];
const LOCALES = { pt: "pt-BR", en: "en-US", es: "es-ES", fr: "fr-FR" };
const lang = LANGS.includes(root.dataset.lang) ? root.dataset.lang : "pt";
const T = (...v) => {
  if (v.length !== LANGS.length || v.some((x) => typeof x !== "string")) throw new Error(`T(): ${LANGS.length} texts expected: ${v[0]}`);
  const s = v[LANGS.indexOf(lang)];
  // French: no-break space before : ; ? ! » and after « (the texts are written with plain spaces).
  return lang === "fr" ? s.replace(/ ([:;?!»%])/g, "\u00a0$1").replace(/« /g, "«\u00a0").replace(/(\d)%/g, "$1\u00a0%") : s;
};
const status = $("pg-status");

const MINIMAL = {
  nodes: [
    { id: "centro", x: 0, y: 0, label: "Centro" },
    { id: "porto", x: 3200, y: -1400, label: "Porto" },
    { id: "serra", x: -3800, y: 3600, label: "Serra" },
    { id: "olaria", x: -400, y: -3900, label: "Olaria" },
  ],
  flows: [
    { origin: "serra", destination: "centro", value: 410 },
    { origin: "porto", destination: "centro", value: 260 },
    { origin: "olaria", destination: "centro", value: 180 },
    { origin: "centro", destination: "porto", value: 90 },
    { origin: "serra", destination: "porto", value: 35 },
  ],
};
const EXAMPLES = {
  minimo: { data: null, opts: { k: 2, mu: 6, group: false, schematic: false, frame: false } },
  cidade: { data: "../data/cidade.json", opts: { k: 3, mu: 6, group: true, schematic: true, frame: false } },
  linhas: { data: "../data/cidade_linhas.json", opts: { k: 3, mu: 6, group: false, schematic: false, frame: false } },
  rmr: { data: "../data/rmr_municipios.json", opts: { k: 3, mu: 6, group: false, schematic: true, frame: false } },
  regic: { data: "../data/regic_pe.json", opts: { k: 1, mu: 6, group: false, schematic: false, frame: true } },
};
const MU = (i) => 0.25 * Math.pow(2, i / 1.5); // slider 0..12 → 0.25..64; 6 → 4
// The parameter of each filter: [name, default, min, max, step].
const FILTER_PARAM = {
  disparity: ["alpha", 0.05, 0, 1, 0.01],
  share: ["share", 0.8, 0, 1, 0.05],
  largest: ["n", 50, 0, 100000, 1],
  threshold: ["min", 100, 0, 1e12, "any"],
};

if (location.protocol === "file:") {
  status.textContent = T(
    "Aberta por file://: o WebAssembly não carrega assim. Sirva a pasta com python3 -m http.server (veja acima).",
    "Opened over file://: the WebAssembly cannot load like this. Serve the folder with python3 -m http.server (see above).",
    "Abierta por file://: así el WebAssembly no se carga. Sirve la carpeta con python3 -m http.server (ver arriba).",
    "Ouverte via file:// : le WebAssembly ne peut pas se charger ainsi. Servez le dossier avec python3 -m http.server (voir ci-dessus).",
  );
  status.classList.add("error");
} else {
  $("pg-file").hidden = true;
  start().catch((e) => fail(e));
}

function fail(e) {
  status.textContent = (T("Erro: ", "Error: ", "Error: ", "Erreur : ") + (e && e.message ? e.message : String(e))).slice(0, 600);
  status.classList.add("error");
}

const urls = [];
function show(img, fig, svg, alt) {
  if (!svg) {
    fig.hidden = true;
    return;
  }
  const url = URL.createObjectURL(new Blob([svg], { type: "image/svg+xml" }));
  urls.push(url);
  while (urls.length > 4) URL.revokeObjectURL(urls.shift());
  img.src = url;
  img.alt = alt;
  img.dataset.bytes = String(svg.length);
  img.dataset.hash = hash(svg);
  fig.hidden = false;
}

function hash(s) {
  let h = 2166136261;
  for (let i = 0; i < s.length; i++) h = Math.imul(h ^ s.charCodeAt(i), 16777619) >>> 0;
  return h.toString(16);
}

function nf(v, d = 0) {
  return new Intl.NumberFormat(LOCALES[lang], { useGrouping: "always", minimumFractionDigits: d, maximumFractionDigits: d }).format(v);
}

async function start() {
  const { init, flowmap, version } = await import(new URL(PKG, BASE).href);
  await init();

  // The options, from the controls. Controls that do not apply are
  // disabled (and left out), so that no combination is refused: k only with
  // top_k, the radius only with smooth corners, one colour per direction
  // only with split.
  function options() {
    const kind = $("pg-filter").value;
    const param = FILTER_PARAM[kind];
    $("pg-k").disabled = kind !== "top_k";
    $("pg-k-label").hidden = $("pg-k").hidden = kind !== "top_k";
    $("pg-param").hidden = $("pg-param-label").hidden = !param;
    if (param) $("pg-param-label").textContent = param[0];
    const split = $("pg-directions").value === "split";
    $("pg-dircol").disabled = !split;
    $("pg-radius").disabled = !["smooth", "bevel"].includes($("pg-corners").value);
    const g = $("pg-group").value;
    const o = {
      group: g === "" ? false : g === "true" ? true : g,
      mu: Number(MU(Number($("pg-mu").value)).toFixed(4)),
    };
    if (kind === "top_k") o.k = Math.max(0, Math.round(Number($("pg-k").value) || 0));
    else {
      const f = { kind };
      if (param) {
        let v = Number($("pg-param").value);
        if (!Number.isFinite(v)) v = param[1];
        v = Math.min(param[3], Math.max(param[2], v));
        if (param[4] === 1) v = Math.round(v);
        f[param[0]] = v;
      }
      o.filter = f;
    }
    o.represent = $("pg-represent").value;
    o.schematic = $("pg-schematic").checked;
    o.lines = $("pg-lines").value;
    o.max_categories = Math.min(64, Math.max(1, Math.round(Number($("pg-maxcat").value) || 8)));
    if ($("pg-html").checked) o.html = true;
    const st = {
      theme: $("pg-theme").value,
      stroke: $("pg-stroke").value,
      directions: $("pg-directions").value,
      corners: $("pg-corners").value,
      place_shape: $("pg-shape").value,
      frame_on_boundary: $("pg-frame").checked,
      line_width: $("pg-linewidth").value,
      lang: $("pg-lang").value,
    };
    if ($("pg-palette").value) st.palette = $("pg-palette").value;
    if (split && $("pg-dircol").checked) st.direction_colours = true;
    if (st.corners === "smooth" || st.corners === "bevel") st.corner_radius = Math.max(0, Number($("pg-radius").value) || 0);
    o.style = st;
    const notes = [];
    if (split && st.stroke === "rails")
      notes.push(
        T(
          "Trilhos e dois sentidos não se combinam: as faixas saem sólidas.",
          "Rails and split directions do not combine: the lanes are drawn solid.",
          "Los rieles y los dos sentidos no se combinan: los carriles salen sólidos.",
          "Les rails et les deux sens ne se combinent pas : les voies sont dessinées pleines.",
        ),
      );
    $("pg-style-note").textContent = notes.join(" ");
    $("pg-style-note").hidden = !notes.length;
    $("pg-mu-out").textContent = nf(o.mu, o.mu < 1 ? 2 : 1);
    $("pg-options").textContent = JSON.stringify(o, null, 1);
    return o;
  }

  let timer = null;
  function draw() {
    clearTimeout(timer);
    status.classList.remove("error");
    let input;
    try {
      input = JSON.parse($("pg-input").value);
    } catch (e) {
      fail(new Error(T("JSON inválido: ", "invalid JSON: ", "JSON no válido: ", "JSON invalide : ") + e.message));
      return;
    }
    levels(input);
    const opts = options();
    status.textContent = T("Calculando…", "Computing…", "Calculando…", "Calcul en cours…");
    // Let the status paint before the (synchronous) computation.
    timer = setTimeout(() => {
      try {
        const t0 = performance.now();
        const out = flowmap(input, opts);
        const ms = performance.now() - t0;
        const a = out.spec.meta.accounting;
        const m = out.spec.meta.metrics;
        const pc = (v) => nf(a.total > 0 ? (100 * v) / a.total : 0) + (lang === "fr" ? "\u00a0%" : "%");
        const omitted = a.filtered + a.unroutable;
        $("pg-honesty").hidden = false;
        $("pg-honesty").textContent = T(
          `${pc(a.routed)} do volume em ${m.segments} trechos · ${pc(a.internal)} interno · ${pc(omitted)} omitido · ${m.places} lugares, ${a.pairs} pares · desvio médio ${nf(m.stretch_mean, 2)}`,
          `${pc(a.routed)} of the volume in ${m.segments} segments · ${pc(a.internal)} internal · ${pc(omitted)} left out · ${m.places} places, ${a.pairs} pairs · mean detour ${nf(m.stretch_mean, 2)}`,
          `${pc(a.routed)} del volumen en ${m.segments} tramos · ${pc(a.internal)} interno · ${pc(omitted)} omitido · ${m.places} lugares, ${a.pairs} pares · rodeo medio ${nf(m.stretch_mean, 2)}`,
          `${pc(a.routed)} du volume sur ${m.segments} tronçons · ${pc(a.internal)} interne · ${pc(omitted)} omis · ${m.places} lieux, ${a.pairs} paires · détour moyen ${nf(m.stretch_mean, 2)}`,
        );
        show($("pg-geo"), $("pg-geo-fig"), out.svg, T("Figura de corredores. ", "Corridor figure. ", "Figura de corredores. ", "Figure des corridors. ") + $("pg-honesty").textContent);
        show($("pg-esq"), $("pg-esq-fig"), out.schematicSvg, T("Figura esquemática.", "Schematic figure.", "Figura esquemática.", "Figure schématique."));
        // The interactive page: its own document, scripts allowed, no access
        // to this page (sandbox without allow-same-origin).
        if (out.html) {
          if ($("pg-html-frame").srcdoc !== out.html) $("pg-html-frame").srcdoc = out.html;
          $("pg-html-fig").hidden = false;
        } else {
          $("pg-html-frame").removeAttribute("srcdoc");
          $("pg-html-fig").hidden = true;
        }
        const cats = out.spec.legend.categories;
        $("pg-lines-note").textContent = cats
          ? T(
              `Modo linhas: ${cats.length} categorias, ${m.line_crossings} cruzamentos nos nós.`,
              `Lines mode: ${cats.length} categories, ${m.line_crossings} crossings at the nodes.`,
              `Modo líneas: ${cats.length} categorías, ${m.line_crossings} cruces en los nodos.`,
              `Mode lignes : ${cats.length} catégories, ${m.line_crossings} croisements aux nœuds.`,
            )
          : T(
              "Sem categorias nesta entrada (ou linhas desligadas): só valem com category nos fluxos.",
              "No categories in this input (or lines off): they only apply with a category in the flows.",
              "No hay categorías en esta entrada (o las líneas están desactivadas): solo se aplican con category en los flujos.",
              "Aucune catégorie dans cette entrée (ou lignes désactivées) : elles ne s’appliquent qu’avec une category dans les flux.",
            );
        if (cats && (opts.style.directions === "split" || opts.style.stroke === "rails")) {
          $("pg-style-note").hidden = false;
          $("pg-style-note").textContent = T(
            "Com linhas, os sentidos e os trilhos não se aplicam (a linha de comando recusa a combinação); use lines: off.",
            "With lines, split directions and rails do not apply (the command line refuses the combination); use lines: off.",
            "Con líneas, los sentidos y los rieles no se aplican (la línea de comandos rechaza la combinación); usa lines: off.",
            "Avec des lignes, les deux sens et les rails ne s’appliquent pas (la ligne de commande refuse la combinaison) ; utilisez lines: off.",
          );
        }
        let msg = T(
          `Pronto em ${nf(ms)} ms (milkflow ${version()}).`,
          `Done in ${nf(ms)} ms (milkflow ${version()}).`,
          `Listo en ${nf(ms)} ms (milkflow ${version()}).`,
          `Terminé en ${nf(ms)} ms (milkflow ${version()}).`,
        );
        if (opts.schematic && out.schematicError) msg += T(" Sem esquemático: ", " No schematic layout: ", " Sin esquemático: ", " Pas de tracé schématique : ") + out.schematicError;
        status.textContent = msg;
        root.dataset.runs = String(Number(root.dataset.runs || 0) + 1);
      } catch (e) {
        fail(e);
      }
    }, 20);
  }

  // The levels of the nodes' `groups`, as options of the aggregation list
  // (kept in sync with the input; a level that disappears falls back to none).
  function levels(input) {
    const sel = $("pg-group");
    const names = new Set();
    for (const n of (input && Array.isArray(input.nodes) && input.nodes) || []) {
      if (n && n.groups && typeof n.groups === "object") for (const k of Object.keys(n.groups)) names.add(k);
    }
    const want = [...names].sort();
    const have = [...sel.options].slice(2).map((o) => o.value);
    if (want.join("\n") === have.join("\n")) return;
    const keep = sel.value;
    while (sel.options.length > 2) sel.remove(2);
    for (const k of want) sel.add(new Option(T(`pelo nível “${k}” de groups`, `by the level “${k}” of groups`, `por el nivel «${k}» de groups`, `selon le niveau « ${k} » de groups`), k));
    sel.value = keep === "" || keep === "true" || want.includes(keep) ? keep : "";
  }

  async function load(name) {
    const ex = EXAMPLES[name];
    status.textContent = T("Carregando o exemplo…", "Loading the example…", "Cargando el ejemplo…", "Chargement de l’exemple…");
    const data = ex.data ? await (await fetch(ex.data)).json() : MINIMAL;
    $("pg-input").value = JSON.stringify(data, null, 1);
    $("pg-k").value = ex.opts.k;
    $("pg-mu").value = ex.opts.mu;
    levels(data);
    $("pg-group").value = ex.opts.group === true ? "true" : ex.opts.group || "";
    $("pg-schematic").checked = ex.opts.schematic;
    $("pg-frame").checked = ex.opts.frame;
    $("pg-filter").value = "top_k";
    draw();
  }

  const controls = ["pg-k", "pg-mu", "pg-group", "pg-schematic", "pg-frame", "pg-filter", "pg-param", "pg-represent", "pg-theme", "pg-palette", "pg-stroke", "pg-directions", "pg-dircol", "pg-corners", "pg-radius", "pg-shape", "pg-lang", "pg-lines", "pg-linewidth", "pg-maxcat", "pg-html"];
  for (const id of controls) $(id).addEventListener("change", draw);
  $("pg-filter").addEventListener("change", () => {
    const p = FILTER_PARAM[$("pg-filter").value];
    if (p) {
      $("pg-param").value = p[1];
      $("pg-param").min = p[2];
      $("pg-param").max = p[3];
      $("pg-param").step = p[4];
    }
  }, { capture: true });
  $("pg-mu").addEventListener("input", options);
  $("pg-run").addEventListener("click", draw);
  $("pg-format").addEventListener("click", () => {
    try {
      $("pg-input").value = JSON.stringify(JSON.parse($("pg-input").value), null, 1);
    } catch (e) {
      fail(new Error(T("JSON inválido: ", "invalid JSON: ", "JSON no válido: ", "JSON invalide : ") + e.message));
    }
  });
  $("pg-example").addEventListener("change", (e) => load(e.target.value).catch(fail));
  $("pg-form").addEventListener("submit", (e) => {
    e.preventDefault();
    draw();
  });
  await load($("pg-example").value);
}
