# Reference outputs written by the native library (tools/reference, a Rust
# program over milk::pipeline::run_json), read as raw bytes.
ref_path <- function(case, what) test_path("ref", paste0(case, ".", what, ".json"))
ref_text <- function(case, what) {
  f <- ref_path(case, what)
  out <- rawToChar(readBin(f, "raw", file.size(f)))
  Encoding(out) <- "UTF-8"
  out
}

tiny_nodes <- function() {
  data.frame(
    id = c("a", "b", "c", "d"),
    x = c(0, 10, 5, 15.25),
    y = c(0, 0.1, 25 / 3, 9),
    label = c("Alpha", NA, NA, "Delta \"quoted\""),
    stringsAsFactors = FALSE
  )
}
tiny_flows <- function() {
  data.frame(
    origin = c("a", "b", "c", "a", "d"),
    destination = c("b", "c", "d", "d", "a"),
    value = c(5, 1 / 3, 2, 1.1, 7),
    stringsAsFactors = FALSE
  )
}

# The tiny case with categories (ref/lines.input.json): NA is no category.
lines_flows <- function() {
  data.frame(
    origin = c("a", "b", "c", "a", "d", "a", "b"),
    destination = c("b", "c", "d", "d", "a", "b", "a"),
    value = c(5, 1 / 3, 2, 1.1, 7, 2.5, 0.7),
    category = c("car", "bus", NA, "bike", "bus", "bus", "walk"),
    stringsAsFactors = FALSE
  )
}

# The names of the style fields documented in the section "Style" of
# ?flowmap, from the installed help.
documented_style_fields <- function() {
  rd <- tools::Rd_db("milkflow")[["flowmap.Rd"]]
  txt <- paste(as.character(rd), collapse = "")
  start <- regexpr("\\section{Style}{", txt, fixed = TRUE)
  stopifnot(start > 0)
  sec <- substr(txt, start, nchar(txt))
  nxt <- regexpr("\\section{", substr(sec, 2, nchar(sec)), fixed = TRUE)
  if (nxt > 0) sec <- substr(sec, 1, nxt)
  items <- regmatches(sec, gregexpr("\\\\item\\{[^\n]*?\\}\\{", sec, perl = TRUE))[[1]]
  unlist(regmatches(items, gregexpr("(?<=\\\\code\\{)[a-z_]+(?=\\})", items, perl = TRUE)))
}

# The output of the core without its warnings (`meta$warnings` of both
# specs): flows without categories whose pairs repeat are summed with a
# warning that the same flows with categories do not give.
drop_warnings <- function(json) {
  out <- jsonlite::fromJSON(json, simplifyVector = FALSE)
  out$spec$meta$warnings <- NULL
  if (!is.null(out$schematic_spec)) out$schematic_spec$meta$warnings <- NULL
  out
}
