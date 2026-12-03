"""milkflow: simplified flow maps in the style of a metro map.

Aggregate, filter and route origin-destination flows through a few shared
corridors, and draw them as SVG; optionally, lay the corridors out on an
octilinear grid (the schematic drawing). The computation is the Rust library
``milk``; this package builds its JSON input and wraps its output.

The API is experimental (0.x): the drawing contract (``Result.spec``) may
still change.

>>> import milkflow
>>> r = milkflow.flowmap(
...     [{"id": "a", "x": 0, "y": 0}, {"id": "b", "x": 10, "y": 0}, {"id": "c", "x": 5, "y": 8}],
...     [{"origin": "a", "destination": "b", "value": 5}, {"origin": "b", "destination": "c", "value": 3}],
... )
>>> r.spec["meta"]["accounting"]["routed"]
8.0
"""

from __future__ import annotations

import json
import math
import os
from typing import Any, Dict, Iterable, List, Mapping, Optional, Sequence, Tuple, Union

from ._milkflow import __version__, run_json

__all__ = ["Result", "flowmap", "flowmap_json", "__version__"]

Records = Union[Iterable[Mapping[str, Any]], Any]
PathLike = Union[str, "os.PathLike[str]"]


def flowmap_json(input_json: str, options_json: str = "") -> str:
    """The raw entry point: input and options as JSON text.

    Returns the outputs as JSON text, ``{"spec", "svg", "schematic_spec",
    "schematic_svg", "schematic_error"}``, plus ``"tikz"`` and
    ``"schematic_tikz"`` (LaTeX ``tikzpicture`` source) only when the
    options ask for ``"tikz": true``, ``"geojson"`` and
    ``"schematic_geojson"`` (GeoJSON text) only with ``"geojson": true``,
    and ``"html"`` (the interactive page) only with ``"html": true``: byte for byte what the native
    library returns. ``options_json`` may be empty. Raises ``ValueError``
    with the library's message when the input or the options are refused.
    The GIL is released while the computation runs.
    """
    if not isinstance(input_json, str) or not isinstance(options_json, str):
        raise TypeError("flowmap_json takes two strings (JSON text)")
    return run_json(input_json, options_json)


class Result:
    """What :func:`flowmap` returns.

    Attributes
    ----------
    spec : dict
        The geographic drawing (the ``FlowSpec``): nodes, segments, legend,
        and ``meta`` with the parameters, the accounting of the volume and
        the metrics.
    svg : str
        The corridor figure.
    schematic_spec, schematic_svg : dict or None, str or None
        The schematic drawing, when asked for and found.
    schematic_error : str or None
        Why there is no schematic drawing, when it was asked for.
    tikz, schematic_tikz : str or None
        The figures as LaTeX ``tikzpicture`` source, when asked for
        (``tikz=True``); ``None`` otherwise. The same figures as the SVG;
        what could not be drawn as asked is a ``% Note:`` line.
    geojson, schematic_geojson : str or None
        The figures as GeoJSON text (a ``FeatureCollection``), when asked
        for (``geojson=True``); ``None`` otherwise. Each paint operation of
        the figure in paint order (``properties.order``), in the input's
        coordinates (not longitude and latitude unless the input is:
        reproject before using it as RFC 7946); ``places[].uses`` tells which
        segments and categories the flows of each place use.
        ``schematic_geojson`` only with a schematic layout.
    html : str or None
        The self-contained interactive page (tooltips, focus on a place,
        zoom, geographic/schematic switch), when asked for (``html=True``);
        ``None`` otherwise. ``_repr_html_`` does not use it.
    """

    __slots__ = ("spec", "svg", "schematic_spec", "schematic_svg", "schematic_error", "tikz", "schematic_tikz", "html", "geojson", "schematic_geojson")

    def __init__(
        self,
        spec: Dict[str, Any],
        svg: str,
        schematic_spec: Optional[Dict[str, Any]] = None,
        schematic_svg: Optional[str] = None,
        schematic_error: Optional[str] = None,
        tikz: Optional[str] = None,
        schematic_tikz: Optional[str] = None,
        html: Optional[str] = None,
        geojson: Optional[str] = None,
        schematic_geojson: Optional[str] = None,
    ) -> None:
        self.spec = spec
        self.svg = svg
        self.schematic_spec = schematic_spec
        self.schematic_svg = schematic_svg
        self.schematic_error = schematic_error
        self.tikz = tikz
        self.schematic_tikz = schematic_tikz
        self.html = html
        self.geojson = geojson
        self.schematic_geojson = schematic_geojson

    @classmethod
    def _from_json(cls, text: str) -> "Result":
        out = json.loads(text)
        return cls(
            out["spec"],
            out["svg"],
            out["schematic_spec"],
            out["schematic_svg"],
            out["schematic_error"],
            out.get("tikz"),
            out.get("schematic_tikz"),
            out.get("html"),
            out.get("geojson"),
            out.get("schematic_geojson"),
        )

    def save(self, path: PathLike, *, schematic: bool = False) -> None:
        """Write the figure (``.svg``) or the spec (``.json``) to ``path``.

        With ``schematic=True``, the schematic drawing instead of the
        geographic one; ``ValueError`` when there is none.
        """
        suffix = os.path.splitext(os.fspath(path))[1].lower()
        if schematic:
            if self.schematic_spec is None or self.schematic_svg is None:
                raise ValueError(f"no schematic drawing: {self.schematic_error or 'not asked for (schematic=True)'}")
            spec, svg = self.schematic_spec, self.schematic_svg
        else:
            spec, svg = self.spec, self.svg
        if suffix == ".svg":
            content = svg
        elif suffix == ".json":
            content = json.dumps(spec, ensure_ascii=False)
        else:
            raise ValueError(f"cannot save as {suffix or 'a file without extension'!r}: use .svg or .json")
        with open(path, "w", encoding="utf-8", newline="") as f:
            f.write(content)

    def _repr_svg_(self) -> str:
        return self.svg

    def _repr_html_(self) -> str:
        return f'<div class="milkflow">{self.svg}</div>'

    def __repr__(self) -> str:
        acc = self.spec["meta"]["accounting"]
        schematic = ""
        if self.schematic_svg is not None:
            schematic = ", schematic"
        elif self.schematic_error is not None:
            schematic = ", no schematic"
        return (
            f"<milkflow.Result: {len(self.spec['nodes'])} places, {len(self.spec['segments'])} segments, "
            f"{acc['routed']:g} of {acc['total']:g} routed{schematic}>"
        )


# ---------------------------------------------------------------------------
# Input building
# ---------------------------------------------------------------------------


def _records(obj: Records, what: str) -> List[Mapping[str, Any]]:
    """A list of mappings from a list of dicts or a data frame (pandas:
    ``to_dict("records")``; polars: ``to_dicts()``), without importing
    either library."""
    rows: List[Mapping[str, Any]]
    if hasattr(obj, "to_dicts"):  # polars, first: its to_dict means something else
        rows = list(obj.to_dicts())
    elif hasattr(obj, "to_dict") and not isinstance(obj, Mapping):
        rows = list(obj.to_dict("records"))
    elif isinstance(obj, (str, bytes, Mapping)):
        raise TypeError(f"`{what}` must be a list of dicts or a data frame, not {type(obj).__name__}")
    else:
        rows = list(obj)
    for i, row in enumerate(rows):
        if not isinstance(row, Mapping):
            raise TypeError(f"{what}[{i}] must be a mapping, not {type(row).__name__}")
    return rows


def _scalar(v: Any) -> Any:
    """Native Python value of a numpy scalar (``.item()``); others as they are."""
    if hasattr(v, "item") and not isinstance(v, (str, bytes)) and callable(v.item):
        try:
            return v.item()
        except (TypeError, ValueError):
            return v
    return v


def _json_default(v: Any) -> Any:
    """``json.dumps`` hook: numpy scalars in the options become numbers."""
    r = _scalar(v)
    if r is v:
        raise TypeError(f"object of type {type(v).__name__} is not JSON serializable")
    return r


def _missing(v: Any) -> bool:
    """None, NaN, pandas.NA and NaT: an empty cell of an optional column."""
    if v is None:
        return True
    if isinstance(v, float) and math.isnan(v):
        return True
    return type(v).__name__ in ("NAType", "NaTType")


def _get(row: Mapping[str, Any], col: str, where: str) -> Any:
    if col not in row:
        raise ValueError(f"{where}: missing column {col!r}")
    v = _scalar(row[col])
    if _missing(v):
        raise ValueError(f"{where}: empty value in column {col!r}")
    return v


def _number(v: Any, where: str) -> float:
    if isinstance(v, bool) or not isinstance(v, (int, float)):
        raise TypeError(f"{where}: expected a number, got {type(v).__name__}")
    x = float(v)
    if not math.isfinite(x):
        raise ValueError(f"{where}: {x} is not a finite number")
    return x


def _ident(v: Any, where: str) -> str:
    """Ids are strings; integers (codes) are accepted and written in decimal."""
    if isinstance(v, str):
        return v
    if isinstance(v, int) and not isinstance(v, bool):
        return str(v)
    raise TypeError(f"{where}: an id must be a string or an integer, got {type(v).__name__}")


def _optional(row: Mapping[str, Any], col: Optional[str]) -> Any:
    if col is None or col not in row:
        return None
    v = _scalar(row[col])
    return None if _missing(v) else v


def _nodes(
    nodes: Records,
    id: str,
    x: str,
    y: str,
    label: Optional[str],
    weight: Optional[str],
    group: Optional[str],
    groups: Optional[str] = None,
    level: Optional[str] = None,
) -> List[Dict[str, Any]]:
    """The nodes as the library reads them. ``groups`` names a column of
    mappings ``{level: group}``; with a ``level``, a node whose mapping lacks
    it takes the column named like the level."""
    out = []
    for i, row in enumerate(_records(nodes, "nodes")):
        w = f"nodes[{i}]"
        node: Dict[str, Any] = {
            "id": _ident(_get(row, id, w), f"{w}.{id}"),
            "x": _number(_get(row, x, w), f"{w}.{x}"),
            "y": _number(_get(row, y, w), f"{w}.{y}"),
        }
        v = _optional(row, label)
        if v is not None:
            node["label"] = str(v)
        v = _optional(row, weight)
        if v is not None:
            node["weight"] = _number(v, f"{w}.{weight}")
        v = _optional(row, group)
        if v is not None:
            node["group"] = _ident(v, f"{w}.{group}")
        levels: Dict[str, str] = {}
        m = row.get(groups) if groups is not None else None
        if isinstance(m, Mapping):
            for name, g in m.items():
                g = _scalar(g)
                if not _missing(g):
                    levels[str(name)] = _ident(g, f"{w}.{groups}[{name!r}]")
        elif m is not None and not _missing(_scalar(m)):
            raise TypeError(f"{w}.{groups}: expected a mapping of level to group, got {type(m).__name__}")
        if level is not None and level not in levels:
            v = _optional(row, level)
            if v is not None:
                levels[level] = _ident(v, f"{w}.{level}")
        if levels:
            node["groups"] = levels
        out.append(node)
    return out


def _flows(flows: Records, origin: str, destination: str, value: str, category: Optional[str]) -> List[Dict[str, Any]]:
    out = []
    for i, row in enumerate(_records(flows, "flows")):
        w = f"flows[{i}]"
        flow: Dict[str, Any] = {
            "origin": _ident(_get(row, origin, w), f"{w}.{origin}"),
            "destination": _ident(_get(row, destination, w), f"{w}.{destination}"),
            "value": _number(_get(row, value, w), f"{w}.{value}"),
        }
        v = _optional(row, category)
        if v is not None:
            flow["category"] = str(v)
        out.append(flow)
    return out


def _skeleton(edges: Iterable[Sequence[Any]]) -> List[Tuple[str, str]]:
    out = []
    for i, e in enumerate(edges):
        a, b = e  # raises on anything but a pair
        out.append((_ident(_scalar(a), f"skeleton[{i}][0]"), _ident(_scalar(b), f"skeleton[{i}][1]")))
    return out


def _boundary(lines: Iterable[Iterable[Sequence[Any]]]) -> List[List[Tuple[float, float]]]:
    out = []
    for i, line in enumerate(lines):
        pts = []
        for j, p in enumerate(line):
            px, py = p
            pts.append((_number(_scalar(px), f"boundary[{i}][{j}]"), _number(_scalar(py), f"boundary[{i}][{j}]")))
        out.append(pts)
    return out


def flowmap(
    nodes: Records,
    flows: Records,
    *,
    skeleton: Optional[Iterable[Sequence[Any]]] = None,
    boundary: Optional[Iterable[Iterable[Sequence[Any]]]] = None,
    crs: Optional[str] = None,
    units: Optional[str] = None,
    additive: bool = True,
    group: Union[bool, str] = False,
    aggregate: Optional[Union[int, Mapping[str, Any]]] = None,
    k: int = 3,
    filter: Optional[Union[str, Mapping[str, Any]]] = None,
    mu: float = 4.0,
    max_stretch: Optional[float] = None,
    skeleton_source: str = "delaunay",
    represent: str = "all",
    schematic: bool = False,
    schematic_options: Optional[Mapping[str, Any]] = None,
    html: bool = False,
    tikz: bool = False,
    lines: str = "auto",
    max_categories: int = 8,
    style: Optional[Mapping[str, Any]] = None,
    id: str = "id",
    x: str = "x",
    y: str = "y",
    label: Optional[str] = "label",
    weight: Optional[str] = "weight",
    node_group: Optional[str] = "group",
    node_groups: Optional[str] = "groups",
    origin: str = "origin",
    destination: str = "destination",
    value: str = "value",
    category: Optional[str] = "category",
    geojson: bool = False,
) -> Result:
    """Simplify and draw a flow map.

    Parameters
    ----------
    nodes : list of dicts, or a data frame
        One row per place: ``id``, planar ``x`` and ``y`` (project
        longitude/latitude first), and optionally ``label``, ``weight`` and
        ``group``. A pandas DataFrame (``to_dict("records")``) or a polars
        DataFrame (``to_dicts()``) works as well; neither is a dependency.
    flows : list of dicts, or a data frame
        One row per directed flow: ``origin``, ``destination``, ``value`` and
        optionally ``category``.
    skeleton : list of (id, id), optional
        Corridors given by the user; used with ``skeleton_source="input"``.
    boundary : list of polylines, optional
        Background outline, in the coordinates of the nodes.
    crs, units : str, optional
        Recorded in the spec.
    additive : bool
        Whether ``value`` can be summed along a corridor (counts, volumes).
    group : bool or str
        ``True``: merge the nodes that share a ``group``. A level name
        (``"municipio"``): merge the nodes that share a group at that level,
        read from the node's ``groups`` mapping (``{"zona": …, "municipio":
        …}``) or, when it lacks the level, from the column of that name. One
        table of nodes then gives the figure at every level. A level that no
        node has is refused.
    aggregate : int or dict, optional
        Automatic spatial aggregation: merge neighbouring places until this
        many remain (``30``), or ``{"to": 30, "keep": ["id", …], "method":
        "ward"}`` with the ids of nodes that are never absorbed (they may
        absorb others, and then represent their group) and the step:
        ``"ward"`` (the default) merges the neighbouring pair of least
        ``m_a·m_b/(m_a+m_b)·d²``, ``d`` between the groups' mass-weighted
        centroids (compact groups of similar weight; Recife and Olinda merge
        early); ``"gravity"`` sends the lightest group to the neighbour of
        largest ``mass / distance²`` (heavy neighbours stay apart to the
        end). The mass is the volume that starts or ends at a place;
        neighbours are the Gabriel edges of the Delaunay triangulation no
        longer than 4 times their median (then contracted). A place
        without one (an island, a far capital) stays alone and does not
        count in ``to``; ``spec["meta"]["warnings"]`` says so, and says when
        no merge is left before ``to``. Each group is drawn at, and named
        after, its heaviest place. Both methods are spatial: they ignore who
        exchanges flow with whom. With ``to`` at least the number of places nothing
        changes; otherwise ``spec["meta"]["aggregation"]["members"]`` lists
        the node ids of each merged place. Not with ``group``.
    k : int
        Pairs per place that design the skeleton (0: all), with the default
        filter (``top_k``). With another filter it must stay 3.
    filter : str or dict, optional
        The filter of the pairs that design the skeleton (ties broken by
        value, origin, destination). A kind alone (``"dominant"``) or a dict
        with its parameters: ``{"kind": "top_k", "k": 3}`` (the default);
        ``{"kind": "dominant"}`` (Nystuen & Dacey: each place's largest
        outflow, when it goes to a place with more arrivals; the places
        without one are the terminal centres); ``{"kind": "disparity",
        "alpha": 0.05}`` (Serrano et al. 2009, directed: significant for the
        origin or the destination; statistical significance, not relevance);
        ``{"kind": "largest", "n": 50}``; ``{"kind": "share", "share": 0.8}``
        (the largest pairs until they cover the share of the volume);
        ``{"kind": "threshold", "min": 100}`` (value at least ``min``).
        Recorded in ``spec["meta"]["params"]["filter"]``.
    mu : float
        Weight of detours against ink; larger keeps more segments.
    max_stretch : float, optional
        Largest stretch allowed to a design pair.
    skeleton_source : {"delaunay", "input"}
        Where the corridors come from.
    represent : {"all", "design"}
        Which pairs are drawn.
    schematic : bool
        Also compute the schematic (octilinear) layout.
    schematic_options : dict, optional
        Options of the schematic layout, every key optional:
        ``sector_slack`` (0 to 4, default 1), ``fallback_slack`` (0 to 4 or
        None), ``spacing`` (0 to 4, default 0.5), ``bridge_cap`` (0, or 1 to
        100; default 1), ``spread`` (0 to 1, default 0), and the weights
        ``w_length``, ``w_bend``, ``w_bend_flow``, ``w_displacement`` (0 to
        1000), and ``pin`` (bool, default False: keep every node at its
        geographic position and only bend the segments to 0°, 45° and 90°,
        over the boundary; the other keys are then not used) and
        ``orthogonal`` (bool, with ``pin``: horizontal and vertical pieces
        alone, no diagonals). Unknown keys
        and values out of range are refused.
    html : bool
        Also write the interactive page (``Result.html``).
    tikz : bool
        Also write the figures as LaTeX ``tikzpicture`` source
        (``Result.tikz``, ``Result.schematic_tikz``).
    geojson : bool
        Also write the figures as GeoJSON (``Result.geojson``,
        ``Result.schematic_geojson``), in the input's coordinates.
    lines : {"auto", "off"}
        ``"auto"``: when the flows have a ``category``, one line per
        category along the corridors (the lines mode: ``segments[].lines``,
        ``legend.categories``); ``"off"``: categories ignored.
    max_categories : int
        Largest number of categories, ``"other"`` included (1 to 64); the
        smallest beyond it are merged into ``"other"``.
    style : dict, optional
        How the figures look: ``width``, ``height``, ``margin``,
        ``class_widths``, ``title``, ``max_labels``, ``key_labels``,
        ``accent``, ``background``, ``font_size``, ``radius_min``,
        ``radius_max``, ``frame_on_boundary``, ``theme`` (``"light"``,
        ``"dark"``, ``"print"``, ``"basemap"``), ``corridor_opacity``,
        ``context_opacity``, ``directions`` (``"sum"``, ``"split"``),
        ``stroke`` (``"solid"``, ``"rails"``), ``palette`` (``"red"``,
        ``"blue"``, ``"green"``, ``"amber"``, ``"purple"``,
        ``"graphite"``), ``direction_colours`` (bool, with split
        directions), ``corners`` (``"round"``, ``"mitre"``, ``"smooth"``, ``"bevel"``),
        ``fade`` (0 to 0.9: the segments fade towards the paper by volume,
        the largest not at all),
        ``corner_radius`` (px, >= 0), ``place_shape`` (``"circle"``,
        ``"square"``), ``exits`` (``"fade"``, ``"dashed"``, ``"arrow"``:
        how a segment cut at the edge of a map framed on the boundary
        ends), ``rail_width`` (px, > 0), ``rail_gap`` (px, >= 0),
        ``max_rails`` (>= 1), ``lines`` (``"auto"``: draw one line per
        category when the flows have one; ``"off"``), ``line_width``
        (``"fixed"``, ``"flow"``), ``line_colours`` (list of ``"#RGB"`` or
        ``"#RRGGBB"``, by index of ``legend.categories``), ``lang``
        (``"pt"``, ``"en"``, ``"es"``, ``"fr"``). Unknown keys and invalid values are refused.
    id, x, y, label, weight, node_group, node_groups : str
        Column names in ``nodes`` (``None`` ignores an optional column);
        ``node_groups`` holds the mappings of levels to groups.
    origin, destination, value, category : str
        Column names in ``flows``.

    Returns
    -------
    Result

    Raises
    ------
    ValueError
        When the library refuses the input or the options (with its
        message), or a required value is missing or not finite.
    TypeError
        When a value has the wrong type.
    """
    data: Dict[str, Any] = {
        "nodes": _nodes(
            nodes, id, x, y, label, weight, node_group, node_groups, group if isinstance(group, str) else None
        ),
        "flows": _flows(flows, origin, destination, value, category),
        "additive": bool(additive),
    }
    if skeleton is not None:
        data["skeleton"] = _skeleton(skeleton)
    if boundary is not None:
        data["boundary"] = _boundary(boundary)
    if crs is not None:
        data["crs"] = str(crs)
    if units is not None:
        data["units"] = str(units)
    options: Dict[str, Any] = {
        "group": group if isinstance(group, str) else bool(group),
        "k": k,
        "mu": mu,
        "skeleton": skeleton_source,
        "represent": represent,
        "schematic": bool(schematic),
        "lines": lines,
        "max_categories": max_categories,
    }
    if tikz:
        options["tikz"] = True
    if geojson:
        options["geojson"] = True
    if html:
        options["html"] = True
    if aggregate is not None:
        options["aggregate"] = {"to": aggregate} if isinstance(aggregate, int) else dict(aggregate)
    if filter is not None:
        options["filter"] = {"kind": filter} if isinstance(filter, str) else dict(filter)
    if schematic_options is not None:
        options["schematic_options"] = dict(schematic_options)
    if max_stretch is not None:
        options["max_stretch"] = max_stretch
    if style is not None:
        options["style"] = dict(style)
    try:
        input_json = json.dumps(data, ensure_ascii=False, allow_nan=False)
        options_json = json.dumps(options, ensure_ascii=False, allow_nan=False, default=_json_default)
    except ValueError as e:  # NaN or infinity in the options
        raise ValueError(f"options: {e}") from None
    return Result._from_json(run_json(input_json, options_json))
