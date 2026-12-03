# One valid value for each style field of the core. The R side keeps no list
# of the fields: this one is only for the test.
style_sample <- list(
  title = "All the fields", theme = "dark", palette = "blue", accent = "#123456",
  background = "#202020", corridor_opacity = 0.9, context_opacity = 0.5,
  directions = "split", direction_colours = TRUE, stroke = "rails",
  rail_width = 1.2, rail_gap = 1, max_rails = 4, corners = "smooth",
  corner_radius = 8, fade = 0.4, place_shape = "square", exits = "dashed", class_widths = c(1, 2, 4, 7, 11),
  radius_min = 2, radius_max = 10, font_size = 10, max_labels = 10,
  key_labels = 5, width = 800, height = 600, margin = 30, frame_on_boundary = TRUE,
  lines = "off", line_width = "flow", line_colours = c("#123", "#456789"), lang = "en"
)

test_that("every documented style field is accepted by the core", {
  documented <- documented_style_fields()
  expect_gt(length(documented), 20)
  expect_identical(setdiff(documented, names(style_sample)), character())
  m <- flowmap(demo_nodes, demo_flows,
    boundary = demo_boundary, schematic = TRUE, tikz = TRUE,
    style = style_sample[documented]
  )
  expect_s3_class(m, "milkflow")
  expect_match(m$svg, "All the fields", fixed = TRUE)
  # Each field alone, so that a field the core ignored would still parse.
  for (f in documented) {
    expect_s3_class(flowmap(demo_nodes, demo_flows, style = style_sample[f]), "milkflow")
  }
  # A one-element class_widths or line_colours is still an array.
  expect_s3_class(flowmap(demo_nodes, demo_flows, style = list(class_widths = 3)), "milkflow")
  expect_s3_class(flowmap(demo_nodes, demo_flows, style = list(line_colours = "#123456")), "milkflow")
})

test_that("the lines are drawn, unless style$lines is off", {
  m <- flowmap(demo_nodes, demo_flows)
  expect_match(m$svg, "class=\"line\"", fixed = TRUE)
  off <- flowmap(demo_nodes, demo_flows, style = list(lines = "off"))
  expect_no_match(off$svg, "class=\"line\"", fixed = TRUE)
  expect_identical(off$spec$lines, m$spec$lines)
  # A colour per category, in the order of the legend.
  red <- flowmap(demo_nodes, demo_flows, style = list(line_colours = "#FF0000"))
  expect_match(red$svg, "#FF0000", ignore.case = TRUE)
  expect_error(
    flowmap(demo_nodes, demo_flows, style = list(line_colours = "red")),
    "^`style\\$line_colours`: \"red\" is not a colour", class = "milkflow_error"
  )
  # The language of the fixed texts.
  pt <- flowmap(demo_nodes, demo_flows, lines = "off")
  en <- flowmap(demo_nodes, demo_flows, lines = "off", style = list(lang = "en"))
  expect_false(identical(pt$svg, en$svg))
})

test_that("an unknown or invalid style field is a clear error", {
  expect_error(
    flowmap(demo_nodes, demo_flows, style = list(colour = "red")),
    "^`style`: unknown field `colour`, expected one of .*`theme`.*See the section \"Style\" of \\?flowmap\\.$",
    class = "milkflow_error"
  )
  expect_error(
    flowmap(demo_nodes, demo_flows, style = list(title = "São \",\"x\":", theme = "neon")),
    "^`style\\$theme`: unknown variant `neon`", class = "milkflow_error"
  )
  expect_error(
    flowmap(demo_nodes, demo_flows, style = list(title = "Ação", rail_width = 0)),
    "^`style\\$rail_width`: 0 must be positive", class = "milkflow_error"
  )
  expect_error(
    flowmap(demo_nodes, demo_flows, style = list(max_rails = 0)),
    "^`style\\$max_rails`: must be at least 1", class = "milkflow_error"
  )
  expect_error(flowmap(demo_nodes, demo_flows, style = list(title = NA)), "non-missing")
})

test_that("the documented style fields are the ones of the core", {
  # A drift check for development: when the core gains a field, document it
  # in ?flowmap. Not run on CRAN, where the vendored core is the one the
  # documentation was written for.
  skip_on_cran()
  err <- tryCatch(flowmap(demo_nodes, demo_flows, style = list(no_such_field = 1)), error = conditionMessage)
  list_part <- sub("\\. See the section.*$", "", sub("^.*expected one of ", "", err))
  known <- regmatches(list_part, gregexpr("(?<=`)[a-z_]+(?=`)", list_part, perl = TRUE))[[1]]
  expect_gt(length(known), 20)
  expect_setequal(documented_style_fields(), known)
})
