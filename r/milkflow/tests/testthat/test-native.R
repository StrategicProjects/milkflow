# The R package must give the bytes of the native library for the same
# input: the JSON door verbatim, and flowmap() from data frames built
# independently of the reference JSON files.

test_that("flowmap_json() returns the native output byte for byte", {
  cases <- sub("\\.input\\.json$", "", dir(test_path("ref"), "\\.input\\.json$"))
  expect_setequal(cases, c("tiny", "demo", "corridors", "lines", "tikz", "filter", "levels", "regions", "junctions", "geojson", "aggregate"))
  for (case in cases) {
    out <- flowmap_json(ref_text(case, "input"), ref_text(case, "options"))
    expect_identical(charToRaw(out), charToRaw(ref_text(case, "expected")), label = case)
  }
})

test_that("flowmap() on data frames matches the native output (exact doubles)", {
  m <- flowmap(tiny_nodes(), tiny_flows(), k = 0)
  expected <- ref_text("tiny", "expected")
  expect_identical(m$json, expected)
  ref <- jsonlite::fromJSON(expected, simplifyVector = FALSE)
  expect_identical(m$svg, ref$svg)
  expect_null(m$schematic_svg)
})

test_that("flowmap() with groups, boundary, style and schematic matches the native output", {
  # `group = TRUE`: the column "group", sent as the core's `group` field.
  towns <- demo_nodes
  names(towns)[names(towns) == "district"] <- "group"
  m <- flowmap(
    towns, demo_flows,
    crs = "local", units = "m", boundary = list(demo_boundary),
    group = TRUE, weight = "population", k = 3, mu = 2, schematic = TRUE,
    lines = "off", style = list(title = "Demo", accent = "#1F5AA6", max_labels = 12)
  )
  expected <- ref_text("demo", "expected")
  expect_identical(m$json, expected)
  ref <- jsonlite::fromJSON(expected, simplifyVector = FALSE)
  expect_identical(m$svg, ref$svg)
  expect_identical(m$schematic_svg, ref$schematic_svg)
  expect_null(m$spec$lines)

  # `lines = "off"` is the output of flows without categories, but for the
  # warning on the pairs that repeat once the categories are dropped.
  expect_warning(
    plain <- flowmap(
      towns, demo_flows[c("origin", "destination", "value")],
      crs = "local", units = "m", boundary = list(demo_boundary),
      group = TRUE, weight = "population", k = 3, mu = 2, schematic = TRUE,
      style = list(title = "Demo", accent = "#1F5AA6", max_labels = 12)
    ),
    "repeated flow", class = "milkflow_warning"
  )
  expect_identical(drop_warnings(plain$json), drop_warnings(expected))
  expect_identical(plain$svg, m$svg)
})

test_that("the lines mode matches the native output", {
  m <- flowmap(
    demo_nodes, demo_flows,
    crs = "local", units = "m", boundary = demo_boundary, weight = "population",
    schematic = TRUE, style = list(title = "Corridors")
  )
  expect_identical(m$json, ref_text("corridors", "expected"))
  expect_false(is.null(m$spec$lines))

  # NA categories, a merge into "other", every pair designs (k = 0).
  expect_warning(
    l <- flowmap(tiny_nodes(), lines_flows(), k = 0, max_categories = 3, schematic = TRUE),
    "merged into `other`: bike, walk", class = "milkflow_warning"
  )
  expect_identical(l$json, ref_text("lines", "expected"))
})

test_that("TikZ output matches the native output", {
  m <- suppressWarnings(flowmap(
    demo_nodes, demo_flows,
    crs = "local", units = "m", boundary = list(demo_boundary), weight = "population",
    schematic = TRUE, tikz = TRUE, max_categories = 2,
    style = list(
      theme = "dark", palette = "amber", corners = "smooth", place_shape = "square",
      directions = "split", direction_colours = TRUE, corridor_opacity = 0.9
    )
  ))
  expected <- ref_text("tikz", "expected")
  expect_identical(m$json, expected)
  ref <- jsonlite::fromJSON(expected, simplifyVector = FALSE)
  expect_identical(m$tikz, ref$tikz)
  expect_identical(m$schematic_tikz, ref$schematic_tikz)
})

test_that("GeoJSON output matches the native output", {
  m <- suppressWarnings(flowmap(
    demo_nodes, demo_flows,
    crs = "local", units = "m", boundary = list(demo_boundary), weight = "population",
    schematic = TRUE, geojson = TRUE,
    style = list(frame_on_boundary = TRUE, corridor_opacity = 0.85)
  ))
  expected <- ref_text("geojson", "expected")
  expect_identical(m$json, expected)
  ref <- jsonlite::fromJSON(expected, simplifyVector = FALSE)
  expect_false(is.null(ref$geojson))
  expect_false(is.null(ref$schematic_geojson))
  expect_identical(m$geojson, ref$geojson)
  expect_identical(m$schematic_geojson, ref$schematic_geojson)
})

test_that("a filter, the schematic options and the page match the native output", {
  m <- flowmap(
    demo_nodes, demo_flows,
    crs = "local", units = "m", boundary = list(demo_boundary), weight = "population",
    filter = "dominant", schematic = TRUE, html = TRUE,
    schematic_options = list(sector_slack = 2, spacing = 0.75),
    style = list(
      title = "Dominant flows", lang = "en", line_width = "flow",
      line_colours = c("#1B9E77", "#D95F02")
    )
  )
  expected <- ref_text("filter", "expected")
  expect_identical(m$json, expected)
  ref <- jsonlite::fromJSON(expected, simplifyVector = FALSE)
  expect_identical(m$html, ref$html)
  expect_identical(m$spec$meta$params$filter, list(kind = "dominant"))
  # The same filter given as a list.
  l <- flowmap(
    demo_nodes, demo_flows,
    crs = "local", units = "m", boundary = list(demo_boundary), weight = "population",
    filter = list(kind = "dominant"), schematic = TRUE, html = TRUE,
    schematic_options = list(spacing = 0.75, sector_slack = 2),
    style = list(
      title = "Dominant flows", lang = "en", line_width = "flow",
      line_colours = c("#1B9E77", "#D95F02")
    )
  )
  expect_identical(l$json, expected)
})

test_that("groups at two levels match the native output and close the accounting", {
  towns <- demo_nodes
  towns$region <- ifelse(towns$district == "Coast", "Shore", "Upland")
  run <- function(level, ...) {
    flowmap(towns, demo_flows,
      crs = "local", units = "m", boundary = list(demo_boundary), weight = "population",
      group = level, ...
    )
  }
  d <- run("district", html = TRUE, style = list(lang = "en"))
  r <- run("region", schematic = TRUE, tikz = TRUE)
  # The reference input holds both levels in `groups`; flowmap() sends only
  # the level asked for, and the bytes are the same.
  expect_identical(d$json, ref_text("levels", "expected"))
  expect_identical(r$json, ref_text("regions", "expected"))
  expect_identical(d$spec$meta$params$group, "district")
  expect_identical(r$spec$meta$params$group, "region")
  expect_setequal(d$spec$nodes$id, c("Coast", "North", "Valley"))
  expect_setequal(r$spec$nodes$id, c("Shore", "Upland"))

  towns_only <- flowmap(towns, demo_flows, weight = "population")
  total <- sum(demo_flows$value)
  for (m in list(towns_only, d, r)) {
    a <- m$spec$meta$accounting
    expect_equal(a$total, total)
    expect_equal(a$routed + a$internal + a$filtered + a$unroutable, a$total)
  }
  # Nested levels: the internal volume grows from towns to districts to regions.
  internal <- vapply(list(towns_only, d, r), function(m) m$spec$meta$accounting$internal, 0)
  expect_true(all(diff(internal) > 0))
  expect_equal(internal[1], sum(demo_flows$value[demo_flows$origin == demo_flows$destination]))
})

test_that("the junctions of a user skeleton match the native output", {
  nodes <- data.frame(
    id = c("a", "b", "c", "d", "x", "y", "e"),
    x = c(0, 10, 20, 10, 10, 15, 40), y = c(10, 20, 10, 0, 10, 15, 40),
    label = c("West", NA, NA, NA, NA, NA, NA)
  )
  flows <- data.frame(origin = c("a", "b", "a", "e"), destination = c("c", "d", "b", "e"), value = c(5, 3, 1, 2))
  skeleton <- data.frame(from = c("a", "x", "y", "y", "x"), to = c("x", "y", "b", "c", "d"))
  m <- flowmap(nodes, flows, skeleton = skeleton, skeleton_source = "input", schematic = TRUE, tikz = TRUE)
  expect_identical(m$json, ref_text("junctions", "expected"))
  expect_identical(m$spec$nodes$kind, c(rep("place", 5), "junction", "junction"))
  expect_identical(m$spec$nodes$id[m$spec$nodes$kind == "junction"], c("x", "y"))
  expect_equal(m$spec$meta$metrics$junctions, 2)
  expect_identical(m$schematic_spec$nodes$kind, m$spec$nodes$kind)
  expect_match(format(m), "^Junctions: 2", all = FALSE)
  # The Delaunay skeleton has places only.
  p <- flowmap(nodes, flows)
  expect_true(all(p$spec$nodes$kind == "place"))
  expect_null(p$spec$meta$metrics$junctions)
  expect_false(any(grepl("^Junctions", format(p))))
})

test_that("automatic aggregation matches the native output and closes the accounting", {
  run <- function(...) {
    flowmap(demo_nodes, demo_flows,
      crs = "local", units = "m", boundary = list(demo_boundary), weight = "population", ...
    )
  }
  a <- run(aggregate = list(to = 6, keep = "T20"), html = TRUE)
  expect_identical(a$json, ref_text("aggregate", "expected"))
  expect_equal(nrow(a$spec$nodes), 6)
  expect_true("T20" %in% a$spec$nodes$id)
  expect_identical(unlist(a$spec$meta$params$aggregate$keep), "T20")
  expect_identical(a$spec$meta$params$aggregate$method, "ward")
  g <- run(aggregate = list(to = 6, keep = "T20", method = "gravity"))
  expect_identical(g$spec$meta$params$aggregate$method, "gravity")
  expect_equal(nrow(g$spec$nodes), 6)
  expect_true("T20" %in% g$spec$nodes$id)
  members <- a$spec$meta$aggregation$members
  expect_true(all(unlist(members, use.names = FALSE) %in% demo_nodes$id))
  expect_false(anyDuplicated(unlist(members, use.names = FALSE)) > 0)
  expect_equal(sum(a$spec$nodes$members), nrow(demo_nodes))
  acc <- a$spec$meta$accounting
  expect_equal(acc$total, sum(demo_flows$value))
  expect_equal(acc$routed + acc$internal + acc$filtered + acc$unroutable, acc$total)
  # A number is `to` alone; `to` at least the number of places changes nothing.
  plain <- run()
  expect_identical(run(aggregate = nrow(demo_nodes))$json, plain$json)
  expect_equal(nrow(run(aggregate = 4)$spec$nodes), 4)
  # Refusals.
  expect_error(run(aggregate = 6, group = "district"), class = "milkflow_error")
  expect_error(run(aggregate = list(to = 6, keep = "nope")), "unknown node", class = "milkflow_error")
  expect_error(run(aggregate = list(to = 1, keep = c("T01", "T20"))), class = "milkflow_error")
  expect_error(run(aggregate = "six"), "aggregate")
  expect_error(run(aggregate = list(to = 6, min_share = 0.1)), "aggregate")
  expect_error(run(aggregate = list(to = 6, method = "nearest")), "nearest", class = "milkflow_error")
  expect_error(run(aggregate = list(to = 6, method = 2)), "method")
})
