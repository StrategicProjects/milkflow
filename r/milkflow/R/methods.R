#' Methods for milkflow objects
#'
#' `format()` and `print()` summarise the accounting of a [flowmap()]: the
#' share of the volume drawn in corridors, kept inside places or groups, left
#' out by the filter and without a path; the number of places and segments
#' (and of junctions, when there are any);
#' in the lines mode, the categories with their share of the volume drawn;
#' the outputs asked for (TikZ, GeoJSON, interactive page), the warnings of the core
#' and the state of the schematic layout.
#'
#' `plot()` shows the SVG in the RStudio Viewer or in the web browser. It uses
#' 'htmltools' when installed and otherwise opens a temporary SVG file with
#' [utils::browseURL()].
#'
#' In 'knitr' and R Markdown documents a milkflow object prints as the SVG,
#' inline, in HTML output; in other formats it prints the summary.
#'
#' @param x A `milkflow` object.
#' @param schematic Use the schematic layout instead of the geographic one.
#' @param ... Not used.
#' @return `format()`: a character vector. `print()` and `plot()`: `x`,
#'   invisibly.
#' @name milkflow-methods
#' @examples
#' m <- flowmap(demo_nodes, demo_flows)
#' print(m)
#' format(m)[1]
#' if (interactive()) plot(m)
NULL

#' @rdname milkflow-methods
#' @export
format.milkflow <- function(x, ...) {
  s <- x$spec
  a <- s$meta$accounting
  pct <- function(v) if (isTRUE(a$total > 0)) sprintf("%5.1f%%", 100 * v / a$total) else "    -"
  num <- function(v) format(v, big.mark = ",", scientific = FALSE, digits = 6)
  out <- c(
    sprintf(
      "<milkflow> %d places (from %d nodes), %d segments, %d width classes",
      as.integer(s$meta$metrics$places), as.integer(s$meta$metrics$input_nodes),
      NROW(s$segments), NROW(s$legend$width_classes)
    ),
    sprintf("Volume: %s in %d pairs (%d routed)", num(a$total), as.integer(a$pairs), as.integer(a$pairs_routed)),
    sprintf("  in corridors   %s", pct(a$routed)),
    sprintf("  internal       %s", pct(a$internal)),
    sprintf("  filtered out   %s", pct(a$filtered)),
    sprintf("  without a path %s", pct(a$unroutable))
  )
  cats <- s$legend$categories
  if (NROW(cats)) {
    drawn <- sum(cats$total)
    lab <- format(cats$label)
    share <- if (drawn > 0) sprintf("%5.1f%%", 100 * cats$total / drawn) else rep("    -", nrow(cats))
    out <- c(
      out,
      sprintf(
        "Lines: %d categories on %d segments%s", nrow(cats), length(unique(s$lines$segment)),
        if (!is.null(s$meta$metrics$line_crossings)) {
          sprintf(", %d crossings at nodes", as.integer(s$meta$metrics$line_crossings))
        } else {
          ""
        }
      ),
      sprintf("  %s %s of the drawn volume", lab, share)
    )
  }
  m <- s$meta$metrics
  if (!is.null(m$junctions)) {
    out <- c(out, sprintf("Junctions: %d (nodes of the skeleton without flows)", as.integer(m$junctions)))
  }
  if (!is.null(m$stretch_mean)) {
    out <- c(out, sprintf("Detour: mean %.2f, max %.2f", m$stretch_mean, m$stretch_max))
  }
  if (!is.null(x$tikz)) out <- c(out, "TikZ: yes")
  if (!is.null(x$geojson)) out <- c(out, "GeoJSON: yes")
  if (!is.null(x$html)) out <- c(out, "Interactive page: yes")
  if (!is.null(x$schematic_svg)) {
    out <- c(out, "Schematic layout: yes")
  } else if (!is.null(x$schematic_error)) {
    out <- c(out, paste("Schematic layout: none -", x$schematic_error))
  }
  w <- s$meta$warnings
  if (length(w)) out <- c(out, paste("Warning:", w))
  out
}

#' @rdname milkflow-methods
#' @export
print.milkflow <- function(x, ...) {
  writeLines(format(x, ...))
  invisible(x)
}

#' @rdname milkflow-methods
#' @export
plot.milkflow <- function(x, schematic = FALSE, ...) {
  svg <- pick_svg(x, schematic)
  if (requireNamespace("htmltools", quietly = TRUE)) {
    print(htmltools::browsable(htmltools::HTML(svg)))
  } else {
    file <- tempfile("milkflow-", fileext = ".svg")
    write_utf8(svg, file)
    utils::browseURL(file)
  }
  invisible(x)
}

#' Write the SVG of a flow map to a file
#'
#' @param x A `milkflow` object from [flowmap()].
#' @param file Path of the file to write.
#' @param schematic Write the schematic layout instead of the geographic one;
#'   an error when there is none.
#' @return `file`, invisibly.
#' @seealso [write_tikz()], [write_html()].
#' @export
#' @examples
#' m <- flowmap(demo_nodes, demo_flows)
#' f <- tempfile(fileext = ".svg")
#' write_svg(m, f)
#' file.size(f) > 0
#' unlink(f)
write_svg <- function(x, file, schematic = FALSE) {
  if (!inherits(x, "milkflow")) abort("`x` must be a milkflow object (see `flowmap()`).")
  scalar_chr(file, "file")
  write_utf8(pick_svg(x, schematic), file)
  invisible(file)
}

#' Write the TikZ picture of a flow map to a file
#'
#' Writes the figure as a bare `tikzpicture`, to be `\input` in a LaTeX
#' document that loads `tikz` (`\usepackage{tikz}`; no other package or TikZ
#' library). The picture is drawn from the same scene as the SVG figure:
#' the same corridors (solid bands, split lanes, rails), the lines of the
#' categories and their connectors, junctions, places, the ends at the
#' edge of a map framed on the boundary, the labels in the same positions,
#' the legend and the honesty line in the language of the style, with the
#' same theme, palette, opacities and corners. The text (labels, title,
#' legend, honesty line) is typeset by LaTeX in the sans-serif family of the
#' document; its placement uses estimated widths, so a document whose sans
#' is much wider than Helvetica may make neighbouring labels touch. Each
#' element has a named TikZ style (`milkflow label`, `milkflow corridor`,
#' `milkflow line`, ...) that the document can redefine with `\tikzset`.
#' Tooltips and the hooks of the interactive page are not written. The
#' picture is 14 cm wide (at most 20 cm tall). Needs `flowmap(..., tikz =
#' TRUE)`.
#'
#' @inheritParams write_svg
#' @param schematic Write the schematic layout instead of the geographic
#'   one; an error when there is none.
#' @return `file`, invisibly.
#' @seealso [write_svg()], [write_html()].
#' @export
#' @examples
#' m <- flowmap(demo_nodes, demo_flows, tikz = TRUE, style = list(theme = "print"))
#' f <- tempfile(fileext = ".tex")
#' write_tikz(m, f)
#' readLines(f, n = 3)
#' unlink(f)
write_tikz <- function(x, file, schematic = FALSE) {
  if (!inherits(x, "milkflow")) abort("`x` must be a milkflow object (see `flowmap()`).")
  scalar_chr(file, "file")
  write_utf8(pick_tikz(x, schematic), file)
  invisible(file)
}

#' Write the GeoJSON of a flow map to a file
#'
#' Writes the figure as one GeoJSON `FeatureCollection`, for a web map
#' (MapLibre, Leaflet, OpenLayers) or a GIS: each paint operation of the
#' figure (bands of the corridors, lines of the categories and their
#' connectors, junctions, places, the ends at the edge of a framed map) is
#' a feature, in paint order (`properties.order`), with its colour, width
#' and what it carries (segment, flows, category, place). Labels, the title
#' and the legend are not written; what a legend needs is in the members of
#' the collection (`categories`, `width_classes`, `honesty`), and
#' `places[].uses` tells which segments and categories the flows of each
#' place use. The coordinates and lengths are in the input's coordinates
#' (`crs_name`), not longitude and latitude unless the input is: reproject
#' before using it as RFC 7946 GeoJSON. Needs `flowmap(..., geojson =
#' TRUE)`.
#'
#' @inheritParams write_svg
#' @param schematic Write the schematic layout instead of the geographic
#'   one; an error when there is none.
#' @return `file`, invisibly.
#' @seealso [write_svg()], [write_tikz()], [write_html()].
#' @export
#' @examples
#' m <- flowmap(demo_nodes, demo_flows, geojson = TRUE)
#' f <- tempfile(fileext = ".geojson")
#' write_geojson(m, f)
#' g <- jsonlite::fromJSON(f, simplifyVector = FALSE)
#' g$type
#' length(g$features)
#' unlink(f)
write_geojson <- function(x, file, schematic = FALSE) {
  if (!inherits(x, "milkflow")) abort("`x` must be a milkflow object (see `flowmap()`).")
  scalar_chr(file, "file")
  write_utf8(pick_geojson(x, schematic), file)
  invisible(file)
}

#' Write the interactive page of a flow map to a file
#'
#' Writes the page made by `flowmap(..., html = TRUE)`: one self-contained
#' HTML file (no network, no external script) with the figure, and the
#' schematic one when there is a layout. Pointing at a place, a segment or
#' a line of a category shows its numbers; clicking one focuses the map on
#' the flows through it. The texts follow `style$lang`.
#'
#' @inheritParams write_svg
#' @return `file`, invisibly.
#' @seealso [write_svg()], [write_tikz()].
#' @export
#' @examples
#' m <- flowmap(demo_nodes, demo_flows, html = TRUE, style = list(lang = "en"))
#' f <- tempfile(fileext = ".html")
#' write_html(m, f)
#' file.size(f) > 0
#' if (interactive()) utils::browseURL(f)
#' unlink(f)
write_html <- function(x, file) {
  if (!inherits(x, "milkflow")) abort("`x` must be a milkflow object (see `flowmap()`).")
  scalar_chr(file, "file")
  if (is.null(x$html)) abort("There is no interactive page: call `flowmap(..., html = TRUE)`.")
  write_utf8(x$html, file)
  invisible(file)
}

pick_tikz <- function(x, schematic) {
  check_flag(schematic, "schematic")
  if (is.null(x$tikz)) abort("There is no TikZ picture: call `flowmap(..., tikz = TRUE)`.")
  if (!schematic) {
    return(x$tikz)
  }
  if (is.null(x$schematic_tikz)) {
    abort(if (!is.null(x$schematic_error)) {
      paste("There is no schematic layout:", x$schematic_error)
    } else {
      "There is no schematic layout: call `flowmap(..., schematic = TRUE, tikz = TRUE)`."
    })
  }
  x$schematic_tikz
}

pick_geojson <- function(x, schematic) {
  check_flag(schematic, "schematic")
  if (is.null(x$geojson)) abort("There is no GeoJSON: call `flowmap(..., geojson = TRUE)`.")
  if (!schematic) {
    return(x$geojson)
  }
  if (is.null(x$schematic_geojson)) {
    abort(if (!is.null(x$schematic_error)) {
      paste("There is no schematic layout:", x$schematic_error)
    } else {
      "There is no schematic layout: call `flowmap(..., schematic = TRUE, geojson = TRUE)`."
    })
  }
  x$schematic_geojson
}

pick_svg <- function(x, schematic) {
  check_flag(schematic, "schematic")
  if (!schematic) {
    return(x$svg)
  }
  if (is.null(x$schematic_svg)) {
    abort(if (!is.null(x$schematic_error)) {
      paste("There is no schematic layout:", x$schematic_error)
    } else {
      "There is no schematic layout: call `flowmap(..., schematic = TRUE)`."
    })
  }
  x$schematic_svg
}

write_utf8 <- function(text, file) {
  con <- file(file, open = "wb")
  on.exit(close(con))
  writeBin(charToRaw(enc2utf8(text)), con)
}

# knitr::knit_print, registered lazily (knitr is in Suggests).
#' @exportS3Method knitr::knit_print
knit_print.milkflow <- function(x, ..., options = NULL) {
  if (knitr::is_html_output()) {
    svg <- sub("^<\\?xml[^>]*>\\s*", "", x$svg)
    knitr::asis_output(paste0("<div class=\"milkflow\">", svg, "</div>"))
  } else {
    knitr::asis_output(paste0("```\n", paste(format(x), collapse = "\n"), "\n```\n"))
  }
}
