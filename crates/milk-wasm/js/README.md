# milkflow

Simplified flow maps in the style of a metro map. Instead of one line per
origin-destination pair, `milkflow` aggregates places, keeps the pairs that
matter, routes all flows through a few shared corridors and draws the result
as SVG, with widths by volume and an honest account of what was left out.
Optionally, it lays the corridors out on an octilinear grid (the schematic
drawing).

The computation is a Rust library compiled to WebAssembly; the same input
gives the same bytes as the native library and the Python package.

> **Experimental.** This is version 0.1. The API and the drawing contract
> (`FlowSpec`) may change before 1.0.

## Install

```sh
npm install milkflow
```

Works in Node ≥ 18 (ES modules) and in browsers, directly or through a
bundler (Vite, webpack 5, Parcel, Rollup), with no configuration: the
package's `exports` pick a Node entry that loads the `.wasm` file from disk,
and a browser entry that fetches it with `new URL(..., import.meta.url)`,
which bundlers recognise and copy.

## Example

```js
import { init, flowmap } from "milkflow";

await init(); // loads the WebAssembly in browsers; resolves at once in Node

const { svg, spec } = flowmap(
  {
    nodes: [
      { id: "rec", x: 0, y: 0, label: "Recife" },
      { id: "oli", x: 4, y: 7, label: "Olinda" },
      { id: "jab", x: -6, y: -9, label: "Jaboatão" },
    ],
    flows: [
      { origin: "jab", destination: "rec", value: 410 },
      { origin: "oli", destination: "rec", value: 260 },
      { origin: "jab", destination: "oli", value: 35 },
    ],
  },
  { k: 2, style: { title: "Commuting" } },
);
document.body.innerHTML = svg; // spec.meta.accounting tells what was drawn
```

Coordinates are planar (`x`, `y`, y up): project longitude and latitude
first, for example to Web Mercator or to a UTM zone.

## API

| Function | Returns |
|---|---|
| `init(source?)` | `Promise<void>`. Loads the module; needed once in browsers. `source` overrides where the `.wasm` comes from (URL, `Response`, bytes or `WebAssembly.Module`). |
| `flowmap(input, options?)` | `{ spec, svg, schematicSpec, schematicSvg, schematicError, tikz, schematicTikz, geojson, schematicGeojson, html }` (the last five `null` unless asked for). Throws an `Error` with the library's message when the input or the options are refused. |
| `flowmapJson(inputJson, optionsJson?)` | The same as JSON text (`schematic_spec` etc.), byte for byte the native output. |
| `version()` | The package version. |

`input` has `nodes` (`id`, `x`, `y`, optional `label`, `weight`, `group`),
`flows` (`origin`, `destination`, `value`, optional `category`) and,
optionally, `skeleton` (pairs of node ids), `boundary` (polylines), `crs`,
`units` and `additive`. Field names are the same snake_case names in every
language and in the output; the TypeScript declarations (`milkflow.d.ts`)
describe all of them.

## Options

Every option is optional; unknown names are an error.

| Option | Default | Meaning |
|---|---|---|
| `group` | `false` | Merge the nodes that share a `group`. |
| `k` | `3` | Pairs per place that design the corridors (`0`: all pairs). |
| `mu` | `4` | Weight of detours against ink: larger keeps more segments. |
| `max_stretch` | none | Largest detour (path / straight distance) allowed to a design pair. |
| `skeleton` | `"delaunay"` | `"input"` uses the corridors given in `input.skeleton`. |
| `represent` | `"all"` | `"design"` draws only the pairs that designed the corridors. |
| `schematic` | `false` | Also compute the schematic (octilinear) drawing. |
| `geojson` | `false` | Also `geojson` and `schematicGeojson` (JSON text): the drawn figure as GeoJSON — each paint operation in paint order, in the input's coordinates (reproject before using it as RFC 7946 lon/lat); `places[].uses` tells which segments/categories each place's flows use. |
| `style` | see below | How the figures look. |

| `style` field | Default | Meaning |
|---|---|---|
| `width`, `height` | `900`, `700` | Canvas in px, fitted to the map within 480–1400 × 320–1500. |
| `margin` | `40` | px. |
| `class_widths` | `[1.5, 3, 5.5, 9, 14]` | Stroke width of each width class, px. |
| `title` | `""` | Drawn at the top. |
| `max_labels`, `key_labels` | `30`, `12` | Places labelled; how many of them may use a leader line. |
| `accent`, `background` | `"#C9372C"`, `"#FBFAF7"` | Colours. |
| `font_size` | `11` | px. |
| `radius_min`, `radius_max` | `3`, `11` | Radii of the smallest and largest place, px. |
| `frame_on_boundary` | `false` | Frame the drawing on `input.boundary` alone. |

## License

MIT OR Apache-2.0.
