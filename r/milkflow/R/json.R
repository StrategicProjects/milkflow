# A small JSON writer for the input and the options of the core.
#
# jsonlite is used to read the output; the input is written here so that
# numbers are exact: each double is written with the fewest significant
# digits (15, 16 or 17) that read back to the same double, which is what
# the Rust side parses. Strings are UTF-8 with the escapes of RFC 8259.

json_str <- function(x) {
  x <- enc2utf8(as.character(x))
  x <- gsub("\\", "\\\\", x, fixed = TRUE)
  x <- gsub("\"", "\\\"", x, fixed = TRUE)
  x <- gsub("\n", "\\n", x, fixed = TRUE)
  x <- gsub("\r", "\\r", x, fixed = TRUE)
  x <- gsub("\t", "\\t", x, fixed = TRUE)
  ctrl <- setdiff(1:31, c(9L, 10L, 13L))
  if (any(grepl("[\001-\037]", x, useBytes = TRUE))) {
    for (i in ctrl) {
      x <- gsub(intToUtf8(i), sprintf("\\u%04x", i), x, fixed = TRUE)
    }
  }
  paste0("\"", x, "\"")
}

json_num <- function(x) {
  x <- as.double(x)
  out <- formatC(x, digits = 15, format = "g")
  for (d in 16:17) {
    redo <- as.double(out) != x
    if (!any(redo)) break
    out[redo] <- formatC(x[redo], digits = d, format = "g")
  }
  trimws(out)
}

json_bool <- function(x) if (isTRUE(x)) "true" else "false"

# An object from named, already-encoded values; NULL values are dropped.
json_obj <- function(...) {
  v <- list(...)
  v <- v[!vapply(v, is.null, logical(1))]
  paste0("{", paste0(json_str(names(v)), ":", unlist(v), collapse = ","), "}")
}

json_arr <- function(x) paste0("[", paste(x, collapse = ","), "]")

# Rows of an object array, column-wise: `cols` is a named list of encoded
# character vectors of the same length, NA meaning "absent".
json_rows <- function(cols) {
  n <- length(cols[[1]])
  if (n == 0L) {
    return("[]")
  }
  keys <- json_str(names(cols))
  parts <- Map(function(k, v) ifelse(is.na(v), NA_character_, paste0(k, ":", v)), keys, cols)
  m <- do.call(cbind, parts)
  rows <- apply(m, 1L, function(r) paste0("{", paste(r[!is.na(r)], collapse = ","), "}"))
  json_arr(rows)
}

# A named list of scalars and vectors as a JSON object (`style`,
# `schematic_options`, `filter`): a value of length one is a scalar, a
# longer vector an array, and so are the fields named in `arrays`. `what` is
# the name of the argument, for the messages.
json_fields <- function(x, what, arrays = character()) {
  vals <- Map(function(key, v) {
    if (!is.atomic(v) || anyNA(v) || !length(v)) {
      abort(sprintf("`%s$%s` must be a non-missing atomic value.", what, key))
    }
    enc <- if (is.logical(v)) {
      ifelse(v, "true", "false")
    } else if (is.numeric(v)) {
      if (any(!is.finite(v))) abort(sprintf("`%s$%s` must be finite.", what, key))
      json_num(v)
    } else {
      json_str(v)
    }
    if (key %in% arrays || length(v) > 1L) json_arr(enc) else enc
  }, names(x), x)
  do.call(json_obj, vals)
}

is_named_list <- function(x) {
  is.list(x) && !is.null(names(x)) && all(nzchar(names(x))) && !anyDuplicated(names(x))
}

# A style list as a JSON object. `class_widths` and `line_colours` are
# always arrays.
json_style <- function(style) {
  if (!length(style)) {
    return(NULL)
  }
  if (!is_named_list(style)) {
    abort("`style` must be a named list, e.g. `list(title = \"Flows\", accent = \"#1F5AA6\")`.")
  }
  json_fields(style, "style", arrays = c("class_widths", "line_colours"))
}

# The options of the schematic layout, or NULL (the defaults).
json_schematic_options <- function(opts) {
  if (is.null(opts)) {
    return(NULL)
  }
  if (!(is_named_list(opts) || (is.list(opts) && !length(opts)))) {
    abort("`schematic_options` must be a named list, e.g. `list(sector_slack = 2)`.")
  }
  if (!length(opts)) {
    return("{}")
  }
  json_fields(opts, "schematic_options")
}

# The filter: NULL (top-k with `k`), a name, or a list with `kind` and the
# parameters of the filter.
json_filter <- function(filter) {
  if (is.null(filter)) {
    return(NULL)
  }
  if (is.character(filter) && length(filter) == 1L && !is.na(filter)) filter <- list(kind = filter)
  if (!is_named_list(filter) || !is.character(filter$kind) || length(filter$kind) != 1L || is.na(filter$kind)) {
    abort(paste(
      "`filter` must be the name of a filter (\"top_k\", \"dominant\", \"disparity\", \"largest\",",
      "\"share\", \"threshold\") or a list with `kind` and its parameters,",
      "e.g. `list(kind = \"disparity\", alpha = 0.01)`."
    ))
  }
  # `kind` first, as the core writes it back in `params`.
  json_fields(c(filter["kind"], filter[names(filter) != "kind"]), "filter")
}

# The automatic aggregation: NULL (none), a number of places, or a list
# with `to`, `keep` (always sent as an array) and `method` (a string the
# core checks: "ward" or "gravity").
json_aggregate <- function(aggregate) {
  if (is.null(aggregate)) {
    return(NULL)
  }
  if (is.numeric(aggregate) && length(aggregate) == 1L) aggregate <- list(to = aggregate)
  if (!is_named_list(aggregate) || is.null(aggregate$to) ||
      !all(names(aggregate) %in% c("to", "keep", "method"))) {
    abort(paste(
      "`aggregate` must be a number of places, e.g. `30`, or a list with `to` and",
      "optionally `keep` and `method`, e.g.",
      "`list(to = 30, keep = c(\"A\", \"B\"), method = \"gravity\")`."
    ))
  }
  if (!is.null(aggregate$method) &&
      !(is.character(aggregate$method) && length(aggregate$method) == 1L && !is.na(aggregate$method))) {
    abort("`aggregate$method` must be \"ward\" or \"gravity\".")
  }
  check_count(aggregate$to, "aggregate$to")
  if (!is.null(aggregate$keep)) {
    keep <- aggregate$keep
    if (!(is.character(keep) || is.numeric(keep) || is.factor(keep)) || anyNA(keep)) {
      abort("`aggregate$keep` must be a vector of node ids without NA.")
    }
    aggregate$keep <- as.character(keep)
    if (!length(keep)) aggregate$keep <- NULL
  }
  fields <- c("to", if (!is.null(aggregate$keep)) "keep", if (!is.null(aggregate$method)) "method")
  json_fields(aggregate[fields], "aggregate", arrays = "keep")
}
