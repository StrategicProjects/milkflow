# Support for 'sf' (in Suggests): points in a projected CRS become the
# coordinates of the nodes; lines and polygons become the boundary.

sf_points <- function(nodes) {
  if (!requireNamespace("sf", quietly = TRUE)) {
    abort("`nodes` is an sf object but the 'sf' package is not installed.")
  }
  geom <- sf::st_geometry(nodes)
  types <- unique(as.character(sf::st_geometry_type(geom)))
  if (!identical(types, "POINT")) {
    abort(sprintf(
      "`nodes` must have POINT geometries; found %s. Use e.g. `sf::st_point_on_surface()` first.",
      paste(types, collapse = ", ")
    ))
  }
  crs <- sf::st_crs(nodes)
  if (is.na(crs)) {
    abort("`nodes` has no CRS. Set a projected one with `sf::st_set_crs()` or `sf::st_transform()`.")
  }
  if (isTRUE(sf::st_is_longlat(nodes))) {
    abort(paste0(
      "`nodes` is in longitude/latitude (", crs$input, "); milkflow needs planar coordinates. ",
      "Project first, e.g. `sf::st_transform(nodes, <a projected CRS such as a UTM zone>)`."
    ))
  }
  xy <- sf::st_coordinates(geom)
  if (anyNA(xy[, 1:2])) abort("`nodes` has empty point geometries.")
  units <- crs$units_gdal
  list(
    data = sf::st_drop_geometry(nodes),
    x = unname(xy[, 1]),
    y = unname(xy[, 2]),
    crs = if (!is.na(crs$epsg)) paste0("EPSG:", crs$epsg) else crs$input,
    units = if (is.null(units) || is.na(units)) NULL else units,
    sf_crs = crs
  )
}

# A list of numeric matrices (polylines) from sf lines or polygons, in the
# CRS of the nodes when they are sf too.
sf_lines <- function(boundary, sf_info) {
  if (!requireNamespace("sf", quietly = TRUE)) {
    abort("`boundary` is an sf object but the 'sf' package is not installed.")
  }
  geom <- sf::st_geometry(if (inherits(boundary, "sfg")) sf::st_sfc(boundary) else boundary)
  bcrs <- sf::st_crs(geom)
  if (!is.null(sf_info) && !is.na(bcrs) && bcrs != sf_info$sf_crs) {
    geom <- sf::st_transform(geom, sf_info$sf_crs)
  } else if (!is.na(bcrs) && isTRUE(sf::st_is_longlat(geom))) {
    abort("`boundary` is in longitude/latitude; project it to the CRS of the nodes first.")
  }
  xy <- sf::st_coordinates(geom)
  keys <- grep("^L[0-9]+$", colnames(xy), value = TRUE)
  if (!length(keys)) abort("`boundary` must contain lines or polygons.")
  id <- interaction(as.data.frame(xy[, keys, drop = FALSE]), drop = TRUE, lex.order = TRUE)
  lapply(split(seq_len(nrow(xy)), id), function(i) unname(xy[i, c("X", "Y"), drop = FALSE]))
}
