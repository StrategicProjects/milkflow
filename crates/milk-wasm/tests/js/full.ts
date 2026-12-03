// Every field of `Input` and `Options` (and `Style`), with a value: `tsc`
// checks that nothing declared is left out (`Required<...>`), and
// milkflow.test.mjs checks that the core accepts all of them (its options
// reject unknown fields) and that these key lists are the declared ones.

import type { Input, InputFlow, InputNode, Options, SchematicOptions, Style } from "milkflow";

export const FULL_STYLE = {
  width: 800,
  height: 600,
  margin: 20,
  class_widths: [1, 2, 4, 7, 11],
  title: "Every option",
  max_labels: 10,
  key_labels: 4,
  accent: "#205090",
  background: "#FFFFFF",
  font_size: 12,
  radius_min: 2,
  radius_max: 8,
  frame_on_boundary: true,
  theme: "dark",
  corridor_opacity: 0.9,
  context_opacity: 0.8,
  directions: "split",
  stroke: "solid",
  palette: "blue",
  direction_colours: true,
  corners: "smooth",
  corner_radius: 18,
  fade: 0.4,
  place_shape: "square",
  exits: "dashed",
  rail_width: 2,
  rail_gap: 1,
  max_rails: 4,
  lines: "off",
  line_width: "flow",
  line_colours: ["#112233", "#ABC"],
  lang: "en",
} satisfies Required<Style>;

export const FULL_SCHEMATIC = {
  sector_slack: 2,
  fallback_slack: 3,
  spacing: 0.4,
  bridge_cap: 1.5,
  spread: 0.1,
  w_length: 0.5,
  w_bend: 3,
  w_bend_flow: 4,
  w_displacement: 1,
  pin: false,
  orthogonal: false,
} satisfies Required<SchematicOptions>;

export const FULL_OPTIONS = {
  group: true,
  // Not with `group` (refused); the key is still checked by the core.
  aggregate: null,
  k: 2,
  filter: { kind: "top_k", k: 2 },
  mu: 3,
  max_stretch: 4,
  skeleton: "input",
  represent: "design",
  schematic: true,
  schematic_options: FULL_SCHEMATIC,
  html: true,
  tikz: true,
  geojson: true,
  lines: "auto",
  max_categories: 2,
  style: FULL_STYLE,
} satisfies Required<Options>;

const NODE = { id: "a", x: 0, y: 0, label: "A", weight: 1, group: "g1", groups: { level: "l1" } } satisfies Required<InputNode>;
const FLOW = { origin: "a", destination: "b", value: 3, category: "bus" } satisfies Required<InputFlow>;

export const FULL_INPUT = {
  crs: "EPSG:31985",
  units: "km",
  additive: true,
  nodes: [
    NODE,
    { id: "b", x: 10, y: 0, label: "B", weight: 2, group: "g2" },
    { id: "c", x: 5, y: 8, label: "C", weight: 3, group: "g3" },
    { id: "d", x: 15, y: 9, label: "D", weight: 4, group: "g4" },
  ],
  flows: [
    FLOW,
    { origin: "b", destination: "c", value: 2, category: "car" },
    { origin: "c", destination: "d", value: 5, category: "bus" },
    { origin: "a", destination: "d", value: 1, category: "car" },
  ],
  skeleton: [
    ["a", "b"],
    ["b", "c"],
    ["c", "d"],
    ["a", "c"],
  ],
  boundary: [
    [
      [-5, -5],
      [20, -5],
      [20, 15],
      [-5, 15],
      [-5, -5],
    ],
  ],
} satisfies Required<Input>;
