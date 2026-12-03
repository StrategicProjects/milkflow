#!/usr/bin/env python3
"""A milkflow figure over a MapLibre GL map.

    tools/maplibre.py [--lang pt|en|es|fr] [--faint-boundary]
                      OUT.html TITLE NAME=SCENE.geojson [NAME=SCENE.geojson ...]

Each SCENE.geojson is the drawn figure as the command line writes it with
`--geojson` (`NAME.geojson`, `NAME-esquematico.geojson`): the paint
operations of the figure, in order, in the coordinates of the input. This
script only shows them: it converts the coordinates to longitude and
latitude (the scenes must be in a UTM zone of SIRGAS 2000 / WGS 84, `crs`
EPSG:319xx, 327xx or 326xx; Krüger series, no dependency), keeps the
order and the widths (lengths on the ground, so the figure grows with the
map), and leaves out the fill of the boundary, which would hide the base
map. With several scenes the page has a switch between them (say,
geographic and pinned). A schematic scene made without `--pin` is deformed
(`georeferenced: false`) and is refused.

Hovering over a place highlights the paths of its own flows (the member
`places` of the scene: the segments and categories its pairs use) and
fades the rest; hovering over an entry of the key highlights a category.
What the pointer is over is written beside the map, not on it.

`--faint-boundary` draws the boundary as thin grey lines, for a boundary
made of many inner limits (municipalities).

The page loads MapLibre GL JS from a CDN and the base map from OpenFreeMap
(no key): it needs the network, unlike the page of `--html`.
"""
import json
import math
import sys

MAPLIBRE = "https://unpkg.com/maplibre-gl@4.7.1/dist/maplibre-gl"
BASEMAP = "https://tiles.openfreemap.org/styles/positron"

# The texts of the page: the locale of the numbers, the note, "origin and
# destination", "internal", and the short units (thousand, million).
WORDS = {
    "pt": ("pt-BR", "Cada trecho é um corredor de agregação, não uma rota observada. Passe o mouse num lugar para ver os caminhos das ligações dele, ou numa entrada da legenda.",
           "Origem e destino", "Interno", [" mil", " mi"]),
    "en": ("en", "Each segment is an aggregation corridor, not an observed route. Hover over a place to see the paths of its own flows, or over an entry of the key.",
           "Origin and destination", "Internal", ["k", "M"]),
    "es": ("es", "Cada tramo es un corredor de agregación, no una ruta observada. Pasa el cursor por un lugar para ver los caminos de sus flujos, o por una entrada de la leyenda.",
           "Origen y destino", "Interno", [" mil", " M"]),
    "fr": ("fr", "Chaque tronçon est un corridor d’agrégation, non un itinéraire observé. Survolez un lieu pour voir les chemins de ses flux, ou une entrée de la légende.",
           "Origine et destination", "Interne", [" k", " M"]),
}


def utm_zone(crs):
    """(zone, south) of an EPSG code of UTM on SIRGAS 2000 or WGS 84."""
    code = int(str(crs).upper().replace("EPSG:", ""))
    if 31965 <= code <= 31976:  # SIRGAS 2000 / UTM 11N..22N
        return code - 31954, False
    if 31977 <= code <= 31985:  # SIRGAS 2000 / UTM 17S..25S
        return code - 31960, True
    if 32601 <= code <= 32660:
        return code - 32600, False
    if 32701 <= code <= 32760:
        return code - 32700, True
    raise SystemExit(f"maplibre: crs {crs} is not a UTM zone this script knows")


def inverse_utm(x, y, zone, south):
    """Longitude and latitude (degrees) of a UTM point, GRS 80."""
    a, f = 6378137.0, 1 / 298.257222101
    n = f / (2 - f)
    big_a = a / (1 + n) * (1 + n**2 / 4 + n**4 / 64)
    beta = [n / 2 - 2 * n**2 / 3 + 37 * n**3 / 96, n**2 / 48 + n**3 / 15, 17 * n**3 / 480]
    delta = [2 * n - 2 * n**2 / 3 - 2 * n**3, 7 * n**2 / 3 - 8 * n**3 / 5, 56 * n**3 / 15]
    xi = (y - (10_000_000.0 if south else 0.0)) / (0.9996 * big_a)
    eta = (x - 500_000.0) / (0.9996 * big_a)
    xi1 = xi - sum(b * math.sin(2 * (j + 1) * xi) * math.cosh(2 * (j + 1) * eta) for j, b in enumerate(beta))
    eta1 = eta - sum(b * math.cos(2 * (j + 1) * xi) * math.sinh(2 * (j + 1) * eta) for j, b in enumerate(beta))
    chi = math.asin(math.sin(xi1) / math.cosh(eta1))
    lat = chi + sum(d * math.sin(2 * (j + 1) * chi) for j, d in enumerate(delta))
    lon = math.radians(zone * 6 - 183) + math.atan2(math.sinh(eta1), math.cos(xi1))
    return [round(math.degrees(lon), 5), round(math.degrees(lat), 5)]


def view(scene, faint):
    """What the page needs of a scene: its paint operations as layers of
    one geometry type each, in order, and what each place highlights."""
    if scene.get("georeferenced") is False:
        raise SystemExit("maplibre: a schematic scene made without --pin is not georeferenced")
    zone, south = utm_zone(scene["crs_name"])
    to = lambda p: inverse_utm(p[0], p[1], zone, south)  # noqa: E731
    box = scene.get("view")
    inside = lambda p: box is None or (box[0][0] <= p[0] <= box[1][0] and box[0][1] <= p[1] <= box[1][1])  # noqa: E731

    def points(geometry):
        c = geometry["coordinates"]
        return [c] if geometry["type"] == "Point" else c if geometry["type"] == "LineString" else [p for ring in c for p in ring]

    def longer(coords, by):
        """`coords` with both ends pushed out `by` along their direction."""
        out = [list(q) for q in coords]
        for end, nxt in ((0, 1), (-1, -2)):
            dx, dy = out[end][0] - out[nxt][0], out[end][1] - out[nxt][1]
            n = math.hypot(dx, dy)
            if n > 0:
                out[end] = [out[end][0] + by * dx / n, out[end][1] + by * dy / n]
        return out

    def line(coords, props, width, colour, cap="round", opacity=None):
        # The map draws every line with flat ends, in one layer, to keep the
        # paint order. The coloured pieces of a line (stroke, connector, end)
        # meet end to end: each is made a little longer so that no seam
        # shows between two of them.
        if props["kind"] in ("stroke", "link", "line_end"):
            # ... but never by more than half its own length: a very short
            # piece would otherwise stick out of the line it belongs to.
            run = sum(math.hypot(q[0] - r[0], q[1] - r[1]) for q, r in zip(coords, coords[1:]))
            coords = longer(coords, min(0.35 * width, 0.5 * run))
        out = {"o": props["order"], "w": width, "c": colour}
        if opacity is not None:
            out["op"] = opacity
        for k in ("kind", "category", "segment", "node"):
            if k in props:
                out[k] = props[k]
        if props["kind"] == "stroke":
            out.update(a=props["a_label"], b=props["b_label"], ab=props["flow_ab"], ba=props["flow_ba"],
                       label=props.get("category_label", ""))
        return ("line", ""), {"type": "Feature", "properties": out, "geometry": {"type": "LineString", "coordinates": [to(p) for p in coords]}}

    # Each paint operation becomes one or two map features; consecutive
    # ones of the same kind of layer share a layer, so the order is kept.
    ops, pending = [], []
    for f in scene["features"]:
        g, p = f["geometry"], f["properties"]
        if g["type"] != "Polygon" and pending:
            ops.extend(pending)
            pending = []
        # What lies wholly outside the view is not drawn (the figure clips it).
        if not any(inside(q) for q in points(g)):
            continue
        base = {"o": p["order"], "kind": p["kind"]}
        if "node" in p:
            base["node"] = p["node"]
        if g["type"] == "LineString":
            if p["kind"] == "boundary":
                ops.append((("line", ""), {"type": "Feature", "properties": {"o": p["order"], "kind": "boundary"}, "geometry": {"type": "LineString", "coordinates": [to(q) for q in g["coordinates"]]}}))
            else:
                ops.append(line(g["coordinates"], p, p["width"], p["colour"], p.get("cap", "round"), p.get("opacity")))
        elif g["type"] == "Polygon":
            rings = [[to(q) for q in ring] for ring in g["coordinates"]]
            if p["kind"] == "boundary":
                # Its fill would hide the base map: the outline alone.
                for ring in rings:
                    ops.append((("line", ""), {"type": "Feature", "properties": {"o": p["order"], "kind": "boundary"}, "geometry": {"type": "LineString", "coordinates": ring}}))
                continue
            if "fill" in p:
                props = dict(base, c=p["fill"])
                if "segment" in p:
                    props["segment"] = p["segment"]
                ops.append((("fill", ""), {"type": "Feature", "properties": props, "geometry": {"type": "Polygon", "coordinates": rings}}))
            if "stroke" in p:
                # The outlines of a run of filled shapes go after the run,
                # so that fills and outlines do not alternate layer by layer.
                # (The ring goes once round and one piece more, so that the
                # flat ends of the outline overlap and the shape closes.)
                for ring in rings:
                    pending.append((("line", ""), {"type": "Feature", "properties": dict(base, w=p["stroke_width"], c=p["stroke"]), "geometry": {"type": "LineString", "coordinates": ring + ring[1:2]}}))
        else:
            props = dict(base, r=p["radius"], c=p.get("fill", "rgba(0,0,0,0)"), s=p.get("stroke", "rgba(0,0,0,0)"), sw=p.get("stroke_width", 0))
            ops.append((("circle", ""), {"type": "Feature", "properties": props, "geometry": {"type": "Point", "coordinates": to(g["coordinates"])}}))
    ops.extend(pending)
    layers = []
    for key, feature in ops:
        if not layers or layers[-1]["type"] != key[0] or layers[-1]["cap"] != key[1]:
            layers.append({"type": key[0], "cap": key[1], "features": []})
        layers[-1]["features"].append(feature)

    # Where each place is, for the pointer, and what it highlights: the
    # strokes of its uses (segment and category), the connectors between two
    # of them, the line ends of its categories at the nodes of its segments,
    # the exits of its segments; and the places at the ends of its segments.
    feats = scene["features"]
    ends = {}
    for f in feats:
        p = f["properties"]
        if p["kind"] == "stroke":
            ends[p["segment"]] = (p["a"], p["b"])
    node_of = {}
    for f in feats:
        p = f["properties"]
        if p["kind"] == "place":
            node_of[p["id"]] = p["node"]
    places = []
    centres = {}
    for f in feats:
        p = f["properties"]
        if p["kind"] != "place":
            continue
        pts = points(f["geometry"])
        if f["geometry"]["type"] == "Point":
            centre, radius = pts[0], p["radius"]
        else:
            xs, ys = [q[0] for q in pts], [q[1] for q in pts]
            centre, radius = [(min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2], (max(xs) - min(xs)) / 2
        centres[p["node"]] = (centre, radius, p)
    for entry in scene.get("places") or []:
        if entry["node"] not in centres:
            continue
        centre, radius, p = centres[entry["node"]]
        if not inside(centre):
            continue
        uses = {(u[0], u[1]) for u in entry["uses"]}
        segs = {u[0] for u in uses}
        on, nodes = [], {entry["node"]}
        for f in feats:
            q = f["properties"]
            cat = q.get("category", -1)
            if q["kind"] == "stroke" and ((q["segment"], cat) in uses or (q["segment"], -1) in uses):
                on.append(q["order"])
                nodes.update(node_of.get(i, -1) for i in ends.get(q["segment"], ()))
            elif q["kind"] == "link" and all((s, cat) in uses for s in q["segments"]):
                on.append(q["order"])
            elif q["kind"] == "line_end" and any((s, cat) in uses and f"{q['id']}" in ends.get(s, ()) for s in segs):
                on.append(q["order"])
            elif q["kind"] == "exit" and q["segment"] in segs:
                on.append(q["order"])
        places.append({
            "type": "Feature",
            "geometry": {"type": "Point", "coordinates": to(centre)},
            "properties": {"node": entry["node"], "name": p.get("label") or entry["id"], "size": p["size"],
                           "internal": p["internal"], "r": radius, "on": on, "nodes": sorted(nodes - {-1})},
        })
    corner = [to(q) for q in box] if box else None
    if corner is None:
        every = [q for layer in layers for f in layer["features"] for q in ([f["geometry"]["coordinates"]] if f["geometry"]["type"] == "Point" else f["geometry"]["coordinates"] if f["geometry"]["type"] == "LineString" else f["geometry"]["coordinates"][0])]
        corner = [[min(q[0] for q in every), min(q[1] for q in every)], [max(q[0] for q in every), max(q[1] for q in every)]]
    return {
        "frame": corner,
        "layers": [{"type": layer["type"], "cap": layer["cap"], "data": {"type": "FeatureCollection", "features": layer["features"]}} for layer in layers],
        "places": {"type": "FeatureCollection", "features": places},
        "categories": [{"label": c["label"], "colour": c["colour"], "total": c["total"]} for c in scene.get("categories") or []],
        "classes": scene.get("width_classes") or [],
        "per_px": scene["per_px"],
    }


PAGE = """<!doctype html>
<html lang="__LOCALE__">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>__TITLE__</title>
<link rel="stylesheet" href="__MAPLIBRE__.css">
<style>
  html, body { height: 100%; margin: 0; }
  /* The key and what the pointer is over sit beside the map, not on it. */
  body { font: 14px/1.4 "Helvetica Neue", Helvetica, Arial, sans-serif; color: #1D1E20;
         display: flex; background: #FBFAF7; }
  #map { flex: 1 1 auto; min-width: 0; min-height: 0; }
  .panel { flex: 0 0 270px; box-sizing: border-box; padding: 12px 14px; overflow-y: auto;
           border-right: 1px solid #DEDBD3; }
  #info { margin-top: 10px; padding-top: 8px; border-top: 1px solid #DEDBD3; min-height: 5.2em; font-size: 13px; }
  #info strong { display: block; margin-bottom: 2px; }
  #info td { padding: 0 8px 0 0; }
  #info td.n { text-align: right; font-variant-numeric: tabular-nums; }
  @media (max-width: 700px) {
    body { flex-direction: column; }
    .panel { flex: 0 0 auto; max-height: 45%; border-right: 0; border-bottom: 1px solid #DEDBD3; }
  }
  .panel h1 { font-size: 15px; margin: 0 0 6px; }
  .panel p { margin: 6px 0 0; color: #5E636A; font-size: 12px; }
  .switch { display: flex; gap: 6px; flex-wrap: wrap; }
  .switch button { font: inherit; padding: 4px 10px; border: 1px solid #C9C6BD; border-radius: 6px; background: #fff; cursor: pointer; }
  .switch button[aria-pressed="true"] { background: #1D1E20; color: #fff; border-color: #1D1E20; }
  .key { display: grid; grid-template-columns: 34px auto; gap: 3px 8px; align-items: center; margin-top: 8px; font-size: 12px; }
  .key i { display: block; background: #C9372C; border-radius: 7px; }
  .key.lines { grid-template-columns: 22px auto auto; cursor: default; }
  .key.lines i { height: 4px; }
  .key.lines span.n { text-align: right; color: #5E636A; font-variant-numeric: tabular-nums; }
  .key.lines .dim { opacity: .25; }
</style>
</head>
<body>
<div class="panel">
  <h1>__TITLE__</h1>
  <div class="switch" id="switch"></div>
  <div class="key" id="key"></div>
  <p>__NOTE__</p>
  <div id="info" aria-live="polite"></div>
</div>
<div id="map"></div>
<script src="__MAPLIBRE__.js"></script>
<script>
const VIEWS = __VIEWS__;
const FAINT = __FAINT__;
const nf = new Intl.NumberFormat('__LOCALE__', { maximumFractionDigits: 0 });
const nf1 = new Intl.NumberFormat('__LOCALE__', { maximumFractionDigits: 1 });
const UNITS = __UNITS__;
const names = Object.keys(VIEWS);
let current = names[0];

const map = new maplibregl.Map({ container: 'map', style: '__BASEMAP__', attributionControl: { compact: true } });
map.addControl(new maplibregl.NavigationControl(), 'top-right');

// A length on the ground (the figure's units) in px: it grows with the map.
const LAT = (VIEWS[current].frame[0][1] + VIEWS[current].frame[1][1]) / 2;
const K = 1 / (78271.517 * Math.cos(LAT * Math.PI / 180));
const ground = (x) => ['interpolate', ['exponential', 2], ['zoom'], 0, ['*', x, K], 22, ['*', x, K * 4194304]];

// What is in evidence: the paint operations (by order) and the places (by
// node) of a place's own flows, or a category; null for everything.
let focused = null;
const DIM = 0.1;
const PAPER = '#F1F1EE';
const BOUNDARY = ['==', ['get', 'kind'], 'boundary'];
const BOUNDARY_COLOUR = FAINT ? '#8A8F96' : '#1D1E20';
const MIN = 1.5;
function lit(f) {
  if (f === null) return () => 1;
  // A category lights its lines; the places stay as they are, so that the
  // lines are seen entering them.
  if (f.category !== undefined) return (d) => ['case', ['any', ['==', ['get', 'category'], f.category], ['in', ['get', 'kind'], ['literal', ['halo', 'ring', 'stub', 'place']]]], 1, d];
  return (d) => ['case', ['in', ['get', 'o'], ['literal', f.on]], 1, d];
}
function focus(f, tag) {
  if (tag === focused) return;
  focused = tag;
  const on = lit(f);
  const nodes = f && f.nodes ? (d) => ['case', ['in', ['get', 'node'], ['literal', f.nodes]], 1, d] : (d) => f === null || f.category !== undefined ? 1 : d;
  layerIds.forEach(([id, type]) => {
    // Casings and halos stay; boundaries too.
    const keep = ['match', ['get', 'kind'], ['boundary', 'casing', 'link_casing', 'line_end_casing'], true, false];
    const place = ['match', ['get', 'kind'], ['place', 'halo', 'ring', 'stub', 'junction'], true, false];
    const value = (base) => ['case', keep, f === null ? base : ['*', base, 0.6], place, nodes(0.25), on(DIM)];
    if (type === 'line') {
      // The coloured pieces of a line overlap a little (no seam): dimmed by
      // opacity, each overlap would show as a darker tick. They are dimmed
      // by colour instead, opaque, and what is lit is drawn over them.
      const piece = ['match', ['get', 'kind'], ['stroke', 'link', 'line_end'], true, false];
      const off = ['all', piece, ['==', on(0), 0]];
      map.setLayoutProperty(id, 'line-sort-key', f === null ? ['get', 'o'] : ['+', ['get', 'o'], ['*', ['case', piece, on(0), 0], 1e7]]);
      map.setPaintProperty(id, 'line-color', ['case', BOUNDARY, BOUNDARY_COLOUR, off,
        ['interpolate', ['linear'], ['+', 1 - DIM, 0], 0, ['to-color', ['get', 'c']], 1, ['to-color', PAPER]], ['get', 'c']]);
      map.setPaintProperty(id, 'line-opacity', ['*', ['coalesce', ['get', 'op'], 1], ['case', piece, 1, value(1)]]);
    }
    else if (type === 'fill') map.setPaintProperty(id, 'fill-opacity', value(1));
    else { map.setPaintProperty(id, 'circle-opacity', value(1)); map.setPaintProperty(id, 'circle-stroke-opacity', value(1)); }
  });
  document.querySelectorAll('#key [data-cat]').forEach(x => x.classList.toggle('dim', !!f && f.category !== undefined && +x.dataset.cat !== f.category));
}

// One layer per run of paint operations of the same type, in order, under
// the first label layer of the base map so that its names stay readable.
let layerIds = [];
function draw(name) {
  layerIds.forEach(([id]) => { map.removeLayer(id); map.removeSource(id); });
  layerIds = [];
  const labels = (map.getStyle().layers.find(l => l.type === 'symbol') || {}).id;
  VIEWS[name].layers.forEach((layer, i) => {
    const id = 'scene-' + i;
    map.addSource(id, { type: 'geojson', data: layer.data });
    const boundary = ['==', ['get', 'kind'], 'boundary'];
    if (layer.type === 'line') map.addLayer({ id, type: 'line', source: id,
      layout: { 'line-join': 'round', 'line-cap': 'butt' },
      paint: { 'line-color': ['case', boundary, FAINT ? '#8A8F96' : '#1D1E20', ['get', 'c']],
               'line-opacity': ['case', boundary, FAINT ? 0.55 : 0.7, ['coalesce', ['get', 'op'], 1]],
               'line-width': ['interpolate', ['exponential', 2], ['zoom']].concat(
                 // A coloured line is never thinner than MIN px, so that the
                 // figure stays readable when the map shows it small.
                 Array.from({ length: 23 }, (_, z) => [z, ['case', boundary,
                   (FAINT ? 0.5 : 1.4) + Math.min(1, Math.max(0, (z - 5) / 5)) * (FAINT ? 0.4 : 1.2),
                   ['match', ['get', 'kind'], ['stroke', 'link', 'line_end'], ['max', MIN, ['*', ['get', 'w'], K * 2 ** z]],
                     ['*', ['get', 'w'], K * 2 ** z]]]]).flat()) } }, labels);
    else if (layer.type === 'fill') map.addLayer({ id, type: 'fill', source: id,
      paint: { 'fill-color': ['get', 'c'], 'fill-antialias': true } }, labels);
    else map.addLayer({ id, type: 'circle', source: id,
      paint: { 'circle-radius': ground(['get', 'r']), 'circle-color': ['get', 'c'],
               'circle-stroke-color': ['get', 's'], 'circle-stroke-width': ground(['get', 'sw']) } }, labels);
    layerIds.push([id, layer.type]);
  });
  // The places, for the pointer: invisible discs over everything.
  if (map.getSource('places')) map.getSource('places').setData(VIEWS[name].places);
  else {
    map.addSource('places', { type: 'geojson', data: VIEWS[name].places });
    map.addLayer({ id: 'places', type: 'circle', source: 'places',
      paint: { 'circle-radius': ['interpolate', ['exponential', 2], ['zoom'],
                 0, ['max', 6, ['*', ['get', 'r'], K]], 22, ['max', 6, ['*', ['get', 'r'], K * 4194304]]],
               'circle-opacity': 0 } });
  }
  focused = null;
}

function bounds(view) {
  const b = new maplibregl.LngLatBounds();
  view.frame.forEach(p => b.extend(p));
  return b;
}

const info = document.getElementById('info');
const esc = s => String(s).replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
map.on('load', () => {
  draw(current);
  map.fitBounds(bounds(VIEWS[current]), { padding: 30, duration: 0 });
  map.on('mousemove', 'places', e => {
    const p = e.features[0].properties;
    map.getCanvas().style.cursor = 'pointer';
    focus({ on: JSON.parse(p.on), nodes: JSON.parse(p.nodes) }, 'p' + p.node);
    info.innerHTML = '<strong>' + esc(p.name) + '</strong><table>' +
      '<tr><td>__OD__</td><td class="n">' + nf.format(p.size) + '</td></tr>' +
      (p.internal > 0 ? '<tr><td>__INTERNAL__</td><td class="n">' + nf.format(p.internal) + '</td></tr>' : '') + '</table>';
  });
  map.on('mouseleave', 'places', () => { map.getCanvas().style.cursor = ''; info.replaceChildren(); focus(null, null); });
});

// The switch between the views and the key.
const sw = document.getElementById('switch');
if (names.length > 1) names.forEach(n => {
  const b = document.createElement('button');
  b.textContent = n;
  b.setAttribute('aria-pressed', n === current);
  b.onclick = () => {
    current = n;
    draw(n);
    drawKey(n);
    sw.querySelectorAll('button').forEach(x => x.setAttribute('aria-pressed', x === b));
  };
  sw.appendChild(b);
});
const short = v => v >= 1e6 ? nf1.format(v / 1e6) + UNITS[1] : v >= 1e3 ? nf.format(v / 1e3) + UNITS[0] : nf.format(v);
const key = document.getElementById('key');
function drawKey(n) {
  key.replaceChildren();
  const v = VIEWS[n];
  if (v.categories.length) {
    key.className = 'key lines';
    v.categories.forEach((c, i) => {
      const line = document.createElement('i');
      line.style.background = c.colour;
      const text = document.createElement('span');
      text.textContent = c.label;
      const total = document.createElement('span');
      total.className = 'n';
      total.textContent = short(c.total);
      [line, text, total].forEach(x => {
        x.dataset.cat = i;
        x.onmouseenter = () => focus({ category: i }, 'c' + i);
        x.onmouseleave = () => focus(null, null);
      });
      key.append(line, text, total);
    });
    return;
  }
  // The key of the widths, as drawn in the figure (px of its canvas).
  key.className = 'key';
  v.classes.forEach(c => {
    const line = document.createElement('i');
    line.style.height = Math.max(1, c.width / v.per_px) + 'px';
    const text = document.createElement('span');
    text.textContent = short(c.min) + '–' + short(c.max);
    key.append(line, text);
  });
}
drawKey(current);
</script>
</body>
</html>
"""


def main(argv):
    lang, faint = "pt", False
    while len(argv) > 1 and argv[1] in ("--lang", "--faint-boundary"):
        if argv[1] == "--faint-boundary":
            faint, argv = True, argv[:1] + argv[2:]
        else:
            lang, argv = argv[2], argv[:1] + argv[3:]
    if lang not in WORDS or len(argv) < 4 or any("=" not in a for a in argv[3:]):
        raise SystemExit(__doc__)
    locale, note, od, internal, units = WORDS[lang]
    out, title = argv[1], argv[2]
    views = {}
    for arg in argv[3:]:
        name, path = arg.split("=", 1)
        with open(path, encoding="utf-8") as f:
            views[name] = view(json.load(f), faint)
    esc = lambda s: s.replace("&", "&amp;").replace("<", "&lt;")  # noqa: E731
    data = lambda v: json.dumps(v, ensure_ascii=False, separators=(",", ":")).replace("</", "<\\/")  # noqa: E731
    page = (
        PAGE.replace("__TITLE__", esc(title))
        .replace("__MAPLIBRE__", MAPLIBRE)
        .replace("__BASEMAP__", BASEMAP)
        .replace("__LOCALE__", locale)
        .replace("__NOTE__", esc(note))
        .replace("__OD__", esc(od))
        .replace("__INTERNAL__", esc(internal))
        .replace("__UNITS__", data(units))
        .replace("__VIEWS__", data(views))
        .replace("__FAINT__", "true" if faint else "false")
    )
    with open(out, "w", encoding="utf-8") as f:
        f.write(page)


if __name__ == "__main__":
    main(sys.argv)
