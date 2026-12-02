library(milkflow)

nodes <- data.frame(
  id    = c("centro", "porto", "serra", "olaria"),
  x     = c(0, 3200, -3800, -400),
  y     = c(0, -1400, 3600, -3900),
  label = c("Centro", "Porto", "Serra", "Olaria")
)
flows <- data.frame(
  origin      = c("serra", "porto", "olaria", "centro", "serra"),
  destination = c("centro", "centro", "centro", "porto", "porto"),
  value       = c(410, 260, 180, 90, 35)
)
m <- flowmap(nodes, flows, k = 2)
write_svg(m, "mapa.svg")
m  # the accounting: in corridors, internal, filtered, without a path
