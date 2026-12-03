# Stub of the extension module built from crates/milk-py/src/lib.rs.

__version__: str

def run_json(input_json: str, options_json: str = "", /) -> str:
    """The pipeline from JSON text to JSON text (the GIL is released while it
    runs). The output object carries ``tikz`` and ``schematic_tikz`` (LaTeX
    source) only when the options say ``"tikz": true``, ``geojson`` and
    ``schematic_geojson`` (GeoJSON text) only with ``"geojson": true``, and ``html`` (the
    interactive page) only with ``"html": true``. Raises ValueError
    with the library's message."""
