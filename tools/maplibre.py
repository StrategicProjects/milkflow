#!/usr/bin/env python3
"""The corridors of a milkflow spec as layers over a MapLibre GL map.

    tools/maplibre.py [--lang pt|en|es|fr] OUT.html TITLE NAME=SPEC.json [NAME=SPEC.json ...]

Each SPEC.json is a drawing contract written by the command line
(`NAME-spec.json`, `NAME-esquematico-spec.json`); with several, the page has
a switch between them (say, geographic and pinned). The specs must be in a
UTM zone of SIRGAS 2000 / WGS 84 (`crs` EPSG:319xx, 327xx or 326xx): the
coordinates are converted to longitude and latitude here, with the Krüger
series (no dependency). A schematic spec made without `--pin` is deformed
and has no place on a map.

The page loads MapLibre GL JS from a CDN and the base map from OpenFreeMap
(no key): it needs the network, unlike the page of `--html`.
"""
import json
import math
import sys

MAPLIBRE = "https://unpkg.com/maplibre-gl@4.7.1/dist/maplibre-gl"
BASEMAP = "https://tiles.openfreemap.org/styles/positron"
WIDTHS = [1.5, 3, 5.5, 9, 14]

# The texts of the page: the note, "origin and destination", "internal",
# the locale of the numbers and its short units (thousand, million).
WORDS = {
    "pt": ("pt-BR", "Cada trecho é um corredor de agregação, não uma rota observada. Passe o mouse num trecho ou num lugar.",
           "Origem e destino", "Interno", [" mil", " mi"]),
    "en": ("en", "Each segment is an aggregation corridor, not an observed route. Hover over a segment or a place.",
           "Origin and destination", "Internal", ["k", "M"]),
    "es": ("es", "Cada tramo es un corredor de agregación, no una ruta observada. Pasa el cursor por un tramo o un lugar.",
           "Origen y destino", "Interno", [" mil", " M"]),
    "fr": ("fr", "Chaque tronçon est un corridor d’agrégation, non un itinéraire observé. Survolez un tronçon ou un lieu.",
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
    return [round(math.degrees(lon), 6), round(math.degrees(lat), 6)]


def view(spec):
    """The GeoJSON of a spec: its segments and its places."""
    zone, south = utm_zone(spec["crs"])
    to = lambda p: inverse_utm(p[0], p[1], zone, south)  # noqa: E731
    nodes = spec["nodes"]
    name = lambda i: nodes[i]["label"] or nodes[i]["id"]  # noqa: E731
    # With a boundary, what leaves it is cut at the edge and ends in an
    # arrow, as in the figures framed on the boundary; the places outside
    # are not drawn.
    outline = [ring for ring in spec.get("boundary", []) if len(ring) > 2]
    span = [max(p[c] for ring in outline for p in ring) - min(p[c] for ring in outline for p in ring) for c in (0, 1)] if outline else [0, 0]
    near = 0.001 * math.hypot(*span)

    def inside(p):
        """In the outline (even-odd), or within `near` of its edge."""
        odd = False
        for ring in outline:
            for a, b in zip(ring, ring[1:] + ring[:1]):
                if (a[1] > p[1]) != (b[1] > p[1]) and p[0] < a[0] + (p[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1]):
                    odd = not odd
                dx, dy = b[0] - a[0], b[1] - a[1]
                t = 0.0 if dx == dy == 0 else max(0.0, min(1.0, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy)))
                if math.hypot(p[0] - a[0] - t * dx, p[1] - a[1] - t * dy) <= near:
                    return True
        return odd

    def leave(path):
        """`path`, from a place inside to one outside, up to where it last
        leaves the outline; and the direction there."""
        last = None
        for i, (p, q) in enumerate(zip(path, path[1:])):
            r = (q[0] - p[0], q[1] - p[1])
            for ring in outline:
                for a, b in zip(ring, ring[1:] + ring[:1]):
                    e = (b[0] - a[0], b[1] - a[1])
                    det = r[0] * e[1] - r[1] * e[0]
                    if det == 0:
                        continue
                    t = ((a[0] - p[0]) * e[1] - (a[1] - p[1]) * e[0]) / det
                    u = ((a[0] - p[0]) * r[1] - (a[1] - p[1]) * r[0]) / det
                    if 0 <= t <= 1 and 0 <= u <= 1 and (last is None or (i, t) > last[:2]):
                        last = (i, t, r)
        if last is None:
            # A place on the edge itself: a short stub in its direction.
            (p, q) = path[0], path[1]
            r = (q[0] - p[0], q[1] - p[1])
            t = min(1.0, 10 * near / (math.hypot(*r) or 1.0))
            cut = [p[0] + t * r[0], p[1] + t * r[1]]
            return [p, cut], (cut, math.degrees(math.atan2(r[0], r[1])))
        i, t, r = last
        p = path[i]
        cut = [p[0] + t * r[0], p[1] + t * r[1]]
        return path[: i + 1] + [cut], (cut, math.degrees(math.atan2(r[0], r[1])))

    is_in = [inside(v["pos"]) for v in nodes] if outline else [True] * len(nodes)
    paths, exits = [], []
    for s in spec["segments"]:
        a, b = is_in[s["a"]], is_in[s["b"]]
        path, out = s["path"], None
        if a and not b:
            path, out = leave(path)
        elif b and not a:
            path, out = leave(path[::-1])
        elif not a and not b:
            path = None
        paths.append(path)
        if out:
            exits.append({
                "type": "Feature",
                "geometry": {"type": "Point", "coordinates": to(out[0])},
                "properties": {"class": s["class"], "bearing": round(out[1], 1)},
            })
    segments = [
        {
            "type": "Feature",
            "geometry": {"type": "LineString", "coordinates": [to(p) for p in path]},
            "properties": {
                "a": name(s["a"]),
                "b": name(s["b"]),
                "ab": s["flow_ab"],
                "ba": s["flow_ba"],
                "total": s["flow_ab"] + s["flow_ba"],
                "class": s["class"],
            },
        }
        for s, path in zip(spec["segments"], paths)
        if path
    ]
    # Thin corridors over wide ones.
    segments.sort(key=lambda f: -f["properties"]["class"])
    places = [
        {
            "type": "Feature",
            "geometry": {"type": "Point", "coordinates": to(v["pos"])},
            "properties": {"name": name(i), "size": v["size"], "internal": v["internal"], "place": v["kind"] == "place"},
        }
        for i, v in enumerate(nodes)
        if is_in[i]
    ]
    # The boundary, and what the map is fitted to: its rings without the
    # far islands, else the places.
    rings = [[to(p) for p in ring] for ring in spec.get("boundary", []) if len(ring) > 1]
    box = lambda pts: [  # noqa: E731
        [min(p[0] for p in pts), min(p[1] for p in pts)],
        [max(p[0] for p in pts), max(p[1] for p in pts)],
    ]
    area = lambda b: (b[1][0] - b[0][0]) * (b[1][1] - b[0][1])  # noqa: E731
    if rings:
        # From the largest ring, take in every ring within a tenth of the
        # frame's diagonal: neighbours and coastal islands, not far ones.
        boxes = sorted((box(r) for r in rings), key=area, reverse=True)
        frame, rest = boxes[0], boxes[1:]
        grown = True
        while grown:
            grown = False
            reach = 0.1 * math.hypot(frame[1][0] - frame[0][0], frame[1][1] - frame[0][1])
            for b in list(rest):
                gap = math.hypot(
                    max(b[0][0] - frame[1][0], frame[0][0] - b[1][0], 0.0),
                    max(b[0][1] - frame[1][1], frame[0][1] - b[1][1], 0.0),
                )
                if gap <= reach:
                    frame = [
                        [min(frame[0][0], b[0][0]), min(frame[0][1], b[0][1])],
                        [max(frame[1][0], b[1][0]), max(frame[1][1], b[1][1])],
                    ]
                    rest.remove(b)
                    grown = True
    elif places:
        frame = box([f["geometry"]["coordinates"] for f in places])
    else:
        frame = None
    return {
        "frame": frame,
        "boundary": {"type": "Feature", "properties": {}, "geometry": {"type": "MultiLineString", "coordinates": rings}},
        "segments": {"type": "FeatureCollection", "features": segments},
        "places": {"type": "FeatureCollection", "features": places},
        "exits": {"type": "FeatureCollection", "features": exits},
    }


PAGE = """<!doctype html>
<html lang="__LOCALE__">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>__TITLE__</title>
<link rel="stylesheet" href="__MAPLIBRE__.css">
<style>
  html, body, #map { height: 100%; margin: 0; }
  body { font: 14px/1.4 "Helvetica Neue", Helvetica, Arial, sans-serif; color: #1D1E20; }
  .panel { position: absolute; top: 12px; left: 12px; z-index: 2; background: rgba(255,255,255,.94);
           border: 1px solid #DEDBD3; border-radius: 8px; padding: 10px 12px; max-width: 300px;
           box-shadow: 0 4px 18px rgba(0,0,0,.12); }
  .panel h1 { font-size: 15px; margin: 0 0 6px; }
  .panel p { margin: 6px 0 0; color: #5E636A; font-size: 12px; }
  .switch { display: flex; gap: 6px; flex-wrap: wrap; }
  .switch button { font: inherit; padding: 4px 10px; border: 1px solid #C9C6BD; border-radius: 6px; background: #fff; cursor: pointer; }
  .switch button[aria-pressed="true"] { background: #1D1E20; color: #fff; border-color: #1D1E20; }
  .key { display: grid; grid-template-columns: 34px auto; gap: 3px 8px; align-items: center; margin-top: 8px; font-size: 12px; }
  .key i { display: block; background: #C9372C; border-radius: 7px; }
  .maplibregl-popup-content { font: 13px/1.4 "Helvetica Neue", Helvetica, Arial, sans-serif; padding: 8px 10px; }
  .maplibregl-popup-content strong { display: block; margin-bottom: 2px; }
  .maplibregl-popup-content td { padding: 0 8px 0 0; }
  .maplibregl-popup-content td.n { text-align: right; font-variant-numeric: tabular-nums; }
</style>
</head>
<body>
<div id="map"></div>
<div class="panel">
  <h1>__TITLE__</h1>
  <div class="switch" id="switch"></div>
  <div class="key" id="key"></div>
  <p>__NOTE__</p>
</div>
<script src="__MAPLIBRE__.js"></script>
<script>
const VIEWS = __VIEWS__;
const BREAKS = __BREAKS__;
const WIDTHS = __WIDTHS__;
const nf = new Intl.NumberFormat('__LOCALE__', { maximumFractionDigits: 0 });
const UNITS = __UNITS__;
const names = Object.keys(VIEWS);
let current = names[0];

const map = new maplibregl.Map({ container: 'map', style: '__BASEMAP__', attributionControl: { compact: true } });
map.addControl(new maplibregl.NavigationControl(), 'top-right');

// Width by class, growing a little with the zoom so that the corridors
// keep their weight when the map is enlarged.
const width = (extra) => ['interpolate', ['linear'], ['zoom'],
  5, ['*', 0.6, ['+', extra, ['at', ['get', 'class'], ['literal', WIDTHS]]]],
  9, ['+', extra, ['at', ['get', 'class'], ['literal', WIDTHS]]],
  13, ['*', 1.8, ['+', extra, ['at', ['get', 'class'], ['literal', WIDTHS]]]]];

function bounds(view) {
  const b = new maplibregl.LngLatBounds();
  if (view.frame) view.frame.forEach(p => b.extend(p));
  else view.places.features.forEach(f => b.extend(f.geometry.coordinates));
  return b;
}

map.on('load', () => {
  // Everything goes under the first label layer of the base map, so that
  // the names of the towns stay readable over the corridors.
  const labels = (map.getStyle().layers.find(l => l.type === 'symbol') || {}).id;
  map.addSource('boundary', { type: 'geojson', data: VIEWS[current].boundary });
  map.addSource('segments', { type: 'geojson', data: VIEWS[current].segments });
  map.addSource('places', { type: 'geojson', data: VIEWS[current].places });
  map.addSource('exits', { type: 'geojson', data: VIEWS[current].exits });
  // The arrowhead of what leaves the boundary: twice as long as wide.
  const head = document.createElement('canvas');
  head.width = 32; head.height = 64;
  const g = head.getContext('2d');
  g.fillStyle = '#C9372C';
  g.beginPath(); g.moveTo(16, 0); g.lineTo(32, 64); g.lineTo(0, 64); g.closePath(); g.fill();
  map.addImage('head', g.getImageData(0, 0, 32, 64));
  map.addLayer({ id: 'boundary', type: 'line', source: 'boundary',
    layout: { 'line-join': 'round' },
    paint: { 'line-color': '#1D1E20', 'line-width': ['interpolate', ['linear'], ['zoom'], 5, 1.4, 10, 2.6],
             'line-opacity': 0.7 } }, labels);
  map.addLayer({ id: 'casing', type: 'line', source: 'segments',
    layout: { 'line-join': 'round', 'line-cap': 'round' },
    paint: { 'line-color': '#FBFAF7', 'line-width': width(3), 'line-opacity': 0.9 } }, labels);
  map.addLayer({ id: 'corridors', type: 'line', source: 'segments',
    layout: { 'line-join': 'round', 'line-cap': 'round', 'line-sort-key': ['-', 0, ['get', 'class']] },
    paint: { 'line-color': '#C9372C', 'line-width': width(0), 'line-opacity': 0.88 } }, labels);
  const head_size = ['/', ['+', 5, ['at', ['get', 'class'], ['literal', WIDTHS]]], 32];
  map.addLayer({ id: 'exits', type: 'symbol', source: 'exits',
    layout: { 'icon-image': 'head', 'icon-anchor': 'bottom', 'icon-rotate': ['get', 'bearing'],
              'icon-rotation-alignment': 'map', 'icon-allow-overlap': true, 'icon-ignore-placement': true,
              'icon-size': ['interpolate', ['linear'], ['zoom'], 5, ['*', 0.6, head_size], 9, head_size, 13, ['*', 1.8, head_size]] } }, labels);
  map.addLayer({ id: 'places', type: 'circle', source: 'places',
    paint: { 'circle-radius': ['interpolate', ['linear'], ['zoom'], 5, 2, 9, 4, 13, 7],
             'circle-color': '#fff', 'circle-stroke-color': '#1D1E20',
             'circle-stroke-width': ['interpolate', ['linear'], ['zoom'], 5, 1, 9, 1.6, 13, 2.4] } }, labels);
  // Room for the panel on the left, where the window is wide enough.
  const left = window.innerWidth > 900 ? 340 : 30;
  map.fitBounds(bounds(VIEWS[current]), { padding: { top: 30, bottom: 30, left: left, right: 30 }, duration: 0 });

  const popup = new maplibregl.Popup({ closeButton: false, closeOnClick: false, maxWidth: '320px' });
  const esc = s => String(s).replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
  map.on('mousemove', 'corridors', e => {
    const p = e.features[0].properties;
    map.getCanvas().style.cursor = 'pointer';
    popup.setLngLat(e.lngLat).setHTML('<strong>' + esc(p.a) + ' — ' + esc(p.b) + '</strong><table>' +
      '<tr><td>' + esc(p.a) + ' → ' + esc(p.b) + '</td><td class="n">' + nf.format(p.ab) + '</td></tr>' +
      '<tr><td>' + esc(p.b) + ' → ' + esc(p.a) + '</td><td class="n">' + nf.format(p.ba) + '</td></tr>' +
      '<tr><td>Total</td><td class="n">' + nf.format(p.total) + '</td></tr></table>').addTo(map);
  });
  map.on('mousemove', 'places', e => {
    const p = e.features[0].properties;
    map.getCanvas().style.cursor = 'pointer';
    popup.setLngLat(e.lngLat).setHTML('<strong>' + esc(p.name) + '</strong><table>' +
      '<tr><td>__OD__</td><td class="n">' + nf.format(p.size) + '</td></tr>' +
      (p.internal > 0 ? '<tr><td>__INTERNAL__</td><td class="n">' + nf.format(p.internal) + '</td></tr>' : '') +
      '</table>').addTo(map);
  });
  ['corridors', 'places'].forEach(l => map.on('mouseleave', l, () => { map.getCanvas().style.cursor = ''; popup.remove(); }));
});

// The switch between the views and the key of the widths.
const sw = document.getElementById('switch');
if (names.length > 1) names.forEach(n => {
  const b = document.createElement('button');
  b.textContent = n;
  b.setAttribute('aria-pressed', n === current);
  b.onclick = () => {
    current = n;
    map.getSource('segments').setData(VIEWS[n].segments);
    map.getSource('places').setData(VIEWS[n].places);
    map.getSource('exits').setData(VIEWS[n].exits);
    drawKey(n);
    sw.querySelectorAll('button').forEach(x => x.setAttribute('aria-pressed', x === b));
  };
  sw.appendChild(b);
});
const short = v => v >= 1e6 ? nf.format(v / 1e6) + UNITS[1] : v >= 1e3 ? nf.format(v / 1e3) + UNITS[0] : nf.format(v);
// The key of the widths: each view has its own classes.
const key = document.getElementById('key');
function drawKey(n) {
  key.replaceChildren();
  (VIEWS[n].classes || BREAKS).forEach((c, i) => {
    const line = document.createElement('i');
    line.style.height = WIDTHS[Math.min(i, WIDTHS.length - 1)] + 'px';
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
    lang = "pt"
    if len(argv) > 2 and argv[1] == "--lang":
        lang, argv = argv[2], argv[:1] + argv[3:]
    if lang not in WORDS or len(argv) < 4 or any("=" not in a for a in argv[3:]):
        raise SystemExit(__doc__)
    locale, note, od, internal, units = WORDS[lang]
    out, title = argv[1], argv[2]
    views, breaks = {}, []
    for arg in argv[3:]:
        name, path = arg.split("=", 1)
        with open(path, encoding="utf-8") as f:
            spec = json.load(f)
        views[name] = view(spec)
        views[name]["classes"] = spec["legend"]["width_classes"]
        breaks = breaks or spec["legend"]["width_classes"]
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
        .replace("__BREAKS__", data(breaks))
        .replace("__WIDTHS__", data(WIDTHS))
    )
    with open(out, "w", encoding="utf-8") as f:
        f.write(page)


if __name__ == "__main__":
    main(sys.argv)
