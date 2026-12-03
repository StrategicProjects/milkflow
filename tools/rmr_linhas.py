#!/usr/bin/env python3
"""One line per part of the Recife metropolitan region where the journey
starts, for the example with parallel lines.

    tools/rmr_linhas.py site/data/rmr_municipios.json site/data/rmr_municipios_linhas.json

The source has no mode of transport: it is origin, destination and the
number of journeys. Each flow takes as `category` the part of the region
of its origin (GROUPS), so the corridors are drawn as four parallel lines.
"""
import json
import sys

GROUPS = {
    "Recife": ["Recife"],
    "Norte": [
        "Olinda", "Paulista", "Abreu e Lima", "Igarassu", "Itapissuma",
        "Ilha de Itamaracá", "Araçoiaba",
    ],
    "Oeste": ["Camaragibe", "São Lourenço da Mata", "Paudalho"],
    "Sul": [
        "Jaboatão dos Guararapes", "Cabo de Santo Agostinho", "Ipojuca",
        "Moreno",
    ],
}


def main(src, dst):
    with open(src, encoding="utf-8") as f:
        data = json.load(f)
    part = {name: group for group, names in GROUPS.items() for name in names}
    label = {n["id"]: n.get("label", n["id"]) for n in data["nodes"]}
    missing = sorted(set(label.values()) - set(part))
    if missing:
        sys.exit(f"no group for: {', '.join(missing)}")
    for flow in data["flows"]:
        flow["category"] = part[label[flow["origin"]]]
    with open(dst, "w", encoding="utf-8") as f:
        json.dump(data, f, ensure_ascii=False)


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    main(sys.argv[1], sys.argv[2])
