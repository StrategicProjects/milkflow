import { writeFileSync } from "node:fs";
import { init, flowmap } from "milkflow";

await init();
const { svg, spec } = flowmap(
  {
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
  },
  { k: 2 },
);
writeFileSync("mapa.svg", svg);
console.log(spec.meta.accounting);
