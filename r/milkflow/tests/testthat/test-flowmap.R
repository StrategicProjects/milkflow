test_that("the happy path returns a milkflow object", {
  m <- flowmap(demo_nodes, demo_flows)
  expect_s3_class(m, "milkflow")
  expect_type(m$svg, "character")
  expect_match(m$svg, "<svg", fixed = TRUE)
  expect_null(m$schematic_svg)
  expect_null(m$schematic_error)
  a <- m$spec$meta$accounting
  expect_equal(a$total, sum(demo_flows$value))
  expect_equal(a$routed + a$internal + a$filtered + a$unroutable, a$total)
  expect_s3_class(m$spec$nodes, "data.frame")
  expect_equal(nrow(m$spec$nodes), nrow(demo_nodes))
  expect_s3_class(m$spec$segments, "data.frame")
  expect_true(is.matrix(m$spec$segments$path[[1]]))
  expect_length(m$spec$nodes$geo[[1]], 2L)
})

test_that("renamed columns, factors and numeric ids work", {
  towns <- data.frame(
    code = factor(c("A", "B", "C")), east = c(0, 10, 4), north = c(0, 0, 8),
    name = c("Ay", "Bee", "Cee")
  )
  trips <- data.frame(from = c("A", "A", "B"), to = c("B", "C", "C"), n = c(10, 4, 2))
  m <- flowmap(towns, trips,
    id = "code", x = "east", y = "north", label = "name",
    origin = "from", destination = "to", value = "n"
  )
  expect_equal(m$spec$meta$accounting$total, 16)
  expect_setequal(m$spec$nodes$label, c("Ay", "Bee", "Cee"))

  # Same map from the default column names.
  std <- flowmap(
    data.frame(id = towns$code, x = towns$east, y = towns$north, label = towns$name),
    data.frame(origin = trips$from, destination = trips$to, value = trips$n)
  )
  expect_identical(m$json, std$json)

  # Numeric ids, written the same way in nodes and flows.
  num <- flowmap(
    data.frame(id = c(1, 2, 300000), x = c(0, 10, 4), y = c(0, 0, 8)),
    data.frame(origin = c(1, 1), destination = c(2, 300000), value = c(3, 4))
  )
  expect_setequal(num$spec$nodes$id, c("1", "2", "300000"))
})

test_that("bad input and options are R errors with the core's message", {
  expect_error(flowmap(demo_nodes, demo_flows, mu = -1), "mu", class = "milkflow_error")
  bad <- demo_flows
  bad$origin[1] <- "nowhere"
  expect_error(flowmap(demo_nodes, bad), "^`flows` row 1: unknown origin `nowhere`$", class = "milkflow_error")
  dup <- rbind(demo_nodes, demo_nodes[1, ])
  expect_error(flowmap(dup, demo_flows), "duplicate node id", class = "milkflow_error")
  expect_error(flowmap(demo_nodes, demo_flows, style = list(colour = "red")), "unknown field", class = "milkflow_error")
  expect_error(flowmap(dup, demo_flows), "duplicate node id `T01`", class = "milkflow_error")
  expect_error(flowmap(demo_nodes, demo_flows, skeleton_source = "input"), "no skeleton", class = "milkflow_error")
  expect_error(flowmap_json("{"), "input", class = "milkflow_error")
})

test_that("positions in the core's messages become rows of the data frames", {
  bad <- demo_flows
  bad$destination[37] <- "nowhere"
  expect_error(flowmap(demo_nodes, bad), "^`flows` row 37: unknown destination `nowhere`$", class = "milkflow_error")
  bad <- demo_flows
  bad$value[12] <- -1
  expect_error(flowmap(demo_nodes, bad), "^`flows` row 12 \\(.* → .*\\): value must be finite and not negative$",
    class = "milkflow_error"
  )
  n <- demo_nodes
  n$id[4] <- ""
  expect_error(flowmap(n, demo_flows), "^`nodes` row 4 has an empty id$", class = "milkflow_error")
  # The row is the position in the data frame, whatever its row names.
  sub <- demo_flows[demo_flows$value > 100, ]
  sub$origin[2] <- "nowhere"
  expect_error(flowmap(demo_nodes, sub), "`flows` row 2:", class = "milkflow_error")
  # The JSON door keeps the core's message, positions from 0.
  expect_error(
    flowmap_json('{"nodes":[{"id":"a","x":0,"y":0}],"flows":[{"origin":"a","destination":"z","value":1}]}'),
    "^flow #0: unknown destination `z`$", class = "milkflow_error"
  )
})

test_that("bad arguments are caught in R before the core", {
  expect_error(flowmap(demo_nodes, demo_flows, value = "trips"), "no column `trips`")
  expect_error(flowmap(demo_nodes, demo_flows, 3), "must be named")
  expect_error(flowmap(demo_nodes, demo_flows, colour = "red"), "`colour`")
  na <- demo_flows
  na$value[2] <- NA
  expect_error(flowmap(demo_nodes, na), "row 2")
  inf <- demo_nodes
  inf$x[3] <- Inf
  expect_error(flowmap(inf, demo_flows), "row 3")
  expect_error(flowmap(demo_nodes, demo_flows, k = -1), "whole number")
  expect_error(flowmap(demo_nodes, demo_flows, k = 1.5), "whole number")
  expect_error(flowmap(demo_nodes, demo_flows, group = 2), "`group`")
  expect_error(flowmap(demo_nodes, demo_flows, group = ""), "`group`")
  expect_error(flowmap(demo_nodes, demo_flows, group = NA), "`group`")
  expect_error(flowmap(demo_nodes, demo_flows, group = c("district", "id")), "`group`")
  expect_error(flowmap(demo_nodes, demo_flows, group = "region"), "no column `region`")
  expect_error(flowmap(demo_nodes, demo_flows, group = TRUE), "no column `group`")
  none <- demo_nodes
  none$region <- NA_character_
  expect_error(flowmap(none, demo_flows, group = "region"), "`nodes\\$region` \\(the group\\) has no value")
  expect_error(flowmap(demo_nodes, demo_flows, schematic = NA), "TRUE or FALSE")
  expect_error(flowmap(demo_nodes, demo_flows, tikz = "yes"), "TRUE or FALSE")
  expect_error(flowmap(demo_nodes, demo_flows, geojson = "yes"), "TRUE or FALSE")
  expect_error(flowmap(demo_nodes, demo_flows, represent = "some"), "should be one of")
  expect_error(flowmap(demo_nodes, demo_flows, style = list("x")), "named list")
  expect_error(flowmap(list(1), demo_flows), "data frame")
})

test_that("the output is deterministic and does not depend on row order", {
  a <- flowmap(demo_nodes, demo_flows, schematic = TRUE)
  b <- flowmap(demo_nodes, demo_flows, schematic = TRUE)
  expect_identical(a$json, b$json)
  set.seed(1)
  c <- flowmap(demo_nodes[sample(nrow(demo_nodes)), ], demo_flows[sample(nrow(demo_flows)), ], schematic = TRUE)
  expect_identical(a$json, c$json)
})

test_that("options reach the core", {
  few <- flowmap(demo_nodes, demo_flows, mu = 0.5)
  many <- flowmap(demo_nodes, demo_flows, mu = 20)
  expect_lte(nrow(few$spec$segments), nrow(many$spec$segments))
  d <- flowmap(demo_nodes, demo_flows, represent = "design", k = 1)
  expect_gt(d$spec$meta$accounting$filtered, 0)
  expect_identical(d$spec$meta$params$represent, "design")
  g <- flowmap(demo_nodes, demo_flows, group = "district")
  expect_equal(nrow(g$spec$nodes), 3L)
  expect_identical(g$spec$meta$params$group, "district")
  # A node without a group (NA) stays alone.
  part <- demo_nodes
  part$district[part$id == "T01"] <- NA
  expect_setequal(flowmap(part, demo_flows, group = "district")$spec$nodes$id, c("Coast", "North", "T01", "Valley"))
  # TRUE is the column "group": the same figure as group = "group", only
  # the recorded parameter differs.
  towns <- transform(demo_nodes, group = district)
  t1 <- flowmap(towns, demo_flows, group = TRUE, html = TRUE)
  t2 <- flowmap(towns, demo_flows, group = "group", html = TRUE)
  expect_true(t1$spec$meta$params$group)
  expect_identical(t2$spec$meta$params$group, "group")
  expect_identical(t1$svg, t2$svg)
  expect_identical(t1$html, t2$html)
  expect_identical(t1$spec$nodes, t2$spec$nodes)
  t <- flowmap(demo_nodes, demo_flows, style = list(title = "A <title> & more"))
  expect_match(t$svg, "A &lt;title&gt; &amp; more", fixed = TRUE)
  sk <- flowmap(demo_nodes[1:3, ], demo_flows[demo_flows$origin %in% demo_nodes$id[1:3] &
    demo_flows$destination %in% demo_nodes$id[1:3], ],
  skeleton = data.frame(a = c("T01", "T02"), b = c("T02", "T03")), skeleton_source = "input"
  )
  expect_equal(nrow(sk$spec$segments), 2L)
})

test_that("format, print, write_svg and knit_print", {
  m <- flowmap(demo_nodes, demo_flows, schematic = TRUE)
  f <- format(m)
  expect_match(f[1], "^<milkflow> 24 places")
  expect_true(any(grepl("in corridors", f)))
  expect_output(print(m), "in corridors")
  utils::capture.output(v <- withVisible(print(m)))
  expect_false(v$visible)

  file <- withr_tempfile()
  expect_identical(write_svg(m, file), file)
  expect_identical(readChar(file, file.size(file), useBytes = TRUE), m$svg)
  write_svg(m, file, schematic = TRUE)
  expect_identical(readChar(file, file.size(file), useBytes = TRUE), m$schematic_svg)
  plain <- flowmap(demo_nodes, demo_flows)
  expect_error(write_svg(plain, file, schematic = TRUE), "schematic = TRUE")
  unlink(file)
  expect_false(any(grepl("TikZ", format(m))))
  expect_false(any(grepl("GeoJSON", format(m))))

  skip_if_not_installed("knitr")
  out <- knitr::knit_print(m)
  expect_s3_class(out, "knit_asis")
})

test_that("tikz = TRUE gives the TikZ pictures and write_tikz() writes them", {
  plain <- flowmap(demo_nodes, demo_flows)
  expect_null(plain$tikz)
  expect_null(plain$schematic_tikz)
  expect_false(grepl("\"tikz\"", plain$json))
  file <- tempfile(fileext = ".tex")
  expect_error(write_tikz(plain, file), "tikz = TRUE")

  m <- flowmap(demo_nodes, demo_flows, schematic = TRUE, tikz = TRUE)
  expect_match(m$tikz, "\\begin{tikzpicture}", fixed = TRUE)
  expect_match(m$schematic_tikz, "\\end{tikzpicture}", fixed = TRUE)
  expect_true(any(grepl("^TikZ: yes$", format(m))))
  # The SVG does not depend on the option.
  expect_identical(m$svg, flowmap(demo_nodes, demo_flows, schematic = TRUE)$svg)
  expect_identical(write_tikz(m, file), file)
  expect_identical(readChar(file, file.size(file), useBytes = TRUE), m$tikz)
  write_tikz(m, file, schematic = TRUE)
  expect_identical(readChar(file, file.size(file), useBytes = TRUE), m$schematic_tikz)
  geo <- flowmap(demo_nodes, demo_flows, tikz = TRUE)
  expect_error(write_tikz(geo, file, schematic = TRUE), "schematic = TRUE")
  expect_error(write_tikz(list(), file), "milkflow object")
  unlink(file)
})

test_that("geojson = TRUE gives the GeoJSON figures and write_geojson() writes them", {
  plain <- flowmap(demo_nodes, demo_flows)
  expect_null(plain$geojson)
  expect_null(plain$schematic_geojson)
  expect_false(grepl("\"geojson\"", plain$json))
  file <- tempfile(fileext = ".geojson")
  expect_error(write_geojson(plain, file), "geojson = TRUE")

  m <- flowmap(demo_nodes, demo_flows, schematic = TRUE, geojson = TRUE)
  expect_false(is.null(m$schematic_svg))
  g <- jsonlite::fromJSON(m$geojson, simplifyVector = FALSE)
  expect_identical(g$type, "FeatureCollection")
  expect_identical(g$milkflow_scene, 1L)
  expect_true(length(g$features) > 0)
  order <- vapply(g$features, function(f) as.integer(f$properties$order), integer(1))
  expect_identical(order, seq_along(g$features) - 1L)
  s <- jsonlite::fromJSON(m$schematic_geojson, simplifyVector = FALSE)
  expect_identical(s$type, "FeatureCollection")
  expect_identical(s$layout, "schematic")
  expect_true(any(grepl("^GeoJSON: yes$", format(m))))
  # The SVG does not depend on the option.
  expect_identical(m$svg, flowmap(demo_nodes, demo_flows, schematic = TRUE)$svg)
  expect_identical(write_geojson(m, file), file)
  expect_identical(readChar(file, file.size(file), useBytes = TRUE), m$geojson)
  write_geojson(m, file, schematic = TRUE)
  expect_identical(readChar(file, file.size(file), useBytes = TRUE), m$schematic_geojson)
  geo <- flowmap(demo_nodes, demo_flows, geojson = TRUE)
  expect_null(geo$schematic_geojson)
  expect_error(write_geojson(geo, file, schematic = TRUE), "schematic = TRUE")
  expect_error(write_geojson(list(), file), "milkflow object")
  unlink(file)
})

test_that("non-ASCII labels survive", {
  n <- data.frame(id = c("a", "b"), x = c(0, 10), y = c(0, 0), label = c("São José", "Água"))
  m <- flowmap(n, data.frame(origin = "a", destination = "b", value = 1))
  expect_true(grepl("São José", m$svg, fixed = TRUE))
  expect_identical(Encoding(m$svg), "UTF-8")
})

test_that("filters other than top-k", {
  dom <- flowmap(demo_nodes, demo_flows, filter = "dominant")
  expect_identical(dom$spec$meta$params$filter, list(kind = "dominant"))
  expect_null(dom$spec$meta$params$k)
  expect_identical(flowmap(demo_nodes, demo_flows, filter = list(kind = "dominant"))$json, dom$json)
  # top_k without its own k is the argument `k`; the parameters record it.
  top <- flowmap(demo_nodes, demo_flows, filter = "top_k", k = 2)
  expect_mapequal(top$spec$meta$params$filter, list(kind = "top_k", k = 2L))
  expect_identical(top$svg, flowmap(demo_nodes, demo_flows, k = 2)$svg)
  for (f in list(
    list(kind = "disparity", alpha = 0.2), list(kind = "largest", n = 20),
    list(kind = "share", share = 0.5), list(kind = "threshold", min = 100)
  )) {
    # A sparse filter may warn about long detours (tested below).
    m <- suppressWarnings(flowmap(demo_nodes, demo_flows, filter = f))
    expect_identical(m$spec$meta$params$filter$kind, f$kind)
  }
  # Parameters in any order; `kind` is written first.
  expect_identical(
    suppressWarnings(flowmap(demo_nodes, demo_flows, filter = list(alpha = 0.2, kind = "disparity")))$json,
    suppressWarnings(flowmap(demo_nodes, demo_flows, filter = list(kind = "disparity", alpha = 0.2)))$json
  )
})

test_that("bad filters and schematic options are clear errors", {
  expect_error(flowmap(demo_nodes, demo_flows, filter = 3), "name of a filter")
  expect_error(flowmap(demo_nodes, demo_flows, filter = list(alpha = 0.1)), "name of a filter")
  expect_error(flowmap(demo_nodes, demo_flows, filter = NA_character_), "name of a filter")
  expect_error(
    flowmap(demo_nodes, demo_flows, filter = "nearest"),
    "^`filter`: unknown variant `nearest`.*See the argument `filter` of \\?flowmap\\.$",
    class = "milkflow_error"
  )
  expect_error(
    flowmap(demo_nodes, demo_flows, filter = "largest"),
    "^`filter`: missing field `n`", class = "milkflow_error"
  )
  expect_error(
    flowmap(demo_nodes, demo_flows, filter = list(kind = "disparity", alpha = 2)),
    "`alpha` must be between 0 and 1", class = "milkflow_error"
  )
  expect_error(
    flowmap(demo_nodes, demo_flows, filter = "dominant", k = 5),
    "only applies to the filter `top_k`", class = "milkflow_error"
  )
  expect_error(flowmap(demo_nodes, demo_flows, schematic_options = 2), "named list")
  expect_error(
    flowmap(demo_nodes, demo_flows, schematic = TRUE, schematic_options = list(grid = 2)),
    "^`schematic_options`: unknown field `grid`.*See the argument `schematic_options` of \\?flowmap\\.$",
    class = "milkflow_error"
  )
  expect_error(
    flowmap(demo_nodes, demo_flows, schematic = TRUE, schematic_options = list(sector_slack = "a")),
    "^`schematic_options\\$sector_slack`: invalid type", class = "milkflow_error"
  )
  expect_error(flowmap(demo_nodes, demo_flows, schematic = TRUE, schematic_options = list(sector_slack = 9)),
    class = "milkflow_error"
  )
  # An error in style still names the style field when the other objects come first.
  expect_error(
    flowmap(demo_nodes, demo_flows, filter = "dominant", schematic_options = list(spread = 0.5),
            style = list(theme = "neon")),
    "^`style\\$theme`: unknown variant `neon`", class = "milkflow_error"
  )
  expect_identical(
    flowmap(demo_nodes, demo_flows, schematic = TRUE, schematic_options = list())$json,
    flowmap(demo_nodes, demo_flows, schematic = TRUE)$json
  )
})

test_that("the interactive page", {
  m <- flowmap(demo_nodes, demo_flows, html = TRUE)
  expect_match(m$html, "^<!DOCTYPE html>")
  expect_match(m$html, "milk-data", fixed = TRUE)
  expect_identical(m$svg, flowmap(demo_nodes, demo_flows)$svg)
  expect_match(format(m), "Interactive page: yes", all = FALSE)
  f <- tempfile(fileext = ".html")
  on.exit(unlink(f))
  expect_identical(write_html(m, f), f)
  expect_identical(readBin(f, "raw", file.size(f)), charToRaw(enc2utf8(m$html)))
  expect_null(flowmap(demo_nodes, demo_flows)$html)
  expect_error(write_html(flowmap(demo_nodes, demo_flows), f), "html = TRUE")
  expect_error(write_html(list(), f), "milkflow object")
  expect_error(flowmap(demo_nodes, demo_flows, html = NA), "TRUE or FALSE")
})

test_that("the warnings of the core are one R warning", {
  dup <- rbind(demo_flows[1:3, ], demo_flows[1, ])
  expect_warning(
    m <- flowmap(demo_nodes, dup),
    "^1 repeated flow\\(s\\) \\(same origin, destination and category as another\\) were summed$",
    class = "milkflow_warning"
  )
  expect_match(format(m), "^Warning: 1 repeated flow", all = FALSE)
  # flowmap_json() and new_milkflow() do not warn.
  expect_no_warning(new_milkflow(m$json))
  expect_no_warning(flowmap(demo_nodes, demo_flows))
})

test_that("a sparse filter with every pair drawn warns about long detours", {
  n <- 16
  th <- 2 * pi * (0:(n - 1)) / n
  hub <- data.frame(id = c("hub", sprintf("r%02d", 1:n)), x = c(0, 100 * cos(th)), y = c(0, 100 * sin(th)))
  trips <- rbind(
    data.frame(origin = "hub", destination = sprintf("r%02d", 1:n), value = 100),
    data.frame(origin = sprintf("r%02d", 1:n), destination = sprintf("r%02d", c(2:n, 1)), value = 1)
  )
  expect_warning(
    m <- flowmap(hub, trips, filter = list(kind = "largest", n = 16)),
    "^filter `largest` with represent `all`: the largest stretch is 5\\.1 .*represent `design`",
    class = "milkflow_warning"
  )
  expect_gt(m$spec$meta$metrics$stretch_max, 4)
  expect_match(format(m), "^Warning: filter `largest`", all = FALSE)
  expect_no_warning(flowmap(hub, trips, filter = list(kind = "largest", n = 16), represent = "design"))
  # The default filter never gets it.
  expect_no_warning(flowmap(hub, trips))
})

test_that("framing on the boundary counts the places off the map", {
  north <- demo_nodes[demo_nodes$district == "North", ]
  bx <- range(north$x)
  by <- range(north$y)
  box <- cbind(c(bx[1], bx[2], bx[2], bx[1], bx[1]), c(by[1], by[1], by[2], by[2], by[1]))
  m <- flowmap(demo_nodes, demo_flows,
    boundary = box, tikz = TRUE,
    style = list(frame_on_boundary = TRUE, lang = "en")
  )
  expect_match(m$svg, "[0-9]+ places off the map")
  expect_match(m$tikz, "places off the map", fixed = TRUE)
  expect_match(m$tikz, "milkflow exit", fixed = TRUE)
  all_in <- flowmap(demo_nodes, demo_flows, boundary = box, style = list(lang = "en"))
  expect_false(grepl("off the map", all_in$svg, fixed = TRUE))
})

test_that("the TikZ picture draws the lines of the categories", {
  m <- flowmap(demo_nodes, demo_flows, tikz = TRUE)
  expect_false(is.null(m$spec$lines))
  expect_match(m$tikz, "\\draw[milkflow line,", fixed = TRUE)
  off <- flowmap(demo_nodes, demo_flows, tikz = TRUE, lines = "off")
  expect_false(grepl("\\draw[milkflow line,", off$tikz, fixed = TRUE))
  expect_match(off$tikz, "\\draw[milkflow corridor,", fixed = TRUE)
})
