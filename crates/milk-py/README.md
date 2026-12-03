# milkflow

Simplified flow maps in the style of a metro map. Instead of one line per
origin-destination pair, `milkflow` aggregates places, keeps the pairs that
matter, routes all flows through a few shared corridors and draws the result
as SVG, with widths by volume and an honest account of what was left out.
Optionally, it lays the corridors out on an octilinear grid (the schematic
drawing).

The computation is a Rust library; the same input gives the same bytes as
the JavaScript (WebAssembly) package.

> **Experimental.** This is version 0.1. The API and the drawing contract
> (`Result.spec`) may change before 1.0.

## Install

```sh
pip install milkflow
```

Wheels for CPython ≥ 3.9 (one `abi3` wheel per platform) on Linux, macOS and
Windows. No dependencies; pandas and polars data frames are accepted when
installed.

## Example

```python
import milkflow

nodes = [
    {"id": "rec", "x": 0, "y": 0, "label": "Recife"},
    {"id": "oli", "x": 4, "y": 7, "label": "Olinda"},
    {"id": "jab", "x": -6, "y": -9, "label": "Jaboatão"},
]
flows = [
    {"origin": "jab", "destination": "rec", "value": 410},
    {"origin": "oli", "destination": "rec", "value": 260},
    {"origin": "jab", "destination": "oli", "value": 35},
]
r = milkflow.flowmap(nodes, flows, k=2, style={"title": "Commuting"})
r.save("commuting.svg")  # in Jupyter, `r` alone shows the figure
print(r.spec["meta"]["accounting"])
```

Coordinates are planar (`x`, `y`, y up): project longitude and latitude
first (for example with pyproj or `GeoDataFrame.to_crs`).

With data frames and other column names:

```python
r = milkflow.flowmap(zones_df, trips_df, id="code", x="easting", y="northing",
                     origin="from", destination="to", value="trips")
```

## API

`milkflow.flowmap(nodes, flows, *, ...) -> Result`

- `nodes`, `flows`: lists of dicts, or any object with `to_dict("records")`
  (pandas) or `to_dicts()` (polars). Extra columns are ignored; empty cells
  in optional columns (`None`, `NaN`) count as missing. Integer ids are
  written in decimal.
- Column names: `id="id"`, `x="x"`, `y="y"`, `label="label"`,
  `weight="weight"`, `node_group="group"`; `origin="origin"`,
  `destination="destination"`, `value="value"`, `category="category"`.
- `skeleton` (pairs of node ids), `boundary` (polylines), `crs`, `units`,
  `additive=True`: the rest of the input.

`Result` has `.spec` (dict), `.svg` (str), `.schematic_spec`,
`.schematic_svg`, `.schematic_error`, `.geojson` and `.schematic_geojson` (with `geojson=True`), `.save(path, schematic=False)` (`.svg`
writes the figure, `.json` the spec) and shows itself in Jupyter.

`milkflow.flowmap_json(input_json, options_json="") -> str` is the raw entry
point: JSON text in, JSON text out, byte for byte the native output.

Errors of the library (an unknown node id, an invalid option) raise
`ValueError` with its message. The GIL is released during the computation.

## Options

| Argument | Default | Meaning |
|---|---|---|
| `group` | `False` | Merge the nodes that share a `group`. |
| `aggregate` | `None` | Merge neighbouring places automatically to `n` (`30`), or `{"to": 30, "keep": ["id", …], "method": "ward"}` with nodes never absorbed and the step: `"ward"` (default, compact groups) or `"gravity"` (the lightest joins its heaviest near neighbour). Places without a near neighbour stay alone and do not count. Each group is drawn at, and named after, its heaviest place; `spec["meta"]["aggregation"]["members"]` lists the ids merged. A spatial heuristic (it ignores who exchanges flow with whom). Not with `group`. |
| `k` | `3` | Pairs per place that design the corridors (`0`: all pairs). |
| `mu` | `4.0` | Weight of detours against ink: larger keeps more segments. |
| `max_stretch` | `None` | Largest detour (path / straight distance) allowed to a design pair. |
| `skeleton_source` | `"delaunay"` | `"input"` uses the corridors given in `skeleton`. |
| `represent` | `"all"` | `"design"` draws only the pairs that designed the corridors. |
| `schematic` | `False` | Also compute the schematic (octilinear) drawing. |
| `geojson` | `False` | Also `Result.geojson` and `.schematic_geojson` (str): the drawn figure as GeoJSON — each paint operation in paint order, in the input's coordinates (reproject before using it as RFC 7946 lon/lat); `places[].uses` tells which segments/categories each place's flows use. |
| `style` | `None` | Dict, see below. |

| `style` key | Default | Meaning |
|---|---|---|
| `width`, `height` | `900`, `700` | Canvas in px, fitted to the map within 480–1400 × 320–1500. |
| `margin` | `40` | px. |
| `class_widths` | `[1.5, 3, 5.5, 9, 14]` | Stroke width of each width class, px. |
| `title` | `""` | Drawn at the top. |
| `max_labels`, `key_labels` | `30`, `12` | Places labelled; how many of them may use a leader line. |
| `accent`, `background` | `"#C9372C"`, `"#FBFAF7"` | Colours. |
| `font_size` | `11` | px. |
| `radius_min`, `radius_max` | `3`, `11` | Radii of the smallest and largest place, px. |
| `frame_on_boundary` | `False` | Frame the drawing on `boundary` alone. |
| `theme` | `"light"` | `"dark"`, `"print"` (greys only) or `"basemap"` (to lay over a map). |
| `corridor_opacity`, `context_opacity` | theme's, `1` | Opacity of the corridors (one group) and of the boundary, 0–1. |
| `directions` | `"sum"` | `"split"`: one lane per direction, side by side, right-hand traffic. |
| `stroke` | `"solid"` | `"rails"`: class c as c + 1 thin parallel rails. |
| `palette` | `None` | Accent tuned for each theme: `"red"`, `"blue"`, `"green"`, `"amber"`, `"purple"`, `"graphite"`; `accent` wins over it. |
| `direction_colours` | `False` | With `"split"`: lanes heading to the main place in one colour, the others in another (colour-blind safe pair). |
| `corners` | `"round"` | `"mitre"` (square joins and ends) or `"smooth"` (bends become arcs). |
| `corner_radius` | `12` | Radius of the smooth bends, px, limited by half the shorter adjacent piece. |
| `place_shape` | `"circle"` | `"square"`: rounded square of the same area. |
| `exits` | `"fade"` | With `frame_on_boundary`, how a segment cut at the edge ends past the boundary: `"fade"` (each line fades into the paper), `"dashed"` (each line goes on dashed) or `"arrow"` (an arrowhead). |
| `rail_width`, `rail_gap`, `max_rails` | `1.6`, `1.5`, `8` | Rails: width and gap in px, most rails per band. |
| `lines` | `"auto"` | With categories in the flows, draw one line per category (metro-map style); `"off"` draws the corridors. Lines prevail over `directions="split"` and `stroke="rails"`. |
| `line_width` | `"fixed"` | `"fixed"`: every line as wide as class 1; `"flow"`: the class width shared among the lines by volume. |
| `line_colours` | `[]` | Colour of each category (`"#RGB"`/`"#RRGGBB"`), by index of `legend.categories`; the rest take the colour-blind-safe palette. |
| `lang` | `"pt"` | `"en"`: legend, honesty line and tooltips in English. |

## License

MIT OR Apache-2.0.
