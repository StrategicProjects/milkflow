// Type definitions for milkflow 0.1 (experimental API).
//
// Written by hand to mirror the Rust structs of the core library `milk`:
// `model::Input` (input), `pipeline::Options` and `svg::Style` (options),
// `model::FlowSpec` (output). Field names are the JSON names, snake_case,
// the same in every language binding. The test suite checks these
// declarations against real outputs and against the options the core
// accepts.

// ---------------------------------------------------------------------------
// Input (Rust: model::Input, model::InNode, model::InFlow)
// ---------------------------------------------------------------------------

/** A planar point `[x, y]`, y up, in the units of the input. */
export type Point = [number, number];

/** A place of the input. */
export interface InputNode {
  /** Unique identifier. */
  id: string;
  /** Planar coordinates (project longitude/latitude before). */
  x: number;
  y: number;
  /** Text drawn next to the place; defaults to the id. */
  label?: string | null;
  weight?: number | null;
  /** Nodes with the same group are merged when `options.group` is true. */
  group?: string | null;
  /**
   * Groups at several levels, by level name (`{municipio: "Recife",
   * regiao: "RMR"}`): `options.group` set to a level name merges the nodes
   * that share a group at that level.
   */
  groups?: Record<string, string>;
}

/** A directed origin-destination flow. */
export interface InputFlow {
  origin: string;
  destination: string;
  /** Finite and not negative; zeros are dropped. */
  value: number;
  category?: string | null;
}

export interface Input {
  nodes: InputNode[];
  flows: InputFlow[];
  /** Coordinate reference system, recorded in the spec (e.g. `"EPSG:31985"`). */
  crs?: string | null;
  /** Units of the coordinates, recorded in the spec (e.g. `"km"`). */
  units?: string | null;
  /**
   * Whether `value` can be summed along a corridor (counts, volumes).
   * Default `true`.
   */
  additive?: boolean;
  /** Corridors given by the user, as pairs of node ids (`skeleton: "input"`). */
  skeleton?: [string, string][] | null;
  /** Background outline: polylines in the coordinates of the nodes. */
  boundary?: Point[][];
}

// ---------------------------------------------------------------------------
// Options (Rust: pipeline::Options, svg::Style). Every field is optional;
// unknown fields are an error.
// ---------------------------------------------------------------------------

/** How the drawing looks. Lengths in SVG pixels. */
export interface Style {
  /** Canvas width, fitted within 480..1400. Default 900. */
  width?: number;
  /** Canvas height, fitted within 320..1500. Default 700. */
  height?: number;
  /** Default 40. */
  margin?: number;
  /** Stroke width of each width class, thinnest first. Default `[1.5, 3, 5.5, 9, 14]`. */
  class_widths?: number[];
  /** Default `""`. */
  title?: string;
  /** How many places get a label. Default 30. */
  max_labels?: number;
  /** How many of those may use a leader line. Default 12. */
  key_labels?: number;
  /** The single accent colour. Default `"#C9372C"`. */
  accent?: string | null;
  /** Background colour. Default `"#FBFAF7"`. */
  background?: string | null;
  /** Size of an ordinary label, px. Default 11. */
  font_size?: number;
  /** Radius of the smallest place, px. Default 3. */
  radius_min?: number;
  /** Radius of the largest place, px. Default 11. */
  radius_max?: number;
  /** Frame the drawing on the boundary alone. Default `false`. */
  frame_on_boundary?: boolean;
  /** Colours of the whole figure. Default "light". */
  theme?: "light" | "dark" | "print" | "basemap";
  /** Opacity of the corridors, 0..1 (default 1; 0.85 in the basemap theme). */
  corridor_opacity?: number | null;
  /** Opacity of the boundary, 0..1. Default 1. */
  context_opacity?: number;
  /** "split": one lane per direction, side by side (right-hand traffic). Default "sum". */
  directions?: "sum" | "split";
  /** "rails": class c drawn as c + 1 thin parallel lines. Default "solid". */
  stroke?: "solid" | "rails";
  /** A named accent tuned for each theme; `accent` wins over it. Default none (the theme's). */
  palette?: "red" | "blue" | "green" | "amber" | "purple" | "graphite" | null;
  /** With split directions: one colour per direction (towards the main place, or not). Default `false`. */
  direction_colours?: boolean;
  /** Corners of the strokes. Default "round". */
  corners?: "round" | "mitre" | "smooth" | "bevel";
  /** Radius of the smooth bends, px, at least 0. Default 12. */
  corner_radius?: number;
  /**
   * Fading by volume, 0 to 0.9: a segment fades towards the paper by
   * `fade × (1 − (volume / largest)^¼)`; the
   * largest keeps its colour. Colours are mixed, not translucent. Default 0.
   */
  fade?: number;
  /** The symbol of a place: circle, or rounded square of the same area. Default "circle". */
  place_shape?: "circle" | "square";
  /**
   * With `frame_on_boundary`: how a segment cut at the edge of the map ends
   * past the boundary. "fade": each line fades into the paper; "dashed": each
   * line goes on dashed; "arrow": an arrowhead (the former look). Default "fade".
   */
  exits?: "arrow" | "dashed" | "fade";
  /** Width of one rail, px, positive. Default 1.6. */
  rail_width?: number;
  /** Gap between rails, px, at least 0. Default 1.5. */
  rail_gap?: number;
  /** Most rails per band, at least 1. Default 8. */
  max_rails?: number;
  /**
   * With categories in the flows: "auto" draws one line per category
   * (split directions and rails then do not apply); "off" draws the
   * corridors. Default "auto".
   */
  lines?: "auto" | "off";
  /** Width of each line: "fixed" (all as class 1) or "flow" (the class width shared by volume). Default "fixed". */
  line_width?: "fixed" | "flow";
  /** Colour of each category, by index of `legend.categories`, `#RGB` or `#RRGGBB`. Default `[]` (the palette). */
  line_colours?: string[];
  /** Language of the fixed texts (legend, honesty line, tooltips, page). Default "pt". */
  lang?: "pt" | "en" | "es" | "fr";
}

/**
 * The filter of the pairs that design the skeleton (Rust: `filter::Filter`,
 * chapter 3). Ties are broken by (value, origin, destination).
 */
export type Filter =
  /** The `k` largest out of every place and into every place (union); `k` absent: `Options.k`; 0: all. */
  | { kind: "top_k"; k?: number }
  /** Nystuen & Dacey: each place's largest outflow, when it goes to a place with more arrivals. */
  | { kind: "dominant" }
  /** Serrano et al. (2009), directed: significant for the origin or the destination at level `alpha` in [0, 1]. Default 0.05. */
  | { kind: "disparity"; alpha?: number }
  /** The `n` largest pairs. */
  | { kind: "largest"; n: number }
  /** The largest pairs until they cover `share` (in [0, 1]) of the volume of the pairs. */
  | { kind: "share"; share: number }
  /** The pairs whose value is at least `min` (finite, at least 0). */
  | { kind: "threshold"; min: number };

/**
 * The stable subset of the schematic layout options (Rust:
 * `schematize::SchematicOptions`). Unknown keys are refused.
 */
export interface SchematicOptions {
  /** Largest deviation of a port from the geographic direction, in 45° sectors, 0..4. Default 1. */
  sector_slack?: number;
  /** When no layout keeps `sector_slack`, retry with this slack (0..4) and warn. Default `null`. */
  fallback_slack?: number | null;
  /** Opening of the dense areas, 0..4. Default 0.5. */
  spacing?: number;
  /** Bridges longer than this times the 90th percentile of the lengths are shortened: 0 (never) or 1..100. Default 1. */
  bridge_cap?: number;
  /** Placement by rank alone (1) or by the opened geography (0). Default 0. */
  spread?: number;
  /** Weights of the layout cost, 0..1000. Defaults 0.5, 3, 4, 1. */
  w_length?: number;
  w_bend?: number;
  w_bend_flow?: number;
  w_displacement?: number;
  /**
   * Keep every node at its geographic position and only bend the segments
   * to 0°, 45° and 90° (the boundary stays): closer to the map, without the
   * guarantees of the grid layout. The other options are then not used.
   * Default false.
   */
  pin?: boolean;
  /**
   * With `pin`: bend the segments to horizontal and vertical pieces alone
   * (no diagonals). Refused without `pin`. Default false.
   */
  orthogonal?: boolean;
}

/**
 * The option `aggregate` (`aggregate::Aggregate`): `to` places besides the
 * isolated ones (at least 1, and at least the number of ids in `keep`);
 * the nodes of `keep` are never absorbed (they may absorb others).
 */
export interface Aggregate {
  to: number;
  keep?: string[];
  /**
   * The step (`aggregate::Method`): `"ward"` (default), the neighbouring
   * pair of least `m_a·m_b/(m_a+m_b)·d²` between centroids; `"gravity"`,
   * the lightest group joins the neighbour of largest `mass / distance²`.
   * Always recorded in `meta.params.aggregate`.
   */
  method?: AggregateMethod;
}

export type AggregateMethod = "ward" | "gravity";

export interface Options {
  /**
   * Aggregate the nodes by their `group` (`true`), or by their group at a
   * level of their `groups` (the level's name). Default `false`.
   */
  group?: boolean | string;
  /**
   * Automatic spatial aggregation: merge the places along near edges
   * (Gabriel edges of the triangulation no longer than 4 times their
   * median), by `method`, until `to` remain; places without a near neighbour stay alone
   * and do not count (a warning says so). Each group is drawn at and named
   * after its heaviest place. Not with `group`. Default none (`null`).
   */
  aggregate?: Aggregate | null;
  /** Pairs per place that design the skeleton (0: all). Default 3. Only with the `top_k` filter. */
  k?: number;
  /** The filter of the design pairs. Default `{kind: "top_k"}` with `k`. */
  filter?: Filter | null;
  /** Weight of detours against ink; larger keeps more segments. Default 4. */
  mu?: number;
  /** Largest stretch allowed to a design pair. Default none. */
  max_stretch?: number | null;
  /** Where the corridors come from. Default `"delaunay"`. */
  skeleton?: "delaunay" | "input";
  /** Which pairs are drawn: all, or only those that designed the skeleton. Default `"all"`. */
  represent?: "all" | "design";
  /** Also compute the schematic (octilinear) layout. Default `false`. */
  schematic?: boolean;
  /** Options of the schematic layout. Default: the library's. */
  schematic_options?: SchematicOptions | null;
  /** Also write the interactive page (`FlowMap.html`). Default `false`. */
  html?: boolean;
  /**
   * Also write the figures as LaTeX `tikzpicture` source (`FlowMap.tikz`,
   * `FlowMap.schematicTikz`): the same figure as the SVG, every style
   * honoured; what could not be drawn as asked is a `% Note:` line of the
   * source. Default `false`.
   */
  tikz?: boolean;
  /**
   * Also write the figures as GeoJSON (`FlowMap.geojson`,
   * `FlowMap.schematicGeojson`): each paint operation of the figure, in
   * paint order (`properties.order`), with its style and what it carries;
   * `places[].uses` tells which segments and categories the flows of each
   * place use. Coordinates are the input's (`crs_name`), not longitude and
   * latitude unless the input is: reproject before using it as RFC 7946.
   * Default `false`.
   */
  geojson?: boolean;
  /**
   * "auto": one line per category when the flows have a `category` (the
   * lines mode); "off": categories ignored. Default "auto".
   */
  lines?: "auto" | "off";
  /**
   * Largest number of categories, "other" included (1..64): the smallest
   * ones beyond it are merged into "other". Default 8.
   */
  max_categories?: number;
  style?: Style;
}

// ---------------------------------------------------------------------------
// Output (Rust: model::FlowSpec and its parts). Experimental contract.
// ---------------------------------------------------------------------------

/** `model::Accounting`: `total = routed + internal + filtered + unroutable`. */
export interface Accounting {
  total: number;
  routed: number;
  internal: number;
  filtered: number;
  unroutable: number;
  pairs: number;
  pairs_routed: number;
}

/** `model::Metrics`. */
export interface Metrics {
  input_nodes: number;
  places: number;
  segments: number;
  drawn_length: number;
  stretch_mean: number;
  stretch_max: number;
  place_coverage_min: number;
  place_coverage_median: number;
  classes_used: number;
  /** Crossings between lines at the nodes; only in the lines mode. */
  line_crossings?: number;
  /** Nodes of kind `"junction"`; absent when there is none. */
  junctions?: number;
}

/** The weights of the schematic layout's cost. */
export interface SchematicWeights {
  length: number;
  bend: number;
  bend_flow: number;
  kink: number;
  turn: number;
  straight: number;
  angle: number;
  sector: number;
  displacement: number;
  clearance: number;
  crowding: number;
  parallel: number;
}

/** What the grid layout recorded (`schematic_options.pin` false). */
export interface SchematicParams {
  method: string;
  grid: [number, number];
  step: number;
  cost: number;
  spread: number;
  bridge_cap: number;
  spacing: number;
  steps_per_spacing: number;
  hub_room: number;
  cells_per_node: number;
  sector_slack: number;
  radius: number;
  starts: number;
  /** Whether chains of degree-2 nodes were routed as one segment. */
  contract_chains: boolean;
  /** Chains with inner nodes in the layout kept. */
  chains: number;
  weights: SchematicWeights;
}

/** What the pinned layout recorded (`schematic_options.pin`). */
export interface PinnedSchematicParams {
  /** "pinned octilinear segments" or "pinned orthogonal segments". */
  method: string;
  pin: true;
  orthogonal: boolean;
  /** A segment this close to an axis or a diagonal (ratio) stays straight. */
  straight_tolerance: number;
  /** Segments that leave a node in a direction another one already uses. */
  shared_ports: number;
  /** Crossings between segments. */
  crossings: number;
  /** Segments that pass close to a node that is not theirs. */
  close_paths: number;
}

/** The options the drawing was computed with. */
export interface Params {
  /** The level name when the options gave one. */
  group: boolean | string;
  /** Absent when the options gave a `filter`. */
  k?: number;
  /** The option `aggregate`, `keep` sorted; only when it merged places. */
  aggregate?: Aggregate;
  /** The filter, with its resolved `k` for `top_k`; only when the options gave one. */
  filter?: Filter;
  mu: number;
  max_stretch: number | null;
  skeleton: "delaunay" | "input";
  represent: "all" | "design";
  /** Only in the lines mode. */
  lines?: "auto" | "off";
  /** Only in the lines mode. */
  max_categories?: number;
  /**
   * What the schematic layout recorded (only in `schematicSpec`): the
   * pinned layout's when `"pin" in schematic`, else the grid layout's.
   */
  schematic?: SchematicParams | PinnedSchematicParams;
}

/** `model::Meta`. */
export interface Meta {
  params: Params;
  accounting: Accounting;
  metrics: Metrics;
  warnings: string[];
  /** Only when the option `aggregate` merged places. */
  aggregation?: Aggregation;
}

/** `model::Aggregation`: the provenance of an automatic aggregation. */
export interface Aggregation {
  /**
   * For every place that stands for more than one input node, by place id
   * (the id of its representative): the ids of those nodes, sorted.
   */
  members: Record<string, string[]>;
}

/** `model::SpecNode`. */
export interface SpecNode {
  id: string;
  /**
   * `"junction"`: a node of the user's skeleton (`skeleton: "input"`) where
   * no flow starts or ends; corridors only meet there. Otherwise `"place"`.
   */
  kind: "place" | "junction";
  /** True position. */
  geo: Point;
  /** Drawn position (equal to `geo` in the geographic drawing). */
  pos: Point;
  /** Routed volume that starts or ends here. */
  size: number;
  internal: number;
  residual_out: number;
  residual_in: number;
  label: string;
  members: number;
}

/** `model::SpecSegment`. */
export interface SpecSegment {
  id: number;
  /** Indices into `FlowSpec.nodes`. */
  a: number;
  b: number;
  /** Centre line from `a` to `b`, at least two points. */
  path: Point[];
  flow_ab: number;
  flow_ba: number;
  /** Width class, 0 the thinnest; index into `legend.width_classes`. */
  class: number;
  /**
   * Lines mode only: the categories on the segment, **from left to right for
   * a traveller going from `a` to `b`** (coordinates y up). Their flows add
   * up exactly to `flow_ab` and `flow_ba`.
   */
  lines?: SpecLine[];
}

/** `model::SpecLine`: one category on one segment. */
export interface SpecLine {
  /** Index into `legend.categories`. */
  category: number;
  flow_ab: number;
  flow_ba: number;
  /**
   * Segments (indices into `FlowSpec.segments`) into which this line
   * continues at node `a` / node `b`: the lanes to join across the node.
   * Absent where the line ends.
   */
  next_a?: number[];
  next_b?: number[];
  /**
   * The volume of this line (both directions) whose pairs start or end at
   * node `a` / node `b`: the line stops there for that much, whether or not
   * it also continues. Absent where everything goes through.
   */
  ends_a?: number;
  ends_b?: number;
}

/** `model::LegendCategory`. */
export interface LegendCategory {
  /** The input's category; `""` for flows without one and merged categories. */
  id: string;
  /** The id, or `"other"` for `""`. */
  label: string;
  /** Routed volume of the category (each pair counted once). */
  total: number;
}

/** `model::WidthClass`. */
export interface WidthClass {
  class: number;
  min: number;
  max: number;
}

/** `model::Legend`. */
export interface Legend {
  width_classes: WidthClass[];
  /** Lines mode only: the categories, in the order of their index. */
  categories?: LegendCategory[];
}

/** `model::FlowSpec`: everything a renderer needs. */
export interface FlowSpec {
  version: string;
  crs: string | null;
  units: string | null;
  meta: Meta;
  nodes: SpecNode[];
  segments: SpecSegment[];
  legend: Legend;
  boundary: Point[][];
}

/** What `flowmap` returns. */
export interface FlowMap {
  /** The geographic drawing. */
  spec: FlowSpec;
  /** The corridor figure. */
  svg: string;
  /** The schematic drawing; `null` when not asked for or not found. */
  schematicSpec: FlowSpec | null;
  schematicSvg: string | null;
  /** Why there is no schematic drawing, when it was asked for. */
  schematicError: string | null;
  /** The corridor figure as a LaTeX `tikzpicture`; `null` unless `options.tikz`. */
  tikz: string | null;
  /** The schematic figure as a `tikzpicture`; `null` unless `options.tikz` and a layout. */
  schematicTikz: string | null;
  /**
   * The corridor figure as a GeoJSON `FeatureCollection` (JSON text), in the
   * input's coordinates (not longitude and latitude unless the input is);
   * `null` unless `options.geojson`.
   */
  geojson: string | null;
  /**
   * The schematic figure as a GeoJSON `FeatureCollection` (JSON text), in the
   * layout's coordinates; `null` unless `options.geojson` and a layout.
   */
  schematicGeojson: string | null;
  /** The self-contained interactive page (HTML); `null` unless `options.html`. */
  html: string | null;
}

// ---------------------------------------------------------------------------
// Functions
// ---------------------------------------------------------------------------

/**
 * Load the WebAssembly module. Needed once in browsers and bundlers before
 * the first call; in Node the module is loaded on import and this resolves
 * at once. Idempotent.
 */
export function init(source?: RequestInfo | URL | Response | BufferSource | WebAssembly.Module): Promise<void>;

/**
 * Simplify and draw a flow map. Throws an `Error` with the library's
 * message when the input or the options are refused.
 */
export function flowmap(input: Input, options?: Options): FlowMap;

/**
 * The raw entry point: input and options as JSON text; returns
 * `{spec, svg, schematic_spec, schematic_svg, schematic_error}` as JSON text
 * (plus `tikz` and `schematic_tikz` only with `options.tikz`, `geojson` and
 * `schematic_geojson` only with `options.geojson`, and `html`
 * only with `options.html`), byte for
 * byte what the native library returns.
 */
export function flowmapJson(inputJson: string, optionsJson?: string): string;

/** The version of the package. */
export function version(): string;
