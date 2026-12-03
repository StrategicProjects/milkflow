"""Tests of the Python binding.

The reproducibility tests feed the cases of crates/milk/tests/bindings/
(input and options, as text) to ``flowmap_json`` and require the very bytes
the native library wrote in NAME.out.json; the same cases through
``flowmap`` must give the same spec and SVG.
"""

from __future__ import annotations

import json
import pathlib
import threading
import time

import pytest

import milkflow

CASES_DIR = pathlib.Path(__file__).resolve().parents[2] / "milk" / "tests" / "bindings"
CASES = sorted(p.name[: -len(".input.json")] for p in CASES_DIR.glob("*.input.json"))


def read(name: str) -> str:
    return (CASES_DIR / name).read_text(encoding="utf-8")


TRIANGLE = json.loads(read("triangulo.input.json"))


def triangle(**kw):
    return milkflow.flowmap(TRIANGLE["nodes"], TRIANGLE["flows"], **kw)


def test_there_are_cases():
    assert len(CASES) >= 5


def test_version():
    assert milkflow.__version__ == "0.1.0"


def test_happy_path_with_dicts():
    r = triangle()
    assert isinstance(r, milkflow.Result)
    assert r.svg.lstrip().startswith(("<svg", "<?xml")) and r.svg.rstrip().endswith("</svg>")
    acc = r.spec["meta"]["accounting"]
    assert acc["total"] == 120 + 80 + 15 + 40 + 7.5 + 9
    assert abs(acc["total"] - (acc["routed"] + acc["internal"] + acc["filtered"] + acc["unroutable"])) < 1e-9
    assert len(r.spec["nodes"]) == 4
    assert r.schematic_spec is None and r.schematic_svg is None and r.schematic_error is None
    assert "4 places" in repr(r)


def test_options_are_passed_and_recorded():
    r = triangle(k=1, mu=0.5, represent="design", style={"title": "Um título & <outro>", "accent": "#123456"})
    params = r.spec["meta"]["params"]
    assert (params["k"], params["mu"], params["represent"]) == (1, 0.5, "design")
    assert "Um título &amp; &lt;outro&gt;" in r.svg and "#123456" in r.svg
    assert r.svg != triangle().svg


def test_schematic():
    case = json.loads(read("esquematico.input.json"))
    r = milkflow.flowmap(case["nodes"], case["flows"], schematic=True, k=0)
    assert (r.schematic_svg is None) != (r.schematic_error is None)
    assert r.tikz is None and r.schematic_tikz is None
    assert r.geojson is None and r.schematic_geojson is None


def test_geojson():
    case = json.loads(read("esquematico.input.json"))
    plain = milkflow.flowmap(case["nodes"], case["flows"], k=0)
    assert plain.geojson is None and plain.schematic_geojson is None
    assert "geojson" not in json.loads(milkflow.flowmap_json(json.dumps(case), "{}"))
    r = milkflow.flowmap(case["nodes"], case["flows"], schematic=True, k=0, geojson=True)
    assert r.svg == milkflow.flowmap(case["nodes"], case["flows"], schematic=True, k=0).svg
    assert (r.schematic_geojson is None) == (r.schematic_svg is None)
    for text in (r.geojson, r.schematic_geojson):
        if text is None:
            continue
        g = json.loads(text)
        assert g["type"] == "FeatureCollection" and g["milkflow_scene"] == 1
        assert g["features"] and [f["properties"]["order"] for f in g["features"]] == list(range(len(g["features"])))
    raw = json.loads(milkflow.flowmap_json(json.dumps({"nodes": case["nodes"], "flows": case["flows"]}), '{"geojson": true, "k": 0}'))
    assert raw["geojson"] == r.geojson
    assert r.schematic_spec is not None and r.schematic_spec["meta"]["params"]["schematic"]["method"]


def test_every_argument():
    case = json.loads(read("grupos.input.json"))
    skeleton = [("r1", "o1"), ("r1", "j"), ("r1", "c"), ("o1", "p"), ("c", "p")]
    r = milkflow.flowmap(
        case["nodes"], case["flows"], skeleton=skeleton, boundary=case["boundary"], crs="EPSG:31985", units="km",
        additive=True, group=True, k=2, mu=3.0, max_stretch=4.0, skeleton_source="input", represent="design",
        schematic=True, tikz=True, style={"title": "Tudo", "frame_on_boundary": True},
    )
    assert r.tikz is not None and "\\begin{tikzpicture}" in r.tikz
    assert r.spec["crs"] == "EPSG:31985" and r.spec["units"] == "km"
    assert r.spec["meta"]["params"]["skeleton"] == "input" and r.spec["meta"]["params"]["max_stretch"] == 4.0
    assert r.spec["boundary"] == case["boundary"]
    assert "Tudo" in r.svg


def test_pandas_data_frames():
    pd = pytest.importorskip("pandas")
    nodes = pd.DataFrame(TRIANGLE["nodes"])
    flows = pd.DataFrame(TRIANGLE["flows"])
    r = milkflow.flowmap(nodes, flows)
    assert r.svg == triangle().svg
    assert r.spec == triangle().spec


def test_pandas_with_missing_optional_values_and_integer_ids():
    pd = pytest.importorskip("pandas")
    nodes = pd.DataFrame({"id": [1, 2, 3], "x": [0.0, 10.0, 5.0], "y": [0, 0, 8], "label": ["A", None, "C"],
                          "weight": [1.0, float("nan"), 2.0], "extra": ["ignored"] * 3})
    flows = pd.DataFrame({"origin": [1, 2], "destination": [2, 3], "value": [5, 3]})
    r = milkflow.flowmap(nodes, flows)
    assert [n["id"] for n in r.spec["nodes"]] == ["1", "2", "3"]
    assert [n["label"] for n in r.spec["nodes"]] == ["A", "2", "C"]


def test_column_names():
    nodes = [{"code": n["id"], "lon": n["x"], "lat": n["y"], "name": n["label"]} for n in TRIANGLE["nodes"]]
    flows = [{"from": f["origin"], "to": f["destination"], "trips": f["value"]} for f in TRIANGLE["flows"]]
    r = milkflow.flowmap(nodes, flows, id="code", x="lon", y="lat", label="name", origin="from", destination="to", value="trips")
    assert r.svg == triangle().svg
    pd = pytest.importorskip("pandas")
    r2 = milkflow.flowmap(pd.DataFrame(nodes), pd.DataFrame(flows), id="code", x="lon", y="lat", label="name",
                          origin="from", destination="to", value="trips")
    assert r2.svg == r.svg


class FakePolars:
    """Duck-typed polars DataFrame: ``to_dicts()``, and a ``to_dict`` that
    would be wrong to call."""

    def __init__(self, rows):
        self.rows = rows

    def to_dicts(self):
        return list(self.rows)

    def to_dict(self, *a, **kw):  # pragma: no cover
        raise AssertionError("to_dicts must be preferred")


def test_polars_like_objects():
    r = milkflow.flowmap(FakePolars(TRIANGLE["nodes"]), FakePolars(TRIANGLE["flows"]))
    assert r.svg == triangle().svg


@pytest.mark.parametrize(
    "kwargs, message",
    [
        ({"mu": -1}, "option `mu` must be finite and not negative"),
        ({"max_stretch": 0}, "option `max_stretch` must be finite and positive"),
        ({"skeleton_source": "voronoi"}, "unknown variant `voronoi`"),
        ({"style": {"colour": "red"}}, "unknown field `colour`"),
        ({"skeleton_source": "input"}, "the input has no skeleton"),
        ({"mu": float("nan")}, "options: "),
        ({"filter": "nope"}, "unknown variant `nope`"),
        ({"filter": {"kind": "share", "share": 2}}, "`share` must be between 0 and 1"),
        ({"filter": "dominant", "k": 5}, "only applies to the filter `top_k`"),
        ({"schematic_options": {"sector_slack": 9}}, "sector_slack"),
        ({"schematic_options": {"max_side": 9}}, "unknown field `max_side`"),
    ],
)
def test_library_errors_are_value_errors(kwargs, message):
    with pytest.raises(ValueError, match=None) as e:
        triangle(**kwargs)
    assert message in str(e.value)


def test_input_errors():
    with pytest.raises(ValueError, match="zz"):
        milkflow.flowmap(TRIANGLE["nodes"], [{"origin": "a", "destination": "zz", "value": 1}])
    with pytest.raises(ValueError, match=r"missing column 'value'"):
        milkflow.flowmap(TRIANGLE["nodes"], [{"origin": "a", "destination": "b"}])
    with pytest.raises(ValueError, match="not a finite number"):
        milkflow.flowmap([{"id": "a", "x": float("inf"), "y": 0}], [])
    with pytest.raises(TypeError, match="expected a number"):
        milkflow.flowmap([{"id": "a", "x": "1", "y": 0}], [])
    with pytest.raises(TypeError):
        milkflow.flowmap("nodes", [])
    with pytest.raises(ValueError, match="^input: "):
        milkflow.flowmap_json("{", "")
    with pytest.raises(TypeError):
        milkflow.flowmap_json({}, "")  # type: ignore[arg-type]


def test_deterministic():
    case_in, case_opt = json.loads(read("aleatorio.input.json")), json.loads(read("aleatorio.options.json"))
    a = milkflow.flowmap(case_in["nodes"], case_in["flows"], k=case_opt["k"], mu=case_opt["mu"], schematic=True)
    b = milkflow.flowmap(case_in["nodes"], case_in["flows"], k=case_opt["k"], mu=case_opt["mu"], schematic=True)
    assert a.svg == b.svg and a.spec == b.spec and a.schematic_svg == b.schematic_svg
    t = (read("grupos.input.json"), read("grupos.options.json"))
    assert milkflow.flowmap_json(*t) == milkflow.flowmap_json(*t)


@pytest.mark.parametrize("name", CASES)
def test_native_python_byte_for_byte(name):
    native = read(f"{name}.out.json")
    got = milkflow.flowmap_json(read(f"{name}.input.json"), read(f"{name}.options.json"))
    if got != native:
        i = next((i for i, (p, q) in enumerate(zip(got, native)) if p != q), min(len(got), len(native)))
        pytest.fail(f"{name}: differs at character {i}: native …{native[i-40:i+40]}… python …{got[i-40:i+40]}…")
    # The same spec and SVG through the idiomatic API.
    ref = json.loads(native)
    inp, opt = json.loads(read(f"{name}.input.json")), json.loads(read(f"{name}.options.json"))
    kwargs = {k: v for k, v in opt.items() if k != "skeleton"}
    if "skeleton" in opt:
        kwargs["skeleton_source"] = opt["skeleton"]
    for k in ("skeleton", "boundary", "crs", "units", "additive"):
        if k in inp:
            kwargs[k] = inp[k]
    r = milkflow.flowmap(inp["nodes"], inp["flows"], **kwargs)
    assert r.svg == ref["svg"]
    assert r.spec == ref["spec"]
    assert r.schematic_svg == ref["schematic_svg"]
    assert r.schematic_spec == ref["schematic_spec"]
    assert r.schematic_error == ref["schematic_error"]


def test_filters():
    plain = triangle()
    assert "filter" not in plain.spec["meta"]["params"] and plain.html is None
    assert triangle(filter="top_k").svg == plain.svg
    assert triangle(filter={"kind": "top_k", "k": 3}).svg == plain.svg
    for f in ["dominant", {"kind": "disparity", "alpha": 0.5}, {"kind": "largest", "n": 2},
              {"kind": "share", "share": 0.8}, {"kind": "threshold", "min": 10}]:
        r = triangle(filter=f, represent="design")
        kind = f if isinstance(f, str) else f["kind"]
        assert r.spec["meta"]["params"]["filter"]["kind"] == kind
        a = r.spec["meta"]["accounting"]
        assert abs(a["total"] - (a["routed"] + a["internal"] + a["filtered"] + a["unroutable"])) < 1e-9


def test_schematic_options_and_page():
    case = json.loads(read("esquematico.input.json"))
    r = milkflow.flowmap(case["nodes"], case["flows"], schematic=True, k=0, html=True,
                         schematic_options={"sector_slack": 2, "spacing": 0.3, "w_bend": 5})
    assert r.html is not None and r.html.startswith("<!DOCTYPE html>")
    if r.schematic_spec is not None:
        rec = r.schematic_spec["meta"]["params"]["schematic"]
        assert rec["sector_slack"] == 2 and rec["weights"]["bend"] == 5
    # The notebook view stays the SVG.
    assert r._repr_html_() == f'<div class="milkflow">{r.svg}</div>'
    assert "html" not in json.loads(milkflow.flowmap_json(json.dumps({"nodes": case["nodes"], "flows": case["flows"]})))


def test_repr_svg_and_html():
    r = triangle()
    assert r._repr_svg_() == r.svg
    html = r._repr_html_()
    assert html.startswith('<div class="milkflow">') and r.svg in html


def test_save(tmp_path):
    r = milkflow.flowmap(**{"nodes": json.loads(read("esquematico.input.json"))["nodes"],
                            "flows": json.loads(read("esquematico.input.json"))["flows"]}, schematic=True, k=0)
    r.save(tmp_path / "a.svg")
    assert (tmp_path / "a.svg").read_text(encoding="utf-8") == r.svg
    r.save(str(tmp_path / "a.json"))
    assert json.loads((tmp_path / "a.json").read_text(encoding="utf-8")) == r.spec
    if r.schematic_svg is not None:
        r.save(tmp_path / "b.svg", schematic=True)
        assert (tmp_path / "b.svg").read_text(encoding="utf-8") == r.schematic_svg
    with pytest.raises(ValueError, match="use .svg or .json"):
        r.save(tmp_path / "a.png")
    with pytest.raises(ValueError, match="no schematic drawing"):
        triangle().save(tmp_path / "c.svg", schematic=True)


def test_releases_the_gil():
    """While one thread computes, the other keeps running Python code. With
    the GIL held for the whole computation the main thread would stall for
    about as long as the computation takes."""
    t = (read("aleatorio.input.json"), read("aleatorio.options.json"))
    want = read("aleatorio.out.json")
    results = []
    started = threading.Event()

    def work():
        started.set()
        results.append(milkflow.flowmap_json(*t))

    worker = threading.Thread(target=work)
    t0 = time.perf_counter()
    worker.start()
    started.wait()  # stalls too, when the worker keeps the GIL
    last, gap = t0, 0.0
    while worker.is_alive():
        now = time.perf_counter()
        gap, last = max(gap, now - last), now
    worker.join()
    elapsed = time.perf_counter() - t0
    assert results == [want]
    assert elapsed > 0.05, "the case is too quick to tell"
    assert gap < elapsed / 3, f"the main thread stalled {gap:.3f} s of {elapsed:.3f} s"


# ---------------------------------------------------------------------------
# Group levels: one table of nodes, one figure per level
# ---------------------------------------------------------------------------

LEVEL_NODES = [
    {"id": "z1", "x": 0.0, "y": 0.0, "groups": {"municipio": "m1", "regiao": "r"}},
    {"id": "z2", "x": 2.0, "y": 1.0, "groups": {"municipio": "m1", "regiao": "r"}},
    {"id": "z3", "x": 10.0, "y": 0.0, "groups": {"municipio": "m2", "regiao": "r"}},
    {"id": "z4", "x": 12.0, "y": 2.0, "groups": {"municipio": "m2", "regiao": "r"}},
]
LEVEL_FLOWS = [
    {"origin": "z1", "destination": "z2", "value": 4},
    {"origin": "z1", "destination": "z3", "value": 3},
    {"origin": "z4", "destination": "z2", "value": 2},
    {"origin": "z3", "destination": "z4", "value": 1},
]


def test_group_levels_close_the_accounting_and_nest():
    internal = []
    for level in [False, "municipio", "regiao"]:
        r = milkflow.flowmap(LEVEL_NODES, LEVEL_FLOWS, group=level)
        a = r.spec["meta"]["accounting"]
        assert a["total"] == a["routed"] + a["internal"] + a["filtered"] + a["unroutable"] == 10
        assert r.spec["meta"]["params"]["group"] == level
        internal.append(a["internal"])
    assert internal == [0, 5, 10]
    with pytest.raises(ValueError, match="level `estado`"):
        milkflow.flowmap(LEVEL_NODES, LEVEL_FLOWS, group="estado")


def test_group_level_from_a_column():
    # A plain column named like the level, as from a data frame.
    rows = [{"id": n["id"], "x": n["x"], "y": n["y"], "municipio": n["groups"]["municipio"]} for n in LEVEL_NODES]
    r = milkflow.flowmap(rows, LEVEL_FLOWS, group="municipio")
    assert sorted(n["id"] for n in r.spec["nodes"]) == ["m1", "m2"]
    pd = pytest.importorskip("pandas")
    r2 = milkflow.flowmap(pd.DataFrame(rows), pd.DataFrame(LEVEL_FLOWS), group="municipio")
    assert r2.svg == r.svg


def test_aggregate_merges_by_proximity_and_keeps_the_volume():
    plain = milkflow.flowmap(LEVEL_NODES, LEVEL_FLOWS)
    r = milkflow.flowmap(LEVEL_NODES, LEVEL_FLOWS, aggregate=2)
    a = r.spec["meta"]["accounting"]
    assert a["total"] == plain.spec["meta"]["accounting"]["total"] == 10
    assert a["total"] == a["routed"] + a["internal"] + a["filtered"] + a["unroutable"]
    # Masses z1 7, z2 6, z3 4, z4 3. Ward: z3–z4 is the cheapest pair
    # (4·3/7·8 ≈ 13.7 against 7·6/13·5 ≈ 16.2 for z1–z2), then z1–z2; each
    # group is named after its heaviest member.
    assert sorted(n["id"] for n in r.spec["nodes"]) == ["z1", "z3"]
    assert r.spec["meta"]["aggregation"]["members"] == {"z1": ["z1", "z2"], "z3": ["z3", "z4"]}
    assert r.spec["meta"]["params"]["aggregate"] == {"to": 2, "method": "ward"}
    # The other step gives the same groups here, and records itself.
    g = milkflow.flowmap(LEVEL_NODES, LEVEL_FLOWS, aggregate={"to": 2, "method": "gravity"})
    assert g.spec["meta"]["aggregation"] == r.spec["meta"]["aggregation"]
    assert g.spec["meta"]["params"]["aggregate"]["method"] == "gravity"
    with pytest.raises(ValueError, match="nearest"):
        milkflow.flowmap(LEVEL_NODES, LEVEL_FLOWS, aggregate={"to": 2, "method": "nearest"})
    kept = milkflow.flowmap(LEVEL_NODES, LEVEL_FLOWS, aggregate={"to": 2, "keep": ["z4"]})
    assert "z4" in [n["id"] for n in kept.spec["nodes"]]
    # Nothing to merge: the very output of the run without the option.
    assert milkflow.flowmap(LEVEL_NODES, LEVEL_FLOWS, aggregate=4).svg == plain.svg
    assert "aggregation" not in milkflow.flowmap(LEVEL_NODES, LEVEL_FLOWS, aggregate=4).spec["meta"]
    with pytest.raises(ValueError, match="cannot be combined"):
        milkflow.flowmap(LEVEL_NODES, LEVEL_FLOWS, aggregate=2, group="municipio")
    with pytest.raises(ValueError, match="unknown node `zz`"):
        milkflow.flowmap(LEVEL_NODES, LEVEL_FLOWS, aggregate={"to": 2, "keep": ["zz"]})


def test_reproducibility_matrix():
    """The native checksums (crates/milk/tests/reproducibility.rs) hold here."""
    import hashlib

    sha = lambda text: hashlib.sha256(text.encode("utf-8")).hexdigest()  # noqa: E731

    def between(s: str, start: str, end: str) -> str:
        i = s.index(start) + len(start)
        return s[i : s.index(end, i)]

    lines = []
    for name in CASES:
        out = milkflow.flowmap_json(read(f"{name}.input.json"), read(f"{name}.options.json"))
        v = json.loads(out)
        lines.append(f"{sha(out)}  {name}.out")
        spec = between(out, '{"spec":', ',"svg":')
        schematic_spec = between(out, ',"schematic_spec":', ',"schematic_svg":')
        lines.append(f"{sha(spec)}  {name}.spec")
        lines.append(f"{sha(v['svg'])}  {name}.svg")
        lines.append(f"{sha(schematic_spec)}  {name}.schematic_spec")
        if isinstance(v.get("schematic_svg"), str):
            lines.append(f"{sha(v['schematic_svg'])}  {name}.schematic_svg")
    want = [l.strip() for l in read("checksums.sha256").splitlines() if l.strip()]
    assert lines == want
