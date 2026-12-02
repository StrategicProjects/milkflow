// Compile-time checks of the public types (run by `tsc -p tsconfig.json`).

import { flowmap, flowmapJson, init, version } from "milkflow";
import type { FlowMap, FlowSpec, Options, SpecSegment } from "milkflow";

await init();
const result: FlowMap = flowmap(
  { nodes: [{ id: "a", x: 0, y: 0 }, { id: "b", x: 1, y: 0 }], flows: [{ origin: "a", destination: "b", value: 1 }] },
  { k: 2, style: { title: "t" } },
);
const spec: FlowSpec = result.spec;
const widest: SpecSegment | undefined = spec.segments[0];
const total: number = spec.meta.accounting.total;
const svg: string = result.svg;
const schematic: string | null = result.schematicSvg;
const raw: string = flowmapJson("{}", "");
const v: string = version();
void [widest, total, svg, schematic, raw, v];

// @ts-expect-error unknown option
const bad1: Options = { unknown: 1 };
// @ts-expect-error wrong enumeration value
const bad2: Options = { skeleton: "voronoi" };
// @ts-expect-error a node needs coordinates
flowmap({ nodes: [{ id: "a" }], flows: [] });
void [bad1, bad2];
