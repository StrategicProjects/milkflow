#!/usr/bin/env python3
"""One line per regional network, for the REGIC example.

    tools/regic_redes.py site/data/regic_pe.json site/data/regic_pe_redes.json

The input carries the hierarchy as `skeleton`: pairs [municipality, its
immediate centre]. Each flow takes as `category` the network of its origin:
the centre directly below Recife on the way up the hierarchy, when that
centre heads one of the larger networks (MAIN); "Recife" for the places
tied to Recife directly or through a small centre; and "Centros de outros
estados" for those whose hierarchy ends outside Pernambuco.
"""
import json
import sys

MAIN = {
    "Caruaru", "Garanhuns", "Serra Talhada", "Arcoverde", "Petrolina",
    "Limoeiro", "Salgueiro", "Palmares", "Vitória de Santo Antão",
}


def main(src, dst):
    with open(src, encoding="utf-8") as f:
        data = json.load(f)
    parent = dict(data["skeleton"])
    label = {n["id"]: n.get("label", n["id"]) for n in data["nodes"]}
    recife = next(n["id"] for n in data["nodes"] if n.get("label") == "Recife")

    def network(place):
        chain = [place]
        while chain[-1] in parent and parent[chain[-1]] not in chain:
            chain.append(parent[chain[-1]])
        if chain[-1] != recife:
            return "Centros de outros estados"
        if len(chain) == 1:
            return "Recife"
        centre = label[chain[-2]]
        return centre if centre in MAIN else "Recife"

    for flow in data["flows"]:
        flow["category"] = network(flow["origin"])
    with open(dst, "w", encoding="utf-8") as f:
        json.dump(data, f, ensure_ascii=False)


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    main(sys.argv[1], sys.argv[2])
