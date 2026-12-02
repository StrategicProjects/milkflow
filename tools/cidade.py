#!/usr/bin/env python3
"""Synthetic city for the gallery: about forty invented places, flows from a
gravity model, a city boundary and a coastline. Deterministic (its own LCG,
no `random`), standard library only.

Usage: python3 tools/cidade.py [OUT.json]   (default exemplos/cidade.json)
"""

import json
import math
import sys

# Linear congruential generator (Knuth's MMIX constants): same numbers on
# every platform and Python version.
_state = 20261201


def rnd():
    global _state
    _state = (_state * 6364136223846793005 + 1442695040888963407) % (1 << 64)
    return (_state >> 11) / float(1 << 53)


# Invented names: centre, inner ring, outer ring, satellite towns.
CENTRO = "Centro Velho"
ANEL1 = ["Porto Novo", "Alto da Sé", "Campina", "Boa Esperança", "Várzea Fria", "Jardim Botânico"]
ANEL2 = [
    "Areal", "Cajueiro", "Mangueira", "Vila Rica", "Pedra Branca", "Lagoa Seca",
    "Santa Luzia", "Bela Vista", "Morro Azul", "Ribeira", "Engenho Velho", "Coqueiral",
]
EIXOS = [
    ("norte", 97, ["Cruzeiro", "Tabuleiro", "Serra do Norte", "Vila do Norte"]),
    ("noroeste", 145, ["Capibaribe", "Ponte Alta", "Arraial"]),
    ("oeste", 190, ["Matadouro", "Engenho Novo", "Campo Grande", "Usina Santa Rita"]),
    ("sudoeste", 235, ["Sítio Novo", "Jaguaré", "Moenda"]),
    ("sul", 268, ["Imbiribeira", "Muribeca", "Cabo Fundo", "Porto Sul"]),
]
SATELITES = [("Nova Aurora", 125, 26000), ("Pau Ferro", 212, 24000), ("Bom Jardim", 252, 24000)]


def polar(r, deg):
    a = math.radians(deg)
    return r * math.cos(a), r * math.sin(a)


def build():
    # Projected metres around an arbitrary origin; the coast is to the east.
    ox, oy = 280000.0, 9110000.0
    places = []

    def add(name, x, y, pop):
        places.append({"id": f"c{len(places):02d}", "label": name, "x": round(ox + x), "y": round(oy + y), "pop": pop})

    add(CENTRO, 0, 0, 180000)
    for i, n in enumerate(ANEL1):
        x, y = polar(2600 + 500 * rnd(), 90 + 36 * i + 10 * (rnd() - 0.5))
        add(n, x, y, 60000 + int(40000 * rnd()))
    for i, n in enumerate(ANEL2):
        x, y = polar(6000 + 1500 * rnd(), 82 + 17 * i + 8 * (rnd() - 0.5))
        add(n, x, y, 25000 + int(30000 * rnd()))
    for _, deg, names in EIXOS:
        for k, n in enumerate(names):
            x, y = polar(9500 + 3600 * k + 600 * rnd(), deg + 10 * (rnd() - 0.5))
            add(n, x, y, int(40000 / (1 + 0.6 * k) * (0.6 + 0.8 * rnd())))
    for n, deg, r in SATELITES:
        x, y = polar(r, deg)
        add(n, x, y, 30000 + int(20000 * rnd()))

    # Flows: gravity model, commuting towards the centre and the inner ring
    # (jobs), with three modes by distance.
    jobs = {p["id"]: p["pop"] * (6.0 if i == 0 else 1.6 if i <= len(ANEL1) else 0.7) for i, p in enumerate(places)}
    flows = []
    for o in places:
        for d in places:
            if o is d:
                internal = round(o["pop"] * 0.012)
                flows.append({"origin": o["id"], "destination": d["id"], "value": internal, "category": "a pé"})
                continue
            dist = math.hypot(o["x"] - d["x"], o["y"] - d["y"]) / 1000.0
            v = 0.0025 * o["pop"] * jobs[d["id"]] / (1.0 + dist) ** 2.2 / 1000.0
            v *= 0.7 + 0.6 * rnd()
            if v < 15:
                continue
            mode = "metrô" if dist > 9 and rnd() < 0.5 else "ônibus" if rnd() < 0.65 else "carro"
            flows.append({"origin": o["id"], "destination": d["id"], "value": round(v), "category": mode})

    # City limits (closed) and a coastline to the east (open).
    def shore(y):
        return 4200 + 1100 * math.sin(y / 5000.0) + 0.06 * abs(y)

    limit = []
    for k in range(0, 27):
        deg = 82 + 7.5 * k
        r = 27500 + 2500 * math.sin(math.radians(3 * deg)) + 1200 * rnd()
        x, y = polar(r, deg)
        if x < shore(y):
            limit.append([round(ox + x), round(oy + y)])
    ys = [p[1] - oy for p in limit]
    lo, hi = min(ys), max(ys)
    coast = [[round(ox + shore(y)), round(oy + y)] for y in (lo + (hi - lo) * k / 30.0 for k in range(31))]
    limit = [coast[-1]] + limit + coast[:-1]
    limit.append(limit[0])

    nodes = [{"id": p["id"], "x": p["x"], "y": p["y"], "label": p["label"], "weight": p["pop"]} for p in places]
    return {
        "crs": "EPSG:31985",
        "units": "m",
        "additive": True,
        "nodes": nodes,
        "flows": flows,
        "boundary": [limit],
    }


if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "exemplos/cidade.json"
    data = build()
    with open(out, "w", encoding="utf-8") as f:
        json.dump(data, f, ensure_ascii=False, indent=1)
        f.write("\n")
    print(f"{out}: {len(data['nodes'])} lugares, {len(data['flows'])} fluxos")
