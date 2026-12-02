# Synthetic example data: invented towns on a plane, with gravity-model
# commuting flows. Nothing here describes a real place.
# Run from the package root: Rscript data-raw/demo.R
set.seed(20261201)
syll <- c("ar", "bel", "cor", "dal", "en", "fal", "gor", "hal", "ir", "jun",
          "kel", "lor", "mar", "nor", "ost", "pal", "quin", "ros", "sal", "tor")
name <- function() {
  s <- paste0(sample(syll, 2), collapse = "")
  paste0(toupper(substr(s, 1, 1)), substr(s, 2, nchar(s)))
}
centres <- data.frame(district = c("North", "Coast", "Valley"),
                      cx = c(30000, 75000, 45000), cy = c(55000, 35000, 15000))
towns <- do.call(rbind, lapply(seq_len(nrow(centres)), function(i) {
  n <- c(9, 8, 7)[i]
  data.frame(x = round(centres$cx[i] + rnorm(n, 0, 9000)),
             y = round(centres$cy[i] + rnorm(n, 0, 7000)),
             district = centres$district[i])
}))
towns$population <- round(exp(rnorm(nrow(towns), 9.5, 0.9)), -2)
towns$population[c(1, 10, 18)] <- c(240000, 410000, 150000) # three hubs
labels <- character()
while (length(labels) < nrow(towns)) labels <- unique(c(labels, name()))
towns$label <- labels
towns$id <- sprintf("T%02d", seq_len(nrow(towns)))
demo_nodes <- towns[, c("id", "label", "x", "y", "population", "district")]

d <- as.matrix(dist(towns[, c("x", "y")])) / 1000 # km
grav <- outer(towns$population^0.9, towns$population^0.7) / (d + 5)^2.2
diag(grav) <- 0
pairs <- which(grav > 0, arr.ind = TRUE)
v <- grav[pairs]
keep <- order(v, decreasing = TRUE)[1:180]
demo_flows <- data.frame(
  origin = towns$id[pairs[keep, 1]],
  destination = towns$id[pairs[keep, 2]],
  value = round(v[keep] / max(v) * 5000)
)
demo_flows <- demo_flows[demo_flows$value > 0, ]
# Trips within each town (internal volume).
demo_flows <- rbind(demo_flows, data.frame(
  origin = towns$id[1:3], destination = towns$id[1:3], value = c(1200, 300, 150)
))
demo_flows <- demo_flows[order(demo_flows$origin, demo_flows$destination), ]

# Trip purposes, for the lines mode: each pair is split among three
# purposes with shares drawn once per pair (a second, fixed seed, so the
# towns and the totals above do not depend on this step). The total of
# each pair is unchanged; parts that round to zero are dropped.
set.seed(20261203)
purposes <- c("work", "study", "leisure")
parts <- lapply(seq_len(nrow(demo_flows)), function(i) {
  v <- demo_flows$value[i]
  p <- stats::rgamma(3, shape = c(6, 2.5, 1.5))
  n <- floor(v * p / sum(p))
  n[3] <- v - n[1] - n[2]
  data.frame(origin = demo_flows$origin[i], destination = demo_flows$destination[i],
             value = n, category = purposes)
})
demo_flows <- do.call(rbind, parts)
demo_flows <- demo_flows[demo_flows$value > 0, ]
demo_flows <- demo_flows[order(demo_flows$origin, demo_flows$destination,
                               match(demo_flows$category, purposes)), ]
rownames(demo_flows) <- NULL
rownames(demo_nodes) <- NULL

# A coastline-like outline around the towns.
ang <- seq(0, 2 * pi, length.out = 41)
r <- 1 + 0.08 * sin(5 * ang)
demo_boundary <- unname(cbind(round(52000 + 52000 * r * cos(ang)),
                              round(36000 + 40000 * r * sin(ang))))
demo_boundary[41, ] <- demo_boundary[1, ]
save(demo_nodes, file = "data/demo_nodes.rda", compress = "xz", version = 2)
save(demo_flows, file = "data/demo_flows.rda", compress = "xz", version = 2)
save(demo_boundary, file = "data/demo_boundary.rda", compress = "xz", version = 2)
