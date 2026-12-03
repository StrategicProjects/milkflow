test_that("categories give the lines as a long data frame", {
  expect_warning(
    m <- flowmap(tiny_nodes(), lines_flows(), k = 0, max_categories = 3),
    "^2 categories beyond the 2 largest merged into `other`: bike, walk$", class = "milkflow_warning"
  )
  cats <- m$spec$legend$categories
  expect_s3_class(cats, "data.frame")
  expect_identical(cats$id, c("bus", "car", ""))
  expect_identical(cats$label, c("bus", "car", "other"))
  a <- m$spec$meta$accounting
  expect_equal(sum(cats$total), a$routed)

  l <- m$spec$lines
  expect_s3_class(l, "data.frame")
  expect_named(l, c(
    "segment", "position", "category", "label", "flow_ab", "flow_ba", "next_a", "next_b",
    "ends_a", "ends_b"
  ))
  # What a line stops at its ends is part of what it carries.
  expect_true(all(l$ends_a >= 0 & l$ends_b >= 0))
  expect_true(all(pmax(l$ends_a, l$ends_b) <= (l$flow_ab + l$flow_ba) * (1 + 1e-9)))
  expect_true(any(l$ends_a + l$ends_b > 0))
  expect_true(all(l$segment %in% m$spec$segments$id))
  expect_true(all(l$category %in% cats$id))
  expect_type(l$next_a, "list")
  expect_true(all(unlist(c(l$next_a, l$next_b)) %in% m$spec$segments$id))
  # Positions run 1, 2, ... within each segment.
  expect_true(all(tapply(l$position, l$segment, function(p) identical(p, seq_along(p)))))
  # The lines of a segment add up to its flows (invariant M7).
  seg <- m$spec$segments
  i <- match(seg$id, sort(unique(l$segment)))
  expect_equal(as.vector(tapply(l$flow_ab, l$segment, sum))[i], seg$flow_ab)
  expect_equal(as.vector(tapply(l$flow_ba, l$segment, sum))[i], seg$flow_ba)
  # The segments themselves keep no list of lines.
  expect_false("lines" %in% names(seg))
  expect_identical(m$spec$meta$params$lines, "auto")
  expect_equal(m$spec$meta$params$max_categories, 3)
})

test_that("`category` picks the column; `lines = \"off\"` ignores it", {
  f <- lines_flows()
  names(f)[4] <- "mode"
  a <- suppressWarnings(flowmap(tiny_nodes(), f, k = 0, max_categories = 3, category = "mode"))
  b <- suppressWarnings(flowmap(tiny_nodes(), lines_flows(), k = 0, max_categories = 3))
  expect_identical(a$json, b$json)
  # Without the argument, a column named otherwise is not a category (and
  # the pair a -> b, given twice, is summed with a warning).
  expect_warning(
    expect_null(flowmap(tiny_nodes(), f, k = 0)$spec$lines),
    "1 repeated flow", class = "milkflow_warning"
  )
  off <- flowmap(tiny_nodes(), lines_flows(), k = 0, lines = "off")
  none <- suppressWarnings(flowmap(tiny_nodes(), lines_flows()[1:3], k = 0))
  expect_identical(drop_warnings(off$json), drop_warnings(none$json))
  expect_identical(off$svg, none$svg)
  expect_null(off$spec$lines)
  expect_null(off$spec$legend$categories)
  # Factors and numbers are categories too.
  f$mode <- factor(f$mode)
  expect_identical(suppressWarnings(flowmap(tiny_nodes(), f, k = 0, max_categories = 3, category = "mode"))$json, b$json)
  expect_error(flowmap(tiny_nodes(), f, category = "purpose"), "no column `purpose`")
})

test_that("max_categories merges the smallest into other and is checked", {
  expect_warning(one <- flowmap(demo_nodes, demo_flows, max_categories = 1), class = "milkflow_warning")
  expect_identical(one$spec$legend$categories$label, "other")
  expect_warning(two <- flowmap(demo_nodes, demo_flows, max_categories = 2), "leisure, study", class = "milkflow_warning")
  expect_identical(two$spec$legend$categories$label, c("work", "other"))
  expect_error(flowmap(demo_nodes, demo_flows, max_categories = 0), "between 1 and 64", class = "milkflow_error")
  expect_error(flowmap(demo_nodes, demo_flows, max_categories = 65), "between 1 and 64", class = "milkflow_error")
  expect_error(flowmap(demo_nodes, demo_flows, max_categories = 2.5), "whole number")
  expect_error(flowmap(demo_nodes, demo_flows, lines = "on"), "should be one of")
})

test_that("print shows the categories", {
  m <- flowmap(demo_nodes, demo_flows)
  f <- format(m)
  expect_true(any(grepl("^Lines: 3 categories on [0-9]+ segments, [0-9]+ crossings at nodes$", f)))
  expect_true(any(grepl("^  work +[0-9.]+% of the drawn volume$", f)))
  expect_false(any(grepl("^Lines", format(flowmap(demo_nodes, demo_flows, lines = "off")))))
})
