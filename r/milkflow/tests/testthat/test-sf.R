test_that("sf points in a projected CRS are accepted", {
  skip_if_not_installed("sf")
  pts <- sf::st_as_sf(demo_nodes, coords = c("x", "y"), crs = 31985)
  m <- flowmap(pts, demo_flows)
  plain <- flowmap(demo_nodes, demo_flows, crs = "EPSG:31985", units = "metre")
  expect_identical(m$svg, plain$svg)
  expect_identical(m$spec$crs, "EPSG:31985")

  ring <- sf::st_sfc(sf::st_polygon(list(demo_boundary)), crs = 31985)
  b <- flowmap(pts, demo_flows, boundary = ring)
  expect_length(b$spec$boundary, 1L)
})

test_that("lon/lat and missing CRS are refused with a clear message", {
  skip_if_not_installed("sf")
  ll <- sf::st_as_sf(data.frame(id = c("a", "b"), x = c(-35, -34.9), y = c(-8, -8.1)), coords = c("x", "y"), crs = 4326)
  f <- data.frame(origin = "a", destination = "b", value = 1)
  expect_error(flowmap(ll, f), "longitude/latitude")
  none <- sf::st_as_sf(data.frame(id = c("a", "b"), x = c(0, 1), y = c(0, 1)), coords = c("x", "y"))
  expect_error(flowmap(none, f), "no CRS")
  lines <- sf::st_as_sf(data.frame(id = "a"), geometry = sf::st_sfc(sf::st_linestring(rbind(c(0, 0), c(1, 1))), crs = 31985))
  expect_error(flowmap(lines, f), "POINT")
})
