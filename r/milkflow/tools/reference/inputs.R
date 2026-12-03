#!/usr/bin/env Rscript
# Writes the inputs and options of the reference cases built from the
# example data (tests/testthat/ref/<case>.input.json and .options.json),
# with jsonlite, independently of the JSON writer of the package. The
# outputs (<case>.expected.json) are then written by the native library:
#
#     Rscript tools/reference/inputs.R
#     cargo run --manifest-path tools/reference/Cargo.toml -- tests/testthat/ref
#
# Run from the package root after data-raw/demo.R. The cases `tiny`,
# `lines` and `junctions` are written by hand (exact doubles such as 1/3,
# NA categories, a skeleton with crossroads).
# The tests in tests/testthat/test-native.R rebuild each case from data
# frames with flowmap() and compare the bytes.

stopifnot(file.exists("DESCRIPTION"), read.dcf("DESCRIPTION")[, "Package"] == "milkflow")
load("data/demo_nodes.rda")
load("data/demo_flows.rda")
load("data/demo_boundary.rda")
ref <- file.path("tests", "testthat", "ref")

write_json <- function(x, case, what) {
  txt <- jsonlite::toJSON(x, auto_unbox = TRUE, digits = NA, null = "null", na = "null")
  writeLines(txt, file.path(ref, paste0(case, ".", what, ".json")), sep = "")
}

nodes <- with(demo_nodes, data.frame(id, label, x, y, weight = population, group = district))
input <- list(
  crs = "local", units = "m", nodes = nodes,
  flows = demo_flows[, c("origin", "destination", "value", "category")],
  boundary = list(demo_boundary)
)
for (case in c("demo", "corridors", "tikz", "filter", "geojson")) write_json(input, case, "input")

# Groups, style and schematic, categories ignored.
write_json(list(group = TRUE, k = 3, mu = 2, schematic = TRUE, lines = "off",
                style = list(title = "Demo", accent = "#1F5AA6", max_labels = 12)), "demo", "options")
# The lines mode (the default with categories) with a schematic layout.
write_json(list(schematic = TRUE, style = list(title = "Corridors")), "corridors", "options")
# TikZ of both figures, a theme and other new style fields.
write_json(list(schematic = TRUE, tikz = TRUE, max_categories = 2,
                style = list(theme = "dark", palette = "amber", corners = "smooth",
                             place_shape = "square", directions = "split",
                             direction_colours = TRUE, corridor_opacity = 0.9)),
           "tikz", "options")
# GeoJSON of both figures (the lines mode), on a map framed on the boundary.
write_json(list(schematic = TRUE, geojson = TRUE,
                style = list(frame_on_boundary = TRUE, corridor_opacity = 0.85)),
           "geojson", "options")
# A filter other than top-k, the interactive page, the schematic options
# and the style fields of the lines and of the language.
write_json(list(filter = list(kind = "dominant"), schematic = TRUE, html = TRUE,
                schematic_options = list(sector_slack = 2, spacing = 0.75),
                style = list(title = "Dominant flows", lang = "en", line_width = "flow",
                             line_colours = list("#1B9E77", "#D95F02"))),
           "filter", "options")

# Groups at two nested levels (the core's `groups`, chapter 2 "Levels"):
# the district of each town and a coarser region. The same input at both
# levels; flowmap() sends only the level asked for.
region <- c(North = "Upland", Valley = "Upland", Coast = "Shore")
levels_nodes <- with(demo_nodes, data.frame(id, label, x, y, weight = population))
levels_nodes$groups <- data.frame(district = demo_nodes$district,
                                  region = unname(region[demo_nodes$district]))
levels_input <- list(
  crs = "local", units = "m", nodes = levels_nodes,
  flows = demo_flows[, c("origin", "destination", "value", "category")],
  boundary = list(demo_boundary)
)
for (case in c("levels", "regions")) write_json(levels_input, case, "input")
# By district, with the interactive page (the members of the groups).
write_json(list(group = "district", html = TRUE, style = list(lang = "en")), "levels", "options")
# By region, with TikZ and a schematic layout.
write_json(list(group = "region", schematic = TRUE, tikz = TRUE), "regions", "options")

# The automatic aggregation (the core's option `aggregate`, chapter 2b):
# the 24 towns merged by proximity into 6 places, Enlor kept, with the
# interactive page (the members of the merged places, from the provenance).
aggregate_nodes <- with(demo_nodes, data.frame(id, label, x, y, weight = population))
aggregate_input <- list(
  crs = "local", units = "m", nodes = aggregate_nodes,
  flows = demo_flows[, c("origin", "destination", "value", "category")],
  boundary = list(demo_boundary)
)
write_json(aggregate_input, "aggregate", "input")
write_json(list(aggregate = list(to = 6, keep = list("T20")), html = TRUE), "aggregate", "options")
