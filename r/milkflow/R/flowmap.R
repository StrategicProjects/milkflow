#' Draw a simplified flow map
#'
#' Aggregates, filters and routes origin-destination flows through a few
#' shared corridors, in the style of a transit map, and draws the result as
#' SVG (and, on request, TikZ, GeoJSON and an interactive HTML page). Optionally also
#' computes a schematic (octilinear) layout, and splits each corridor into
#' one line per category of the flows.
#'
#' The pipeline is the one of the Rust core of the package (the crate
#' 'milkflow', `pipeline::run_json`): the same input and options give the
#' same bytes in R, in Rust and in the other bindings.
#'
#' @section Filters:
#' The corridors are designed by a subset of the pairs, chosen by a filter;
#' the other pairs are then routed on those corridors (with `represent =
#' "all"`) or left out (`"design"`). Without `filter`, each place keeps its
#' `k` largest outgoing and incoming pairs (`"top_k"`). `filter` is the name
#' of a filter or a list with `kind` and its parameters:
#' \describe{
#'   \item{`"top_k"`}{the `k` largest pairs of each place, outgoing and
#'     incoming (`list(kind = "top_k", k = 5)`; without `k`, the argument
#'     `k`; `0` keeps every pair);}
#'   \item{`"dominant"`}{the dominant flows of Nystuen and Dacey (1961): the
#'     largest flow of each place, when it goes to a larger place (size =
#'     the volume arriving there); a forest whose roots are the centres of
#'     the nodal regions;}
#'   \item{`"disparity"`}{the disparity backbone of Serrano, Boguna and
#'     Vespignani (2009): the pairs significant for their origin or their
#'     destination at level `alpha` (between 0 and 1, default 0.05);}
#'   \item{`"largest"`}{the `n` largest pairs (`n` required);}
#'   \item{`"share"`}{the largest pairs until they cover the fraction
#'     `share` (0 to 1, required) of the volume;}
#'   \item{`"threshold"`}{the pairs whose value is at least `min`
#'     (required).}
#' }
#' The argument `k` only applies to `"top_k"`: giving another `k` than the
#' default next to another filter is an error. With `filter`, the
#' parameters recorded in `x$spec$meta$params` hold the filter instead of
#' `k`.
#'
#' A sparse filter (any but `"top_k"`) with `represent = "all"` routes every
#' pair on corridors that only a few pairs designed: when the largest detour
#' (`x$spec$meta$metrics$stretch_max`) is above 4, the core says so in a
#' warning, which suggests `represent = "design"`.
#'
#' @section Groups and levels:
#' With `group`, the nodes are merged into their groups before anything
#' else: a group becomes one place, at the weighted centroid of its members,
#' and the flows inside it become its internal volume. A node whose group is
#' `NA` stays a place of its own.
#'
#' `group` names a column of `nodes`. The same table can hold the groups of
#' several nested levels (say a column `district` and a column `region`),
#' and each call draws the level it names: `flowmap(nodes, flows, group =
#' "district")`, then `group = "region"`. The column is passed to the core
#' as that level of the nodes' `groups` (in JSON, `"groups": {"region":
#' "Upland"}` and the option `"group": "region"`), and
#' `x$spec$meta$params$group` records the name of the level. At every level
#' the accounting closes (`total = routed + internal + filtered +
#' unroutable`); when the levels nest, the internal volume can only grow
#' from a level to the coarser one. Nesting is not checked.
#'
#' `group = TRUE` takes the column `"group"` and passes it as the single
#' `group` field of the core's nodes (`params$group` is then `TRUE`): the
#' figure is the same as with `group = "group"`, only the parameters
#' recorded differ.
#'
#' @section Automatic aggregation:
#' Without groups of your own, `aggregate = 30` merges neighbouring places
#' until 30 remain besides the isolated ones. The mass of a place is the
#' volume that starts or ends at it (a flow from a place to itself counts at
#' both ends). Neighbours are near: edges of the Delaunay triangulation of
#' the places that are Gabriel edges (they do not jump over another place)
#' and no longer than 4 times the median of those edges, contracted after
#' each merge. Two methods choose each merge:
#'
#' - `method = "ward"` (the default) merges the pair of neighbouring groups
#'   of least `m_a * m_b / (m_a + m_b) * d^2`, `m` their masses and `d` the
#'   distance between their mass-weighted centroids: compact groups of
#'   similar weight, and two heavy places very close to each other (Recife
#'   and Olinda) merge early.
#' - `method = "gravity"`: the group of smallest mass joins the neighbouring
#'   group of largest `mass / distance^2`, the distance measured between the
#'   two representatives: heavy neighbouring places stay apart to the end,
#'   while the light interior becomes a few large groups.
#'
#' A place without a near neighbour (an island, a capital of another state)
#' stays alone and does not count in `to`; when no merge is left before `to`
#' the call stops there. Both are reported in `x$spec$meta$warnings`, and the
#' classes of width are then fitted to the segments between the other places.
#' Each group is drawn at, and named after, its member of largest mass (its
#' representative), so the map keeps real names at real places; the
#' centroids only serve the choice. Ties are broken by mass and then by id,
#' and the result does not depend on the order of the rows.
#'
#' `aggregate = list(to = 30, keep = c("2611606", "2607901"))` protects the
#' nodes of `keep`: they are never absorbed (they may absorb others, and
#' then represent their group), and two of them never merge. `to` must be at
#' least 1 and at least the number of nodes in `keep`. With `to` at least
#' the number of places nothing is merged and the output is byte for byte
#' that of a call without `aggregate`; otherwise
#' `x$spec$meta$params$aggregate` records the option (with its method) and
#' `x$spec$meta$aggregation$members` lists, for each place that stands for
#' several nodes, their ids (the interactive page shows their names). As
#' with `group`, the flows inside a group become its internal volume, the
#' accounting closes and `members` counts the nodes. `aggregate` and `group`
#' cannot be combined.
#'
#' Both methods are spatial: they ignore who exchanges flow with whom.
#' `ward` may, at an intermediate `to`, elect a minor centre as the
#' representative of a compact piece of the interior; `gravity` keeps large
#' neighbours apart and draws a small place into the heavy place near it
#' even when its flows go elsewhere. There are no zoom levels: another `to`
#' is another call.
#'
#' @section Warnings:
#' The core reports what it changed in the input without refusing it
#' (repeated pairs summed, nodes at the same point merged, categories merged
#' into `"other"`, a schematic layout found only with a looser rule, long
#' detours with a sparse filter, see "Filters") in `x$spec$meta$warnings` (and
#' `x$schematic_spec$meta$warnings`). `flowmap()` signals them once, as one R
#' warning of class `milkflow_warning` (one line per warning of the core),
#' and `print()` lists them again; [flowmap_json()] and [new_milkflow()]
#' never warn.
#'
#' @section Coordinates:
#' Coordinates must be **planar** (projected), in a unit such as metres:
#' the core measures lengths with Euclidean distance. Longitude and latitude
#' are refused when `nodes` is an `sf` object; with a plain data frame it is
#' up to the caller (project first, e.g. with `sf::st_transform()`).
#'
#' @section Accounting:
#' Every unit of flow ends in exactly one bucket: drawn in a corridor
#' (`routed`), inside a place or group (`internal`), left out by the filter
#' (`filtered`) or without a path in the skeleton (`unroutable`). The print
#' method reports the shares; the numbers are in `x$spec$meta$accounting`.
#'
#' @section Lines (categories):
#' When the flows have a category (`category`, by default the column
#' `"category"` when there is one) and `lines = "auto"`, each segment is
#' split into one *line* per category that crosses it, as on a transit map:
#' the core orders the lines along the corridors so that they cross as
#' little as possible, and continues each line from one segment to the next.
#' At most `max_categories` categories are kept, `"other"` included: the
#' smallest ones, and the flows without a category (`NA` or `""`), go to
#' `"other"`. The routing, the accounting and the width classes do not
#' change: the lines are a finer account of the same corridors.
#'
#' The lines are returned in the specification, as two data frames:
#' \describe{
#'   \item{`x$spec$legend$categories`}{one row per category: `id` (the
#'     category, `""` for `"other"`), `label` and `total` (the volume drawn
#'     in corridors);}
#'   \item{`x$spec$lines`}{one row per line of a segment, the long format:
#'     `segment` (the `id` of the segment in `x$spec$segments`), `position`
#'     (1 is the leftmost line for a traveller going from end `a` to end
#'     `b` of the segment), `category` and `label` (as in the legend),
#'     `flow_ab`, `flow_ba` (the volume of the category in each direction),
#'     `next_a`, `next_b`: list columns with the `id`s of the segments
#'     the line continues into at end `a` and at end `b` (empty where it
#'     ends), and `ends_a`, `ends_b`: the volume of the line whose pairs
#'     start or end at end `a` / end `b` (0 where everything goes
#'     through; a line may both continue and stop at a place).}
#' }
#' Without categories, or with `lines = "off"`, both are `NULL` and the
#' output is the one of a run without categories.
#'
#' The SVG figure and the interactive page draw the lines: each segment
#' becomes a bundle of parallel lines, one colour per category (a palette
#' safe for colour-blind readers, `"other"` in grey), joined from one
#' segment to the next at the nodes, with a legend of the categories. The
#' style fields `lines`, `line_width` and `line_colours` (section "Style")
#' control them; `style = list(lines = "off")` draws the corridors as one
#' band while keeping the lines in the specification. The TikZ figure is
#' drawn from the same scene as the SVG, lines included (see
#' [write_tikz()]). `x$spec$meta$metrics$line_crossings` counts the
#' crossings of the lines at the nodes.
#'
#' @section Junctions:
#' With `skeleton_source = "input"` (corridors given by the user, such as a
#' road or transit network), the network may have nodes where no flow
#' starts or ends: crossroads and forks. A node of the user's skeleton with
#' no flow of its own and at least one drawn segment is a *junction*: its
#' `kind` in `x$spec$nodes` is `"junction"` (otherwise `"place"`), its size,
#' internal volume and residuals are 0, and the figures draw it as a small
#' dot, never as a place, and without a label.
#' `x$spec$meta$metrics$junctions` counts them (absent without junctions).
#' With the Delaunay skeleton every node is a place.
#'
#' @section Style:
#' `style` is a named list passed to the core as a JSON object; every field
#' is optional and an unknown name is an error that lists the fields the
#' core knows. Lengths are SVG pixels; the canvas and the symbols are then
#' fitted to each drawing. The TikZ figure follows the same style (it is
#' drawn from the same scene as the SVG). Colours are `"#RRGGBB"` (or any
#' SVG colour; the TikZ figure needs `"#RRGGBB"` or `"#RGB"` and otherwise
#' takes the theme's colour, with a note in the picture). The
#' fields of this version:
#' \describe{
#'   \item{`title`}{text above the map (default none);}
#'   \item{`theme`}{colour scheme: `"light"` (default), `"dark"`, `"print"`
#'     (greys only) or `"basemap"` (no background, to lay over a base map);}
#'   \item{`palette`}{a named accent tuned to the theme: `"red"`, `"blue"`,
#'     `"green"`, `"amber"`, `"purple"` or `"graphite"` (default: the
#'     theme's own accent);}
#'   \item{`accent`, `background`}{explicit colours of the corridors and of
#'     the paper (also halos and casings); they win over `theme` and
#'     `palette`;}
#'   \item{`corridor_opacity`}{opacity of the corridors, as one group
#'     (default 1, or 0.85 with `"basemap"`);}
#'   \item{`context_opacity`}{opacity of the boundary (default 1);}
#'   \item{`directions`}{`"sum"` (default: one band per segment, as wide as
#'     the class of its total) or `"split"` (one lane per direction, keeping
#'     to the right);}
#'   \item{`direction_colours`}{with `directions = "split"`, one colour per
#'     direction (towards / away from the main place) instead of the accent
#'     (default `FALSE`);}
#'   \item{`stroke`}{`"solid"` (default) or `"rails"` (class `c` drawn as
#'     `c + 1` thin parallel rails; not combined with split lanes);}
#'   \item{`rail_width`, `rail_gap`, `max_rails`}{width of a rail (default
#'     1.6, positive), gap between rails (1.5, at least 0) and the largest
#'     number of rails (8, at least 1);}
#'   \item{`corners`}{`"round"` (default), `"mitre"` (mitred joins, square
#'     junctions) or `"smooth"` (the bends inside a segment's path become
#'     arcs) or `"bevel"` (the bends are cut by a straight piece);}
#'   \item{`corner_radius`}{radius of the bends with `corners = "smooth"`, size of the cut with `"bevel"`
#'     (default 12, at least 0);}
#'   \item{`fade`}{fading by volume, 0 to 0.9 (default 0): the segments
#'     fade towards the paper, the largest not at all;}
#'   \item{`place_shape`}{symbol of a place: `"circle"` (default) or
#'     `"square"`;}
#'   \item{`exits`}{with `frame_on_boundary`, how a segment cut at the edge
#'     of the map ends past the boundary: `"fade"` (default, each line
#'     fades into the paper), `"dashed"` (each line goes on dashed) or
#'     `"arrow"` (an arrowhead);}
#'   \item{`class_widths`}{stroke width of each width class, thinnest first
#'     (default `c(1.5, 3, 5.5, 9, 14)`); always sent as an array;}
#'   \item{`radius_min`, `radius_max`}{radius of the smallest and of the
#'     largest place (default 3 and 11);}
#'   \item{`font_size`}{size of an ordinary label (default 11; in TikZ,
#'     scaled with the picture, in the sans-serif family of the document);}
#'   \item{`max_labels`, `key_labels`}{how many places get a label (default
#'     30), by decreasing volume, and how many of the first ones may get a
#'     leader line when there is no room next to the place (default 12);}
#'   \item{`width`, `height`, `margin`}{the canvas the fitting starts from
#'     (default 900 by 700, at most; margin 40);}
#'   \item{`frame_on_boundary`}{frame the map on the boundary alone, so that
#'     the region fills the canvas even when some places lie far outside it
#'     (default `FALSE`). Nothing is cut silently: the places outside the
#'     frame are not drawn and the honesty line counts them ("2 places off
#'     the map"), and a segment towards one of them is cut at the edge of
#'     the map and ends there as `exits` says;}
#'   \item{`lines`}{in the lines mode, `"auto"` (default) draws one line per
#'     category, `"off"` the corridors as one band (the lines stay in the
#'     specification);}
#'   \item{`line_width`}{width of the lines: `"fixed"` (default: every line
#'     as wide as the second width class, so that a corridor is as wide as
#'     its number of lines, as on a metro map) or `"flow"` (the width of the
#'     corridor's class shared among its lines by their volume);}
#'   \item{`line_colours`}{the colour of each category's line, in the order
#'     of `x$spec$legend$categories`, as `"#RRGGBB"` or `"#RGB"` (anything
#'     else is an error); the categories beyond the vector take the
#'     palette; always sent as an array;}
#'   \item{`lang`}{the language of the fixed texts of the SVG figure and of
#'     the page and of the TikZ figure (legend, honesty line, tooltips,
#'     number format): `"pt"`
#'     (Brazilian Portuguese, default), `"en"`, `"es"` or `"fr"`.}
#' }
#' Later versions of the core may add fields; the R side does not keep a
#' list of them, so they work here as soon as the core knows them. A value
#' of length one is a JSON scalar, a longer vector an array.
#'
#' @param nodes A data frame of places, one row per node, with an id and
#'   planar coordinates; or an `sf` object of points in a projected CRS.
#' @param flows A data frame of flows, one row per origin-destination pair
#'   (and category), with a non-negative value. Duplicate pairs are summed;
#'   flows from a node to itself count as internal.
#' @param ... Must be empty; the arguments after it must be named.
#' @param skeleton Optional corridors given by the user: a data frame or
#'   matrix whose first two columns are node ids. Used with
#'   `skeleton_source = "input"`; its nodes without flows become junctions
#'   (see the section "Junctions").
#' @param boundary Optional background outline, in the coordinates of the
#'   nodes: a two-column numeric matrix (one polyline), a list of them, or an
#'   `sf`/`sfc` object of lines or polygons.
#' @param crs,units Optional text recorded in the output (e.g. `"EPSG:31985"`,
#'   `"m"`). Taken from `nodes` when it is an `sf` object.
#' @param group Aggregate the nodes into groups before routing: `FALSE` (no
#'   aggregation), the name of a column of `nodes` that holds the group of
#'   each node at some level (`NA`: the node stays alone), or `TRUE` (the
#'   column `"group"`). See the section "Groups and levels".
#' @param aggregate Optional automatic aggregation (see the
#'   section "Automatic aggregation"): the number of places, e.g. `30`, or a
#'   list with `to`, `keep` (ids of nodes never absorbed) and `method`
#'   (`"ward"`, the default, or `"gravity"`), e.g.
#'   `list(to = 30, keep = "2611606", method = "gravity")`. `NULL` (default):
#'   none. Not with `group`.
#' @param k Pairs per place that design the corridors (the `k` largest
#'   outgoing and incoming); `0` uses every pair. Only for the default
#'   filter, `"top_k"`.
#' @param filter Optional filter of the pairs that design the corridors
#'   (see the section "Filters"): the name of a filter, e.g. `"dominant"`,
#'   or a list with `kind` and its parameters, e.g. `list(kind =
#'   "disparity", alpha = 0.01)`. `NULL` (default): the `k` largest pairs of
#'   each place.
#' @param mu Weight of the detours against the ink, in units of a reference
#'   scale: larger values keep more segments.
#' @param max_stretch Optional largest detour (path length over straight
#'   distance) allowed to a design pair.
#' @param skeleton_source Where the corridors come from: the Delaunay
#'   triangulation of the places, pruned (`"delaunay"`), or `skeleton`
#'   (`"input"`).
#' @param represent Which pairs are drawn: all of them (`"all"`) or only those
#'   that designed the corridors (`"design"`).
#' @param schematic Also compute the schematic (octilinear) layout. Runs of
#'   nodes with two segments (stations along a line) are laid out as one
#'   path between their ends, with the nodes set along it; the number of
#'   such chains is in `x$schematic_spec$meta$params$schematic$chains`. When
#'   no valid layout is found the geographic map still stands and the
#'   reason is in `$schematic_error`.
#' @param schematic_options Optional named list of options of the schematic
#'   layout, passed to the core as a JSON object (an unknown name is an
#'   error): `sector_slack` (largest deviation of a port from the geographic
#'   direction, in sectors of 45 degrees, 0 to 4, default 1),
#'   `fallback_slack` (the slack tried when no layout satisfies
#'   `sector_slack`, with a warning; 0 to 4, default none), `spacing` (least
#'   distance between two nodes of average degree, as a fraction of the
#'   square root of the area per node, 0 to 4, default 0.5), `bridge_cap` (long segments are shortened to this many
#'   times the 90th percentile of the lengths; 0 never, or 1 to 100, default
#'   1), `spread` (0 keeps the geography, 1 places the nodes by rank; 0 to
#'   1, default 0) and the weights `w_length`, `w_bend`, `w_bend_flow`,
#'   `w_displacement` (0 to 1000; defaults 0.5, 3, 4, 1); and `pin`
#'   (`TRUE` keeps every node at its geographic position and only bends the
#'   segments to 0, 45 and 90 degrees, over the boundary: closer to the map,
#'   without the guarantees of the grid layout; default `FALSE`) and
#'   `orthogonal` (with `pin = TRUE`: horizontal and vertical pieces alone,
#'   no diagonals; default `FALSE`).
#' @param tikz Also write the figures as TikZ pictures (a bare
#'   `tikzpicture`, for a LaTeX document that loads `tikz`), in `$tikz` and
#'   `$schematic_tikz`; see [write_tikz()].
#' @param geojson Also write the figures as GeoJSON, in `$geojson` and
#'   `$schematic_geojson`: each paint operation of the figure in paint
#'   order, in the input's coordinates (reproject before using it as RFC 7946
#'   longitude and latitude); `places[].uses` tells which segments and
#'   categories the flows of each place use. See [write_geojson()].
#' @param html Also write the interactive page (one self-contained HTML
#'   file, without network: the figures, a focus on each place, segment and
#'   line, and the numbers in tooltips), in `$html`; see [write_html()].
#' @param lines `"auto"`: one line per category when the flows have
#'   categories (see the section "Lines"); `"off"`: ignore the categories.
#' @param max_categories The largest number of categories, `"other"`
#'   included, from 1 to 64; the smallest categories beyond it are merged
#'   into `"other"`.
#' @param style A named list of drawing options passed to the core, e.g.
#'   `list(title = "Commuting", theme = "dark", corners = "smooth")`. See the
#'   section "Style" for the fields; unknown names are an error.
#' @param id,x,y Column names in `nodes` (`x` and `y` are ignored for `sf`).
#' @param origin,destination,value Column names in `flows`.
#' @param category Optional column name in `flows`: the category of each
#'   flow (character, factor or numeric; `NA` means none). `NULL` uses the
#'   column `"category"` when it exists. See the section "Lines".
#' @param label,weight Optional column names in `nodes`: the text drawn next
#'   to a place (default: its id) and the weight of a node when its group's
#'   position is averaged (default: its volume). `NULL` uses the columns
#'   `"label"` and `"weight"` when they exist.
#'
#' @return An object of class `milkflow`: a list with
#'   \describe{
#'     \item{`spec`}{the drawing specification (`FlowSpec`), parsed with
#'       [jsonlite::fromJSON()]: nodes (with their `kind`, `"place"` or
#'       `"junction"`), segments, legend and `meta` (the parameters, the
#'       accounting, the metrics and the warnings);}
#'     \item{`svg`}{the corridor map, one SVG string;}
#'     \item{`schematic_spec`, `schematic_svg`}{the schematic layout and its
#'       SVG, or `NULL`;}
#'     \item{`schematic_error`}{why there is no schematic layout when one was
#'       asked for, or `NULL`;}
#'     \item{`tikz`, `schematic_tikz`}{the figures as TikZ pictures, with
#'       `tikz = TRUE` (and a schematic layout for the second), or `NULL`;}
#'     \item{`geojson`, `schematic_geojson`}{the figures as GeoJSON text (a
#'       `FeatureCollection` in the input's coordinates), with
#'       `geojson = TRUE` (and a schematic layout for the second), or `NULL`;}
#'     \item{`html`}{the interactive page, with `html = TRUE`, or `NULL`;}
#'     \item{`json`}{the output of the core, verbatim.}
#'   }
#'   Errors of the core (unknown ids, non-finite values, bad options) are
#'   signalled as conditions of class `milkflow_error`; where the core
#'   names a flow or a node by its position, the message gives the row of
#'   `flows` or `nodes` (counted from 1). The warnings of the core are
#'   signalled as one warning of class `milkflow_warning` (see the section
#'   "Warnings").
#'
#' @seealso [write_svg()], [write_tikz()], [write_geojson()], [write_html()], [flowmap_json()],
#'   [demo_nodes].
#' @export
#' @examples
#' m <- flowmap(demo_nodes, demo_flows, style = list(title = "Commuting"))
#' m
#' # The share of the volume drawn in corridors:
#' m$spec$meta$accounting$routed / m$spec$meta$accounting$total
#'
#' # demo_flows has a column "category" (trip purpose): one line per purpose.
#' m$spec$legend$categories
#' head(m$spec$lines)
#' # Ignore the categories, and draw with another theme and palette.
#' d <- flowmap(demo_nodes, demo_flows, lines = "off",
#'              style = list(theme = "dark", palette = "amber", corners = "smooth"))
#' d
#'
#' # Aggregate the towns by district and keep fewer corridors.
#' g <- flowmap(demo_nodes, demo_flows, group = "district", mu = 1)
#' g
#' # A coarser level of the same towns: two regions.
#' towns <- demo_nodes
#' towns$region <- ifelse(towns$district == "Coast", "Shore", "Upland")
#' r <- flowmap(towns, demo_flows, group = "region")
#' c(district = g$spec$meta$accounting$internal, region = r$spec$meta$accounting$internal)
#'
#' # Without groups: merge the towns by proximity into 6 places, Enlor kept.
#' a <- flowmap(demo_nodes, demo_flows, aggregate = list(to = 6, keep = "T20"))
#' a$spec$meta$aggregation$members
#'
#' # Corridors designed by the dominant flows only, figure in English.
#' n <- flowmap(demo_nodes, demo_flows, filter = "dominant", style = list(lang = "en"))
#' n$spec$meta$params$filter
#' flowmap(demo_nodes, demo_flows, filter = list(kind = "share", share = 0.8),
#'         represent = "design")
#'
#' # Other column names.
#' trips <- data.frame(from = "A", to = c("B", "C"), n = c(10, 4))
#' towns <- data.frame(code = c("A", "B", "C"), east = c(0, 10, 4), north = c(0, 0, 8))
#' flowmap(towns, trips, id = "code", x = "east", y = "north",
#'         origin = "from", destination = "to", value = "n")
#'
#' \donttest{
#' s <- flowmap(demo_nodes, demo_flows, schematic = TRUE, tikz = TRUE, html = TRUE,
#'              schematic_options = list(sector_slack = 2))
#' is.null(s$schematic_svg)
#' substr(s$tikz, 1, 80)
#' nchar(s$html)
#' }
#' if (interactive()) plot(m)
flowmap <- function(nodes, flows, ...,
                    skeleton = NULL, boundary = NULL, crs = NULL, units = NULL,
                    group = FALSE, k = 3, filter = NULL, mu = 4, max_stretch = NULL,
                    skeleton_source = c("delaunay", "input"),
                    represent = c("all", "design"),
                    schematic = FALSE, schematic_options = NULL, tikz = FALSE, html = FALSE,
                    lines = c("auto", "off"), max_categories = 8,
                    style = list(),
                    id = "id", x = "x", y = "y",
                    origin = "origin", destination = "destination", value = "value",
                    category = NULL, label = NULL, weight = NULL, geojson = FALSE,
                    aggregate = NULL) {
  if (...length()) {
    dots <- names(list(...))
    abort(paste0(
      "Arguments after `...` must be named and known; got ",
      if (is.null(dots) || any(!nzchar(dots))) "an unnamed argument" else paste0("`", dots, "`", collapse = ", "),
      "."
    ))
  }
  skeleton_source <- match.arg(skeleton_source)
  represent <- match.arg(represent)
  lines <- match.arg(lines)

  # Group: FALSE, TRUE (the column "group", the core's `group` field) or
  # the name of a column, sent as a level of the core's `groups`.
  group_col <- NULL
  group_level <- NULL
  if (is.character(group) && length(group) == 1L && !is.na(group) && nzchar(group)) {
    group_col <- group
    group_level <- group
  } else if (isTRUE(group)) {
    group_col <- "group"
  } else if (!isFALSE(group)) {
    abort("`group` must be TRUE, FALSE or the name of a column of `nodes`.")
  }

  # sf nodes: coordinates, CRS and units from the geometry.
  sf_info <- NULL
  if (inherits(nodes, "sf")) {
    sf_info <- sf_points(nodes)
    nodes <- sf_info$data
    x <- ".milkflow_x"
    y <- ".milkflow_y"
    nodes[[x]] <- sf_info$x
    nodes[[y]] <- sf_info$y
    if (is.null(crs)) crs <- sf_info$crs
    if (is.null(units)) units <- sf_info$units
  }
  nodes <- check_frame(nodes, "nodes")
  flows <- check_frame(flows, "flows")

  node_cols <- list(
    id = column(nodes, "nodes", id, "id", "character"),
    x = column(nodes, "nodes", x, "x", "number"),
    y = column(nodes, "nodes", y, "y", "number"),
    label = optional_column(nodes, "nodes", label, "label", "character"),
    weight = optional_column(nodes, "nodes", weight, "weight", "number"),
    group = if (!is.null(group_col)) column(nodes, "nodes", group_col, "group", "character")
  )
  if (anyNA(node_cols$id)) abort("`nodes`: the id column has missing values.")
  for (v in c("x", "y")) {
    bad <- which(!is.finite(node_cols[[v]]))
    if (length(bad)) {
      abort(sprintf("`nodes`: coordinate `%s` is missing or not finite in row %s.", v, row_list(bad)))
    }
  }
  bad <- which(!is.na(node_cols$weight) & !is.finite(node_cols$weight))
  if (length(bad)) abort(sprintf("`nodes`: weight not finite in row %s.", row_list(bad)))
  if (!is.null(group_level) && all(is.na(node_cols$group))) {
    abort(sprintf("`nodes$%s` (the group) has no value: every node would stay alone.", group_level))
  }

  flow_cols <- list(
    origin = column(flows, "flows", origin, "origin", "character"),
    destination = column(flows, "flows", destination, "destination", "character"),
    value = column(flows, "flows", value, "value", "number"),
    category = optional_column(flows, "flows", category, "category", "character")
  )
  for (v in c("origin", "destination")) {
    bad <- which(is.na(flow_cols[[v]]))
    if (length(bad)) abort(sprintf("`flows`: %s is missing in row %s.", v, row_list(bad)))
  }
  bad <- which(!is.finite(flow_cols$value))
  if (length(bad)) abort(sprintf("`flows`: value is missing or not finite in row %s.", row_list(bad)))

  input <- json_obj(
    crs = if (!is.null(crs)) json_str(scalar_chr(crs, "crs")),
    units = if (!is.null(units)) json_str(scalar_chr(units, "units")),
    nodes = json_rows(Filter(Negate(is.null), list(
      id = json_str(node_cols$id),
      x = json_num(node_cols$x),
      y = json_num(node_cols$y),
      label = if (!is.null(node_cols$label)) na_json(node_cols$label, json_str),
      weight = if (!is.null(node_cols$weight)) na_json(node_cols$weight, json_num),
      group = if (!is.null(node_cols$group) && is.null(group_level)) na_json(node_cols$group, json_str),
      groups = if (!is.null(group_level)) {
        na_json(node_cols$group, function(v) paste0("{", json_str(group_level), ":", json_str(v), "}"))
      }
    ))),
    flows = json_rows(Filter(Negate(is.null), list(
      origin = json_str(flow_cols$origin),
      destination = json_str(flow_cols$destination),
      value = json_num(flow_cols$value),
      category = if (!is.null(flow_cols$category)) na_json(flow_cols$category, json_str)
    ))),
    skeleton = if (!is.null(skeleton)) json_skeleton(skeleton),
    boundary = if (!is.null(boundary)) json_boundary(boundary, sf_info)
  )

  options <- json_obj(
    group = if (!is.null(group_level)) json_str(group_level) else json_bool(group),
    aggregate = json_aggregate(aggregate),
    k = json_num(check_count(k, "k")),
    filter = json_filter(filter),
    mu = json_num(check_number(mu, "mu")),
    max_stretch = if (!is.null(max_stretch)) json_num(check_number(max_stretch, "max_stretch")),
    skeleton = json_str(skeleton_source),
    represent = json_str(represent),
    schematic = json_bool(check_flag(schematic, "schematic")),
    schematic_options = json_schematic_options(schematic_options),
    tikz = json_bool(check_flag(tikz, "tikz")),
    geojson = json_bool(check_flag(geojson, "geojson")),
    html = json_bool(check_flag(html, "html")),
    lines = json_str(lines),
    max_categories = json_num(check_count(max_categories, "max_categories")),
    style = json_style(style)
  )

  args <- list(filter = filter, schematic_options = schematic_options, style = style)
  out <- new_milkflow(run_core(input, options, args = args))
  warn_core(out)
  out
}

# The warnings of the core, as one R warning (see the section "Warnings").
warn_core <- function(x) {
  w <- unique(c(x$spec$meta$warnings, x$schematic_spec$meta$warnings))
  if (length(w)) {
    warning(structure(
      class = c("milkflow_warning", "warning", "condition"),
      list(message = paste(w, collapse = "\n"), call = NULL)
    ))
  }
  invisible(x)
}

#' Run the core on JSON text
#'
#' The low-level door of the package: the input and the options as JSON text
#' in the formats of the Rust core (`milkflow::pipeline::run_json`),
#' the output JSON text out, unchanged. [flowmap()] builds the JSON from data
#' frames and parses the output; this function is for reproducing a run
#' exactly across languages, or for inputs kept as JSON files.
#'
#' @param input JSON text: an object with `nodes` (`id`, `x`, `y`, optional
#'   `label`, `weight`, `group`, `groups`: an object of groups by level),
#'   `flows` (`origin`, `destination`, `value`,
#'   optional `category`) and optionally `crs`, `units`, `skeleton` (pairs
#'   of ids) and `boundary` (a list of polylines).
#' @param options JSON text with the options (`group`, `k`, `filter`, `mu`,
#'   `max_stretch`, `skeleton`, `represent`, `schematic`,
#'   `schematic_options`, `tikz`, `geojson`, `html`, `lines`, `max_categories`,
#'   `style`; see [flowmap()]); `""` or `"{}"` for the defaults. `filter` is
#'   an object such as `{"kind": "dominant"}`; `group` is `true`, `false` or
#'   the name of a level of the nodes' `groups`.
#' @return One string: a JSON object with `spec`, `svg`, `schematic_spec`,
#'   `schematic_svg`, `schematic_error`, with `"tikz": true` also `tikz` and
#'   `schematic_tikz`, with `"geojson": true` also `geojson` and
#'   `schematic_geojson`, and with `"html": true` also `html`. Errors of the core are signalled as conditions of
#'   class `milkflow_error`, with the core's message unchanged (positions
#'   such as `flow #0` count from 0 in the JSON arrays).
#' @export
#' @examples
#' input <- '{"nodes":[{"id":"a","x":0,"y":0},{"id":"b","x":10,"y":0}],
#'            "flows":[{"origin":"a","destination":"b","value":5}]}'
#' out <- flowmap_json(input)
#' substr(out, 1, 60)
#' m <- new_milkflow(out)
#' m
flowmap_json <- function(input, options = "") {
  input <- paste(scalar_chr(input, "input", collapse = TRUE), collapse = "\n")
  options <- scalar_chr(options, "options", collapse = TRUE)
  run_core(input, options)
}

# One call to the core. With `args` (the arguments `filter`,
# `schematic_options` and `style` of flowmap()), the input was written by
# flowmap() from data frames, row by row: the core's 0-based positions
# ("flow #0") become the rows of the data frames, and an error in reading
# the options names the argument (see core_message()).
run_core <- function(input, options, args = NULL) {
  res <- milkflow_run_json(enc2utf8(input), enc2utf8(options))
  msg <- res[2]
  Encoding(msg) <- "UTF-8"
  switch(res[1],
    ok = msg,
    error = abort(if (!is.null(args)) core_message(msg, args) else msg, class = "milkflow_error"),
    abort(
      paste0("internal error in the Rust library (a bug, please report it): ", msg),
      class = c("milkflow_panic", "milkflow_error")
    )
  )
}

#' @rdname flowmap_json
#' @param json The output of [flowmap_json()].
#' @export
new_milkflow <- function(json) {
  json <- scalar_chr(json, "json")
  out <- jsonlite::fromJSON(json, simplifyVector = FALSE)
  parse <- function(s) if (is.null(s)) NULL else simplify_spec(s)
  structure(
    list(
      spec = parse(out$spec),
      svg = out$svg,
      schematic_spec = parse(out$schematic_spec),
      schematic_svg = out$schematic_svg,
      schematic_error = out$schematic_error,
      tikz = out$tikz,
      schematic_tikz = out$schematic_tikz,
      geojson = out$geojson,
      schematic_geojson = out$schematic_geojson,
      html = out$html,
      json = json
    ),
    class = "milkflow"
  )
}

# The spec with its tables as data frames (nodes, segments, width classes,
# categories). `geo` and `pos` become list columns of numeric vectors
# c(x, y); `path`, a list column of two-column matrices. The lines of the
# segments, when there are any, become one long data frame, `lines` (see
# the section "Lines" of ?flowmap); the column `lines` of the segments is
# dropped.
simplify_spec <- function(s) {
  lines <- spec_lines(s)
  s$segments <- lapply(s$segments, function(g) {
    g$lines <- NULL
    g
  })
  s$nodes <- spec_table(s$nodes, c("geo", "pos"))
  s$segments <- spec_table(s$segments, "path")
  s$lines <- lines
  s$legend$width_classes <- spec_table(s$legend$width_classes)
  if (!is.null(s$legend$categories)) s$legend$categories <- spec_table(s$legend$categories)
  s$boundary <- lapply(s$boundary, function(l) do.call(rbind, lapply(l, unlist)))
  s$meta$warnings <- unlist(s$meta$warnings)
  s
}

# A data frame from a list of JSON objects. The columns are the union of
# the keys, in order of appearance (a key absent from a row is NA there), so
# that fields added by later versions of the core come through. `vec_cols`
# become list columns: of numeric vectors, or of matrices for arrays of
# points.
spec_table <- function(rows, vec_cols = character()) {
  if (!length(rows)) {
    return(data.frame())
  }
  cols <- unique(unlist(lapply(rows, names)))
  out <- lapply(cols, function(cl) {
    v <- lapply(rows, `[[`, cl)
    if (cl %in% vec_cols) {
      lapply(v, function(p) {
        if (length(p) && is.list(p[[1]])) do.call(rbind, lapply(p, unlist)) else as.numeric(unlist(p))
      })
    } else if (any(vapply(v, function(e) length(e) > 1L || is.list(e), logical(1)))) {
      lapply(v, unlist)
    } else {
      unlist(lapply(v, function(e) if (is.null(e)) NA else e))
    }
  })
  names(out) <- cols
  df <- data.frame(lapply(out, function(c) if (is.list(c)) I(c) else c), stringsAsFactors = FALSE)
  for (cl in cols[vapply(out, is.list, logical(1))]) df[[cl]] <- unclass(df[[cl]])
  df
}

# The lines of the segments as one long data frame, or NULL without lines.
spec_lines <- function(s) {
  cats <- s$legend$categories
  if (!length(cats)) {
    return(NULL)
  }
  rows <- unlist(lapply(s$segments, function(g) {
    Map(function(l, i) {
      cat <- cats[[l$category + 1]]
      list(
        segment = g$id, position = i, category = cat$id, label = cat$label,
        flow_ab = l$flow_ab, flow_ba = l$flow_ba,
        next_a = as.numeric(unlist(l$next_a)), next_b = as.numeric(unlist(l$next_b)),
        ends_a = if (is.null(l$ends_a)) 0 else l$ends_a,
        ends_b = if (is.null(l$ends_b)) 0 else l$ends_b
      )
    }, g$lines, seq_along(g$lines))
  }), recursive = FALSE)
  if (!length(rows)) {
    return(data.frame(
      segment = numeric(), position = integer(), category = character(), label = character(),
      flow_ab = numeric(), flow_ba = numeric(), next_a = I(list()), next_b = I(list()),
      ends_a = numeric(), ends_b = numeric()
    ))
  }
  col <- function(k, f) f(vapply(rows, function(r) r[[k]], f(1)))
  df <- data.frame(
    segment = col("segment", as.numeric), position = col("position", as.integer),
    category = vapply(rows, `[[`, "", "category"), label = vapply(rows, `[[`, "", "label"),
    flow_ab = col("flow_ab", as.numeric), flow_ba = col("flow_ba", as.numeric),
    stringsAsFactors = FALSE
  )
  df$next_a <- lapply(rows, `[[`, "next_a")
  df$next_b <- lapply(rows, `[[`, "next_b")
  df$ends_a <- col("ends_a", as.numeric)
  df$ends_b <- col("ends_b", as.numeric)
  df
}

# The core's message for an input written by flowmap(): its positions in
# the JSON arrays ("flow #0", "node #3", counted from 0) become rows of the
# data frames (counted from 1). An error in reading the options can only
# come from `filter`, `schematic_options` or `style` (flowmap() checks the
# other options): the message then names the argument and, within
# `schematic_options` and `style`, the field. Both are found by asking the
# core to read each of them alone (and then each of its fields alone) next
# to a tiny input, so that nothing depends on the position the JSON parser
# may or may not report ("at line 1 column 150", dropped).
core_message <- function(msg, args) {
  for (what in c("flow", "node")) {
    m <- gregexpr(paste0("\\b", what, " #([0-9]+)"), msg, perl = TRUE)
    hits <- regmatches(msg, m)[[1]]
    if (length(hits)) {
      rows <- as.numeric(sub(".*#", "", hits)) + 1
      regmatches(msg, m) <- list(sprintf("`%ss` row %s", what, format(rows, scientific = FALSE, trim = TRUE)))
    }
  }
  if (!startsWith(msg, "options: ")) {
    return(msg)
  }
  body <- sub(" at line [0-9]+ column [0-9]+$", "", substring(msg, nchar("options: ") + 1L))
  encode <- list(filter = json_filter, schematic_options = json_schematic_options, style = json_style)
  refused <- function(arg, value) {
    enc <- encode[[arg]](value)
    if (is.null(enc)) {
      return(FALSE)
    }
    res <- milkflow_run_json(probe_input, paste0("{", json_str(arg), ":", enc, "}"))
    res[1] == "error" && startsWith(res[2], "options: ")
  }
  for (arg in names(encode)) {
    value <- args[[arg]]
    if (!length(value) || !refused(arg, value)) next
    field <- paste0("`", arg, "`")
    if (arg != "filter" && is.list(value) && !grepl("^unknown field", body)) {
      for (key in names(value)) {
        if (refused(arg, value[key])) {
          field <- paste0("`", arg, "$", key, "`")
          break
        }
      }
    }
    see <- if (arg == "style") "the section \"Style\"" else paste0("the argument `", arg, "`")
    return(paste0(field, ": ", body, ". See ", see, " of ?flowmap."))
  }
  msg
}

# The smallest input the core accepts, to read options against.
probe_input <- paste0(
  '{"nodes":[{"id":"a","x":0,"y":0},{"id":"b","x":1,"y":0}],',
  '"flows":[{"origin":"a","destination":"b","value":1}]}'
)

# ---------------------------------------------------------------- helpers

abort <- function(message, class = character(), call = NULL) {
  stop(structure(
    class = c(class, "error", "condition"),
    list(message = message, call = call)
  ))
}

row_list <- function(i) {
  s <- paste(utils::head(i, 5), collapse = ", ")
  if (length(i) > 5) s <- paste0(s, ", ... (", length(i), " rows)")
  s
}

check_frame <- function(d, what) {
  if (inherits(d, "sf")) d <- sf::st_drop_geometry(d)
  if (is.matrix(d)) d <- as.data.frame(d, stringsAsFactors = FALSE)
  if (!is.data.frame(d)) abort(sprintf("`%s` must be a data frame.", what))
  d
}

column <- function(d, what, name, role, type) {
  name <- scalar_chr(name, role)
  if (!name %in% names(d)) {
    abort(sprintf(
      "`%s` has no column `%s` (the %s). Name it with `%s = \"...\"`; columns: %s.",
      what, name, role, role, paste0("`", names(d), "`", collapse = ", ")
    ))
  }
  v <- d[[name]]
  if (type == "number") {
    if (!is.numeric(v)) abort(sprintf("`%s$%s` (the %s) must be numeric.", what, name, role))
    as.double(v)
  } else {
    if (is.factor(v)) v <- as.character(v)
    if (!is.character(v) && !is.numeric(v) && !is.logical(v)) {
      abort(sprintf("`%s$%s` (the %s) must be character, factor or numeric.", what, name, role))
    }
    out <- as.character(v)
    if (is.double(v)) out[!is.na(v)] <- trimws(formatC(v[!is.na(v)], digits = 15, format = "fg"))
    out
  }
}

optional_column <- function(d, what, name, default, type) {
  if (is.null(name)) {
    if (!default %in% names(d)) {
      return(NULL)
    }
    name <- default
  }
  column(d, what, name, default, type)
}

na_json <- function(v, enc) {
  out <- rep(NA_character_, length(v))
  ok <- !is.na(v)
  out[ok] <- enc(v[ok])
  out
}

scalar_chr <- function(v, what, collapse = FALSE) {
  if (!is.character(v) || anyNA(v) || (!collapse && length(v) != 1L) || !length(v)) {
    abort(sprintf("`%s` must be a single string.", what))
  }
  v
}

check_number <- function(v, what) {
  if (!is.numeric(v) || length(v) != 1L || !is.finite(v)) {
    abort(sprintf("`%s` must be a single finite number.", what))
  }
  v
}

check_count <- function(v, what) {
  if (!is.numeric(v) || length(v) != 1L || !is.finite(v) || v < 0 || v != round(v) || v > 2^53) {
    abort(sprintf("`%s` must be a whole number, 0 or more.", what))
  }
  v
}

check_flag <- function(v, what) {
  if (!is.logical(v) || length(v) != 1L || is.na(v)) abort(sprintf("`%s` must be TRUE or FALSE.", what))
  v
}

json_skeleton <- function(skeleton) {
  if (is.data.frame(skeleton) || is.matrix(skeleton)) {
    if (ncol(skeleton) < 2L) abort("`skeleton` must have two columns of node ids.")
    a <- skeleton[, 1]
    b <- skeleton[, 2]
  } else {
    abort("`skeleton` must be a data frame or matrix whose first two columns are node ids.")
  }
  a <- as.character(if (is.factor(a)) as.character(a) else a)
  b <- as.character(if (is.factor(b)) as.character(b) else b)
  if (anyNA(a) || anyNA(b)) abort("`skeleton` has missing node ids.")
  json_arr(paste0("[", json_str(a), ",", json_str(b), "]"))
}

json_boundary <- function(boundary, sf_info) {
  if (inherits(boundary, c("sf", "sfc", "sfg"))) {
    lines <- sf_lines(boundary, sf_info)
  } else if (is.matrix(boundary) || is.data.frame(boundary)) {
    lines <- list(as.matrix(boundary))
  } else if (is.list(boundary)) {
    lines <- lapply(boundary, as.matrix)
  } else {
    abort("`boundary` must be a two-column matrix, a list of them, or an sf object.")
  }
  enc <- vapply(lines, function(m) {
    if (!is.numeric(m) || ncol(m) < 2L) abort("Each `boundary` polyline must be a numeric matrix with two columns.")
    if (any(!is.finite(m[, 1:2]))) abort("`boundary` has missing or non-finite coordinates.")
    json_arr(paste0("[", json_num(m[, 1]), ",", json_num(m[, 2]), "]"))
  }, "")
  json_arr(enc)
}
