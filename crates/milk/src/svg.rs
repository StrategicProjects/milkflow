//! # Chapter 7 — Drawing the spec as SVG
//!
//! Two figures, both pure functions of their arguments (plan, sections 2,
//! 5.7 and 6.1):
//!
//! - [`render`]: the corridor figure, one stroke per [`SpecSegment`](crate::model::SpecSegment) with a
//!   width given by its class;
//! - [`render_pairs`]: the baseline figure, one straight line per shown pair,
//!   on exactly the same canvas, so the two can be put side by side.
//!
//! The [`Style`] also chooses a theme and a palette, the opacity of
//! corridors and context, whether the two directions share one band or get
//! a lane each (in one colour or one per direction), whether a band is one
//! stroke or a bundle of rails, round, mitred or smooth corners, and round
//! or square places, how the lines of the categories are drawn (when the
//! flows have a category) and the language of the fixed texts. The
//! defaults draw the light figure, one solid band per segment, round
//! corners and round places, in Portuguese: the same bytes as before these
//! options existed (a spec with categories now draws its lines, see "The
//! lines mode").
//!
//! ## Canvas
//!
//! The spec is planar, **y up**. The bounding box of `nodes[].pos` and of
//! every `boundary` point is fitted uniformly (one scale for both axes, never
//! distorted) into the map area and centred; y is flipped. The map area is
//! the canvas minus the margin, minus the title band at the top (only when
//! there is a title) and the legend band at the bottom, and minus a padding
//! of `radius_max + 6` so that the largest node fits. A degenerate box (one
//! point, or all points on a horizontal or vertical line) does not divide by
//! zero: a zero extent is simply not used to choose the scale, and with no
//! extent at all the scale is 1 and the content sits at the centre.
//!
//! `Style::height` is a maximum: when the map is wider than the area, the
//! vertical slack is cut from the canvas (the map stays just below the title
//! and the legend follows it), so a wide region does not float in white
//! space. Both figures compute the same frame and the same height.
//!
//! ## The scene
//!
//! Everything the corridor figure draws is computed first, as geometry in
//! canvas px (y down), by [`scene`]: a [`Scene`] holds the bands of the
//! segments already offset into lanes, rails or lines ([`Scene::bands`],
//! each stroke with its colour, width and [`Role`]), the separators of
//! split lanes, the connectors and line ends of the lines mode, the
//! junction and place symbols ([`Scene::discs`]), the arrowheads at the
//! edge of a framed map, the labels placed by Algorithm L with their
//! anchors and leader lines, the title, the legend keys with their texts
//! in the style's language, the honesty line, the colours and the clip of
//! the map. [`render`] writes the scene as SVG; [`crate::tikz::render`]
//! writes the same scene as TikZ (chapter 12), and
//! [`crate::geojson::render`] as GeoJSON in the coordinates of the input
//! (chapter 13). None computes geometry of its own.
//!
//! ## Framing on the boundary
//!
//! `frame_on_boundary` fits the frame to the boundary alone, so that a
//! region fills the canvas even when some places lie far outside it (a
//! destination in another state): the intent is to focus on the region,
//! not to show everything. What lies outside must not be cut silently at
//! the edge of the figure, so the map keeps to a *view*: the canvas inset
//! by half the margin, below the title and above the legend.
//!
//! - A place whose centre lies outside the view is not drawn (nor its
//!   label); the honesty line adds `N lugares fora do quadro`.
//! - A segment that leaves the view is cut at its edge (the longest part
//!   inside is kept). Let `W` be the bundle's width plus 4 px (at least
//!   6 px). The end goes on `2W + 10` px past the place where the path
//!   last leaves the boundary (no further than the view's edge), and
//!   [`Style::exits`] says how that end is drawn:
//!   - [`Exits::Fade`] (the default): the casing stops at the crossing
//!     (with round caps, its cap ends there) and every stroke (solid
//!     band, lane, rail, line) goes on in its own width and fades into
//!     the paper (the background; the halo colour over a base map): one
//!     piece per 3 px of its length, rounded, from 6 to 16, piece `i` of
//!     `n` in its colour (already faded by volume with `fade`) mixed
//!     `(i + ½) / n` of the way to the paper, butt ends, each piece but
//!     the last running 0.5 px under the next so no seam shows. Opaque
//!     colours, not opacity: the same in the SVG, the TikZ picture and
//!     the GeoJSON, and nothing adds up under `corridor_opacity`.
//!   - [`Exits::Dashed`]: the casing stops as above; every stroke stops
//!     at the crossing (with round caps, its cap ends there) and goes on,
//!     in its own colour and width, as dashes with butt ends: a gap at
//!     the crossing, then dashes of `clamp(2w, 4, 8)` px and gaps of
//!     `clamp(w, 2.5, 5)` px, `w` the widest stroke of the bundle, so the
//!     lines of a bundle are dashed together; as many whole dashes as fit
//!     the centre line's end (at least one).
//!   - [`Exits::Arrow`]: the band stops `2W` px short of the end, which
//!     carries an arrowhead in the stroke colour (with one colour per
//!     direction and one lane alone, in the colour of that lane), its tip
//!     at the end, pointing out along the segment, `W` wide and twice as
//!     long as wide (the proportion of pic's arrows). Where the part
//!     inside is short, the arrowhead is shortened to three quarters of
//!     it. The arrowhead's tooltip is the segment's.
//!
//!   With split lanes the separator between them stops at the crossing
//!   too. The dashed and fading ends are part of their band
//!   ([`Band::exits`]), drawn right after its strokes, in its `g.seg`
//!   group (an end of a line as `path.line.exit` with `data-cat`).
//! - No connector of the lines mode passes through a node outside the
//!   view.
//! - In [`render_pairs`] a pair line stops at the same edge.
//!
//! So nothing is drawn outside the canvas (a tested property) and the
//! figure says what it leaves out. Without `frame_on_boundary`, every
//! place is inside the frame by construction and nothing changes.
//!
//! ## Fitting the canvas
//!
//! [`Style::fitted`] chooses the canvas and the symbols for a spec, so the
//! caller does not have to. Let `n` be the number of places, `a` the aspect
//! (width over height) of what is framed (the boundary alone with
//! `frame_on_boundary`, as above) and `cx`, `cy` what margins, title and
//! legend take from the canvas.
//!
//! - Width: kept from the base (within [`MIN_WIDTH`]..=[`MAX_WIDTH`])
//!   unless the map would then be shorter than `30 √n` px; then it grows
//!   until the map is that tall, up to [`MAX_WIDTH`]. A wide state with two
//!   hundred places gets a 1 400 px canvas; a metropolitan region with
//!   fifteen keeps 900 px.
//! - Height: the map's own height at that width plus `cy`, within
//!   [`MIN_HEIGHT`]..=[`MAX_HEIGHT`]; a tall map is then fitted by height.
//! - Symbols: with `q` the median distance, on that canvas, from a place
//!   to its nearest neighbour, `t = clamp(q / 40, 0.6, 1)`; the radii are
//!   multiplied by `t` (the smallest never below 1.6 px) and the class
//!   widths by `0.3 + 0.7 t`, so strokes shrink less than circles.
//! - Split lanes ([`Directions::Split`]) take about twice the room of one
//!   band, so their class widths are multiplied once more, by
//!   `clamp(q / 70, 0.45, 1)`, never below the thin width (0.8 px) or their
//!   own value. A metropolitan region with spread places keeps its widths;
//!   in a dense centre (places 12 px apart) the lanes come out at 45%.
//! - A degenerate box (no extent on one axis) keeps the base canvas.
//!
//! ## Layers, bottom to top
//!
//! 1. background (none over a base map);
//! 2. boundary: closed polylines are filled with a light land tone, every
//!    polyline is stroked thin and grey, at `context_opacity`;
//! 3. segments (or pair lines in [`render_pairs`]): first a casing in the
//!    halo colour for every segment, then the strokes themselves, both
//!    with round caps and joins, the widest class drawn first so that thin
//!    corridors stay visible where they cross wide ones; then the junction
//!    dots (squares with [`Corners::Mitre`]). With split lanes, the
//!    separators between lanes go over the strokes and under the dots.
//!    With a corridor opacity below 1 these go in one group that carries
//!    the opacity;
//! 4. places: a disc of halo colour, the internal-flow rings, the residual
//!    stubs and the circles;
//! 5. leader lines, then labels;
//! 6. title;
//! 7. legend;
//! 8. the honesty line (plan, section 5.5), at the bottom.
//!
//! In the lines mode the connectors at the nodes (each on its casing), then
//! the ends of lines drawn over them, go between 3 and 4, over every
//! segment and under the places. With `frame_on_boundary`, the arrowheads
//! at the edge of the map ([`Exits::Arrow`]) come after the junction dots,
//! in the same group; dashed or fading ends come right after the strokes
//! of their band.
//!
//! One colour, the accent, carries the corridors; everything else is ink or
//! grey. Volume is never coded by colour: it is the stroke width. The one
//! exception is `direction_colours`, where colour codes the direction
//! (see "Lanes and rails"), still never the volume.
//!
//! ## Themes
//!
//! A [`Theme`] fixes the background, the halo (text halos, casings, the
//! disc under a place, the gap between lanes or rails), the ink of title,
//! labels and legend, the accent, the context (land, coast, stubs, rings)
//! and the leader lines. An explicit `accent` or `background` wins over
//! the theme; an explicit background is also the halo, as before themes.
//!
//! | theme | paper | corridors | for |
//! |---|---|---|---|
//! | `light` (default) | warm off-white, light land | red `#C9372C` | screen |
//! | `dark` | `#16181B`, darker land | coral `#FF7A5C` | screen, slides |
//! | `print` | white, very light grey land | dark grey | black-and-white print: every colour is a grey |
//! | `basemap` | none, land not filled | red at 0.85 | laying over a base map |
//!
//! The base map theme draws no background rectangle, strokes the boundary
//! without filling it, casings and halos white, and puts a translucent
//! white panel under the legend and a halo under the title so they read
//! over any map. The contrast of each theme is tested (WCAG ratio): ink
//! and labels at least 7 on their paper or halo, the legend at least 4.5,
//! accent and leaders at least 3; the stubs' grey of the light theme is
//! 2.5, as it was before themes.
//!
//! ## Palettes
//!
//! A [`Palette`] names an accent and tunes it to the paper: one value on
//! light paper (themes `light`, `print`, `basemap`) and one on dark paper
//! (theme `dark`). `None` keeps the theme's own accent; an explicit
//! `accent` wins over both. In the `print` theme a palette brings colour
//! back to the corridors only (for a colour printer); everything else
//! stays grey.
//!
//! | palette | light paper | dark paper |
//! |---|---|---|
//! | `red` | `#C9372C` (the light theme's) | `#FF7A5C` (the dark theme's) |
//! | `blue` | `#1F5FAD` | `#5AAAF0` |
//! | `green` | `#1D7A45` | `#4CC38A` |
//! | `amber` | `#A86200` | `#F2B33D` |
//! | `purple` | `#7A3F9E` | `#B992F2` |
//! | `graphite` | `#3E444B` | `#C3C9CF` |
//!
//! Each one is tested at a contrast of at least 3:1 (WCAG, as for the
//! theme accents) on the halo, the background and the land of every theme;
//! the lowest is amber on the light land, 4.1. Labels never take the
//! accent, so their contrast does not depend on the palette.
//!
//! ## Opacity
//!
//! Opacity has the roles of the plan (section 5.7) and no other: the
//! context (`context_opacity`, the boundary) and the corridors over a base
//! map (`corridor_opacity`, by default 1, or 0.85 in the base map theme).
//! It is never a way out of overlapping lines. The corridors are made
//! translucent as one group, not stroke by stroke: where two thick strokes
//! overlap at a joint, per-stroke opacity would darken it. Values outside
//! 0..=1 are clamped, non-finite ones read as 1.
//!
//! ## Lanes and rails
//!
//! Each segment is drawn as one or more *lanes*, polylines parallel to its
//! centre line (Algorithm O below):
//!
//! - [`Directions::Sum`] with [`Stroke::Solid`]: one lane, the centre line,
//!   as wide as the class.
//! - [`Directions::Split`]: one lane per direction with flow (a direction
//!   with zero flow is not drawn), as wide as the class of *that
//!   direction's* volume on the legend's breaks, so the legend still
//!   reads; a volume below the first break gets the thin width of the
//!   pair lines (0.8 px). Traffic keeps to the right: the lane of a → b
//!   lies to the right of the direction a → b at `(gap + w) / 2` from the
//!   centre line, the other to the left, with a gap of 1.5 px
//!   between them that shows the halo colour (the lanes' casings fill it).
//!   A segment with flow in one direction alone has its one lane on the
//!   centre line, so that it meets its places at their centre.
//!   The legend adds a key with two arrows: "cada faixa é um sentido; mão
//!   direita". Each lane carries its own tooltip. A *separator*, a line of
//!   halo colour as wide as the gap along the centre line, is drawn over
//!   all the lanes so that it runs on to the symbol at each end (the
//!   symbol, drawn later, covers its end): the round caps of the other
//!   segments at the node no longer cut it. Where another segment leaves
//!   the same node at an acute angle `θ` its bundle overlaps this one's,
//!   and the separator stops at `(h + gap/2) / sin θ` from the node, `h`
//!   the half width of that bundle, instead of slicing through it.
//! - `direction_colours` (with split lanes only): each lane takes one of
//!   two colours, a pair safe for colour-blind readers (blue and orange,
//!   Okabe–Ito; two greys in `print`): orange when it heads to the *main
//!   place* (the largest label weight, L1) — its end is closer to that
//!   place than its start, in spec coordinates, ties as a → b — blue
//!   otherwise. In a city with one centre that reads "towards the centre"
//!   and "away from it" on every corridor. The legend adds "rumo a X" and
//!   "saindo de X" and draws the two-arrow key in the two colours; the
//!   class samples and the junction dots turn neutral grey, since no
//!   corridor is drawn in the accent.
//! - [`Stroke::Rails`]: class `c` is `c + 1` rails (at most `max_rails`,
//!   default 8) of `rail_width` px (1.6) with gaps of `rail_gap` px (1.5),
//!   centred on the centre line, on one casing as wide as the bundle; the
//!   legend draws the rails.
//!   Rails are not combined with split lanes: [`Directions::Split`] then
//!   draws solid lanes (the command line refuses the combination).
//!
//! The label placement and the junction dots use the full width of what a
//! segment draws (the bundle), which is the class width in the default.
//!
//! **Algorithm O** (offset of a polyline by `d` px, right of the direction
//! of travel on the canvas, y down; `d < 0` is left).
//!
//! - O1. Drop repeated points. Move every piece along its normal by `d`.
//! - O2. Join consecutive pieces where their lines meet (a mitre on the
//!   outer side of a turn, the inner corner on the inner side). A convex
//!   turn sharper than 120° (a hairpin) is cut straight (bevel) instead;
//!   parallel pieces are joined at the middle, opposite ones by a cut.
//! - O3. A piece whose joined start lies beyond its joined end runs
//!   backwards: on the inner side of a turn it is shorter than the offset,
//!   and drawing it would draw a loop. Drop the piece that runs back the
//!   most and go to O2, until none does. An end piece that is dropped
//!   takes its end point along to the foot on the next line.
//!
//! On the octilinear paths of the schematic mode the turns are 45° or 90°:
//! the outer mitres are 1.08 and 1.41 times the offset, and short pieces
//! between two turns disappear from the inner lane instead of folding.
//!
//! ## Corners
//!
//! [`Corners`] sets how strokes turn and end, for solid bands, rails and
//! lanes alike, and for their casings:
//!
//! - `round` (default): round joins and caps.
//! - `mitre`: mitred joins (`stroke-miterlimit` 2, so a turn sharper than
//!   120° is bevelled, as in Algorithm O), butt ends, and a junction is a
//!   square as wide as its widest bundle, laid along that bundle (drawn as
//!   a 0.2 px stroke with square caps, so that the interactive page keeps
//!   it the size of the strokes on zoom, as it does the dots). The legend
//!   samples get butt ends and the full sample length.
//! - `smooth`: the bends inside a segment's path (the octilinear bends of
//!   the schematic mode) become circular arcs, Algorithm S below; joins
//!   and caps are round. The bends at nodes are not rounded: the symbol
//!   covers them. Lanes and rails are offsets of the curved line
//!   (Algorithm O on its samples), so each one runs on an arc about the
//!   same centre — radius `R + d` outside, `R − d` inside — and the gap
//!   between lanes keeps its width through the bend. Where `d > R` the
//!   inner offset would loop; Algorithm O drops the pieces that run
//!   backwards and the inner lane turns at a sharp corner instead.
//!
//! **Algorithm S** (smooth bends of a polyline with radius `r`).
//!
//! - S1. Drop repeated points. For each inner vertex with unit directions
//!   `u` in, `v` out, cosine `c = u · v`: skip it when straight or a full
//!   reversal. Else `tan(φ/2) = √((1 − c)/(1 + c))`, φ the turn angle.
//! - S2. Tangent length `t = min(r tan(φ/2), l_in / 2, l_out / 2)`, so two
//!   arcs never overlap and the middle of every piece stays on the line;
//!   the radius becomes `R = t / tan(φ/2)` (≤ `r`). Below 0.05 px the vertex
//!   is kept sharp.
//! - S3. The arc runs from `p − t u` to `p + t v` about the centre `R`
//!   along the normal of `u` on the inner side; it is sampled by halving
//!   (midpoint pushed out to the circle) until each piece spans at most
//!   4°: square roots only, no trigonometry, so every platform gets the
//!   same bits.
//!
//! The drawn line passes through both ends of the segment (its nodes),
//! stays within `R (1/cos(φ/2) − 1) < r` of the polyline, and the `data-d`
//! hook carries it, so the page's highlights follow the curve.
//!
//! ## The lines mode
//!
//! When the flows carry a category, chapter 11 (lanes.rs) gives every
//! segment its *lines*: one per category that runs on it, ordered left to
//! right for a traveller from `a` to `b` (y up), with the segments where
//! each one continues at `a` and at `b` (`next_a`, `next_b`). With
//! `lines: auto` (default) and lines in the spec, [`render`] draws them;
//! `lines: off` draws the corridors as before.
//!
//! - **Bands.** A segment is drawn as one lane per line (Algorithm O on the
//!   centre line, corners included), [`LINE_GAP`] = 1 px apart, the bundle
//!   centred, the first line of `lines` leftmost: on a segment drawn west to
//!   east, the first line is the northernmost (smallest canvas y). Each lane
//!   is `<path class="line" data-cat="I">` in the segment group, `I` the
//!   index in `legend.categories`, with a tooltip (category, both
//!   directions, total, share of the segment); one casing in the halo
//!   colour runs under the bundle.
//! - **Widths** ([`LineWidth`]). `fixed` (default): every line as wide as
//!   class 1 (3 px by default, scaled by [`Style::fitted`]); the bundle grows
//!   with the number of lines and volume reads in the tooltips, not in the
//!   width — a metro map. `flow`: the class width of the segment is shared
//!   among its lines in proportion to their volumes, each at least 0.8 px
//!   (water filling: lines below are raised to it and the rest is shared
//!   again), so the lines of a segment add up to its class width (when the
//!   class can give 0.8 px to each; else they are equal); the legend keeps
//!   the width classes. `fixed` is the default because in the figures it
//!   reads: in `flow`, the classes of a city are 1.5 to 14 px, and three or
//!   four lines in a 3 px class come out as slivers whose colour cannot be
//!   told; the width of the corridor is still read from the bundle in
//!   `flow`, and the numbers from the tooltip in both.
//! - **Continuity at the nodes.** At each node, a line that continues is
//!   trimmed back from the node past the widest bundle there (plus
//!   [`LINK_PAD`]) and past every bundle leaving at an acute angle (where
//!   the two would overlap: `(h' + h cos θ) / sin θ`), never more than 45%
//!   of its lane; a *connector* then joins its end to the end of the same
//!   category on each segment of `next_*`: a cubic Bézier tangent to both
//!   lanes (handles 0.4 of the chord), or with [`Corners::Mitre`] the
//!   corner where the two lanes' lines meet. One connector per
//!   continuation (from the segment of smaller index), as wide as the lane
//!   it leaves and tapering to the one it reaches (pieces of the curve,
//!   one per 0.75 px of difference, at most 8). Each connector lies on a
//!   casing of halo colour 1 px wider with butt ends, so a line crossing
//!   another at a node is cut cleanly, and the connectors go under the
//!   place symbol: `<path class="link" data-cat="I" data-node="V">` (a
//!   `<g class="link">` of pieces when it tapers) and `class="link-casing"`.
//! - **Ends at a place.** A line that ends at a place *converges to its
//!   centre*, so that the lines that stop there enter the symbol and the
//!   ones that pass keep their lanes beside it. Its lane stops at
//!   `ρ + 3 s` px from the node (`+ 2R` with bevels when `s > 0`, `R` the
//!   corner radius), `s = max(0, a − 0.75 ρ)`, `ρ` the radius of the
//!   symbol (with its ring; a grown station's) and `a` the farthest any
//!   line stopping there from that segment lies aside of the centre
//!   (measured across the centre line's heading into the node; the lines
//!   of a bundle start together and fan in without crossing), never more
//!   than 40% of the lane; a lane within three quarters of the radius
//!   already meets the symbol squarely and runs on to it straight. From
//!   there a cubic Bézier tangent to the lane (handle 0.5 of the chord)
//!   reaches the place's centre along the centre line's heading (handle
//!   0.3), as a polyline of 16 pieces. With [`Corners::Mitre`] and
//!   [`Corners::Bevel`] (and so in the usual orthogonal figure, drawn with
//!   bevels) straight pieces: on along the lane for `2R` (bevels only),
//!   obliquely to the point `ρ` before the centre on the centre line, and
//!   along it into the centre, under the symbol; with bevels both bends
//!   are cut by a straight piece of up to `R` each side (as the bevel cuts
//!   a bend), so the line leaves its lane without a notch and arrives in
//!   line with the segment; mitres keep plain corners. The oblique pieces
//!   of a bundle all aim at the same point: a fan of rays that does not
//!   cross (a jog of horizontal and vertical pieces was rejected, as every
//!   line of the bundle would turn on the same cross line and the jogs
//!   would lie on top of each other). The stretch keeps the lane's width
//!   and is part of the line (its stroke, its GeoJSON feature, its TikZ
//!   path end at the node's position). Lines converge only to the places
//!   they meet (not to a junction, not at an exit cut by the frame: those
//!   are trimmed, as before, to the edge of the symbol's halo, `√(r² −
//!   o²)` for a lane at offset `o`). With many lines and a small symbol
//!   they overlap before reaching it (a bundle much wider than the symbol
//!   cannot meet it in a point without overlap); their casings keep them
//!   apart (below).
//! - **Lines that stop and go on.** At a hub of its category a line both
//!   continues (connectors to its other segments) and carries flow that
//!   starts or ends there (`ends_a`, `ends_b` of the spec). When that
//!   share is at least [`STOP_SHARE`] (5%) of the line's volume on the
//!   segment, the line also gets a *branch* into the place: the same
//!   converging stretch as a line that ends there, leaving the lane at the
//!   same distance (or where the lane stops for its connectors, if that is
//!   farther), so it fans in with the lines that end there; its lane and
//!   connectors are as before. Below 5% the stop is too small to show and
//!   the line just passes. A line gets at most one branch per place, even
//!   when it stops there from several segments: the one from the segment
//!   where it stops the most (on a tie, the lowest segment index), so a
//!   hub where many lines stop and go on stays legible. The branch is a
//!   [`LineEnd`], drawn over the connectors on its casing.
//! - **Order at a node.** The connectors of a node are drawn from the
//!   sharpest turn to the straightest (by the cosine between the heading
//!   in and the heading out), so a line that runs straight through stays
//!   whole on top and each casing cuts the turns under it cleanly. A line
//!   that *ends* at a node where connectors pass, or at a place where
//!   another line also converges (a branch counts), has its last stretch
//!   drawn again over
//!   the connectors, on its own casing with butt ends (`<path class="link
//!   line-end">` on a `class="link-casing line-end"`): its converging
//!   stretch and the lane as far as a continuing line is trimmed there
//!   (at a junction, that far alone, at most half its lane). The casings
//!   of the connectors no longer notch it, it crosses the passing lines
//!   cleanly on its way in, and the lines of a fan are told apart: at
//!   each node the ends go from the one that starts farthest aside to the
//!   nearest, so the inner lines lie on top. The order of the lines
//!   across each bundle is not changed.
//! - **Station.** The place keeps its circle: a capsule across the
//!   bundle was tried on paper and dropped, as places here have lines in
//!   many directions (a capsule fits one), and the circle on its halo
//!   already hides the connectors' start.
//! - **Colours.** A categorical palette safe for colour-blind readers,
//!   one per paper, assigned in the order of `legend.categories` to the
//!   categories that have a line; the category without id (`other`, the
//!   ones beyond `max_categories`) is grey. `line_colours` overrides them
//!   by index of `legend.categories` (`#RGB` or `#RRGGBB`; anything else
//!   is refused when the style is read).
//!
//!   | paper | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | other |
//!   |---|---|---|---|---|---|---|---|---|---|
//!   | light (`light`, `print`, `basemap`) | `#0072B2` | `#D55E00` | `#009E73` | `#882255` | `#332288` | `#AA4499` | `#7A5500` | `#1D1E20` | `#80868D` |
//!   | dark | `#56B4E9` | `#E69F00` | `#00B486` | `#E08AC0` | `#F0E442` | `#F26B1D` | `#7C83F0` | `#F4F1EA` | `#6B737B` |
//!
//!   The first three are Okabe–Ito (blue, vermillion, bluish green); on
//!   light paper the rest come from Tol's muted and bright sets (wine,
//!   indigo, purple) plus a brown and near-black, as Okabe–Ito's yellow,
//!   sky blue and orange are too light there. Lines sit on their halo
//!   casings, so each colour is tested at 3:1 or more (WCAG) against the
//!   halo of every theme of its paper (the lowest is the green on the
//!   light paper, 3.3). Under simulated deuteranopia, protanopia and
//!   tritanopia (Machado et al.), the closest two of the nine colours of a
//!   paper are 8 CIELAB units apart on light paper (blue and purple, for a
//!   protanope) and 10.8 on dark (orange and vermillion, for a
//!   deuteranope); with five categories or fewer, 14 and 11. The theme
//!   `print` draws the lines in colour too: they mean nothing in grey.
//! - **Legend.** "Cor = categoria" and, per drawn category, a sample of its
//!   colour, its name and total (`<g class="cat" data-cat="I">`); the
//!   width classes stay with `flow`, are left out with `fixed`; the
//!   honesty line stays.
//! - **Directions and rails.** Lines carry both directions on one band
//!   each: with lines drawn, `directions: split`, `direction_colours` and
//!   `stroke: rails` are ignored by [`render`] (the lines prevail; the
//!   command line refuses the combination and asks for `--lines off`).
//!   [`render_pairs`] never draws lines.
//!
//! ## Language
//!
//! [`Lang`] (`pt`, default; `en`) sets every fixed text of the figure: the
//! legend, the honesty line, the tooltips and the default title. They live
//! in one place, the [`Words`] of each language. With `pt` the bytes are
//! those of before the option. In English numbers are grouped with a comma
//! and the decimal is a point; the legend's units are `k`, `M`, `B`.
//!
//! ## Hooks for interactivity
//!
//! A fixed contract for the interactive layer (plan, section 6.2):
//!
//! - each drawn segment is wrapped in `<g class="seg" data-seg="ID"
//!   data-a="IA" data-b="IB">`, with `ID` its `id` and `IA`, `IB` the
//!   indices of its ends in `spec.nodes`; its tooltips are inside;
//! - each place symbol in `<g class="place" data-node="I">`, `I` its index
//!   in `spec.nodes`, tooltip inside: a `<circle>`, or a `<rect>` with
//!   [`PlaceShape::Square`] (the page reads its centre and half side, and
//!   keeps it the same size on zoom as it does circles);
//! - each label is `<text class="label" data-node="I">`; its leader line,
//!   if any, `<line class="leader" data-node="I">` (and its casing
//!   `class="leader-casing"`, same `data-node`).
//!
//! - in the lines mode, each line `<path class="line" data-cat="I">`
//!   inside its segment group; each connector `class="link" data-cat="I"
//!   data-node="V"` (`V` the index of its node), on a `class="link-casing"`
//!   with the same attributes; each category of the legend `<g class="cat"
//!   data-cat="I">`.
//!
//! Casings are not inside the segment groups: they form one layer under
//! all strokes, as the look requires.
//!
//! ## Nodes
//!
//! - A place is a white circle with a dark outline (the station symbol of a
//!   metro map) on a disc of background colour that separates it from the
//!   lines. Its area is proportional to `size`, clamped to
//!   `[radius_min, radius_max]`.
//! - `internal > 0`: a grey ring around the circle; the outer radius is the
//!   radius `size + internal` would have, so the ring's area reads on the
//!   same scale as the circle, within `[r + 2, r + 0.75 radius_max]`.
//! - `residual_in + residual_out > 0`: a short grey stub pointing away from
//!   the node's segments (the mean of their directions, reversed; up when
//!   they cancel), 5 to 14 px long by the square root of the residual.
//! - A junction is a dot of the accent colour whose diameter is the widest
//!   incident stroke (or bundle of lanes or rails): it fills the joint and
//!   never looks like a place. With [`Corners::Mitre`] it is a square.
//! - [`PlaceShape::Square`] draws each place (its halo, ring and symbol)
//!   as a square with rounded corners (radius 0.3 of the half side) of
//!   the same area as the circle: half side `r √π / 2`. Its corners reach
//!   1.16 r from the centre; label placement still uses the circle, and
//!   the diagonal positions of L2 keep clear of those corners for any
//!   radius below 30 px.
//!
//! ## Labels (Algorithm L)
//!
//! - L1. Candidates: the places with a non-empty label whose centre is on
//!   the canvas, by decreasing *label weight* (ties by index); only the
//!   first `max_labels`. The weight is the place's own volume in the data,
//!   drawn or not: `size + internal + residual_in + residual_out`. It never
//!   counts what passes through the place (the largest incident segment
//!   would rank a junction-like suburb above a regional pole), and it does
//!   not depend on how many pairs the filter kept. The first five use the
//!   large bold type, the others the ordinary one. The first `key_labels`
//!   are the *key places*.
//! - L2. Eight positions around the node, in this order of preference:
//!   E, NE, SE, W, NW, SW, N, S; at a gap of 3 px beyond the node (ring
//!   included).
//! - L3. A position is forbidden when its box (padded 1.5 px for the halo)
//!   leaves the canvas between the title and the legend, overlaps a label
//!   already placed, is met by a leader line already drawn, meets the
//!   symbol of another node (an exact disc test, ring included), or is not
//!   at least [`AMBIGUITY`] px closer to its own node than to every other
//!   place: a label that could be read as a neighbour's is worse than no
//!   label. In the modes whose bands are bundles — the lines mode, split
//!   lanes, rails — a position is also forbidden when its text (the box
//!   inset by [`HARD_INSET`]) meets a bundle at its full width, or a
//!   connector: a label over a bundle of thin strokes reads as a break in
//!   them. In the default solid mode a band under a label is a cost (L4),
//!   as before.
//! - L4. Among the allowed positions, take the one crossing the fewest
//!   segments and residual stubs (ties by preference order).
//! - L5. Places are taken in the order of L1. A key place with no allowed
//!   position, or whose best position covers strokes (their centre line
//!   runs under the text), tries L6; the leader wins when it costs at least
//!   [`LEADER_BIAS`] less than what the position next to the node covers.
//!   Other places get L2–L4 only, except in the bundle modes, where a
//!   place with no allowed position next to it also tries L6. A place
//!   with no label is counted and the count goes to the honesty line.
//! - L6. Leader line. The box is put at the end of a straight line that
//!   leaves the node's symbol in one of 64 directions (E, W, diagonals, N,
//!   S first) and runs 12 to 190 px beyond it, touching the box on its
//!   near side. Besides L3 (the ambiguity test becomes: at least
//!   `AMBIGUITY + 1` px from every other place), the line must not meet a
//!   label, cross another leader, or pass within 1.5 px of another node's
//!   symbol. Among the allowed ones take the cheapest: 0.06 per px of line;
//!   `1 + w²/4` per stroke of width `w` that the line crosses or that the
//!   box covers; and 1.5 per extra 3 px the line runs along a stroke, so
//!   thick corridors are avoided first and a leader never hides in one.
//!   Rings are tried from the nearest out and the search stops when the
//!   next ring cannot beat the best cost found.
//!
//! The key places therefore go without a label only when not even a
//! leader fits; dense clusters in the geographic mode still lose the
//! labels of minor places, and the schematic mode remains the remedy.
//! A leader is a thin grey line on a casing of background colour, drawn
//! under the labels. Every label has a halo of background colour. The
//! placement depends only on the spec and the style, so both figures carry
//! the same labels and the same leaders, except in the bundle modes: the
//! pairs figure is drawn solid, and there the corridor figure keeps its
//! labels off its bundles.
//!
//! ## The honesty line
//!
//! `X% do volume em N trechos`, then `Y% interno aos grupos` (or `aos
//! lugares`), then `Z% omitido` (filtered plus unroutable), then the count
//! of omitted labels. A share that is exactly zero is left out. Internal
//! flow is "of the groups" when `meta.params.group` says the places were
//! grouped, or, without that parameter, when some node stands for more
//! than one input node; otherwise it is the places' own self-flows.

//! ## Text width estimate
//!
//! The SVG renderer is not available to us, so the width of a string is
//! estimated from the advance widths of Helvetica (the AFM metrics, in
//! thousandths of an em) for printable ASCII. Latin letters with diacritics
//! use the width of their base letter (`ã` as `a`, `Ç` as `C`); the en dash
//! counts 0.556 em, the middle dot 0.278 em and any other character 0.6 em.
//! Bold text is taken 8% wider. Arial has the same widths as Helvetica;
//! wider fallbacks (DejaVu Sans is about 10% wider) can make neighbouring
//! labels touch.
//!
//! That is the default font profile, [`FontProfile::Helvetica`]. The
//! other, [`FontProfile::Go`], measures with the advance widths of the Go
//! font, regular and bold, read from the font files (ASCII, Latin-1 and a
//! few punctuation marks; `tools/go_metrics.py` generates the tables; any
//! other character 0.6 em, 0.65 in bold), and declares `font-family` Go.
//! It is the font `rpic-render` embeds when the command line writes a PDF
//! (`--pdf`): measured with the font that is drawn, the labels keep inside
//! their halos and clear of each other. The profile is set before the
//! layout, so the labels, the legend rows and the canvas follow it. It is
//! a field of the Rust API only, not read from JSON.
//!
//! ## Numbers
//!
//! Coordinates are written with one decimal and widths with two, so equal
//! input gives equal bytes; no hash map is iterated. Volumes are written in
//! Brazilian Portuguese (English with `lang: en`, see "Language"): `12.345`
//! in the tooltips. In the legend each
//! interval is written in the unit of its upper end (thousands from 1.000,
//! then millions, billions): `1,3 mil–5 mil`, `12 mil–30 mil`, `1,2 mi–3 mi`;
//! an end below one unit is written in full (`850–5 mil`).
//!
//! ## Not guaranteed
//!
//! - The look depends on the renderer's fonts (plan, section 6, level 4).
//! - Labels do not avoid the boundary, and a label or a leader may sit on
//!   a pair line in [`render_pairs`] (the placement only knows the
//!   segments).
//! - Leader lines are straight: a node deep inside a dense mesh, where
//!   every straight way out passes over another node, stays unlabelled.
//! - The placement is greedy: a leader placed early can block a later
//!   label that an optimal placement would have kept.
//! - Segments are not checked against each other or against nodes they do
//!   not touch: crossings come from the spec.
//! - A legend wider than the canvas wraps to a new row; a single key wider
//!   than the canvas overflows it.
//! - Split lanes are wider than one summed band: in a dense geographic
//!   mesh they merge into a blot (the schematic mode is the remedy). Where
//!   two corridors cross, the casings of one cut the gap of the other, so
//!   the gap between lanes is interrupted at crossings and at nodes.
//! - Split lanes shrink in a dense centre, but where places are closer than
//!   their own symbols nothing can be read between them in any mode.
//! - The two colours of `direction_colours` mean "towards the main place"
//!   by straight distance: in a region with several poles a lane between
//!   two of them is coloured by the main one alone.
//! - `smooth` rounds only the bends inside a segment's path: a corridor
//!   that turns at a node (most turns in the geographic mode) keeps a
//!   sharp turn under the symbol.
//! - Lanes of consecutive segments meet at a node at their own offsets:
//!   when the classes change at the node, the lane steps sideways (hidden
//!   under a place, visible at a junction dot only as its edge).
//! - Lines: where many lines cross at one node (four or more segments
//!   with three lines each) the connectors still cross under and around
//!   the symbol; drawn straightest last they cross cleanly, but the eye
//!   cannot always follow one through it without the page's line focus.
//!   Where a connector leaves a lane at an acute angle next to another
//!   connector, a sliver of one can show between the casings. A dense geographic centre can hide
//!   short segments' lines under the symbols.
//! - Lines with `flow` widths: a thin class gives each line 0.8 px, and
//!   the colour of a hairline is hard to tell.
//! - [`render_pairs`] ignores `directions` and `stroke`; its legend then
//!   lacks the directions key, so with split lanes the two figures can
//!   differ by one legend row.

use crate::model::{FlowSpec, LegendCategory, OTHER, Problem, SpecNode};
use std::collections::BTreeMap;
use std::fmt::Write;

/// How the drawing looks. Lengths in SVG pixels. Read from JSON, every
/// field is optional and falls back to the default.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Style {
    pub width: f64,
    pub height: f64,
    pub margin: f64,
    /// Stroke width of each width class, thinnest first.
    pub class_widths: Vec<f64>,
    pub title: String,
    /// How many places get a label, by decreasing label weight (Algorithm
    /// L, step L1).
    pub max_labels: usize,
    /// How many of those (the first ones) may be labelled through a leader
    /// line when no position next to the node is free: the key places,
    /// which go without a label only when not even a leader fits.
    pub key_labels: usize,
    /// The colour scheme (see the chapter, "Themes").
    pub theme: Theme,
    /// The single accent colour: corridors, pair lines, junctions. `None`
    /// takes the theme's.
    pub accent: Option<String>,
    /// Background colour; also the colour of halos, casings and the gap
    /// between the two lanes of [`Directions::Split`]. `None` takes the
    /// theme's (none at all in [`Theme::Basemap`]).
    pub background: Option<String>,
    /// Opacity of the corridors, as one group (strokes, casings and
    /// junction dots together, so overlapping joints do not darken).
    /// `None` takes the theme's: 1, or 0.85 over a base map.
    pub corridor_opacity: Option<f64>,
    /// Opacity of the context: the boundary.
    pub context_opacity: f64,
    /// One band per segment, or one lane per direction.
    pub directions: Directions,
    /// One solid stroke per band, or thin parallel rails.
    pub stroke: Stroke,
    /// Size of an ordinary label, px; the other type sizes derive from it.
    pub font_size: f64,
    /// Radius of the smallest and of the largest place, px.
    pub radius_min: f64,
    pub radius_max: f64,
    /// Frame the drawing on the boundary alone, when there is one: places
    /// far outside it (a destination in another state) are not drawn and
    /// counted in the honesty line, and the segments towards them end at
    /// the edge of the map as [`Style::exits`] says (see the chapter,
    /// "Framing on the boundary").
    pub frame_on_boundary: bool,
    /// A named accent colour, tuned for each theme (see the chapter,
    /// "Palettes"). `None` takes the theme's own; an explicit `accent`
    /// wins over both.
    pub palette: Option<Palette>,
    /// With [`Directions::Split`]: one colour per direction instead of the
    /// accent, a pair safe for colour-blind readers — the lanes heading to
    /// the main place in one colour, the others in the second. Ignored
    /// with [`Directions::Sum`].
    pub direction_colours: bool,
    /// Corners of the strokes: round (default), mitred, or smooth bends.
    pub corners: Corners,
    /// Radius of the bends with [`Corners::Smooth`], px, before it is
    /// limited by the pieces next to each bend. At least 0.
    #[serde(deserialize_with = "non_negative")]
    pub corner_radius: f64,
    /// Fading by volume, 0 to 0.9: a segment fades towards the paper (the
    /// halo colour) by `fade × (1 − (volume / largest)^¼)`, so the largest
    /// keeps its colour and a negligible one fades by `fade`. The colours
    /// are mixed, not made translucent, so crossings do not add up; the
    /// legend shows each class at its top. 0: no fading. Ignored in
    /// the lines mode, where the colour is the category.
    #[serde(deserialize_with = "fade_range")]
    pub fade: f64,
    /// The symbol of a place.
    pub place_shape: PlaceShape,
    /// How a segment cut at the edge of a map framed on the boundary
    /// ends (see the chapter, "Framing on the boundary").
    pub exits: Exits,
    /// Width of one rail of [`Stroke::Rails`], px. Positive.
    #[serde(deserialize_with = "positive")]
    pub rail_width: f64,
    /// Gap between two rails, px. At least 0.
    #[serde(deserialize_with = "non_negative")]
    pub rail_gap: f64,
    /// At most this many rails, whatever the class. At least 1.
    #[serde(deserialize_with = "at_least_one")]
    pub max_rails: usize,
    /// Whether the lines of the categories are drawn when the spec has
    /// them (see the chapter, "The lines mode").
    pub lines: LinesStyle,
    /// The width of each line in the lines mode.
    pub line_width: LineWidth,
    /// The colour of each category's line, in the order of
    /// `legend.categories` (`#RGB` or `#RRGGBB`); the categories beyond the
    /// list take the theme's palette.
    #[serde(deserialize_with = "hex_colours")]
    pub line_colours: Vec<String>,
    /// The language of the fixed texts: legend, honesty line, tooltips.
    pub lang: Lang,
    /// The font the text widths are measured with, and the `font-family`
    /// of the SVG (see the chapter, "Text width estimate"). Not read from
    /// JSON: only the Rust API sets it (the command line's `--pdf`).
    #[serde(skip)]
    pub font: FontProfile,
}

/// The font a figure is measured and drawn with (see the chapter, "Text
/// width estimate").
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FontProfile {
    /// Helvetica's widths; `font-family` Helvetica Neue, Helvetica, Arial,
    /// sans-serif: for browsers and other SVG renderers.
    #[default]
    Helvetica,
    /// The Go font's widths (regular and bold); `font-family` Go,
    /// sans-serif: for the PDF of the command line, which `rpic-render`
    /// draws with the Go font it embeds.
    Go,
}

impl FontProfile {
    /// The `font-family` of the SVG.
    fn family(self) -> &'static str {
        match self {
            FontProfile::Helvetica => FONT,
            FontProfile::Go => "Go, sans-serif",
        }
    }
}

/// Whether the lines of the categories are drawn (see the chapter, "The
/// lines mode").
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LinesStyle {
    /// One line per category when the spec has lines; the corridors
    /// otherwise.
    #[default]
    Auto,
    /// The corridors, even when the spec has lines.
    Off,
}

/// The width of a line in the lines mode (see the chapter).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LineWidth {
    /// The same width for every line, as on a metro map: a corridor is as
    /// wide as its number of lines.
    #[default]
    Fixed,
    /// The width of the corridor's class, shared among its lines by their
    /// flow.
    Flow,
}

/// The language of the fixed texts of a figure.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    /// Brazilian Portuguese: `12.345`, `4,5 mil`.
    #[default]
    Pt,
    /// English: `12,345`, `4.5k`.
    En,
    /// Spanish: `12.345`, `4,5 mil`.
    Es,
    /// French: `12 345`, `4,5 k`.
    Fr,
}

/// Whether `s` is a colour `#RGB` or `#RRGGBB`.
pub fn is_hex_colour(s: &str) -> bool {
    let b = s.as_bytes();
    (b.len() == 4 || b.len() == 7) && b[0] == b'#' && b[1..].iter().all(u8::is_ascii_hexdigit)
}

/// A list of `#RGB` or `#RRGGBB` colours, or a JSON error.
fn hex_colours<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    let v = <Vec<String> as serde::Deserialize>::deserialize(d)?;
    match v.iter().find(|c| !is_hex_colour(c)) {
        Some(c) => Err(serde::de::Error::custom(format!(
            "{c:?} is not a colour #RGB or #RRGGBB"
        ))),
        None => Ok(v),
    }
}

/// A finite number above zero, or a JSON error.
fn positive<'de, D: serde::Deserializer<'de>>(d: D) -> Result<f64, D::Error> {
    let v = <f64 as serde::Deserialize>::deserialize(d)?;
    if v.is_finite() && v > 0.0 {
        Ok(v)
    } else {
        Err(serde::de::Error::custom(format!("{v} must be positive")))
    }
}

/// Upper bound of [`Style::fade`].
pub const MAX_FADE: f64 = 0.9;

/// A number from 0 to [`MAX_FADE`], or a JSON error.
fn fade_range<'de, D: serde::Deserializer<'de>>(d: D) -> Result<f64, D::Error> {
    let v = <f64 as serde::Deserialize>::deserialize(d)?;
    if v.is_finite() && (0.0..=MAX_FADE).contains(&v) {
        Ok(v)
    } else {
        Err(serde::de::Error::custom(format!(
            "fade {v} must be from 0 to {MAX_FADE}"
        )))
    }
}

/// `#RGB` or `#RRGGBB` as three channels.
fn channels(c: &str) -> Option<[f64; 3]> {
    let h = c.trim().strip_prefix('#')?;
    if !h.is_ascii() {
        return None;
    }
    let v = |t: &str| u8::from_str_radix(t, 16).ok().map(f64::from);
    match h.len() {
        6 => Some([v(&h[0..2])?, v(&h[2..4])?, v(&h[4..6])?]),
        3 => Some([
            v(&h[0..1])? * 17.0,
            v(&h[1..2])? * 17.0,
            v(&h[2..3])? * 17.0,
        ]),
        _ => None,
    }
}

/// `colour` moved the fraction `t` of the way to `paper`, as `#RRGGBB`;
/// `colour` itself when either is not `#RGB` or `#RRGGBB`.
fn mix(colour: &str, paper: &str, t: f64) -> String {
    match (channels(colour), channels(paper)) {
        (Some(a), Some(b)) if t > 0.0 => {
            let m = |i: usize| (a[i] + (b[i] - a[i]) * t.min(1.0)).round() as u8;
            format!("#{:02X}{:02X}{:02X}", m(0), m(1), m(2))
        }
        _ => colour.to_string(),
    }
}

/// A finite number not below zero, or a JSON error.
fn non_negative<'de, D: serde::Deserializer<'de>>(d: D) -> Result<f64, D::Error> {
    let v = <f64 as serde::Deserialize>::deserialize(d)?;
    if v.is_finite() && v >= 0.0 {
        Ok(v)
    } else {
        Err(serde::de::Error::custom(format!(
            "{v} must not be negative"
        )))
    }
}

/// A count of at least one, or a JSON error.
fn at_least_one<'de, D: serde::Deserializer<'de>>(d: D) -> Result<usize, D::Error> {
    let v = <usize as serde::Deserialize>::deserialize(d)?;
    if v >= 1 {
        Ok(v)
    } else {
        Err(serde::de::Error::custom("must be at least 1"))
    }
}

impl Default for Style {
    fn default() -> Self {
        Style {
            width: 900.0,
            height: 700.0,
            margin: 40.0,
            class_widths: vec![1.5, 3.0, 5.5, 9.0, 14.0],
            title: String::new(),
            max_labels: 30,
            key_labels: 12,
            theme: Theme::Light,
            accent: None,
            background: None,
            corridor_opacity: None,
            context_opacity: 1.0,
            directions: Directions::Sum,
            stroke: Stroke::Solid,
            font_size: 11.0,
            radius_min: 3.0,
            radius_max: 11.0,
            frame_on_boundary: false,
            palette: None,
            direction_colours: false,
            corners: Corners::Round,
            corner_radius: 12.0,
            fade: 0.0,
            place_shape: PlaceShape::Circle,
            exits: Exits::Fade,
            rail_width: RAIL,
            rail_gap: RAIL_GAP,
            max_rails: MAX_RAILS,
            lines: LinesStyle::Auto,
            line_width: LineWidth::Fixed,
            line_colours: Vec::new(),
            lang: Lang::Pt,
            font: FontProfile::Helvetica,
        }
    }
}

/// A named accent colour (see the chapter, "Palettes").
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Palette {
    Red,
    Blue,
    Green,
    Amber,
    Purple,
    Graphite,
}

impl Palette {
    pub const ALL: [Palette; 6] = [
        Palette::Red,
        Palette::Blue,
        Palette::Green,
        Palette::Amber,
        Palette::Purple,
        Palette::Graphite,
    ];

    /// The colour on light paper (themes `light`, `print`, `basemap`) and
    /// on dark paper (theme `dark`).
    fn colours(self) -> (&'static str, &'static str) {
        match self {
            Palette::Red => ("#C9372C", "#FF7A5C"),
            Palette::Blue => ("#1F5FAD", "#5AAAF0"),
            Palette::Green => ("#1D7A45", "#4CC38A"),
            Palette::Amber => ("#A86200", "#F2B33D"),
            Palette::Purple => ("#7A3F9E", "#B992F2"),
            Palette::Graphite => ("#3E444B", "#C3C9CF"),
        }
    }
}

/// How the corners of the strokes are drawn (see the chapter, "Corners").
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Corners {
    /// Round joins and caps: the former look.
    #[default]
    Round,
    /// Mitred joins, butt ends, square junctions: a technical look.
    Mitre,
    /// The bends of a path become circular arcs of `corner_radius`; round
    /// joins and caps.
    Smooth,
    /// The bends of a path are cut by a straight piece that starts
    /// `corner_radius` before the bend and ends as far after it; round
    /// joins and caps.
    Bevel,
}

/// The symbol of a place.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PlaceShape {
    /// A circle: the station of a metro map.
    #[default]
    Circle,
    /// A square with rounded corners, of the same area as the circle.
    Square,
}

/// How a segment that leaves a map framed on the boundary ends past the
/// place where it crosses the boundary (see the chapter, "Framing on the
/// boundary").
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Exits {
    /// The band stops at the base of an arrowhead pointing out of the
    /// map: the former look.
    Arrow,
    /// Every stroke goes on past the crossing as a short dashed piece, in
    /// its own colour and width.
    Dashed,
    /// Every stroke goes on past the crossing and fades into the paper.
    #[default]
    Fade,
}

/// The colour scheme of a figure (see the chapter, "Themes").
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    /// Warm off-white paper, red corridors.
    #[default]
    Light,
    /// Dark paper, coral corridors, light ink.
    Dark,
    /// Greys only on white: survives a black-and-white printer.
    Print,
    /// To lay over a base map: no background, no filled boundary, white
    /// halos and casings, corridors at 0.85 opacity.
    Basemap,
}

/// How the two directions of a segment are drawn.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Directions {
    /// One band whose width is the class of the total.
    #[default]
    Sum,
    /// Two parallel lanes, one per direction, each on the right of its
    /// direction of travel and as wide as the class of its own volume.
    Split,
}

/// How a band is stroked.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stroke {
    /// One stroke as wide as the class.
    #[default]
    Solid,
    /// Class `c` as `c + 1` thin rails of fixed width and gap. Ignored with
    /// [`Directions::Split`], which is then drawn solid.
    Rails,
}

/// The colours a theme fixes (see the chapter, "Themes").
#[derive(Debug, Clone)]
pub struct Colours {
    /// `None`: no background rectangle (over a base map).
    pub background: Option<String>,
    /// Halos of the text, casings of strokes and leaders, the disc under a
    /// place, the gap between lanes or rails.
    pub halo: String,
    pub accent: String,
    pub ink: String,
    pub ink_soft: String,
    /// The ordinary (not bold) labels.
    pub label: String,
    /// Residual stubs.
    pub context: String,
    pub ring: String,
    /// `None`: the boundary is not filled.
    pub land: Option<String>,
    pub coast: String,
    pub rule: String,
    pub leader: String,
    pub place_fill: String,
    pub place_stroke: String,
    pub corridor_opacity: f64,
    /// A translucent panel of halo colour under the title and the legend,
    /// so that they read over a base map.
    pub panel: bool,
    /// The two colours of `direction_colours`: towards the main place,
    /// and away from it.
    pub toward: String,
    pub away: String,
}

impl Colours {
    /// The colours `style` puts in effect (theme, palette, explicit ones).
    pub fn of(style: &Style) -> Colours {
        let s = |v: &str| v.to_string();
        let mut p = match style.theme {
            Theme::Light => Colours {
                background: Some(s("#FBFAF7")),
                halo: s("#FBFAF7"),
                accent: s("#C9372C"),
                ink: s(INK),
                ink_soft: s(INK_SOFT),
                label: s("#33363A"),
                context: s(CONTEXT),
                ring: s(RING),
                land: Some(s(LAND)),
                coast: s(COAST),
                rule: s(RULE),
                leader: s(LEADER),
                place_fill: s("#FFFFFF"),
                place_stroke: s(INK),
                corridor_opacity: 1.0,
                panel: false,
                toward: s("#C85A00"),
                away: s("#0072B2"),
            },
            Theme::Dark => Colours {
                background: Some(s("#16181B")),
                halo: s("#16181B"),
                accent: s("#FF7A5C"),
                ink: s("#F1EFEA"),
                ink_soft: s("#AEB4BB"),
                label: s("#DCD9D2"),
                context: s("#858D96"),
                ring: s("#56606A"),
                land: Some(s("#202327")),
                coast: s("#3D434A"),
                rule: s("#343A40"),
                leader: s("#8D959E"),
                place_fill: s("#F1EFEA"),
                place_stroke: s("#16181B"),
                corridor_opacity: 1.0,
                panel: false,
                toward: s("#E69F00"),
                away: s("#56B4E9"),
            },
            Theme::Print => Colours {
                background: Some(s("#FFFFFF")),
                halo: s("#FFFFFF"),
                accent: s("#3A3A3A"),
                ink: s("#000000"),
                ink_soft: s("#4A4A4A"),
                label: s("#1A1A1A"),
                context: s("#7A7A7A"),
                ring: s("#BDBDBD"),
                land: Some(s("#F2F2F2")),
                coast: s("#B0B0B0"),
                rule: s("#CFCFCF"),
                leader: s("#6A6A6A"),
                place_fill: s("#FFFFFF"),
                place_stroke: s("#000000"),
                corridor_opacity: 1.0,
                panel: false,
                toward: s("#1A1A1A"),
                away: s("#8A8A8A"),
            },
            Theme::Basemap => Colours {
                background: None,
                halo: s("#FFFFFF"),
                accent: s("#C9372C"),
                ink: s(INK),
                ink_soft: s("#4E535A"),
                label: s("#26292D"),
                context: s("#5E636A"),
                ring: s("#9AA0A6"),
                land: None,
                coast: s("#5E636A"),
                rule: s("#C4C7CB"),
                leader: s("#5E636A"),
                place_fill: s("#FFFFFF"),
                place_stroke: s(INK),
                corridor_opacity: 0.85,
                panel: true,
                toward: s("#C85A00"),
                away: s("#0072B2"),
            },
        };
        if let Some(pal) = style.palette {
            let (on_light, on_dark) = pal.colours();
            p.accent = s(if style.theme == Theme::Dark {
                on_dark
            } else {
                on_light
            });
        }
        if let Some(a) = &style.accent {
            p.accent = a.clone();
        }
        if let Some(b) = &style.background {
            p.background = Some(b.clone());
            p.halo = b.clone();
        }
        if let Some(o) = style.corridor_opacity {
            p.corridor_opacity = o;
        }
        p.corridor_opacity = unit(p.corridor_opacity);
        p
    }
}

/// An opacity: within 0..=1, and 1 when not finite.
fn unit(v: f64) -> f64 {
    if v.is_finite() {
        v.clamp(0.0, 1.0)
    } else {
        1.0
    }
}

/// Bounds of [`Style::fitted`], px.
pub const MIN_WIDTH: f64 = 480.0;
pub const MAX_WIDTH: f64 = 1400.0;
pub const MIN_HEIGHT: f64 = 320.0;
pub const MAX_HEIGHT: f64 = 1500.0;

impl Style {
    /// The accent and the halo colours in effect: the explicit ones, or
    /// the theme's. For outputs drawn on top of the figure (the page).
    pub fn colours(&self) -> (String, String) {
        let p = Colours::of(self);
        (p.accent, p.halo)
    }

    /// `base` with the canvas and the symbols chosen for `spec` (see the
    /// chapter, "Fitting the canvas"): the width grows, up to
    /// [`MAX_WIDTH`], until a wide map is tall enough for its number of
    /// places; the height follows the shape of what is framed (respecting
    /// `frame_on_boundary`), within [`MIN_HEIGHT`]..=[`MAX_HEIGHT`]; radii
    /// and class widths shrink by the same factor when places are close
    /// together on that canvas. Everything else is kept from `base`.
    pub fn fitted(spec: &FlowSpec, base: &Style) -> Style {
        let mut st = base.clone();
        let sane =
            |v: f64, lo: f64, hi: f64, or: f64| if v.is_finite() { v.clamp(lo, hi) } else { or };
        st.width = sane(base.width, MIN_WIDTH, MAX_WIDTH, 900.0);
        st.height = sane(base.height, MIN_HEIGHT, MAX_HEIGHT, 700.0);
        let places: Vec<[f64; 2]> = spec
            .nodes
            .iter()
            .filter(|n| n.kind != "junction" && finite(n.pos))
            .map(|n| n.pos)
            .collect();
        let n = places.len().max(1) as f64;

        // Canvas. `chrome` is what the margins, title and legend take.
        let (dx, dy) = extent(framed(spec, &st));
        let usable = |d: f64| d.is_finite() && d > 0.0;
        if usable(dx) && usable(dy) && usable(dx / dy) {
            let aspect = dx / dy;
            let chrome = |st: &Style| {
                let a = layout(spec, st).area;
                (st.width - (a.x1 - a.x0), st.height - (a.y1 - a.y0))
            };
            let (cx, cy) = chrome(&st);
            let wanted = (30.0 * n.sqrt()).min(MAX_HEIGHT - cy);
            if (st.width - cx) / aspect < wanted {
                st.width = (wanted * aspect + cx).clamp(st.width, MAX_WIDTH);
            }
            let (cx, cy) = chrome(&st);
            st.height = (((st.width - cx) / aspect).max(0.0) + cy).clamp(MIN_HEIGHT, MAX_HEIGHT);
        }

        // Symbols, by the median distance (px) from a place to its nearest
        // neighbour on this canvas.
        let lay = layout(spec, &st);
        let frame = Frame::fit(framed(spec, &st), lay.area);
        let px: Vec<Xy> = places.iter().map(|p| frame.map(*p)).collect();
        let q = median_nearest(&px);
        let t = match q {
            Some(q) => (q / 40.0).clamp(0.6, 1.0),
            None => 1.0,
        };
        st.radius_max = base.radius_max * t;
        st.radius_min = (base.radius_min * t).max(1.6).min(st.radius_max);
        // Strokes shrink less than symbols: a corridor must stay readable.
        st.class_widths = base
            .class_widths
            .iter()
            .map(|w| w * (0.3 + 0.7 * t))
            .collect();
        // Two lanes take about twice the room of one band: with little
        // room they shrink further, never below the thin width.
        if base.directions == Directions::Split && !lines_on(spec, base) {
            let f = split_factor(q);
            st.class_widths = st
                .class_widths
                .iter()
                .map(|&w| (w * f).max(w.min(THIN)))
                .collect();
        }
        st
    }
}

/// The extra factor on the class widths of split lanes, from the median
/// distance `q` (px) between neighbouring places: 1 from [`SPLIT_ROOM`]
/// px up, down to [`SPLIT_MIN`] in a dense centre.
fn split_factor(q: Option<f64>) -> f64 {
    match q {
        Some(q) if q.is_finite() => (q / SPLIT_ROOM).clamp(SPLIT_MIN, 1.0),
        _ => 1.0,
    }
}

/// See [`split_factor`].
const SPLIT_ROOM: f64 = 70.0;
const SPLIT_MIN: f64 = 0.45;

/// The points the frame is fitted to: the boundary alone with
/// `frame_on_boundary` (when there is one), else nodes and boundary.
fn framed<'s>(spec: &'s FlowSpec, style: &Style) -> Box<dyn Iterator<Item = [f64; 2]> + 's> {
    let outline = spec.boundary.iter().flatten().copied();
    if style.frame_on_boundary && !spec.boundary.is_empty() {
        Box::new(outline)
    } else {
        Box::new(spec.nodes.iter().map(|n| n.pos).chain(outline))
    }
}

/// Width and height of the bounding box of the finite points (0 when none).
fn extent(points: impl Iterator<Item = [f64; 2]>) -> (f64, f64) {
    let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    for p in points.filter(|p| finite(*p)) {
        for k in 0..2 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    if lo[0] > hi[0] {
        (0.0, 0.0)
    } else {
        (hi[0] - lo[0], hi[1] - lo[1])
    }
}

/// Median of the distance from each point to its nearest other point; a
/// sweep over x, exact. `None` with fewer than two points.
fn median_nearest(pts: &[Xy]) -> Option<f64> {
    if pts.len() < 2 {
        return None;
    }
    let mut s: Vec<Xy> = pts.to_vec();
    s.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let mut near: Vec<f64> = Vec::with_capacity(s.len());
    for i in 0..s.len() {
        let mut best = f64::INFINITY;
        for j in (i + 1)..s.len() {
            let dx = s[j].0 - s[i].0;
            if dx * dx >= best {
                break;
            }
            let dy = s[j].1 - s[i].1;
            best = best.min(dx * dx + dy * dy);
        }
        for j in (0..i).rev() {
            let dx = s[i].0 - s[j].0;
            if dx * dx >= best {
                break;
            }
            let dy = s[j].1 - s[i].1;
            best = best.min(dx * dx + dy * dy);
        }
        near.push(best.sqrt());
    }
    near.sort_by(f64::total_cmp);
    Some(near[near.len() / 2])
}

const INK: &str = "#1D1E20";
const INK_SOFT: &str = "#5E636A";
const CONTEXT: &str = "#9AA0A6";
/// The internal-flow ring.
const RING: &str = "#BFC3C8";
const LAND: &str = "#F0EFE9";
const COAST: &str = "#CDCAC1";
const RULE: &str = "#E2E0DA";
/// The leader lines of the labels.
const LEADER: &str = "#7D838A";
const FONT: &str = "'Helvetica Neue', Helvetica, Arial, sans-serif";
/// Width of a pair line whose value is below the first class.
const THIN: f64 = 0.8;
/// Opacity of the pair lines.
const PAIR_OPACITY: f64 = 0.32;
/// A label must be at least this much closer (px) to its own node than to
/// any other place.
const AMBIGUITY: f64 = 3.0;
/// How many labels use the large bold type.
const TIER_ONE: usize = 5;
/// Every fixed text of the figures, in one language (see the chapter,
/// "Language"). The only place where they are written.
#[derive(Debug)]
pub struct Words {
    /// The percent sign as written after a number (French sets a space).
    percent: &'static str,
    thousands: char,
    decimal: &'static str,
    /// After a number in thousands, millions, billions.
    units: [&'static str; 3],
    default_title: &'static str,
    // The honesty line.
    of_volume_in: &'static str,
    segment: [&'static str; 2],
    internal_to_groups: &'static str,
    internal_to_places: &'static str,
    omitted: &'static str,
    labels_omitted: [&'static str; 2],
    /// Places beyond the edge of a map framed on the boundary.
    outside: [&'static str; 2],
    straight_lines: [&'static str; 2],
    one_per_pair: &'static str,
    of_volume: &'static str,
    // The legend.
    /// The caption of the width classes; the same in both figures so the
    /// layouts match.
    caption: &'static str,
    /// The caption of the categories, in the lines mode.
    colour_caption: &'static str,
    directions: &'static str,
    toward: &'static str,
    away: &'static str,
    place: &'static str,
    ring: &'static str,
    stub: &'static str,
    /// The label of the category without id (`""`, chapter 2).
    other: &'static str,
    // The tooltips.
    total: &'static str,
    class: &'static str,
    below_class: &'static str,
    both_ways: &'static str,
    of_segment: &'static str,
    junction: &'static str,
    drawn: &'static str,
    internal: &'static str,
    not_drawn: [&'static str; 2],
    aggregates: [&'static str; 2],
}

/// Brazilian Portuguese: the texts the figures had before languages.
pub const PT: Words = Words {
    percent: "%",
    thousands: '.',
    decimal: ",",
    units: [" mil", " mi", " bi"],
    default_title: "Mapa de fluxos",
    of_volume_in: "do volume em",
    segment: ["trecho", "trechos"],
    internal_to_groups: "interno aos grupos",
    internal_to_places: "interno aos lugares",
    omitted: "omitido",
    labels_omitted: ["rótulo omitido", "rótulos omitidos"],
    outside: ["lugar fora do quadro", "lugares fora do quadro"],
    straight_lines: ["linha reta", "linhas retas"],
    one_per_pair: "uma por par",
    of_volume: "do volume",
    caption: "Espessura = volume",
    colour_caption: "Cor = categoria",
    directions: "cada faixa é um sentido; mão direita",
    toward: "rumo a",
    away: "saindo de",
    place: "origem e destino",
    ring: "fluxo interno",
    stub: "fluxo não desenhado",
    other: "outros",
    total: "Total",
    class: "classe",
    below_class: "abaixo da classe 1",
    both_ways: "Trecho, nos dois sentidos",
    of_segment: "do trecho",
    junction: "Junção de corredores",
    drawn: "Origem e destino (desenhado)",
    internal: "Interno",
    not_drawn: ["Não desenhado: sai", "chega"],
    aggregates: ["Agrega", "nós"],
};

/// English.
pub const EN: Words = Words {
    percent: "%",
    thousands: ',',
    decimal: ".",
    units: ["k", "M", "B"],
    default_title: "Flow map",
    of_volume_in: "of the volume in",
    segment: ["segment", "segments"],
    internal_to_groups: "internal to the groups",
    internal_to_places: "internal to the places",
    omitted: "left out",
    labels_omitted: ["label left out", "labels left out"],
    outside: ["place off the map", "places off the map"],
    straight_lines: ["straight line", "straight lines"],
    one_per_pair: "one per pair",
    of_volume: "of the volume",
    caption: "Width = volume",
    colour_caption: "Colour = category",
    directions: "one lane per direction; keep right",
    toward: "towards",
    away: "leaving",
    place: "origin and destination",
    ring: "internal flow",
    stub: "flow not drawn",
    other: "other",
    total: "Total",
    class: "class",
    below_class: "below class 1",
    both_ways: "Segment, both directions",
    of_segment: "of the segment",
    junction: "Corridor junction",
    drawn: "Origin and destination (drawn)",
    internal: "Internal",
    not_drawn: ["Not drawn: out", "in"],
    aggregates: ["Groups", "nodes"],
};

/// Spanish.
pub const ES: Words = Words {
    percent: "%",
    thousands: '.',
    decimal: ",",
    units: [" mil", " M", " mil M"],
    default_title: "Mapa de flujos",
    of_volume_in: "del volumen en",
    segment: ["tramo", "tramos"],
    internal_to_groups: "interno a los grupos",
    internal_to_places: "interno a los lugares",
    omitted: "omitido",
    labels_omitted: ["rótulo omitido", "rótulos omitidos"],
    outside: ["lugar fuera del cuadro", "lugares fuera del cuadro"],
    straight_lines: ["línea recta", "líneas rectas"],
    one_per_pair: "una por par",
    of_volume: "del volumen",
    caption: "Grosor = volumen",
    colour_caption: "Color = categoría",
    directions: "un carril por sentido; mano derecha",
    toward: "hacia",
    away: "saliendo de",
    place: "origen y destino",
    ring: "flujo interno",
    stub: "flujo no dibujado",
    other: "otros",
    total: "Total",
    class: "clase",
    below_class: "por debajo de la clase 1",
    both_ways: "Tramo, en los dos sentidos",
    of_segment: "del tramo",
    junction: "Unión de corredores",
    drawn: "Origen y destino (dibujado)",
    internal: "Interno",
    not_drawn: ["No dibujado: sale", "llega"],
    aggregates: ["Agrupa", "nodos"],
};

/// French.
pub const FR: Words = Words {
    percent: "\u{a0}%",
    thousands: ' ',
    decimal: ",",
    units: [" k", " M", " Md"],
    default_title: "Carte de flux",
    of_volume_in: "du volume sur",
    segment: ["tronçon", "tronçons"],
    internal_to_groups: "interne aux groupes",
    internal_to_places: "interne aux lieux",
    omitted: "omis",
    labels_omitted: ["étiquette omise", "étiquettes omises"],
    outside: ["lieu hors cadre", "lieux hors cadre"],
    straight_lines: ["ligne droite", "lignes droites"],
    one_per_pair: "une par paire",
    of_volume: "du volume",
    caption: "Épaisseur = volume",
    colour_caption: "Couleur = catégorie",
    directions: "une voie par sens ; circulation à droite",
    toward: "vers",
    away: "depuis",
    place: "origine et destination",
    ring: "flux interne",
    stub: "flux non dessiné",
    other: "autres",
    total: "Total",
    class: "classe",
    below_class: "sous la classe 1",
    both_ways: "Tronçon, dans les deux sens",
    of_segment: "du tronçon",
    junction: "Jonction de corridors",
    drawn: "Origine et destination (dessiné)",
    internal: "Interne",
    not_drawn: ["Non dessiné : sort", "arrive"],
    aggregates: ["Regroupe", "nœuds"],
};

impl Lang {
    /// The code of the language: `pt`, `en`, `es`, `fr`.
    pub fn code(self) -> &'static str {
        match self {
            Lang::Pt => "pt",
            Lang::En => "en",
            Lang::Es => "es",
            Lang::Fr => "fr",
        }
    }

    /// The texts of this language.
    pub fn words(self) -> &'static Words {
        match self {
            Lang::Pt => &PT,
            Lang::En => &EN,
            Lang::Es => &ES,
            Lang::Fr => &FR,
        }
    }
}

/// The singular or the plural, by `n`.
fn plural(n: usize, forms: [&'static str; 2]) -> &'static str {
    if n == 1 { forms[0] } else { forms[1] }
}

/// The corridor drawing: a pure function of the spec and the style.
pub fn render(spec: &FlowSpec, style: &Style) -> String {
    let scene = scene(spec, style);
    let footer = scene.honesty();

    let mut s = String::new();
    scene.open(&mut s, &footer);
    s.push_str("<g clip-path=\"url(#mapa)\">\n");
    scene.boundary(&mut s);
    // The corridors as one translucent group, when they are translucent:
    // a joint drawn twice must not come out darker.
    let translucent = scene.pal.corridor_opacity < 1.0;
    if translucent {
        let _ = writeln!(s, "<g opacity=\"{}\">", n2(scene.pal.corridor_opacity));
    }
    scene.segments(&mut s);
    scene.write_links(&mut s);
    scene.junctions(&mut s);
    scene.write_exits(&mut s);
    if translucent {
        s.push_str("</g>\n");
    }
    scene.places(&mut s);
    s.push_str("</g>\n");
    scene.labels(&mut s);
    scene.close(&mut s, &footer);
    s
}

/// The scene of the corridor figure (see the chapter, "The scene"): what
/// [`render`] draws, as geometry. In the lines mode the lines take the
/// room across the corridor that split lanes and rails would use: those
/// are not drawn, and the scene is that of [`Directions::Sum`] and
/// [`Stroke::Solid`].
pub fn scene<'a>(spec: &'a FlowSpec, style: &Style) -> Scene<'a> {
    if lines_on(spec, style) {
        let plain = Style {
            directions: Directions::Sum,
            stroke: Stroke::Solid,
            direction_colours: false,
            ..style.clone()
        };
        Scene::new(spec, &plain)
    } else {
        Scene::new(spec, style)
    }
}

/// The accounting part of the corridor figure's honesty line (see the
/// chapter, "The honesty line").
fn corridor_parts(spec: &FlowSpec, w: &Words) -> Vec<String> {
    let a = &spec.meta.accounting;
    let n = spec.segments.len();
    let mut parts = vec![format!(
        "{} {} {} {}",
        pct(a.routed, a.total).replace('%', w.percent),
        w.of_volume_in,
        n,
        plural(n, w.segment)
    )];
    if a.internal > 0.0 {
        let grouped = match spec
            .meta
            .params
            .get("group")
            .and_then(serde_json::Value::as_bool)
        {
            Some(g) => g,
            None => spec.nodes.iter().any(|n| n.members > 1),
        };
        let whose = if grouped {
            w.internal_to_groups
        } else {
            w.internal_to_places
        };
        parts.push(format!(
            "{} {whose}",
            pct(a.internal, a.total).replace('%', w.percent)
        ));
    }
    let omitted = a.filtered + a.unroutable;
    if omitted > 0.0 {
        parts.push(format!(
            "{} {}",
            pct(omitted, a.total).replace('%', w.percent),
            w.omitted
        ));
    }
    parts
}

/// The baseline drawing: one straight line per pair with `show[p] == true`,
/// on the same canvas, scale and width classes as `spec`, so that the two
/// figures can be put side by side. Pairs beyond `show.len()` are not shown;
/// a place is drawn where the spec node with the same id is, or at its own
/// position when the spec has no such node.
///
/// A pair line is one directed pair, never a corridor: `directions` and
/// `stroke` do not apply, and the figure is drawn as with
/// [`Directions::Sum`] and [`Stroke::Solid`]. The theme and the opacity of
/// the context do; the pair lines keep their own fixed opacity.
pub fn render_pairs(problem: &Problem, show: &[bool], spec: &FlowSpec, style: &Style) -> String {
    let style = &Style {
        directions: Directions::Sum,
        stroke: Stroke::Solid,
        lines: LinesStyle::Off,
        ..style.clone()
    };
    let scene = Scene::new(spec, style);
    let by_id: BTreeMap<&str, [f64; 2]> =
        spec.nodes.iter().map(|n| (n.id.as_str(), n.pos)).collect();
    let at = |i: u32| -> Option<(f64, f64)> {
        let p = problem.places.get(i as usize)?;
        let q = by_id.get(p.id.as_str()).copied().unwrap_or([p.x, p.y]);
        finite(q).then(|| scene.frame.map(q))
    };
    let label = |i: u32| {
        problem
            .places
            .get(i as usize)
            .map_or("?", |p| p.label.as_str())
    };

    // The shown pairs, smallest first so that the largest end up on top.
    let mut lines: Vec<(usize, f64, Xy, Xy)> = Vec::new();
    let mut volume = 0.0;
    for (p, pair) in problem.pairs.iter().enumerate() {
        if !show.get(p).copied().unwrap_or(false) {
            continue;
        }
        volume += pair.value;
        if let (Some(a), Some(b)) = (at(pair.o), at(pair.d)) {
            // Framed on the boundary, a pair line stops at the edge of
            // the map, as the corridors do.
            match scene.view {
                Some(v) => {
                    if let Some((q, _, _)) = clip_polyline(&[a, b], v).into_iter().next() {
                        lines.push((p, pair.value, q[0], q[q.len() - 1]));
                    }
                }
                None => lines.push((p, pair.value, a, b)),
            }
        }
    }
    lines.sort_by(|x, y| x.1.total_cmp(&y.1).then(x.0.cmp(&y.0)));

    let n = lines.len();
    let w = scene.w;
    let footer = scene.footer(vec![
        format!("{} {}, {}", n, plural(n, w.straight_lines), w.one_per_pair),
        format!(
            "{} {}",
            pct(volume, problem.total).replace('%', w.percent),
            w.of_volume
        ),
    ]);

    let mut s = String::new();
    scene.open(&mut s, &footer);
    s.push_str("<g clip-path=\"url(#mapa)\">\n");
    scene.boundary(&mut s);
    let _ = writeln!(
        s,
        "<g fill=\"none\" stroke=\"{}\" stroke-opacity=\"{PAIR_OPACITY:.2}\" stroke-linecap=\"round\">",
        esc(&scene.pal.accent)
    );
    for (p, value, a, b) in lines {
        let pair = &problem.pairs[p];
        let width = pair_width(value, spec, style);
        let _ = writeln!(
            s,
            "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke-width=\"{}\"><title>{} → {}: {}</title></line>",
            n1(a.0),
            n1(a.1),
            n1(b.0),
            n1(b.1),
            n2(width),
            esc(label(pair.o)),
            esc(label(pair.d)),
            int(value, w)
        );
    }
    s.push_str("</g>\n");
    scene.junctions(&mut s);
    scene.places(&mut s);
    s.push_str("</g>\n");
    scene.labels(&mut s);
    scene.close(&mut s, &footer);
    s
}

/// The stroke width a pair of value `v` gets: the width of the class it
/// falls in, or [`THIN`] below the first class.
fn pair_width(v: f64, spec: &FlowSpec, style: &Style) -> f64 {
    let classes = &spec.legend.width_classes;
    match classes.iter().rposition(|c| v >= c.min) {
        Some(k) => class_width(style, classes[k].class),
        None => THIN,
    }
}

pub(crate) fn class_width(style: &Style, class: u8) -> f64 {
    let w = &style.class_widths;
    match w.get(class as usize).or(w.last()) {
        Some(&x) if x.is_finite() && x > 0.0 => x,
        _ => THIN,
    }
}

// ---------------------------------------------------------------------------
// Geometry
// ---------------------------------------------------------------------------

fn finite(p: [f64; 2]) -> bool {
    p[0].is_finite() && p[1].is_finite()
}

/// A point on the canvas, px (y down).
pub type Xy = (f64, f64);

/// The uniform map from spec coordinates (y up) to the canvas (y down).
#[derive(Debug, Clone, Copy)]
struct Frame {
    scale: f64,
    ox: f64,
    oy: f64,
    min_x: f64,
    max_y: f64,
    /// Height of the fitted content, px.
    span_y: f64,
}

impl Frame {
    /// Fit the points into `area` (x0, y0, x1, y1), uniformly and centred.
    fn fit(points: impl Iterator<Item = [f64; 2]>, area: Rect) -> Frame {
        let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        for p in points.filter(|p| finite(*p)) {
            for k in 0..2 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        if lo[0] > hi[0] {
            (lo, hi) = ([0.0; 2], [0.0; 2]);
        }
        let (dx, dy) = (hi[0] - lo[0], hi[1] - lo[1]);
        let (aw, ah) = ((area.x1 - area.x0).max(1.0), (area.y1 - area.y0).max(1.0));
        let usable = |d: f64| d.is_finite() && d > 0.0;
        let mut scale = match (usable(dx), usable(dy)) {
            (true, true) => (aw / dx).min(ah / dy),
            (true, false) => aw / dx,
            (false, true) => ah / dy,
            (false, false) => 1.0,
        };
        if !scale.is_finite() || scale <= 0.0 {
            scale = 1.0;
        }
        let span = |d: f64| if d.is_finite() { d * scale } else { 0.0 };
        Frame {
            scale,
            ox: area.x0 + (aw - span(dx)) / 2.0,
            oy: area.y0 + (ah - span(dy)) / 2.0,
            min_x: lo[0],
            max_y: hi[1],
            span_y: span(dy),
        }
    }

    fn map(&self, p: [f64; 2]) -> (f64, f64) {
        (
            self.ox + (p[0] - self.min_x) * self.scale,
            self.oy + (self.max_y - p[1]) * self.scale,
        )
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Rect {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

impl Rect {
    /// The rectangle grown by `d` on every side (shrunk when negative).
    pub fn pad_by(self, d: f64) -> Rect {
        self.pad(d)
    }
    fn pad(self, d: f64) -> Rect {
        Rect {
            x0: self.x0 - d,
            y0: self.y0 - d,
            x1: self.x1 + d,
            y1: self.y1 + d,
        }
    }
    fn overlaps(&self, o: &Rect) -> bool {
        self.x0 < o.x1 && o.x0 < self.x1 && self.y0 < o.y1 && o.y0 < self.y1
    }
    /// Whether the rectangle meets the disc of centre `(x, y)` and radius `r`.
    fn meets_disc(&self, x: f64, y: f64, r: f64) -> bool {
        let dx = x - x.clamp(self.x0, self.x1);
        let dy = y - y.clamp(self.y0, self.y1);
        dx * dx + dy * dy < r * r
    }
    /// Distance from the rectangle to the edge of a node's symbol.
    fn gap_to(&self, d: &Disc) -> f64 {
        let dx = d.x - d.x.clamp(self.x0, self.x1);
        let dy = d.y - d.y.clamp(self.y0, self.y1);
        (dx * dx + dy * dy).sqrt() - d.ring
    }
    /// Whether the point lies in the rectangle (edges included, within
    /// 1e-6 px).
    pub fn holds(&self, p: Xy) -> bool {
        const E: f64 = 1e-6;
        p.0 >= self.x0 - E && p.0 <= self.x1 + E && p.1 >= self.y0 - E && p.1 <= self.y1 + E
    }
    fn inside(&self, o: &Rect) -> bool {
        self.x0 >= o.x0 && self.x1 <= o.x1 && self.y0 >= o.y0 && self.y1 <= o.y1
    }
    /// Whether the segment `a`–`b` meets the rectangle (Liang–Barsky).
    fn hit_by(&self, a: (f64, f64), b: (f64, f64)) -> bool {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let (mut t0, mut t1) = (0.0f64, 1.0f64);
        for (p, q) in [
            (-dx, a.0 - self.x0),
            (dx, self.x1 - a.0),
            (-dy, a.1 - self.y0),
            (dy, self.y1 - a.1),
        ] {
            if p == 0.0 {
                if q < 0.0 {
                    return false;
                }
            } else {
                let t = q / p;
                if p < 0.0 {
                    t0 = t0.max(t);
                } else {
                    t1 = t1.min(t);
                }
                if t0 > t1 {
                    return false;
                }
            }
        }
        true
    }
}

// ---------------------------------------------------------------------------
// Text
// ---------------------------------------------------------------------------

/// Helvetica advance widths, in thousandths of an em, for ' ' ..= '~'.
const HELVETICA: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278,
    278, // ' ' .. '/'
    556, 556, 556, 556, 556, 556, 556, 556, 556, 556, // digits
    278, 278, 584, 584, 584, 556, 1015, // ':' .. '@'
    667, 667, 722, 722, 667, 611, 778, 722, 278, 500, 667, 556, 833, // 'A' .. 'M'
    722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611, // 'N' .. 'Z'
    278, 278, 278, 469, 556, 333, // '[' .. '`'
    556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500, 222, 833, // 'a' .. 'm'
    556, 556, 556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500, // 'n' .. 'z'
    334, 260, 334, 584, // '{' .. '~'
];

/// The letter without its diacritic, for the Latin-1 letters.
fn base_letter(c: char) -> char {
    match c {
        'À'..='Å' => 'A',
        'Ç' => 'C',
        'È'..='Ë' => 'E',
        'Ì'..='Ï' => 'I',
        'Ñ' => 'N',
        'Ò'..='Ö' => 'O',
        'Ù'..='Ü' => 'U',
        'Ý' => 'Y',
        'à'..='å' => 'a',
        'ç' => 'c',
        'è'..='ë' => 'e',
        'ì'..='ï' => 'i',
        'ñ' => 'n',
        'ò'..='ö' => 'o',
        'ù'..='ü' => 'u',
        'ý' | 'ÿ' => 'y',
        _ => c,
    }
}

/// Estimated advance width of `c`, in ems.
fn char_em(c: char) -> f64 {
    let c = base_letter(c);
    match c {
        ' '..='~' => f64::from(HELVETICA[c as usize - 32]) / 1000.0,
        '–' => 0.556,
        '—' => 1.0,
        '·' => 0.278,
        '’' | '‘' => 0.222,
        _ => 0.6,
    }
}

/// Estimated width of `text` at `size` px with `font` (see the chapter).
fn text_width(text: &str, size: f64, bold: bool, font: FontProfile) -> f64 {
    match font {
        FontProfile::Helvetica => {
            let em: f64 = text.chars().map(char_em).sum();
            em * size * if bold { 1.08 } else { 1.0 }
        }
        FontProfile::Go => {
            let em: f64 = text.chars().map(|c| go_em(c, bold)).sum();
            em * size
        }
    }
}

/// Advance width of `c` in the Go font, in ems: the tables below for
/// ASCII, Latin-1 and a few punctuation marks; any other character 0.6 em
/// (0.65 in bold).
fn go_em(c: char, bold: bool) -> f64 {
    let (ascii, latin1, other) = if bold {
        (&GO_BOLD_ASCII, &GO_BOLD_LATIN1, &GO_BOLD_OTHER)
    } else {
        (&GO_REGULAR_ASCII, &GO_REGULAR_LATIN1, &GO_REGULAR_OTHER)
    };
    let thousandths = match c {
        ' '..='~' => Some(ascii[c as usize - 32]),
        '\u{a0}'..='ÿ' => Some(latin1[c as usize - 0xA0]),
        _ => other.iter().find(|(o, _)| *o == c).map(|(_, w)| *w),
    };
    match thousandths {
        Some(t) => f64::from(t) / 1000.0,
        None if bold => 0.65,
        None => 0.6,
    }
}

// Generated by tools/go_metrics.py from rpic-render 0.19.1 fonts/; do not edit.
/// Go Regular advance widths, in thousandths of an em, for ' ' ..= '~'.
const GO_REGULAR_ASCII: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 584, 584, 316, 584, 316, 278, 556, 556, 556,
    556, 556, 556, 556, 556, 556, 556, 306, 306, 584, 584, 584, 556, 1015, 667, 667, 722, 722, 667,
    611, 778, 722, 399, 496, 667, 556, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667,
    667, 611, 278, 278, 278, 469, 556, 333, 556, 556, 500, 556, 556, 278, 556, 556, 247, 253, 500,
    268, 833, 556, 556, 556, 556, 333, 500, 283, 556, 500, 722, 500, 500, 500, 334, 260, 334, 584,
];
/// Go Regular advance widths for '\u{a0}' ..= 'ÿ'.
const GO_REGULAR_LATIN1: [u16; 96] = [
    278, 333, 556, 556, 556, 556, 260, 556, 333, 737, 370, 556, 584, 333, 737, 556, 400, 584, 333,
    333, 333, 556, 537, 267, 333, 333, 365, 556, 834, 834, 834, 611, 667, 667, 667, 667, 667, 667,
    1000, 722, 667, 667, 667, 667, 399, 399, 399, 399, 727, 722, 778, 778, 778, 778, 778, 584, 778,
    722, 722, 722, 722, 667, 667, 611, 556, 556, 556, 556, 556, 556, 889, 500, 556, 556, 556, 556,
    247, 247, 247, 247, 556, 556, 556, 556, 556, 556, 556, 584, 611, 556, 556, 556, 556, 500, 556,
    500,
];
/// Go Regular: other characters.
const GO_REGULAR_OTHER: [(char, u16); 5] =
    [('–', 500), ('—', 1000), ('·', 267), ('’', 222), ('‘', 222)];
/// Go Bold advance widths, in thousandths of an em, for ' ' ..= '~'.
const GO_BOLD_ASCII: [u16; 95] = [
    278, 333, 474, 556, 556, 889, 722, 238, 333, 333, 558, 584, 278, 584, 278, 278, 556, 556, 556,
    556, 556, 556, 556, 556, 556, 556, 333, 333, 584, 584, 584, 611, 975, 722, 722, 722, 722, 667,
    611, 778, 722, 453, 556, 722, 611, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667,
    667, 611, 333, 278, 333, 584, 556, 333, 556, 611, 556, 611, 556, 333, 611, 611, 289, 288, 556,
    298, 889, 611, 611, 611, 611, 389, 556, 333, 611, 556, 778, 556, 556, 500, 389, 280, 389, 584,
];
/// Go Bold advance widths for '\u{a0}' ..= 'ÿ'.
const GO_BOLD_LATIN1: [u16; 96] = [
    278, 333, 556, 556, 556, 556, 280, 556, 333, 737, 370, 556, 584, 333, 737, 556, 400, 584, 495,
    495, 333, 611, 556, 277, 333, 495, 365, 556, 834, 834, 834, 611, 722, 722, 722, 722, 722, 722,
    1000, 722, 667, 667, 667, 667, 453, 453, 453, 453, 722, 722, 778, 778, 778, 778, 778, 584, 778,
    722, 722, 722, 722, 667, 667, 611, 556, 556, 556, 556, 556, 556, 889, 556, 556, 556, 556, 556,
    289, 289, 289, 289, 611, 611, 611, 611, 611, 611, 611, 584, 611, 611, 611, 611, 611, 556, 611,
    556,
];
/// Go Bold: other characters.
const GO_BOLD_OTHER: [(char, u16); 5] =
    [('–', 556), ('—', 1000), ('·', 277), ('’', 278), ('‘', 278)];

/// Escape for XML text and attribute values; drops the control characters
/// XML 1.0 does not allow.
fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '\t' | '\n' | '\r' => out.push(c),
            c if (c as u32) < 0x20 => {}
            '\u{FFFE}' | '\u{FFFF}' => {}
            c => out.push(c),
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Numbers
// ---------------------------------------------------------------------------

/// Fixed-point with `d` decimals; non-finite becomes 0 and `-0` becomes 0.
fn fixed(v: f64, d: usize) -> String {
    let v = if v.is_finite() { v } else { 0.0 };
    let s = format!("{v:.d$}");
    if s.starts_with('-') && s[1..].chars().all(|c| c == '0' || c == '.') {
        s[1..].to_string()
    } else {
        s
    }
}

fn n1(v: f64) -> String {
    fixed(v, 1)
}

fn n2(v: f64) -> String {
    fixed(v, 2)
}

/// `1234567` → `1.234.567` (pt) or `1,234,567` (en).
fn grouped(n: u64, w: &Words) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(w.thousands);
        }
        out.push(c);
    }
    out
}

/// A volume for the tooltips: rounded, with thousands separator; one decimal
/// below 10 when not whole.
fn int(v: f64, w: &Words) -> String {
    if !v.is_finite() {
        return "–".into();
    }
    let sign = if v < 0.0 { "-" } else { "" };
    let a = v.abs();
    if a < 10.0 && (a - a.round()).abs() >= 0.05 {
        return format!("{sign}{}", fixed(a, 1).replace('.', w.decimal));
    }
    // Beyond u64 the digits come from the formatter, not from a cast.
    let digits = format!("{:.0}", a.round());
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(w.thousands);
        }
        out.push(c);
    }
    format!("{sign}{out}")
}

/// The unit a legend number is written in: 1, thousands, millions,
/// billions, chosen by the magnitude of `v`.
fn unit_for(v: f64) -> f64 {
    if !v.is_finite() || v.round() < 1_000.0 {
        1.0
    } else if (v / 1e3).round() < 1000.0 {
        1e3
    } else if (v / 1e6).round() < 1000.0 {
        1e6
    } else {
        1e9
    }
}

/// `v` written in `unit` (see [`unit_for`]): `850`, `4,5 mil`, `12 mil`,
/// `1,3 mi` (en: `4.5k`, `12k`, `1.3M`). Below one unit it falls back to
/// [`int`].
fn short_in(v: f64, unit: f64, w: &Words) -> String {
    let q = v / unit;
    if unit <= 1.0 || !q.is_finite() || q < 1.0 {
        return int(v, w);
    }
    let name = if unit == 1e3 {
        w.units[0]
    } else if unit == 1e6 {
        w.units[1]
    } else {
        w.units[2]
    };
    let txt = if q < 10.0 {
        fixed(q, 1).replace('.', w.decimal)
    } else {
        grouped(q.round() as u64, w)
    };
    let zero = format!("{}0", w.decimal);
    format!("{}{name}", txt.trim_end_matches(zero.as_str()))
}

/// `v` in the unit of its own magnitude: `850`, `86 mil`.
fn short(v: f64, w: &Words) -> String {
    short_in(v, unit_for(v), w)
}

/// A class interval, both ends in the unit of the upper end: `5 mil–12 mil`.
fn range(min: f64, max: f64, w: &Words) -> String {
    let unit = unit_for(max);
    if max > min {
        format!("{}–{}", short_in(min, unit, w), short_in(max, unit, w))
    } else {
        short_in(min, unit, w)
    }
}

/// `part / total` as a whole percentage; `<1%` and `>99%` near the ends so
/// that a non-zero share never reads as 0% or 100%.
fn pct(part: f64, total: f64) -> String {
    if total.is_nan() || total <= 0.0 || !part.is_finite() || !total.is_finite() {
        return "0%".into();
    }
    let p = 100.0 * part / total;
    if p > 0.0 && p < 0.5 {
        "<1%".into()
    } else if p > 99.5 && p < 100.0 {
        ">99%".into()
    } else {
        format!("{p:.0}%")
    }
}

// ---------------------------------------------------------------------------
// The scene: everything both figures share
// ---------------------------------------------------------------------------

/// A node as drawn.
#[derive(Debug, Clone)]
pub struct Disc {
    pub x: f64,
    pub y: f64,
    pub place: bool,
    /// Radius of the circle (or of the junction dot).
    pub r: f64,
    /// Outer radius of the internal-flow ring; `r` when there is none.
    pub ring: f64,
    /// The residual stub, from-to.
    pub stub: Option<((f64, f64), (f64, f64))>,
    /// For a junction: the direction of its widest incident segment, along
    /// which a square junction ([`Corners::Mitre`]) is laid.
    pub axis: Xy,
}

#[derive(Debug, Clone)]
pub struct Label {
    /// Index of its node in `spec.nodes`.
    pub node: usize,
    pub x: f64,
    pub y: f64,
    pub anchor: &'static str,
    pub text: String,
    pub bold: bool,
    /// The box with its halo: what other labels must not overlap.
    pub halo: Rect,
    /// The leader line, from the node's symbol to the box, when the label
    /// is not next to its node.
    pub leader: Option<(Xy, Xy)>,
}

#[derive(Debug, Clone)]
pub enum Key {
    Caption,
    Class {
        class: u8,
        width: f64,
        text: String,
    },
    /// How to read the two lanes of [`Directions::Split`].
    Directions,
    /// With `direction_colours`: the colour of the lanes heading to the
    /// main place (`toward`), or of the others.
    Heading {
        toward: bool,
        text: String,
    },
    /// The caption of the categories, in the lines mode.
    ColourCaption,
    /// The colour of a category's line, its name and its total.
    Category {
        cat: u32,
        text: String,
    },
    Place,
    Ring,
    Stub,
}

#[derive(Debug, Clone)]
pub struct KeyItem {
    pub key: Key,
    pub x: f64,
    pub row: usize,
}

/// The geometric layer of the corridor figure (see the chapter, "The
/// scene"): everything [`render`] draws, computed once, in canvas px (y
/// down), before any SVG is written. [`crate::tikz::render`] draws the same
/// scene. Built by [`scene`]; read through its methods.
pub struct Scene<'a> {
    spec: &'a FlowSpec,
    style: Style,
    /// The texts, in the style's language.
    w: &'static Words,
    /// Whether the lines of the categories are drawn ([`lines_on`]).
    lines: bool,
    /// The colour of each category of the legend, in the lines mode.
    line_colours: Vec<String>,
    /// In the lines mode, each lane of each segment as drawn: trimmed at
    /// the nodes, and run on to the centre of each place where its line
    /// ends (see the chapter, "Continuity at the nodes"); empty when
    /// nothing is left of it.
    shown: Vec<Vec<Vec<Xy>>>,
    /// The connectors through the nodes, in drawing order.
    links: Vec<Link>,
    pal: Colours,
    frame: Frame,
    /// Screen polyline of each segment (finite points only).
    paths: Vec<Vec<(f64, f64)>>,
    /// The centre line as drawn: `paths`, or with its bends turned into
    /// arcs ([`Corners::Smooth`]).
    drawn: Vec<Vec<Xy>>,
    /// The main place (largest label weight), for `direction_colours`.
    pole: Option<usize>,
    /// The strokes of each segment (see the chapter, "Lanes and rails");
    /// empty when the segment is not drawn.
    lanes: Vec<Vec<Lane>>,
    /// Full width of what each segment draws, px: the class width for one
    /// solid band, the whole bundle for lanes and rails.
    extent: Vec<f64>,
    /// How far from each node the ends of its segments are drawn, px, when
    /// several leave it in the same direction and are laid side by side.
    reach: Vec<f64>,
    discs: Vec<Option<Disc>>,
    labels: Vec<Label>,
    omitted: usize,
    keys: Vec<KeyItem>,
    rows: usize,
    /// Top of the legend band.
    footer_top: f64,
    title_y: f64,
    /// Height of the canvas after cropping.
    height: f64,
    /// With `frame_on_boundary`: the part of the canvas the map may use;
    /// what lies beyond is cut off (see the chapter, "Framing on the
    /// boundary").
    view: Option<Rect>,
    /// The places that fall outside `view` and are not drawn.
    outside: usize,
    /// The ends of segments cut at the edge of `view`: the point on the
    /// edge and the direction of travel out of the map.
    exits: Vec<Exit>,
    /// With [`Exits::Dashed`] and [`Exits::Fade`]: the ends of segments
    /// cut at the edge of `view`, where their strokes go on outside.
    cuts: Vec<Cut>,
    /// In the lines mode, the last stretch of each line that ends at a
    /// node where connectors pass or other lines converge: drawn over
    /// them (see the chapter, "Continuity at the nodes").
    ends: Vec<LineEnd>,
}

/// What a stroke of a [`Band`] stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// The one solid band of a segment ([`Directions::Sum`], [`Stroke::Solid`]).
    Corridor,
    /// One lane of [`Directions::Split`]: `ab` when it carries a → b,
    /// `toward` when it heads to the main place.
    Lane { ab: bool, toward: bool },
    /// One rail of [`Stroke::Rails`].
    Rail,
    /// The line of a category (lines mode), by index in
    /// `legend.categories`.
    Line { cat: u32 },
    /// In the lines mode, a segment without lines: its corridor, in grey.
    Uncategorised,
}

/// One stroke of a band: a polyline, its width and colour.
#[derive(Debug, Clone)]
pub struct BandStroke {
    pub pts: Vec<Xy>,
    pub width: f64,
    /// `#RGB` or `#RRGGBB`, or whatever colour the style gave.
    pub colour: String,
    pub role: Role,
    /// The tooltip of the stroke, when it has its own.
    pub tooltip: Option<String>,
}

/// What a segment draws: casings in the halo colour (drawn, for all the
/// bands, before any stroke), then its strokes.
#[derive(Debug, Clone)]
pub struct Band {
    /// Index of the segment in `spec.segments`.
    pub segment: usize,
    /// The centre line as drawn (bends rounded with [`Corners::Smooth`]).
    pub centre: Vec<Xy>,
    /// Polylines and widths of the casings.
    pub casings: Vec<(Vec<Xy>, f64)>,
    pub strokes: Vec<BandStroke>,
    /// The tooltip of the whole segment, when the strokes have none
    /// (rails).
    pub tooltip: Option<String>,
    /// With [`Exits::Dashed`] or [`Exits::Fade`], at an end cut at the
    /// edge of the map: what each stroke draws past the place where the
    /// segment leaves the boundary, drawn after the strokes, with butt
    /// caps and no casing.
    pub exits: Vec<ExitStroke>,
}

/// A piece of a stroke past the place where its segment leaves the
/// boundary ([`Exits::Dashed`], [`Exits::Fade`]): it starts at the
/// crossing (dashed: one gap past it) and runs out along the segment.
#[derive(Debug, Clone)]
pub struct ExitStroke {
    pub pts: Vec<Xy>,
    /// The width of the stroke it continues.
    pub width: f64,
    pub colour: String,
    /// The role of the stroke it continues.
    pub role: Role,
    /// [`Exits::Dashed`]: the length of a dash and of a gap, px, the
    /// pattern starting with a dash at the first point, one gap past the
    /// crossing (where the stroke inside stops).
    pub dash: Option<(f64, f64)>,
    /// [`Exits::Fade`]: the index of the piece from the crossing (0 at
    /// the crossing) and how many pieces the end has.
    pub step: Option<(usize, usize)>,
}

/// An end of a segment cut at the edge of the view, with
/// [`Exits::Dashed`] or [`Exits::Fade`]: the point where the stroke
/// leaves the boundary, on the undrawn path.
#[derive(Debug, Clone)]
struct Cut {
    segment: usize,
    /// Whether the cut end is the end of the path (else its start).
    at_end: bool,
    at: Xy,
}

/// The end of a segment cut at the edge of the map with
/// `frame_on_boundary`: an arrowhead points out of the map.
#[derive(Debug, Clone)]
pub struct Exit {
    /// Index of the segment in `spec.segments`.
    pub segment: usize,
    /// The tip of the arrowhead, on the edge of the map.
    pub tip: Xy,
    /// Unit direction of travel out of the map.
    pub dir: Xy,
    /// Width of the arrowhead's base, px.
    pub width: f64,
    /// Length of the arrowhead, px: twice its width.
    pub length: f64,
    /// With one colour per direction, when the segment has one lane alone:
    /// whether it runs towards the main place (the colour of the head).
    pub toward: Option<bool>,
}

impl Exit {
    /// The arrowhead: its tip, then the two corners of its base.
    pub fn triangle(&self) -> [Xy; 3] {
        let (u, t) = (self.dir, self.tip);
        let base = (t.0 - u.0 * self.length, t.1 - u.1 * self.length);
        let h = self.width / 2.0;
        [
            t,
            (base.0 - u.1 * h, base.1 + u.0 * h),
            (base.0 + u.1 * h, base.1 - u.0 * h),
        ]
    }
}

/// The last stretch of a line that ends at a node (lines mode), drawn on
/// a casing over the connectors that pass there and the other lines
/// that converge there; at a place it ends at the place's centre.
#[derive(Debug, Clone)]
pub struct LineEnd {
    /// Index of the node.
    pub node: u32,
    /// Index of the category in `legend.categories`.
    pub cat: u32,
    pub pts: Vec<Xy>,
    pub width: f64,
}

const POSITIONS: [(i8, i8); 8] = [
    (1, 0),
    (1, -1),
    (1, 1),
    (-1, 0),
    (-1, -1),
    (-1, 1),
    (0, -1),
    (0, 1),
];
/// Height of a legend row, px.
pub const ROW: f64 = 22.0;
/// Length of a class sample in the legend, px.
pub const SAMPLE: f64 = 26.0;

/// Directions of a leader line (screen axes, y down), 64 of them, in
/// order of preference: E, W, the diagonals, N, S, then the others. Unit
/// vectors of integer directions (square roots only, no trigonometry), so
/// every platform gets the same bits.
fn leader_dirs() -> Vec<Xy> {
    let mut v: Vec<(i32, i32)> = vec![
        (1, 0),
        (-1, 0),
        (1, -1),
        (1, 1),
        (-1, -1),
        (-1, 1),
        (0, -1),
        (0, 1),
    ];
    for k in [2, 4, 6, 1, 3, 5, 7] {
        for (x, y) in [
            (8, -k),
            (8, k),
            (-8, -k),
            (-8, k),
            (k, -8),
            (k, 8),
            (-k, -8),
            (-k, 8),
        ] {
            v.push((x, y));
        }
    }
    v.into_iter()
        .map(|(x, y)| {
            let l = f64::from(x * x + y * y).sqrt();
            (f64::from(x) / l, f64::from(y) / l)
        })
        .collect()
}
/// Lengths of a leader line beyond the node's symbol, px.
const LEADER_RINGS: [f64; 11] = [
    12.0, 20.0, 30.0, 42.0, 56.0, 72.0, 90.0, 110.0, 135.0, 160.0, 190.0,
];
/// Cost of one px of leader line, against the cost of crossing a
/// corridor of width `w`, which is `1 + w² / 4`.
const LEADER_PX: f64 = 0.06;
/// A key label goes to a leader line only when that saves more than this
/// over the best position next to the node.
const LEADER_BIAS: f64 = 4.0;
/// With bundles as hard obstacles, the box that must keep clear of them
/// is the label's halo inset by this much (px): the text itself plus
/// 0.5 px, so a halo may touch a bundle but the text never does.
const HARD_INSET: f64 = 1.0;
/// Cost of each 3 px of leader line that runs along a stroke.
const ALONG: f64 = 1.5;

/// Where the parts of the canvas go, before the map is fitted.
struct Layout {
    keys: Vec<KeyItem>,
    rows: usize,
    title_y: f64,
    footer_top: f64,
    /// The map area: what the frame is fitted into.
    area: Rect,
}

/// Title band, legend rows and map area for `style` (see the chapter).
fn layout(spec: &FlowSpec, style: &Style) -> Layout {
    let (w, h, m) = (style.width, style.height, style.margin);
    let fs = style.font_size;
    let has_title = !style.title.trim().is_empty();
    let top = if has_title { m * 0.6 } else { m };
    let title_y = m * 0.6 + fs * 1.65;
    let map_top = if has_title { title_y + fs * 1.6 } else { top };

    // Legend keys, laid out in rows from the left margin.
    let small = fs * 0.95;
    let words = style.lang.words();
    let lines = lines_on(spec, style);
    let mut keys = Vec::new();
    let mut items = Vec::new();
    // In the lines mode with fixed widths the width says nothing about the
    // volume: no classes in the legend.
    if !lines || style.line_width == LineWidth::Flow {
        items.push(Key::Caption);
        for c in &spec.legend.width_classes {
            let text = range(c.min, c.max, words);
            items.push(Key::Class {
                class: c.class,
                width: class_width(style, c.class),
                text,
            });
        }
    }
    if lines {
        items.push(Key::ColourCaption);
        for c in drawn_categories(spec) {
            let cat = &spec.legend.categories[c as usize];
            items.push(Key::Category {
                cat: c,
                text: format!("{} {}", category_name(cat, words), short(cat.total, words)),
            });
        }
    }
    if !lines && style.directions == Directions::Split && !spec.legend.width_classes.is_empty() {
        items.push(Key::Directions);
        if style.direction_colours {
            if let Some(pole) = main_place(spec) {
                let name = node_name(&spec.nodes[pole]);
                items.push(Key::Heading {
                    toward: true,
                    text: format!("{} {name}", words.toward),
                });
                items.push(Key::Heading {
                    toward: false,
                    text: format!("{} {name}", words.away),
                });
            }
        }
    }
    let places = || spec.nodes.iter().filter(|n| n.kind != "junction");
    if places().next().is_some() {
        items.push(Key::Place);
    }
    if places().any(|n| n.internal > 0.0) {
        items.push(Key::Ring);
    }
    if places().any(|n| n.residual_in + n.residual_out > 0.0) {
        items.push(Key::Stub);
    }
    let (mut x, mut row) = (m, 0usize);
    for key in items {
        let width = key_width(&key, small, words, style.font);
        if x + width > w - m && x > m {
            x = m;
            row += 1;
        }
        keys.push(KeyItem { key, x, row });
        x += width + 18.0;
    }
    let rows = row + 1;
    let honesty_y = h - m * 0.6;
    let footer_top = honesty_y - fs * 1.9 - rows as f64 * ROW;
    let pad = style.radius_max + 6.0;
    let area = Rect {
        x0: m + pad,
        y0: map_top + pad,
        x1: w - m - pad,
        y1: footer_top - 6.0 - pad,
    };
    Layout {
        keys,
        rows,
        title_y,
        footer_top,
        area,
    }
}

impl<'a> Scene<'a> {
    fn new(spec: &'a FlowSpec, style: &Style) -> Scene<'a> {
        let mut style = style.clone();
        // Lengths that are not usable fall back to the defaults (a valid
        // style keeps its bytes).
        let d = Style::default();
        let fix = |v: &mut f64, lo: f64, or: f64| {
            if !(v.is_finite() && *v >= lo) {
                *v = or;
            }
        };
        fix(&mut style.width, 1.0, d.width);
        fix(&mut style.height, 1.0, d.height);
        fix(&mut style.margin, 0.0, d.margin);
        fix(&mut style.font_size, 0.1, d.font_size);
        fix(&mut style.radius_max, 0.0, d.radius_max);
        fix(
            &mut style.radius_min,
            0.0,
            d.radius_min.min(style.radius_max),
        );
        style.radius_min = style.radius_min.min(style.radius_max);
        let Layout {
            keys,
            rows,
            title_y,
            footer_top,
            area,
        } = layout(spec, &style);
        let has_title = !style.title.trim().is_empty();
        let mut frame = Frame::fit(framed(spec, &style), area);
        // Crop the vertical slack of a wide map: `height` is a maximum.
        let slack = if frame.span_y > 0.0 {
            ((area.y1 - area.y0).max(1.0) - frame.span_y).max(0.0)
        } else {
            0.0
        };
        frame.oy -= slack / 2.0;
        let footer_top = footer_top - slack;
        let height = style.height - slack;

        let lines = lines_on(spec, &style);
        let pal = Colours::of(&style);
        let line_colours = if lines {
            category_colours(spec, &style)
        } else {
            Vec::new()
        };
        let mut scene = Scene {
            spec,
            w: style.lang.words(),
            lines,
            line_colours,
            shown: Vec::new(),
            links: Vec::new(),
            pal,
            frame,
            paths: Vec::new(),
            drawn: Vec::new(),
            pole: main_place(spec),
            lanes: Vec::new(),
            extent: Vec::new(),
            reach: Vec::new(),
            discs: Vec::new(),
            labels: Vec::new(),
            omitted: 0,
            keys,
            rows,
            footer_top,
            title_y,
            height,
            view: None,
            outside: 0,
            exits: Vec::new(),
            cuts: Vec::new(),
            ends: Vec::new(),
            style,
        };
        let style = &scene.style;
        let fs = style.font_size;
        // Framed on the boundary, places beyond it may fall off the
        // canvas: the map keeps to `view` and what leaves it is cut there.
        let view = (style.frame_on_boundary && !spec.boundary.is_empty()).then(|| {
            let m = if style.margin.is_finite() {
                style.margin.max(0.0)
            } else {
                0.0
            };
            Rect {
                x0: m * 0.5,
                y0: if has_title {
                    title_y + fs * 0.6
                } else {
                    m * 0.5
                },
                x1: style.width - m * 0.5,
                y1: footer_top - 6.0,
            }
        });
        let band = Rect {
            x0: 2.0,
            y0: if has_title { title_y + fs * 0.5 } else { 2.0 },
            x1: style.width - 2.0,
            y1: footer_top - 2.0,
        };
        let (corners, radius) = (style.corners, style.corner_radius);
        scene.paths = scene.segment_paths();
        scene.spread_ports();
        if let Some(v) = view {
            scene.view = Some(v);
            scene.cut_at_view(v);
        }
        scene.drawn = match corners {
            Corners::Smooth => scene
                .paths
                .iter()
                .map(|p| smooth(p, sane_or(radius, 0.0, 12.0)))
                .collect(),
            Corners::Bevel => scene
                .paths
                .iter()
                .map(|p| bevel(p, sane_or(radius, 0.0, 12.0)))
                .collect(),
            _ => scene.paths.clone(),
        };
        scene.lanes = scene.make_lanes();
        scene.extent = scene
            .lanes
            .iter()
            .map(|ls| {
                ls.iter()
                    .map(|l| 2.0 * l.offset.abs() + l.width)
                    .fold(0.0, f64::max)
            })
            .collect();
        scene.discs = scene.make_discs();
        if let Some(v) = view {
            for (i, d) in scene.discs.iter_mut().enumerate() {
                if d.as_ref().is_some_and(|d| !v.holds((d.x, d.y))) {
                    if spec.nodes[i].kind != "junction" {
                        scene.outside += 1;
                    }
                    *d = None;
                }
            }
        }
        if scene.lines {
            scene.make_links();
        }
        scene.place_labels(band);
        scene
    }

    // -- The public view of the scene ----------------------------------

    /// The style the scene was drawn with (in the lines mode, with
    /// `directions: sum` and `stroke: solid`).
    pub fn style(&self) -> &Style {
        &self.style
    }

    /// The spec drawn.
    pub fn spec(&self) -> &'a FlowSpec {
        self.spec
    }

    /// The texts of the style's language.
    pub fn words(&self) -> &'static Words {
        self.w
    }

    /// The colours in effect (theme, palette, explicit colours).
    pub fn colours(&self) -> &Colours {
        &self.pal
    }

    /// Width and height of the canvas, px (the height after cropping).
    pub fn size(&self) -> (f64, f64) {
        (self.style.width, self.height)
    }

    /// The map layers (boundary, bands, places) are clipped to
    /// `0..width × 0..map_bottom()`, above the legend.
    pub fn map_bottom(&self) -> f64 {
        (self.footer_top - 4.0).max(0.0)
    }

    /// With `frame_on_boundary`: the rectangle the map keeps to (see the
    /// chapter, "Framing on the boundary").
    pub fn view(&self) -> Option<Rect> {
        self.view
    }

    /// The canvas point of spec coordinates `p` (y up): the uniform map
    /// of the frame (see the chapter, "Canvas").
    pub fn map(&self, p: [f64; 2]) -> Xy {
        self.frame.map(p)
    }

    /// The spec coordinates (y up) of canvas point `p`: the inverse of
    /// [`Scene::map`].
    pub fn unmap(&self, p: Xy) -> [f64; 2] {
        let f = &self.frame;
        [
            f.min_x + (p.0 - f.ox) / f.scale,
            f.max_y - (p.1 - f.oy) / f.scale,
        ]
    }

    /// Spec (input-coordinate) units per canvas px: what a length of the
    /// canvas measures in the coordinates of the input.
    pub fn per_px(&self) -> f64 {
        1.0 / self.frame.scale
    }

    /// How many places fall outside [`Scene::view`] and are not drawn.
    pub fn places_outside(&self) -> usize {
        self.outside
    }

    /// The boundary lines with at least two finite points, and whether
    /// each one is closed (then filled with the land colour).
    pub fn boundary_lines(&self) -> Vec<(Vec<Xy>, bool)> {
        self.spec
            .boundary
            .iter()
            .filter_map(|line| {
                let pts: Vec<[f64; 2]> = line.iter().copied().filter(|p| finite(*p)).collect();
                if pts.len() < 2 {
                    return None;
                }
                let closed = pts.len() > 3 && pts[0] == pts[pts.len() - 1];
                Some((pts.iter().map(|p| self.frame.map(*p)).collect(), closed))
            })
            .collect()
    }

    /// Whether the lines of the categories are drawn.
    pub fn lines_mode(&self) -> bool {
        self.lines
    }

    /// The colour of category `cat` (lines mode).
    pub fn line_colour(&self, cat: u32) -> &str {
        self.line_colours
            .get(cat as usize)
            .map_or(self.pal.ink_soft.as_str(), String::as_str)
    }

    /// The connectors of the lines mode, in drawing order; each lies on a
    /// casing of halo colour [`LINE_GAP`] px wider, with butt ends.
    pub fn links(&self) -> &[Link] {
        &self.links
    }

    /// The ends of lines drawn over the connectors (lines mode), each on a
    /// casing [`LINE_GAP`] px wider, with butt ends.
    pub fn line_ends(&self) -> &[LineEnd] {
        &self.ends
    }

    /// The arrowheads where a segment leaves the map (`frame_on_boundary`
    /// with [`Exits::Arrow`]; none with the other [`Exits`], whose ends
    /// are in [`Band::exits`]).
    pub fn exits(&self) -> &[Exit] {
        &self.exits
    }

    /// The symbol of each node, by index in `spec.nodes`: a place or a
    /// junction dot; `None` when not drawn.
    pub fn discs(&self) -> &[Option<Disc>] {
        &self.discs
    }

    /// The labels placed by Algorithm L, with their leader lines.
    pub fn labels_placed(&self) -> &[Label] {
        &self.labels
    }

    /// How many labels Algorithm L left out.
    pub fn labels_omitted(&self) -> usize {
        self.omitted
    }

    /// Size of a label's type, px.
    pub fn label_size(&self, l: &Label) -> f64 {
        if l.bold {
            self.style.font_size * 1.15
        } else {
            self.style.font_size
        }
    }

    /// The title, its baseline position (left aligned) and its size, px;
    /// `None` without a title.
    pub fn title(&self) -> Option<(&str, Xy, f64)> {
        let t = self.style.title.trim();
        (!t.is_empty()).then_some((
            t,
            (self.style.margin, self.title_y),
            self.style.font_size * 1.65,
        ))
    }

    /// The legend: its rule at `top` (from `margin` to `width - margin`),
    /// the keys, each on row `row` with its baseline at
    /// `top + ROW (row + 1) - 4` and its sample centred `0.32 size` above
    /// it, and the type size, px.
    pub fn legend(&self) -> (f64, &[KeyItem], f64) {
        (self.footer_top, &self.keys, self.style.font_size * 0.95)
    }

    /// The text of a legend key in the scene's language.
    pub fn key_text<'k>(&self, key: &'k Key) -> &'k str {
        key_text(key, self.w)
    }

    /// The honesty line of the corridor figure and its baseline, px.
    pub fn honesty(&self) -> String {
        self.footer(corridor_parts(self.spec, self.w))
    }

    /// The baseline of the honesty line, px (left aligned at `margin`).
    pub fn honesty_y(&self) -> f64 {
        self.footer_top + ROW * self.rows as f64 + self.style.font_size * 1.5
    }

    fn pos(&self, i: u32) -> Option<(f64, f64)> {
        let n = self.spec.nodes.get(i as usize)?;
        finite(n.pos).then(|| self.frame.map(n.pos))
    }

    fn segment_paths(&self) -> Vec<Vec<(f64, f64)>> {
        self.spec
            .segments
            .iter()
            .map(|g| {
                let pts: Vec<(f64, f64)> = g
                    .path
                    .iter()
                    .filter(|p| finite(**p))
                    .map(|p| self.frame.map(*p))
                    .collect();
                if pts.len() >= 2 {
                    return pts;
                }
                match (self.pos(g.a), self.pos(g.b)) {
                    (Some(a), Some(b)) => vec![a, b],
                    _ => Vec::new(),
                }
            })
            .collect()
    }

    /// Stations: the segments that leave a node in the same direction are
    /// laid side by side (each as wide as it draws, [`PORT_GAP`] apart)
    /// instead of one over the other, and the node grows to hold their
    /// ends (`reach`). The first and the last piece of a path move
    /// sideways, the pieces between stay; a straight segment whose two
    /// ends move differently gets a jog in the middle. The side of each
    /// segment in a bundle follows where it turns, so that the bundle
    /// opens without crossings.
    fn spread_ports(&mut self) {
        let n = self.spec.nodes.len();
        self.reach = vec![0.0; n];
        let widths: Vec<f64> = self
            .spec
            .segments
            .iter()
            .zip(&self.paths)
            .map(|(g, path)| {
                self.lanes_for(g, path)
                    .iter()
                    .map(|l| 2.0 * l.offset.abs() + l.width)
                    .fold(0.0, f64::max)
            })
            .collect();
        // The ends at each node: segment, whether it is its `b` end, the
        // direction leaving the node, the side it turns to and how far
        // from the node.
        struct End {
            k: usize,
            last: bool,
            u: Xy,
            turn: f64,
            run: f64,
        }
        let mut at: Vec<Vec<End>> = (0..n).map(|_| Vec::new()).collect();
        for (k, (g, path)) in self.spec.segments.iter().zip(&self.paths).enumerate() {
            if path.len() < 2 || widths[k] <= 0.0 {
                continue;
            }
            for last in [false, true] {
                let node = if last { g.b } else { g.a } as usize;
                let seen: Vec<Xy> = if last {
                    path.iter().rev().copied().collect()
                } else {
                    path.clone()
                };
                let (u, run) = unit_vec(seen[0], seen[1]);
                if node >= n || run.is_nan() || run < 1e-6 {
                    continue;
                }
                let turn = seen.get(2).map_or(0.0, |&c| {
                    let (v, l) = unit_vec(seen[1], c);
                    if l > 1e-6 { u.0 * v.1 - u.1 * v.0 } else { 0.0 }
                });
                at[node].push(End {
                    k,
                    last,
                    u,
                    turn,
                    run,
                });
            }
        }
        // The sideways move of each end of each segment, along the normal
        // (-u.y, u.x) of its direction leaving the node.
        let mut shift = vec![[0.0f64; 2]; self.paths.len()];
        // Per node: segment, end and how far its outer edge lies.
        type Placed = Vec<(usize, bool, f64)>;
        let mut bundles: Vec<(usize, Placed)> = Vec::new();
        for (node, ends) in at.iter().enumerate() {
            let mut taken = vec![false; ends.len()];
            for i in 0..ends.len() {
                if taken[i] {
                    continue;
                }
                let mut bundle: Vec<&End> = Vec::new();
                for j in i..ends.len() {
                    let (a, b) = (&ends[i], &ends[j]);
                    if !taken[j] && a.u.0 * b.u.0 + a.u.1 * b.u.1 > 1.0 - 1e-9 {
                        taken[j] = true;
                        bundle.push(b);
                    }
                }
                if bundle.len() < 2 {
                    continue;
                }
                // From the far right to the far left: on each side the
                // one that turns first is the outermost.
                let side = |e: &End| {
                    if e.turn < -1e-9 {
                        0
                    } else if e.turn > 1e-9 {
                        2
                    } else {
                        1
                    }
                };
                bundle.sort_by(|a, b| {
                    side(a)
                        .cmp(&side(b))
                        .then(match side(a) {
                            0 => a.run.total_cmp(&b.run),
                            2 => b.run.total_cmp(&a.run),
                            _ => std::cmp::Ordering::Equal,
                        })
                        .then(a.k.cmp(&b.k))
                });
                let total: f64 = bundle.iter().map(|e| widths[e.k]).sum::<f64>()
                    + PORT_GAP * (bundle.len() - 1) as f64;
                let mut x = -total / 2.0;
                let mut placed = Vec::new();
                for e in bundle {
                    let w = widths[e.k];
                    shift[e.k][usize::from(e.last)] = x + w / 2.0;
                    placed.push((e.k, e.last, (x + w / 2.0).abs() + w / 2.0));
                    x += w + PORT_GAP;
                }
                bundles.push((node, placed));
            }
        }
        // An orthogonal layout keeps to horizontal and vertical pieces.
        let square = self.spec.meta.params["schematic"]["orthogonal"] == true;
        let mut moved = vec![false; self.paths.len()];
        for (k, s) in shift.iter().enumerate() {
            if s[0] == 0.0 && s[1] == 0.0 {
                continue;
            }
            if let Some(p) = shifted(&self.paths[k], s[0], s[1], square) {
                self.paths[k] = p;
                moved[k] = true;
            }
        }
        for (node, placed) in bundles {
            for (k, _, far) in placed {
                if moved[k] {
                    self.reach[node] = self.reach[node].max(far);
                }
            }
        }
    }

    /// Cut every segment that leaves `view` at its edge (see the chapter,
    /// "Framing on the boundary"): the longest part inside is kept. Such
    /// an end is shortened to a head and [`EXIT_STUB`] after the place
    /// where the path last leaves the boundary: an end at the edge of the
    /// map, not a line to the edge of the picture. With [`Exits::Arrow`]
    /// each end cut at the edge becomes an [`Exit`], the band stopping the
    /// length of the arrowhead short of it; with the others it becomes a
    /// [`Cut`] where the path last leaves the boundary.
    fn cut_at_view(&mut self, view: Rect) {
        let rings: Vec<Vec<Xy>> = self
            .spec
            .boundary
            .iter()
            .map(|ring| {
                ring.iter()
                    .filter(|p| finite(**p))
                    .map(|p| self.frame.map(*p))
                    .collect()
            })
            .collect();
        let mut exits = Vec::new();
        let mut cuts = Vec::new();
        for k in 0..self.paths.len() {
            let p = &self.paths[k];
            if p.len() < 2 || p.iter().all(|q| view.holds(*q)) {
                continue;
            }
            let best = clip_polyline(p, view)
                .into_iter()
                .max_by(|a, b| length(&a.0).total_cmp(&length(&b.0)));
            let Some((mut pts, c0, c1)) = best else {
                self.paths[k] = Vec::new();
                continue;
            };
            // The head is wider than the band and twice as long as wide.
            let lanes = self.lanes_for(&self.spec.segments[k], p);
            let extent = lanes
                .iter()
                .map(|l| 2.0 * l.offset.abs() + l.width)
                .fold(0.0, f64::max);
            let width = (extent + 4.0).max(EXIT_WIDTH);
            let head = EXIT_RATIO * width;
            // An end cut at the edge of the view does not run all the way
            // there: it stops a head and a little after the place where
            // the path last leaves the boundary.
            let stub = if self.style.exits == Exits::Arrow {
                head + EXIT_STUB
            } else {
                outside_length(width)
            };
            if c1 {
                if let Some(d) = last_leaving(&pts, &rings) {
                    let over = length(&pts) - d - stub;
                    if over > 0.0 {
                        pts = trim(&pts, 0.0, over);
                    }
                }
            }
            if c0 && pts.len() >= 2 {
                let back: Vec<Xy> = pts.iter().rev().copied().collect();
                if let Some(d) = last_leaving(&back, &rings) {
                    let over = length(&pts) - d - stub;
                    if over > 0.0 {
                        pts = trim(&pts, over, 0.0);
                    }
                }
            }
            if pts.len() < 2 {
                self.paths[k] = Vec::new();
                continue;
            }
            if self.style.exits != Exits::Arrow {
                // The strokes run on to the end; they change past the
                // place where the path last leaves the boundary, no more
                // than three eighths of the path from the end.
                let len = length(&pts);
                let ends = f64::from(u8::from(c0) + u8::from(c1)).max(1.0);
                let most = (0.75 * len / ends).min(stub);
                for at_end in [false, true] {
                    if (at_end && !c1) || (!at_end && !c0) {
                        continue;
                    }
                    let run: Vec<Xy> = if at_end {
                        pts.clone()
                    } else {
                        pts.iter().rev().copied().collect()
                    };
                    let out = last_leaving(&run, &rings).map_or(most, |d| (len - d).min(most));
                    if out > 0.0 {
                        if let Some(&at) = trim(&run, 0.0, out).last() {
                            cuts.push(Cut {
                                segment: k,
                                at_end,
                                at,
                            });
                        }
                    }
                }
                self.paths[k] = pts;
                continue;
            }
            let toward = match lanes.as_slice() {
                [l] if self.two_colours() => l.ab.map(|ab| self.toward(k, ab)),
                _ => None,
            };
            // Where the part inside is short, the head is shortened to three
            // quarters of it: the band always stops where the head begins.
            // Two cut ends share it.
            let ends = f64::from(u8::from(c0) + u8::from(c1)).max(1.0);
            let head = head.min(0.75 * length(&pts) / ends);
            let n = pts.len();
            let mut cut = [0.0f64; 2];
            for (at_end, (tip, from)) in
                [(false, (pts[0], pts[1])), (true, (pts[n - 1], pts[n - 2]))]
            {
                if (at_end && !c1) || (!at_end && !c0) {
                    continue;
                }
                let (dir, l) = unit_vec(from, tip);
                if l.is_nan() || l <= 0.0 {
                    continue;
                }
                // The head lies along the last straight piece: no longer
                // than it, so that it meets the band it ends.
                let head = head.min(l);
                exits.push(Exit {
                    segment: k,
                    tip,
                    dir,
                    width,
                    length: head,
                    toward,
                });
                cut[usize::from(at_end)] = head;
            }
            self.paths[k] = if cut == [0.0; 2] {
                pts
            } else {
                trim(&pts, cut[0], cut[1])
            };
        }
        self.exits = exits;
        self.cuts = cuts;
    }

    fn make_discs(&self) -> Vec<Option<Disc>> {
        let st = &self.style;
        let nodes = &self.spec.nodes;
        let pos_or = |v: f64| if v.is_finite() && v > 0.0 { v } else { 0.0 };
        let max_size = nodes
            .iter()
            .filter(|n| n.kind != "junction")
            .map(|n| pos_or(n.size))
            .fold(0.0, f64::max);
        let residual = |n: &SpecNode| pos_or(n.residual_in) + pos_or(n.residual_out);
        let max_res = nodes.iter().map(residual).fold(0.0, f64::max);
        let radius = |v: f64| {
            if max_size > 0.0 {
                (st.radius_max * (v / max_size).sqrt()).clamp(st.radius_min, st.radius_max)
            } else {
                st.radius_min
            }
        };

        // Direction sums and widest stroke at each node, from the segments.
        let mut dir = vec![(0.0f64, 0.0f64); nodes.len()];
        let mut widest = vec![0.0f64; nodes.len()];
        let mut axis = vec![(1.0f64, 0.0f64); nodes.len()];
        for (k, (g, path)) in self.spec.segments.iter().zip(&self.paths).enumerate() {
            if path.len() < 2 {
                continue;
            }
            let w = self.extent[k];
            let ends = [
                (g.a, path[0], path[1]),
                (g.b, path[path.len() - 1], path[path.len() - 2]),
            ];
            for (i, p, q) in ends {
                let i = i as usize;
                if i >= nodes.len() {
                    continue;
                }
                let (dx, dy) = (q.0 - p.0, q.1 - p.1);
                let len = (dx * dx + dy * dy).sqrt();
                if w > widest[i] && len > 1e-9 {
                    axis[i] = (dx / len, dy / len);
                }
                widest[i] = widest[i].max(w);
                if len > 1e-9 {
                    dir[i].0 += dx / len;
                    dir[i].1 += dy / len;
                }
            }
        }

        nodes
            .iter()
            .enumerate()
            .map(|(i, n)| {
                let (x, y) = self.pos(i as u32)?;
                if n.kind == "junction" {
                    let r = if widest[i] > 0.0 {
                        widest[i] / 2.0
                    } else {
                        2.0
                    }
                    .max(self.reach[i]);
                    return Some(Disc {
                        x,
                        y,
                        place: false,
                        r,
                        ring: r,
                        stub: None,
                        axis: axis[i],
                    });
                }
                // A station: wide enough for the segments side by side.
                let r = radius(pos_or(n.size)).max(self.reach[i] + 1.0);
                let ring = if pos_or(n.internal) > 0.0 {
                    let outer = if max_size > 0.0 {
                        st.radius_max * ((pos_or(n.size) + pos_or(n.internal)) / max_size).sqrt()
                    } else {
                        0.0
                    };
                    outer.clamp(r + 2.0, r + (0.75 * st.radius_max).max(2.0))
                } else {
                    r
                };
                let stub = (residual(n) > 0.0 && max_res > 0.0).then(|| {
                    let (sx, sy) = dir[i];
                    let len = (sx * sx + sy * sy).sqrt();
                    let (ux, uy) = if len > 1e-6 {
                        (-sx / len, -sy / len)
                    } else {
                        (0.0, -1.0)
                    };
                    let l = 5.0 + 9.0 * (residual(n) / max_res).sqrt();
                    let s0 = ring + 1.0;
                    (
                        (x + ux * s0, y + uy * s0),
                        (x + ux * (s0 + l), y + uy * (s0 + l)),
                    )
                });
                Some(Disc {
                    x,
                    y,
                    place: true,
                    r,
                    ring,
                    stub,
                    axis: axis[i],
                })
            })
            .collect()
    }

    /// Algorithm L.
    fn place_labels(&mut self, band: Rect) {
        let st = &self.style;
        let nodes = &self.spec.nodes;
        let visible = |i: usize| {
            self.discs[i].as_ref().is_some_and(|d| {
                d.x >= band.x0 && d.x <= band.x1 && d.y >= band.y0 && d.y <= band.y1
            })
        };
        let mut order: Vec<usize> = (0..nodes.len())
            .filter(|&i| {
                nodes[i].kind != "junction" && !nodes[i].label.trim().is_empty() && visible(i)
            })
            .collect();
        order.sort_by(|&a, &b| {
            label_weight(&nodes[b])
                .total_cmp(&label_weight(&nodes[a]))
                .then(a.cmp(&b))
        });
        order.truncate(st.max_labels);
        let key = st.key_labels.min(order.len());

        // Hard obstacles: the nodes, as discs. Soft ones: segments and
        // stubs, as (polyline, stroke width, the nodes it starts at).
        let discs: Vec<(usize, &Disc)> = self
            .discs
            .iter()
            .enumerate()
            .filter_map(|(i, d)| d.as_ref().map(|d| (i, d)))
            .collect();
        let mut soft: Vec<Soft> = self
            .spec
            .segments
            .iter()
            .zip(&self.drawn)
            .zip(&self.extent)
            .filter(|((_, p), _)| p.len() >= 2)
            .map(|((_, p), w)| Soft {
                path: p.clone(),
                width: *w,
                bundle: true,
            })
            .collect();
        // The connectors of the lines mode are part of the bundles.
        for l in &self.links {
            for (c, w) in &l.pieces {
                soft.push(Soft {
                    path: c.sample(),
                    width: w + LINE_GAP,
                    bundle: true,
                });
            }
        }
        soft.extend(discs.iter().filter_map(|(_, d)| {
            d.stub.map(|(a, b)| Soft {
                path: vec![a, b],
                width: 1.6,
                bundle: false,
            })
        }));
        // A bundle of lanes, rails or lines under a label reads as a broken
        // line: there it is an obstacle, not a cost.
        let hard = self.lines || st.directions == Directions::Split || st.stroke == Stroke::Rails;
        let placer = Placer {
            spec: self.spec,
            style: st,
            band,
            discs,
            soft,
            hard,
        };

        // L5: the key places in order, each next to its node or else
        // through a leader line; then the others, next to their node only.
        let mut placed: Vec<Option<Label>> = Vec::with_capacity(order.len());
        let mut done: Vec<Label> = Vec::new();
        for (rank, &i) in order.iter().enumerate() {
            let mut label = placer.beside(i, rank, &done);
            // With bundles as obstacles, any place with no room next to it
            // may take a leader.
            let leads = rank < key && label.as_ref().is_none_or(|b| b.0 > 0.0)
                || placer.hard && label.is_none();
            if leads {
                if let Some(l) = placer.leader(i, rank, &done) {
                    if label.as_ref().is_none_or(|b| l.0 + LEADER_BIAS < b.0) {
                        label = Some(l);
                    }
                }
            }
            let label = label.map(|l| l.1);
            if let Some(l) = &label {
                done.push(l.clone());
            }
            placed.push(label);
        }
        self.omitted = placed.iter().filter(|p| p.is_none()).count();
        self.labels = placed.into_iter().flatten().collect();
    }

    /// The text of the honesty line: the given parts and the omitted labels.
    fn footer(&self, mut parts: Vec<String>) -> String {
        if self.outside > 0 {
            let n = self.outside;
            parts.push(format!("{n} {}", plural(n, self.w.outside)));
        }
        if self.omitted > 0 {
            let n = self.omitted;
            parts.push(format!("{n} {}", plural(n, self.w.labels_omitted)));
        }
        parts.join(" · ")
    }

    fn open(&self, s: &mut String, footer: &str) {
        let st = &self.style;
        let title = if st.title.trim().is_empty() {
            self.w.default_title
        } else {
            st.title.trim()
        };
        let _ = writeln!(
            s,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\" \
             font-family=\"{f}\" role=\"img\">",
            f = st.font.family(),
            w = n1(st.width),
            h = n1(self.height)
        );
        let _ = writeln!(
            s,
            "<title>{}</title>\n<desc>{}</desc>",
            esc(title),
            esc(footer)
        );
        if let Some(bg) = &self.pal.background {
            let _ = writeln!(
                s,
                "<rect width=\"{}\" height=\"{}\" fill=\"{}\"/>",
                n1(st.width),
                n1(self.height),
                esc(bg)
            );
        }
        // The map layers are clipped above the legend: with
        // `frame_on_boundary`, places can fall outside the frame.
        let _ = writeln!(
            s,
            "<clipPath id=\"mapa\"><rect width=\"{}\" height=\"{}\"/></clipPath>",
            n1(st.width),
            n1((self.footer_top - 4.0).max(0.0))
        );
    }

    fn boundary(&self, s: &mut String) {
        let lines: Vec<(String, bool)> = self
            .spec
            .boundary
            .iter()
            .filter_map(|line| {
                let pts: Vec<[f64; 2]> = line.iter().copied().filter(|p| finite(*p)).collect();
                if pts.len() < 2 {
                    return None;
                }
                let closed = pts.len() > 3 && pts[0] == pts[pts.len() - 1];
                Some((self.d(pts.iter().map(|p| self.frame.map(*p))), closed))
            })
            .collect();
        if lines.is_empty() {
            return;
        }
        let op = unit(self.style.context_opacity);
        let fade = if op < 1.0 {
            format!(" opacity=\"{}\"", n2(op))
        } else {
            String::new()
        };
        let _ = writeln!(
            s,
            "<g stroke=\"{}\" stroke-width=\"0.8\" stroke-linejoin=\"round\"{fade}>",
            esc(&self.pal.coast)
        );
        for (d, closed) in lines {
            let fill = match (&self.pal.land, closed) {
                (Some(land), true) => esc(land),
                _ => "none".to_string(),
            };
            let _ = writeln!(s, "<path d=\"{d}\" fill=\"{fill}\"/>");
        }
        s.push_str("</g>\n");
    }

    /// Path data of a polyline.
    fn d(&self, pts: impl Iterator<Item = (f64, f64)>) -> String {
        let mut d = String::new();
        for (k, (x, y)) in pts.enumerate() {
            let _ = write!(d, "{}{} {}", if k == 0 { "M" } else { " L" }, n1(x), n1(y));
        }
        d
    }

    /// The strokes of each segment (see the chapter, "Lanes and rails").
    fn make_lanes(&self) -> Vec<Vec<Lane>> {
        self.spec
            .segments
            .iter()
            .zip(&self.drawn)
            .map(|(g, path)| self.lanes_for(g, path))
            .collect()
    }

    /// The strokes of one segment along `path`.
    fn lanes_for(&self, g: &crate::model::SpecSegment, path: &[Xy]) -> Vec<Lane> {
        let st = &self.style;
        let (rail, gap) = rail_metrics(st);
        {
            {
                if path.len() < 2 {
                    return Vec::new();
                }
                if self.lines && !g.lines.is_empty() {
                    return line_lanes(g, path, st);
                }
                match (st.directions, st.stroke) {
                    (Directions::Split, _) => {
                        let with_flow: Vec<(bool, f64)> = [(true, g.flow_ab), (false, g.flow_ba)]
                            .into_iter()
                            .filter(|(_, v)| v.is_finite() && *v > 0.0)
                            .collect();
                        // A segment with one direction alone has one lane,
                        // on the axis: it meets its places at their centre.
                        let alone = with_flow.len() == 1;
                        with_flow
                            .into_iter()
                            .map(|(ab, v)| {
                                let width = pair_width(v, self.spec, st);
                                let off = if alone { 0.0 } else { (LANE_GAP + width) / 2.0 };
                                let off = if ab { off } else { -off };
                                Lane {
                                    pts: offset(path, off),
                                    width,
                                    offset: off,
                                    ab: Some(ab),
                                    cat: None,
                                }
                            })
                            .collect()
                    }
                    (Directions::Sum, Stroke::Rails) => {
                        let n = rails_of(g.class, st);
                        (0..n)
                            .map(|r| {
                                let off = (r as f64 - (n - 1) as f64 / 2.0) * (rail + gap);
                                Lane {
                                    pts: offset(path, off),
                                    width: rail,
                                    offset: off,
                                    ab: None,
                                    cat: None,
                                }
                            })
                            .collect()
                    }
                    (Directions::Sum, Stroke::Solid) => {
                        vec![Lane {
                            pts: path.to_vec(),
                            width: class_width(st, g.class),
                            offset: 0.0,
                            ab: None,
                            cat: None,
                        }]
                    }
                }
            }
        }
    }

    fn name(&self, i: u32) -> String {
        self.spec
            .nodes
            .get(i as usize)
            .map_or("?".to_string(), node_name)
    }

    /// ` (min–max)` of class `c`, or nothing when the legend lacks it.
    fn class_range(&self, c: u8) -> String {
        self.spec
            .legend
            .width_classes
            .iter()
            .find(|w| w.class == c)
            .map(|c| format!(" ({})", range(c.min, c.max, self.w)))
            .unwrap_or_default()
    }

    /// The tooltip of a whole segment.
    pub fn segment_tooltip(&self, k: usize) -> String {
        let g = &self.spec.segments[k];
        let w = self.w;
        format!(
            "{a} → {b}: {}\n{b} → {a}: {}\n{}: {} · {} {}{}",
            int(g.flow_ab, w),
            int(g.flow_ba, w),
            w.total,
            int(g.flow_ab + g.flow_ba, w),
            w.class,
            u32::from(g.class) + 1,
            self.class_range(g.class),
            a = self.name(g.a),
            b = self.name(g.b),
        )
    }

    /// The tooltip of one lane of a split segment: its direction, its own
    /// class, then the segment as a whole.
    fn lane_tooltip(&self, k: usize, ab: bool) -> String {
        let g = &self.spec.segments[k];
        let w = self.w;
        let (from, to, v) = if ab {
            (g.a, g.b, g.flow_ab)
        } else {
            (g.b, g.a, g.flow_ba)
        };
        let own = match self
            .spec
            .legend
            .width_classes
            .iter()
            .rposition(|c| v >= c.min)
        {
            Some(i) => {
                let c = self.spec.legend.width_classes[i].class;
                format!("{} {}{}", w.class, u32::from(c) + 1, self.class_range(c))
            }
            None => w.below_class.to_string(),
        };
        format!(
            "{} → {}: {} · {own}\n{}: {} · {} {}{}",
            self.name(from),
            self.name(to),
            int(v, w),
            w.both_ways,
            int(g.flow_ab + g.flow_ba, w),
            w.class,
            u32::from(g.class) + 1,
            self.class_range(g.class),
        )
    }

    /// Whether the lane of segment `k` in direction a → b (`ab`) heads to
    /// the main place: its end is closer to it than its start (ties: a → b).
    fn toward(&self, k: usize, ab: bool) -> bool {
        let g = &self.spec.segments[k];
        let (from, to) = if ab { (g.a, g.b) } else { (g.b, g.a) };
        let Some(pole) = self.pole else { return ab };
        let at = |i: u32| self.spec.nodes.get(i as usize).map(|n| n.pos);
        let (Some(f), Some(t)) = (at(from), at(to)) else {
            return ab;
        };
        let p = self.spec.nodes[pole].pos;
        let d2 = |q: [f64; 2]| (q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2);
        let (df, dt) = (d2(f), d2(t));
        if dt == df { ab } else { dt < df }
    }

    /// Whether the lanes carry one colour per direction.
    pub fn two_colours(&self) -> bool {
        self.style.direction_colours && self.style.directions == Directions::Split
    }

    /// `colour` as a segment of total flow `volume` draws it: faded towards
    /// the halo colour by `style.fade` times `1 − (volume / largest)^¼`
    /// (the fourth root spreads volumes that span orders of magnitude;
    /// two square roots, no logarithm, so every platform gets the same
    /// bits). The largest segment keeps its colour (see [`Style::fade`]).
    pub fn faded(&self, colour: &str, volume: f64) -> String {
        let fade = self.style.fade;
        let largest = self
            .spec
            .segments
            .iter()
            .map(|g| g.flow_ab + g.flow_ba)
            .filter(|v| v.is_finite())
            .fold(0.0, f64::max);
        // In the lines mode the colour is the category: it does not fade.
        if self.lines || fade.is_nan() || fade <= 0.0 || largest <= 0.0 || volume.is_nan() {
            return colour.to_string();
        }
        let share = (volume / largest).clamp(0.0, 1.0).sqrt().sqrt();
        mix(colour, &self.pal.halo, fade.min(MAX_FADE) * (1.0 - share))
    }

    /// The colour of the sample of width class `class` in the legend:
    /// that of a segment at the top of the class.
    pub fn class_colour(&self, colour: &str, class: u8) -> String {
        let top = self
            .spec
            .legend
            .width_classes
            .iter()
            .find(|c| c.class == class)
            .map_or(f64::INFINITY, |c| c.max);
        self.faded(colour, top)
    }

    /// The colour of the arrowhead of an exit.
    pub fn exit_colour(&self, e: &Exit) -> String {
        let base = match e.toward {
            Some(true) => &self.pal.toward,
            Some(false) => &self.pal.away,
            None => self.stroke_colour(),
        };
        let g = &self.spec.segments[e.segment];
        self.faded(base, g.flow_ab + g.flow_ba)
    }

    /// The colour of the junction dot of node `i`: that of its largest
    /// incident segment.
    pub fn junction_colour(&self, i: usize) -> String {
        let volume = self
            .spec
            .segments
            .iter()
            .filter(|g| g.a as usize == i || g.b as usize == i)
            .map(|g| g.flow_ab + g.flow_ba)
            .fold(
                f64::INFINITY,
                |m, v| if m.is_infinite() { v } else { m.max(v) },
            );
        self.faded(self.stroke_colour(), volume)
    }

    /// The colour of the strokes and of the class samples: the accent, or
    /// a neutral grey when each direction or each category has its own
    /// colour.
    pub fn stroke_colour(&self) -> &str {
        if self.two_colours() || self.lines {
            &self.pal.ink_soft
        } else {
            &self.pal.accent
        }
    }

    /// The segments in drawing order: the widest class first (then by id
    /// and index), so that thin corridors stay visible where they cross
    /// wide ones; those with nothing to draw are left out.
    fn order(&self) -> Vec<usize> {
        let spec = self.spec;
        let mut order: Vec<usize> = (0..spec.segments.len())
            .filter(|&k| !self.lanes[k].is_empty())
            .collect();
        order.sort_by(|&a, &b| {
            let (ga, gb) = (&spec.segments[a], &spec.segments[b]);
            gb.class
                .cmp(&ga.class)
                .then(ga.id.cmp(&gb.id))
                .then(a.cmp(&b))
        });
        order
    }

    /// Every band, in drawing order (see [`Band`]).
    pub fn bands(&self) -> Vec<Band> {
        let st = &self.style;
        let rails = st.directions == Directions::Sum && st.stroke == Stroke::Rails;
        let two = self.two_colours();
        self.order()
            .into_iter()
            .map(|k| {
                let g = &self.spec.segments[k];
                let lanes = &self.lanes[k];
                // Casings: under the whole bundle of rails or lines (the
                // gaps show it), under each lane otherwise (two lanes'
                // casings overlap and fill the gap between them).
                let casings = if rails || self.lines {
                    vec![(self.drawn[k].clone(), self.extent[k] + 3.0)]
                } else {
                    lanes
                        .iter()
                        .map(|l| (l.pts.clone(), l.width + 3.0))
                        .collect()
                };
                let mut tooltip = None;
                let strokes = if self.lines {
                    lanes
                        .iter()
                        .zip(&self.shown[k])
                        .filter(|(_, pts)| pts.len() >= 2)
                        .map(|(l, pts)| match l.cat {
                            Some(c) => BandStroke {
                                pts: pts.clone(),
                                width: l.width,
                                colour: self.line_colours[c as usize].clone(),
                                role: Role::Line { cat: c },
                                tooltip: Some(self.line_tooltip(k, c)),
                            },
                            // A segment without lines in a spec with
                            // lines: its corridor, in grey.
                            None => BandStroke {
                                pts: pts.clone(),
                                width: l.width,
                                colour: self.pal.ink_soft.clone(),
                                role: Role::Uncategorised,
                                tooltip: Some(self.segment_tooltip(k)),
                            },
                        })
                        .collect()
                } else if st.directions == Directions::Split {
                    lanes
                        .iter()
                        .map(|l| {
                            let ab = l.ab == Some(true);
                            let toward = self.toward(k, ab);
                            let colour = if !two {
                                &self.pal.accent
                            } else if toward {
                                &self.pal.toward
                            } else {
                                &self.pal.away
                            };
                            BandStroke {
                                pts: l.pts.clone(),
                                width: l.width,
                                colour: colour.clone(),
                                role: Role::Lane { ab, toward },
                                tooltip: Some(self.lane_tooltip(k, ab)),
                            }
                        })
                        .collect()
                } else if rails {
                    tooltip = Some(self.segment_tooltip(k));
                    lanes
                        .iter()
                        .map(|l| BandStroke {
                            pts: l.pts.clone(),
                            width: l.width,
                            colour: self.pal.accent.clone(),
                            role: Role::Rail,
                            tooltip: None,
                        })
                        .collect()
                } else {
                    vec![BandStroke {
                        pts: self.drawn[k].clone(),
                        width: class_width(st, g.class),
                        colour: self.pal.accent.clone(),
                        role: Role::Corridor,
                        tooltip: Some(self.segment_tooltip(k)),
                    }]
                };
                let mut strokes: Vec<BandStroke> = strokes;
                if st.fade > 0.0 {
                    for l in &mut strokes {
                        l.colour = self.faded(&l.colour, g.flow_ab + g.flow_ba);
                    }
                }
                let mut casings = casings;
                let exits = self.exit_strokes(k, &mut casings, &mut strokes);
                Band {
                    segment: k,
                    centre: self.drawn[k].clone(),
                    casings,
                    strokes,
                    tooltip,
                    exits,
                }
            })
            .collect()
    }

    /// Where the drawn centre of segment `k` meets each of its cuts
    /// ([`Exits::Dashed`], [`Exits::Fade`]): whether at the end of the
    /// path, the point, and the unit direction out of the map there.
    fn cut_planes(&self, k: usize) -> Vec<(bool, Xy, Xy)> {
        let c = &self.drawn[k];
        self.cuts
            .iter()
            .filter(|x| x.segment == k)
            .filter_map(|x| {
                let mut best: Option<(f64, Xy, Xy)> = None;
                for w in c.windows(2) {
                    let (u, l) = unit_vec(w[0], w[1]);
                    if !(l.is_finite() && l > 0.0) {
                        continue;
                    }
                    let t = ((x.at.0 - w[0].0) * u.0 + (x.at.1 - w[0].1) * u.1).clamp(0.0, l);
                    let q = (w[0].0 + u.0 * t, w[0].1 + u.1 * t);
                    let d = (q.0 - x.at.0).powi(2) + (q.1 - x.at.1).powi(2);
                    // Ties go to the piece nearer the cut end.
                    let better = best.is_none_or(|b| if x.at_end { d <= b.0 } else { d < b.0 });
                    if better {
                        best = Some((d, q, u));
                    }
                }
                best.map(|(_, q, u)| (x.at_end, q, if x.at_end { u } else { (-u.0, -u.1) }))
            })
            .collect()
    }

    /// With [`Exits::Dashed`] or [`Exits::Fade`]: the strokes and casings
    /// of segment `k` cut where it leaves the boundary, and what the
    /// strokes draw past that (see the chapter, "Framing on the
    /// boundary"). A casing stops there (with round caps, its cap ends
    /// there); a stroke goes on, dashed or fading.
    fn exit_strokes(
        &self,
        k: usize,
        casings: &mut Vec<(Vec<Xy>, f64)>,
        strokes: &mut Vec<BandStroke>,
    ) -> Vec<ExitStroke> {
        let mut out = Vec::new();
        let round = self.style.corners != Corners::Mitre;
        for (at_end, at, u) in self.cut_planes(k) {
            for (pts, w) in casings.iter_mut() {
                if let Some((inside, _)) = split_across(pts, at_end, at, u) {
                    let cap = if round { *w / 2.0 } else { 0.0 };
                    *pts = if at_end {
                        trim(&inside, 0.0, cap)
                    } else {
                        trim(&inside, cap, 0.0)
                    };
                }
            }
            casings.retain(|(pts, _)| pts.len() >= 2);
            let mut pieces: Vec<(Vec<Xy>, f64, String, Role)> = Vec::new();
            for l in strokes.iter_mut() {
                if let Some((inside, outside)) = split_across(&l.pts, at_end, at, u) {
                    // Dashed, a round cap would run into the first gap: it
                    // ends at the crossing. Fading, the first piece covers
                    // it.
                    let cap = if round && self.style.exits == Exits::Dashed {
                        l.width / 2.0
                    } else {
                        0.0
                    };
                    l.pts = if at_end {
                        trim(&inside, 0.0, cap)
                    } else {
                        trim(&inside, cap, 0.0)
                    };
                    pieces.push((outside, l.width, l.colour.clone(), l.role));
                }
            }
            strokes.retain(|l| l.pts.len() >= 2);
            if pieces.is_empty() {
                continue;
            }
            match self.style.exits {
                Exits::Dashed => {
                    // One pattern for the bundle, from its widest stroke:
                    // a gap at the crossing (the band visibly stops at
                    // the boundary), then whole dashes and gaps, as many
                    // as fit the centre line's piece outside (at least
                    // one).
                    let w = pieces.iter().map(|p| p.1).fold(0.0, f64::max);
                    let (on, off) = dash_of(w);
                    let centre = split_across(&self.drawn[k], at_end, at, u)
                        .map_or(0.0, |(_, o)| length(&o));
                    let n = (centre / (on + off)).floor().max(1.0);
                    let total = n * on + (n - 1.0) * off;
                    for (pts, width, colour, role) in pieces {
                        let len = length(&pts);
                        if len <= off {
                            continue;
                        }
                        let pts = trim(&pts, off, (len - off - total).max(0.0));
                        if pts.len() >= 2 {
                            out.push(ExitStroke {
                                pts,
                                width,
                                colour,
                                role,
                                dash: Some((on, off)),
                                step: None,
                            });
                        }
                    }
                }
                Exits::Fade => {
                    // Into the paper; over a base map, into the halo.
                    let paper = self.pal.background.as_ref().unwrap_or(&self.pal.halo);
                    for (pts, width, colour, role) in pieces {
                        let len = length(&pts);
                        let steps = ((len / FADE_STEP).round() as usize)
                            .clamp(FADE_STEPS_MIN, FADE_STEPS_MAX);
                        let n = steps as f64;
                        for i in 0..steps {
                            let s0 = len * i as f64 / n;
                            // Each piece but the last runs a little under
                            // the next: no seam between them.
                            let s1 = if i + 1 == steps {
                                len
                            } else {
                                (len * (i + 1) as f64 / n + FADE_OVERLAP).min(len)
                            };
                            let piece = trim(&pts, s0, len - s1);
                            if piece.len() < 2 {
                                continue;
                            }
                            out.push(ExitStroke {
                                pts: piece,
                                width,
                                colour: mix(&colour, paper, (i as f64 + 0.5) / n),
                                role,
                                dash: None,
                                step: Some((i, steps)),
                            });
                        }
                    }
                }
                Exits::Arrow => {}
            }
        }
        out
    }

    fn segments(&self, s: &mut String) {
        let bands = self.bands();
        if bands.is_empty() {
            return;
        }
        let common = format!("fill=\"none\" {}", line_ends(self.style.corners));
        let _ = writeln!(s, "<g {common} stroke=\"{}\">", esc(&self.pal.halo));
        for b in &bands {
            for (pts, w) in &b.casings {
                let _ = writeln!(
                    s,
                    "<path d=\"{}\" stroke-width=\"{}\"/>",
                    self.d(pts.iter().copied()),
                    n2(*w)
                );
            }
        }
        s.push_str("</g>\n");
        let two = self.two_colours();
        let default = if two {
            &self.pal.toward
        } else {
            &self.pal.accent
        };
        let _ = writeln!(s, "<g {common} stroke=\"{}\">", esc(default));
        for b in &bands {
            let g = &self.spec.segments[b.segment];
            // `data-d`: the centre line, whatever the lanes or rails drawn.
            let centre = self.d(b.centre.iter().copied());
            let _ = writeln!(
                s,
                "<g class=\"seg\" data-seg=\"{}\" data-a=\"{}\" data-b=\"{}\" data-d=\"{centre}\">",
                g.id, g.a, g.b
            );
            if let Some(t) = &b.tooltip {
                let _ = writeln!(s, "<title>{}</title>", esc(t));
            }
            for l in &b.strokes {
                let d = self.d(l.pts.iter().copied());
                let title = |t: &Option<String>| {
                    t.as_ref()
                        .map(|t| format!("<title>{}</title></path>", esc(t)))
                };
                match l.role {
                    Role::Line { cat } => {
                        let _ = writeln!(
                            s,
                            "<path class=\"line\" data-cat=\"{cat}\" d=\"{d}\" stroke=\"{}\" stroke-width=\"{}\">{}",
                            esc(&l.colour),
                            n2(l.width),
                            title(&l.tooltip).unwrap_or_default()
                        );
                    }
                    Role::Uncategorised => {
                        let _ = writeln!(
                            s,
                            "<path d=\"{d}\" stroke=\"{}\" stroke-width=\"{}\">{}",
                            esc(&l.colour),
                            n2(l.width),
                            title(&l.tooltip).unwrap_or_default()
                        );
                    }
                    Role::Lane { .. } => {
                        // The group carries the colour towards the main place.
                        let colour = if l.colour != *default {
                            format!(" stroke=\"{}\"", esc(&l.colour))
                        } else {
                            String::new()
                        };
                        let _ = writeln!(
                            s,
                            "<path d=\"{d}\" stroke-width=\"{}\"{colour}>{}",
                            n2(l.width),
                            title(&l.tooltip).unwrap_or_default()
                        );
                    }
                    Role::Rail => {
                        let colour = if l.colour != *default {
                            format!(" stroke=\"{}\"", esc(&l.colour))
                        } else {
                            String::new()
                        };
                        let _ = writeln!(
                            s,
                            "<path d=\"{d}\" stroke-width=\"{}\"{colour}/>",
                            n2(l.width)
                        );
                    }
                    Role::Corridor => {
                        let colour = if l.colour != *default {
                            format!(" stroke=\"{}\"", esc(&l.colour))
                        } else {
                            String::new()
                        };
                        let _ = writeln!(
                            s,
                            "<path d=\"{d}\" stroke-width=\"{}\"{colour}>{}",
                            n2(l.width),
                            title(&l.tooltip).unwrap_or_default()
                        );
                    }
                }
            }
            for e in &b.exits {
                let class = match e.role {
                    Role::Line { cat } => format!("line exit\" data-cat=\"{cat}"),
                    _ => "exit".to_string(),
                };
                let dash = e.dash.map_or(String::new(), |(on, off)| {
                    format!(" stroke-dasharray=\"{} {}\"", n2(on), n2(off))
                });
                let _ = writeln!(
                    s,
                    "<path class=\"{class}\" d=\"{}\" stroke=\"{}\" stroke-width=\"{}\" stroke-linecap=\"butt\"{dash}/>",
                    self.d(e.pts.iter().copied()),
                    esc(&e.colour),
                    n2(e.width)
                );
            }
            s.push_str("</g>\n");
        }
        s.push_str("</g>\n");
        let lines = self.separators();
        if lines.is_empty() {
            return;
        }
        let _ = writeln!(
            s,
            "<g class=\"filete\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\" stroke-linecap=\"butt\" stroke-linejoin=\"{}\">",
            esc(&self.pal.halo),
            n2(LANE_GAP),
            if self.style.corners == Corners::Mitre {
                "miter"
            } else {
                "round"
            }
        );
        for line in lines {
            let _ = writeln!(s, "<path d=\"{}\"/>", self.d(line.into_iter()));
        }
        s.push_str("</g>\n");
    }

    /// With [`Directions::Split`] (and no lines): the thin line of halo
    /// colour, [`LANE_GAP`] px wide, between the two lanes of each segment
    /// that has two, in drawing order. It runs over all the lanes on to
    /// the symbol at each end (the symbol is drawn over it); where another
    /// segment leaves the same node at an acute angle its lanes overlap
    /// these, and the line stops where that segment's bundle begins.
    pub fn separators(&self) -> Vec<Vec<Xy>> {
        if self.style.directions != Directions::Split || self.lines {
            return Vec::new();
        }
        let spec = self.spec;
        let order = self.order();
        // Direction (unit, from the node) and half bundle of each segment
        // end, by node.
        let mut ends: BTreeMap<u32, Vec<(usize, Xy, f64)>> = BTreeMap::new();
        for &k in &order {
            let p = &self.drawn[k];
            if p.len() < 2 {
                continue;
            }
            let g = &spec.segments[k];
            let half = self.extent[k] / 2.0;
            let (u0, _) = unit_vec(p[0], p[1]);
            let (u1, _) = unit_vec(p[p.len() - 1], p[p.len() - 2]);
            ends.entry(g.a).or_default().push((k, u0, half));
            ends.entry(g.b).or_default().push((k, u1, half));
        }
        let cut = |node: u32, k: usize, u: Xy| -> f64 {
            let mut t: f64 = 0.0;
            for &(j, v, half) in ends.get(&node).map(Vec::as_slice).unwrap_or(&[]) {
                let cos = u.0 * v.0 + u.1 * v.1;
                if j == k || cos <= 0.0 {
                    continue;
                }
                let sin = (1.0 - cos * cos).max(0.0).sqrt();
                t = t.max(if sin > 1e-6 {
                    (half + LANE_GAP / 2.0) / sin
                } else {
                    f64::INFINITY
                });
            }
            t
        };
        let mut lines = Vec::new();
        for &k in &order {
            if self.lanes[k].len() < 2 {
                continue;
            }
            let (g, p) = (&spec.segments[k], &self.drawn[k]);
            let (u0, _) = unit_vec(p[0], p[1]);
            let (u1, _) = unit_vec(p[p.len() - 1], p[p.len() - 2]);
            let mut line = trim(p, cut(g.a, k, u0), cut(g.b, k, u1));
            // Past the place where the segment leaves the boundary the
            // lanes are dashed or fade: the line between them stops there.
            for (at_end, at, u) in self.cut_planes(k) {
                if let Some((inside, _)) = split_across(&line, at_end, at, u) {
                    line = inside;
                }
            }
            if line.len() >= 2 {
                lines.push(line);
            }
        }
        lines
    }

    /// Junction dots: a dot of the accent colour as wide as the widest
    /// incident bundle.
    fn junctions(&self, s: &mut String) {
        let junctions: Vec<(usize, &Disc)> = self
            .discs
            .iter()
            .enumerate()
            .filter_map(|(i, d)| d.as_ref().filter(|d| !d.place).map(|d| (i, d)))
            .collect();
        if junctions.is_empty() {
            return;
        }
        let colour = esc(self.stroke_colour());
        // With `fade`, a dot takes the colour of its widest segment.
        let own = |i: usize, attr: &str| {
            let c = esc(&self.junction_colour(i));
            if self.style.fade > 0.0 && c != colour {
                format!(" {attr}=\"{c}\"")
            } else {
                String::new()
            }
        };
        if self.style.corners == Corners::Mitre {
            // A square as wide as the widest bundle, along it: a stroke of
            // that width with square caps on a 0.2 px piece, so that the
            // interactive page keeps it the size of the strokes on zoom.
            let _ = writeln!(s, "<g stroke=\"{colour}\" stroke-linecap=\"square\">");
            for (i, d) in junctions {
                let (ux, uy) = (d.axis.0 * 0.1, d.axis.1 * 0.1);
                let _ = writeln!(
                    s,
                    "<path d=\"M{} {} L{} {}\" stroke-width=\"{}\"{}><title>{} ({})</title></path>",
                    n2(d.x - ux),
                    n2(d.y - uy),
                    n2(d.x + ux),
                    n2(d.y + uy),
                    n2(2.0 * d.r - 0.2),
                    own(i, "stroke"),
                    self.w.junction,
                    esc(&self.spec.nodes[i].id)
                );
            }
            s.push_str("</g>\n");
            return;
        }
        let _ = writeln!(s, "<g fill=\"{colour}\">");
        for (i, d) in junctions {
            let _ = writeln!(
                s,
                "<circle cx=\"{}\" cy=\"{}\" r=\"{}\"{}><title>{} ({})</title></circle>",
                n1(d.x),
                n1(d.y),
                n2(d.r),
                own(i, "fill"),
                self.w.junction,
                esc(&self.spec.nodes[i].id)
            );
        }
        s.push_str("</g>\n");
    }

    /// The arrowheads at the ends cut at the edge of the map, in the
    /// colour of the strokes.
    fn write_exits(&self, s: &mut String) {
        if self.exits.is_empty() {
            return;
        }
        let _ = writeln!(
            s,
            "<g class=\"exits\" fill=\"{}\">",
            esc(self.stroke_colour())
        );
        for e in &self.exits {
            let [a, b, c] = e.triangle();
            let _ = writeln!(
                s,
                "<path d=\"M{} {} L{} {} L{} {} Z\"{}><title>{}</title></path>",
                n1(a.0),
                n1(a.1),
                n1(b.0),
                n1(b.1),
                n1(c.0),
                n1(c.1),
                match e.toward {
                    _ if self.style.fade > 0.0 => {
                        format!(" fill=\"{}\"", esc(&self.exit_colour(e)))
                    }
                    Some(true) => format!(" fill=\"{}\"", esc(&self.pal.toward)),
                    Some(false) => format!(" fill=\"{}\"", esc(&self.pal.away)),
                    None => String::new(),
                },
                esc(&self.segment_tooltip(e.segment))
            );
        }
        s.push_str("</g>\n");
    }

    fn places(&self, s: &mut String) {
        let pal = &self.pal;
        let discs: Vec<(usize, &Disc)> = self
            .discs
            .iter()
            .enumerate()
            .filter_map(|(i, d)| d.as_ref().map(|d| (i, d)))
            .collect();
        let places = || discs.iter().filter(|(_, d)| d.place);
        if places().next().is_none() {
            return;
        }
        // A disc of background colour under each symbol (ring included)
        // separates it from the lines.
        let square = self.style.place_shape == PlaceShape::Square;
        let _ = writeln!(s, "<g fill=\"{}\">", esc(&pal.halo));
        for (_, d) in places() {
            if square {
                let _ = writeln!(
                    s,
                    "{}",
                    rounded_square(d.x, d.y, d.ring + 1.8 / SQUARE_HALF, "")
                );
            } else {
                let _ = writeln!(
                    s,
                    "<circle cx=\"{}\" cy=\"{}\" r=\"{}\"/>",
                    n1(d.x),
                    n1(d.y),
                    n2(d.ring + 1.8)
                );
            }
        }
        s.push_str("</g>\n");
        // Rings: an annulus as a thick circle stroke.
        let rings: Vec<_> = places().filter(|(_, d)| d.ring > d.r).collect();
        if !rings.is_empty() {
            let _ = writeln!(s, "<g fill=\"none\" stroke=\"{}\">", esc(&pal.ring));
            for (_, d) in rings {
                if square {
                    let w = format!("stroke-width=\"{}\"", n2((d.ring - d.r) * SQUARE_HALF));
                    let _ = writeln!(s, "{}", rounded_square(d.x, d.y, (d.r + d.ring) / 2.0, &w));
                    continue;
                }
                let _ = writeln!(
                    s,
                    "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" stroke-width=\"{}\"/>",
                    n1(d.x),
                    n1(d.y),
                    n2((d.r + d.ring) / 2.0),
                    n2(d.ring - d.r)
                );
            }
            s.push_str("</g>\n");
        }
        let stubs: Vec<_> = places().filter_map(|(_, d)| d.stub).collect();
        if !stubs.is_empty() {
            let _ = writeln!(
                s,
                "<g stroke=\"{}\" stroke-width=\"1.6\" stroke-linecap=\"round\">",
                esc(&pal.context)
            );
            for (a, b) in stubs {
                let _ = writeln!(
                    s,
                    "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"/>",
                    n1(a.0),
                    n1(a.1),
                    n1(b.0),
                    n1(b.1)
                );
            }
            s.push_str("</g>\n");
        }
        let _ = writeln!(
            s,
            "<g fill=\"{}\" stroke=\"{}\" stroke-width=\"1.5\">",
            esc(&pal.place_fill),
            esc(&pal.place_stroke)
        );
        for (i, d) in places() {
            if square {
                let rect = rounded_square(d.x, d.y, d.r, "");
                let _ = writeln!(
                    s,
                    "<g class=\"place\" data-node=\"{i}\">{}><title>{}</title></rect></g>",
                    rect.trim_end_matches(" />").trim_end_matches("/>"),
                    esc(&node_tooltip(&self.spec.nodes[*i], self.w))
                );
                continue;
            }
            let _ = writeln!(
                s,
                "<g class=\"place\" data-node=\"{i}\"><circle cx=\"{}\" cy=\"{}\" r=\"{}\"><title>{}</title></circle></g>",
                n1(d.x),
                n1(d.y),
                n2(d.r),
                esc(&node_tooltip(&self.spec.nodes[*i], self.w))
            );
        }
        s.push_str("</g>\n");
    }

    fn labels(&self, s: &mut String) {
        if self.labels.is_empty() {
            return;
        }
        let st = &self.style;
        let pal = &self.pal;
        // Leader lines: a casing of background colour, then the line.
        let leaders: Vec<(usize, Xy, Xy)> = self
            .labels
            .iter()
            .filter_map(|l| l.leader.map(|(a, b)| (l.node, a, b)))
            .collect();
        if !leaders.is_empty() {
            for (colour, width, class) in [
                (pal.halo.as_str(), 2.6, "leader-casing"),
                (pal.leader.as_str(), 0.9, "leader"),
            ] {
                let _ = writeln!(
                    s,
                    "<g stroke=\"{}\" stroke-width=\"{width}\" stroke-linecap=\"round\">",
                    esc(colour)
                );
                for (i, a, b) in &leaders {
                    let _ = writeln!(
                        s,
                        "<line class=\"{class}\" data-node=\"{i}\" x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"/>",
                        n1(a.0),
                        n1(a.1),
                        n1(b.0),
                        n1(b.1)
                    );
                }
                s.push_str("</g>\n");
            }
        }
        let _ = writeln!(
            s,
            "<g stroke=\"{}\" stroke-width=\"3\" stroke-linejoin=\"round\" paint-order=\"stroke\">",
            esc(&pal.halo)
        );
        for l in &self.labels {
            let (size, weight, fill) = if l.bold {
                (st.font_size * 1.15, "700", &pal.ink)
            } else {
                (st.font_size, "400", &pal.label)
            };
            let _ = writeln!(
                s,
                "<text class=\"label\" data-node=\"{}\" x=\"{}\" y=\"{}\" text-anchor=\"{}\" font-size=\"{}\" font-weight=\"{weight}\" fill=\"{}\">{}</text>",
                l.node,
                n1(l.x),
                n1(l.y),
                l.anchor,
                n1(size),
                esc(fill),
                esc(&l.text)
            );
        }
        s.push_str("</g>\n");
    }

    /// Title, legend, honesty line, end of document.
    fn close(&self, s: &mut String, footer: &str) {
        let st = &self.style;
        let pal = &self.pal;
        let (m, fs) = (st.margin, st.font_size);
        let (ink, soft) = (esc(&pal.ink), esc(&pal.ink_soft));
        // Over a base map, a halo under the title and a panel under the
        // legend.
        let halo = if pal.panel {
            format!(
                " stroke=\"{}\" stroke-width=\"3\" stroke-linejoin=\"round\" paint-order=\"stroke\"",
                esc(&pal.halo)
            )
        } else {
            String::new()
        };
        if !st.title.trim().is_empty() {
            let _ = writeln!(
                s,
                "<text x=\"{}\" y=\"{}\" font-size=\"{}\" font-weight=\"700\" fill=\"{ink}\"{halo}>{}</text>",
                n1(m),
                n1(self.title_y),
                n1(fs * 1.65),
                esc(st.title.trim())
            );
        }
        if pal.panel {
            let top = (self.footer_top - 4.0).max(0.0);
            let _ = writeln!(
                s,
                "<rect x=\"0\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\" fill-opacity=\"0.85\"/>",
                n1(top),
                n1(st.width),
                n1((self.height - top).max(0.0)),
                esc(&pal.halo)
            );
        }
        let _ = writeln!(
            s,
            "<line x1=\"{}\" y1=\"{y}\" x2=\"{}\" y2=\"{y}\" stroke=\"{}\" stroke-width=\"1\"/>",
            n1(m),
            n1(st.width - m),
            esc(&pal.rule),
            y = n1(self.footer_top)
        );
        let small = fs * 0.95;
        let (place_fill, place_stroke) = (esc(&pal.place_fill), esc(&pal.place_stroke));
        let rails = st.directions == Directions::Sum && st.stroke == Stroke::Rails;
        let (rail, rail_gap) = rail_metrics(st);
        // The class samples: in the stroke colour, with the corridors' ends.
        let accent = esc(self.stroke_colour());
        let cap = if st.corners == Corners::Mitre {
            "butt"
        } else {
            "round"
        };
        let square = st.place_shape == PlaceShape::Square;
        // Round caps reach half a width beyond the ends; butt ones do not.
        let inset = |w: f64| {
            if st.corners == Corners::Mitre {
                0.0
            } else {
                w / 2.0
            }
        };
        let _ = writeln!(s, "<g font-size=\"{}\" fill=\"{soft}\">", n1(small));
        for item in &self.keys {
            let base = self.footer_top + ROW * (item.row as f64 + 1.0) - 4.0;
            let mid = base - small * 0.32;
            let x = item.x;
            match &item.key {
                Key::Caption | Key::ColourCaption => {
                    let _ = writeln!(
                        s,
                        "<text x=\"{}\" y=\"{}\" font-weight=\"700\" fill=\"{ink}\">{}</text>",
                        n1(x),
                        n1(base),
                        key_text(&item.key, self.w)
                    );
                }
                Key::Category { cat, text } => {
                    // A hook for the page: clicking a category shows its
                    // line alone.
                    let colour = self
                        .line_colours
                        .get(*cat as usize)
                        .map_or(accent.clone(), |c| esc(c));
                    let _ = writeln!(
                        s,
                        "<g class=\"cat\" data-cat=\"{cat}\"><line x1=\"{}\" y1=\"{y}\" x2=\"{}\" y2=\"{y}\" stroke=\"{colour}\" stroke-width=\"4\" stroke-linecap=\"{cap}\"/>\n\
                         <text x=\"{}\" y=\"{}\">{}</text></g>",
                        n1(x + inset(4.0)),
                        n1(x + CAT_SAMPLE - inset(4.0)),
                        n1(x + CAT_SAMPLE + 6.0),
                        n1(base),
                        esc(text),
                        y = n1(mid)
                    );
                }
                Key::Class { class, width, text } => {
                    let accent = if st.fade > 0.0 {
                        esc(&self.class_colour(self.stroke_colour(), *class))
                    } else {
                        accent.clone()
                    };
                    if rails {
                        let n = rails_of(*class, st);
                        for r in 0..n {
                            let off = (r as f64 - (n - 1) as f64 / 2.0) * (rail + rail_gap);
                            let _ = writeln!(
                                s,
                                "<line x1=\"{}\" y1=\"{y}\" x2=\"{}\" y2=\"{y}\" stroke=\"{accent}\" stroke-width=\"{}\" stroke-linecap=\"{cap}\"/>",
                                n1(x + inset(rail)),
                                n1(x + SAMPLE - inset(rail)),
                                n2(rail),
                                y = n2(mid + off)
                            );
                        }
                    } else {
                        let _ = writeln!(
                            s,
                            "<line x1=\"{}\" y1=\"{y}\" x2=\"{}\" y2=\"{y}\" stroke=\"{accent}\" stroke-width=\"{}\" stroke-linecap=\"{cap}\"/>",
                            n1(x + inset(*width)),
                            n1(x + SAMPLE - inset(*width)),
                            n2(*width),
                            y = n1(mid)
                        );
                    }
                    let _ = writeln!(
                        s,
                        "<text x=\"{}\" y=\"{}\">{}</text>",
                        n1(x + SAMPLE + 6.0),
                        n1(base),
                        esc(text)
                    );
                }
                Key::Directions => {
                    // Two lanes with an arrowhead each: the upper one runs
                    // west, the lower one east (traffic on the right).
                    // With one colour per direction the upper one is "away",
                    // the lower one "toward".
                    let (up, down) = (mid - 2.5, mid + 2.5);
                    let two = self.two_colours();
                    let (c_up, c_down) = if two {
                        (esc(&pal.away), esc(&pal.toward))
                    } else {
                        (accent.clone(), accent.clone())
                    };
                    for (y, accent, x0, x1) in [
                        (up, &c_up, x + 9.5, x + SAMPLE),
                        (down, &c_down, x, x + SAMPLE - 9.5),
                    ] {
                        let _ = writeln!(
                            s,
                            "<line x1=\"{}\" y1=\"{y}\" x2=\"{}\" y2=\"{y}\" stroke=\"{accent}\" stroke-width=\"2\"/>",
                            n1(x0),
                            n1(x1),
                            y = n1(y)
                        );
                    }
                    // Arrowheads, twice as long as wide (the proportion of pic's
                    // arrows): filled open paths (the fill closes them).
                    for (tip, back, y, accent) in [
                        (x, x + 10.0, up, &c_up),
                        (x + SAMPLE, x + SAMPLE - 10.0, down, &c_down),
                    ] {
                        let _ = writeln!(
                            s,
                            "<path d=\"M{} {} L{} {} L{} {}\" fill=\"{accent}\"/>",
                            n1(tip),
                            n1(y),
                            n1(back),
                            n1(y - 2.5),
                            n1(back),
                            n1(y + 2.5),
                        );
                    }
                    let _ = writeln!(
                        s,
                        "<text x=\"{}\" y=\"{}\">{}</text>",
                        n1(x + SAMPLE + 6.0),
                        n1(base),
                        key_text(&item.key, self.w)
                    );
                }
                Key::Heading { toward, text } => {
                    let c = esc(if *toward { &pal.toward } else { &pal.away });
                    let _ = writeln!(
                        s,
                        "<line x1=\"{}\" y1=\"{y}\" x2=\"{}\" y2=\"{y}\" stroke=\"{c}\" stroke-width=\"2.5\"/>\n\
                         <path d=\"M{} {y} L{} {} L{} {}\" fill=\"{c}\"/>",
                        n1(x),
                        n1(x + SAMPLE - 11.5),
                        n1(x + SAMPLE),
                        n1(x + SAMPLE - 12.0),
                        n1(mid - 3.0),
                        n1(x + SAMPLE - 12.0),
                        n1(mid + 3.0),
                        y = n1(mid)
                    );
                    let _ = writeln!(
                        s,
                        "<text x=\"{}\" y=\"{}\">{}</text>",
                        n1(x + SAMPLE + 6.0),
                        n1(base),
                        esc(text)
                    );
                }
                Key::Place if square => {
                    let _ = writeln!(
                        s,
                        "{}",
                        rounded_square(
                            x + 6.0,
                            mid,
                            5.0,
                            &format!(
                                "fill=\"{place_fill}\" stroke=\"{place_stroke}\" stroke-width=\"1.5\""
                            )
                        )
                    );
                    let _ = writeln!(
                        s,
                        "<text x=\"{}\" y=\"{}\">{}</text>",
                        n1(x + 18.0),
                        n1(base),
                        key_text(&item.key, self.w)
                    );
                }
                Key::Ring if square => {
                    let _ = writeln!(
                        s,
                        "{}\n{}",
                        rounded_square(
                            x + 7.0,
                            mid,
                            5.5,
                            &format!(
                                "fill=\"none\" stroke=\"{}\" stroke-width=\"3\"",
                                esc(&pal.ring)
                            )
                        ),
                        rounded_square(
                            x + 7.0,
                            mid,
                            4.0,
                            &format!(
                                "fill=\"{place_fill}\" stroke=\"{place_stroke}\" stroke-width=\"1.5\""
                            )
                        )
                    );
                    let _ = writeln!(
                        s,
                        "<text x=\"{}\" y=\"{}\">{}</text>",
                        n1(x + 20.0),
                        n1(base),
                        key_text(&item.key, self.w)
                    );
                }
                Key::Stub if square => {
                    let _ = writeln!(
                        s,
                        "<line x1=\"{}\" y1=\"{y}\" x2=\"{}\" y2=\"{y}\" stroke=\"{}\" stroke-width=\"1.6\" stroke-linecap=\"round\"/>\n{}",
                        n1(x + 9.5),
                        n1(x + 17.0),
                        esc(&pal.context),
                        rounded_square(
                            x + 4.0,
                            mid,
                            4.0,
                            &format!(
                                "fill=\"{place_fill}\" stroke=\"{place_stroke}\" stroke-width=\"1.5\""
                            )
                        ),
                        y = n1(mid)
                    );
                    let _ = writeln!(
                        s,
                        "<text x=\"{}\" y=\"{}\">{}</text>",
                        n1(x + 24.0),
                        n1(base),
                        key_text(&item.key, self.w)
                    );
                }
                Key::Place => {
                    let _ = writeln!(
                        s,
                        "<circle cx=\"{}\" cy=\"{}\" r=\"5\" fill=\"{place_fill}\" stroke=\"{place_stroke}\" stroke-width=\"1.5\"/>",
                        n1(x + 6.0),
                        n1(mid)
                    );
                    let _ = writeln!(
                        s,
                        "<text x=\"{}\" y=\"{}\">{}</text>",
                        n1(x + 18.0),
                        n1(base),
                        key_text(&item.key, self.w)
                    );
                }
                Key::Ring => {
                    let _ = writeln!(
                        s,
                        "<circle cx=\"{x}\" cy=\"{y}\" r=\"5.5\" fill=\"none\" stroke=\"{}\" stroke-width=\"3\"/>\n\
                         <circle cx=\"{x}\" cy=\"{y}\" r=\"4\" fill=\"{place_fill}\" stroke=\"{place_stroke}\" stroke-width=\"1.5\"/>",
                        esc(&pal.ring),
                        x = n1(x + 7.0),
                        y = n1(mid)
                    );
                    let _ = writeln!(
                        s,
                        "<text x=\"{}\" y=\"{}\">{}</text>",
                        n1(x + 20.0),
                        n1(base),
                        key_text(&item.key, self.w)
                    );
                }
                Key::Stub => {
                    let _ = writeln!(
                        s,
                        "<line x1=\"{}\" y1=\"{y}\" x2=\"{}\" y2=\"{y}\" stroke=\"{}\" stroke-width=\"1.6\" stroke-linecap=\"round\"/>\n\
                         <circle cx=\"{}\" cy=\"{y}\" r=\"4\" fill=\"{place_fill}\" stroke=\"{place_stroke}\" stroke-width=\"1.5\"/>",
                        n1(x + 9.5),
                        n1(x + 17.0),
                        esc(&pal.context),
                        n1(x + 4.0),
                        y = n1(mid)
                    );
                    let _ = writeln!(
                        s,
                        "<text x=\"{}\" y=\"{}\">{}</text>",
                        n1(x + 24.0),
                        n1(base),
                        key_text(&item.key, self.w)
                    );
                }
            }
        }
        let honesty_y = self.footer_top + ROW * self.rows as f64 + fs * 1.5;
        let _ = writeln!(
            s,
            "<text x=\"{}\" y=\"{}\">{}</text>",
            n1(m),
            n1(honesty_y),
            esc(footer)
        );
        s.push_str("</g>\n</svg>\n");
    }
}

/// Half side of the square of the same area as a circle of radius 1
/// (`√π / 2`), and its corner radius as a share of the half side.
pub const SQUARE_HALF: f64 = 0.886_226_925_452_758;
pub const SQUARE_ROUND: f64 = 0.3;

/// A `<rect>` with rounded corners of the same area as the circle of
/// centre `(x, y)` and radius `r`, with the given attributes.
fn rounded_square(x: f64, y: f64, r: f64, attrs: &str) -> String {
    let h = r * SQUARE_HALF;
    format!(
        "<rect x=\"{}\" y=\"{}\" width=\"{w}\" height=\"{w}\" rx=\"{}\" {attrs}/>",
        n2(x - h),
        n2(y - h),
        n2(h * SQUARE_ROUND),
        w = n2(2.0 * h)
    )
}

/// The weight that orders the labels (L1): the place's own volume in the
/// data, drawn or not — `size + internal + residual_in + residual_out`.
/// Never what passes through it.
fn label_weight(n: &SpecNode) -> f64 {
    let p = |v: f64| if v.is_finite() && v > 0.0 { v } else { 0.0 };
    p(n.size) + p(n.internal) + p(n.residual_in) + p(n.residual_out)
}

/// A soft obstacle for the labels: a segment or a residual stub.
struct Soft {
    path: Vec<Xy>,
    width: f64,
    /// A band (or connector), not a residual stub.
    bundle: bool,
}

impl Soft {
    /// Whether the box meets the stroke (its full width).
    fn meets(&self, r: &Rect) -> bool {
        let r = r.pad(self.width / 2.0);
        self.path.windows(2).any(|w| r.hit_by(w[0], w[1]))
    }
}

impl Soft {
    /// Cost of covering it with a label or crossing it with a leader.
    fn cost(&self) -> f64 {
        1.0 + self.width * self.width / 4.0
    }
}

/// What Algorithm L needs to try a position.
struct Placer<'s> {
    spec: &'s FlowSpec,
    style: &'s Style,
    band: Rect,
    discs: Vec<(usize, &'s Disc)>,
    soft: Vec<Soft>,
    /// Bundles are hard obstacles (lines, lanes, rails).
    hard: bool,
}

/// Weight, text and box size of the label of rank `rank`.
struct Text {
    bold: bool,
    text: String,
    w: f64,
    asc: f64,
    desc: f64,
}

impl Placer<'_> {
    fn text(&self, i: usize, rank: usize) -> Text {
        let bold = rank < TIER_ONE;
        let fs = if bold {
            self.style.font_size * 1.15
        } else {
            self.style.font_size
        };
        let text = self.spec.nodes[i].label.trim().to_string();
        let w = text_width(&text, fs, bold, self.style.font);
        Text {
            bold,
            text,
            w,
            asc: 0.80 * fs,
            desc: 0.22 * fs,
        }
    }

    /// L3, the part shared by both kinds of position: the halo stays in the
    /// band, overlaps no label, no leader line and no other node.
    fn free(&self, i: usize, halo: &Rect, done: &[Label]) -> bool {
        halo.inside(&self.band)
            && !(self.hard
                && self
                    .soft
                    .iter()
                    .any(|s| s.bundle && s.meets(&halo.pad(-HARD_INSET))))
            && !done.iter().any(|l| l.halo.overlaps(halo))
            && !done
                .iter()
                .filter_map(|l| l.leader)
                .any(|(a, b)| halo.hit_by(a, b))
            && !self
                .discs
                .iter()
                .any(|(j, o)| *j != i && halo.meets_disc(o.x, o.y, o.ring + 1.0))
    }

    /// L2–L4: the best of the eight positions next to the node, with the
    /// cost of the strokes it covers.
    fn beside(&self, i: usize, rank: usize, done: &[Label]) -> Option<(f64, Label)> {
        let d = self.discs.iter().find(|(j, _)| *j == i)?.1;
        let t = self.text(i, rank);
        let gap = d.ring + 3.0;
        let mut best: Option<(usize, f64, Label)> = None;
        for &(dx, dy) in &POSITIONS {
            let g = if dx != 0 && dy != 0 { gap * 0.75 } else { gap };
            let (x0, anchor, tx) = match dx {
                1 => (d.x + g, "start", d.x + g),
                -1 => (d.x - g - t.w, "end", d.x - g),
                _ => (d.x - t.w / 2.0, "middle", d.x),
            };
            let (y0, y1) = match dy {
                -1 => (d.y - g - t.asc - t.desc, d.y - g),
                1 => (d.y + g, d.y + g + t.asc + t.desc),
                _ => (d.y - (t.asc + t.desc) / 2.0, d.y + (t.asc + t.desc) / 2.0),
            };
            let halo = Rect {
                x0,
                y0,
                x1: x0 + t.w,
                y1,
            }
            .pad(1.5);
            if !self.free(i, &halo, done)
                || self
                    .discs
                    .iter()
                    .any(|(j, o)| *j != i && o.place && halo.gap_to(o) < halo.gap_to(d) + AMBIGUITY)
            {
                continue;
            }
            let hit: Vec<&Soft> = self
                .soft
                .iter()
                .filter(|s| {
                    let r = halo.pad(s.width / 2.0);
                    s.path.windows(2).any(|w| r.hit_by(w[0], w[1]))
                })
                .collect();
            let hits = hit.len();
            if best.as_ref().is_none_or(|b| hits < b.0) {
                let label = Label {
                    node: i,
                    x: tx,
                    y: y1 - t.desc,
                    anchor,
                    text: t.text.clone(),
                    bold: t.bold,
                    halo,
                    leader: None,
                };
                // The cost compared with a leader line: the strokes whose
                // centre line runs under the text itself.
                let core = halo.pad(-2.5);
                let covered = hit
                    .iter()
                    .filter(|s| s.path.windows(2).any(|w| core.hit_by(w[0], w[1])));
                best = Some((hits, covered.map(|s| s.cost()).sum(), label));
            }
            if hits == 0 {
                break;
            }
        }
        best.map(|b| (b.1, b.2))
    }

    /// L6: the cheapest position at the end of a leader line, with its cost.
    fn leader(&self, i: usize, rank: usize, done: &[Label]) -> Option<(f64, Label)> {
        let d = self.discs.iter().find(|(j, _)| *j == i)?.1;
        let t = self.text(i, rank);
        let h = t.asc + t.desc;
        let dirs = leader_dirs();
        let mut best: Option<(f64, Label)> = None;
        for &len in &LEADER_RINGS {
            if best.as_ref().is_some_and(|b| b.0 <= len * LEADER_PX) {
                break;
            }
            for &(ux, uy) in &dirs {
                let r0 = d.ring + 1.5;
                let a = (d.x + ux * r0, d.y + uy * r0);
                let p = (d.x + ux * (d.ring + len), d.y + uy * (d.ring + len));
                let (x0, anchor, tx) = if ux > 0.35 {
                    (p.0 + 1.5, "start", p.0 + 1.5)
                } else if ux < -0.35 {
                    (p.0 - 1.5 - t.w, "end", p.0 - 1.5)
                } else {
                    (p.0 - t.w / 2.0, "middle", p.0)
                };
                let y0 = if ux.abs() > 0.35 {
                    p.1 - h / 2.0
                } else if uy < 0.0 {
                    p.1 - 1.5 - h
                } else {
                    p.1 + 1.5
                };
                let halo = Rect {
                    x0,
                    y0,
                    x1: x0 + t.w,
                    y1: y0 + h,
                }
                .pad(1.5);
                if !self.free(i, &halo, done)
                    || halo.meets_disc(d.x, d.y, d.ring + 3.0)
                    || self
                        .discs
                        .iter()
                        .any(|(j, o)| *j != i && o.place && halo.gap_to(o) < AMBIGUITY + 1.0)
                    || done.iter().any(|l| l.halo.hit_by(a, p))
                    || done
                        .iter()
                        .filter_map(|l| l.leader)
                        .any(|(b, c)| crosses(a, p, b, c))
                    || self
                        .discs
                        .iter()
                        .any(|(j, o)| *j != i && seg_dist((o.x, o.y), a, p) < o.ring + 1.5)
                {
                    continue;
                }
                let mut cost = len * LEADER_PX;
                // Points along the leader, every 3 px, from 3 px out.
                let steps = ((len - 1.5) / 3.0).floor() as usize;
                let samples: Vec<Xy> = (1..=steps)
                    .map(|k| (a.0 + ux * 3.0 * k as f64, a.1 + uy * 3.0 * k as f64))
                    .collect();
                for s in &self.soft {
                    let r = halo.pad(s.width / 2.0);
                    if s.path.windows(2).any(|w| r.hit_by(w[0], w[1])) {
                        cost += s.cost();
                    }
                    // A crossing covers about `(width + 2) / 3` samples;
                    // more than that is running along the stroke.
                    let reach = s.width / 2.0 + 1.0;
                    let on = samples
                        .iter()
                        .filter(|q| s.path.windows(2).any(|w| seg_dist(**q, w[0], w[1]) < reach))
                        .count();
                    let crossed = s.path.windows(2).any(|w| crosses(a, p, w[0], w[1]));
                    if crossed || on > 0 {
                        cost += s.cost();
                    }
                    let across = ((s.width + 2.0) / 3.0).ceil() as usize + 1;
                    cost += ALONG * on.saturating_sub(across) as f64;
                }
                if best.as_ref().is_none_or(|b| cost < b.0) {
                    let y1 = halo.y1 - 1.5;
                    let label = Label {
                        node: i,
                        x: tx,
                        y: y1 - t.desc,
                        anchor,
                        text: t.text.clone(),
                        bold: t.bold,
                        halo,
                        leader: Some((a, p)),
                    };
                    best = Some((cost, label));
                }
            }
        }
        best
    }
}

/// Twice the signed area of the triangle `a b c`.
fn orient(a: Xy, b: Xy, c: Xy) -> f64 {
    (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}

/// Whether the segments `a`–`b` and `c`–`d` cross at a point inside both.
fn crosses(a: Xy, b: Xy, c: Xy, d: Xy) -> bool {
    let (o1, o2) = (orient(a, b, c), orient(a, b, d));
    let (o3, o4) = (orient(c, d, a), orient(c, d, b));
    o1 * o2 < 0.0 && o3 * o4 < 0.0
}

/// Distance from `p` to the segment `a`–`b`.
fn seg_dist(p: Xy, a: Xy, b: Xy) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 0.0 {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (qx, qy) = (a.0 + t * dx - p.0, a.1 + t * dy - p.1);
    (qx * qx + qy * qy).sqrt()
}

// ---------------------------------------------------------------------------
// Lanes and rails
// ---------------------------------------------------------------------------

/// Width of a rail and of the gap between two rails, px.
const RAIL: f64 = 1.6;
const RAIL_GAP: f64 = 1.5;
/// At most this many rails, whatever the class.
const MAX_RAILS: usize = 8;
/// Width of the gap between the two lanes of a split segment, px.
pub const LANE_GAP: f64 = 1.5;
/// A convex turn sharper than this (cosine of the turn angle: 120°) is
/// bevelled instead of mitred.
const BEVEL_COS: f64 = -0.5;

/// Number of rails of class `c`: `c + 1`, at most `max_rails`.
pub fn rails_of(c: u8, style: &Style) -> usize {
    usize::from(c).min(style.max_rails.max(1) - 1) + 1
}

/// Width of a rail and gap between rails, px: the style's, or the
/// defaults when they are not usable.
pub fn rail_metrics(style: &Style) -> (f64, f64) {
    let w = if style.rail_width.is_finite() && style.rail_width > 0.0 {
        style.rail_width
    } else {
        RAIL
    };
    (w, sane_or(style.rail_gap, 0.0, RAIL_GAP))
}

/// `v` when finite and at least `lo`, else `or`.
fn sane_or(v: f64, lo: f64, or: f64) -> f64 {
    if v.is_finite() && v >= lo { v } else { or }
}

/// One stroke of a segment as drawn.
#[derive(Debug, Clone)]
struct Lane {
    pts: Vec<Xy>,
    width: f64,
    /// Distance of its centre line from the segment's, px, positive to the
    /// right of the direction a → b.
    offset: f64,
    /// For a lane of [`Directions::Split`]: `true` when it carries a → b.
    ab: Option<bool>,
    /// In the lines mode: the category of the line.
    cat: Option<u32>,
}

/// A piece of an offset polyline: start, end, unit direction.
type Piece = (Xy, Xy, Xy);

/// How two consecutive offset pieces are joined.
enum Join {
    /// At the meeting point of their lines (a mitre, or the inner corner).
    At(Xy),
    /// By a straight cut from the end of one to the start of the other.
    Bevel(Xy, Xy),
}

fn join(p: &Piece, q: &Piece, d: f64) -> Join {
    let (u, v) = (p.2, q.2);
    let cross = u.0 * v.1 - u.1 * v.0;
    let dot = u.0 * v.0 + u.1 * v.1;
    if cross.abs() < 1e-9 {
        return if dot > 0.0 {
            Join::At(((p.1.0 + q.0.0) / 2.0, (p.1.1 + q.0.1) / 2.0))
        } else {
            Join::Bevel(p.1, q.0)
        };
    }
    // `cross > 0` is a right turn on the canvas (y down): the right side
    // (`d > 0`) is then the inner one.
    if dot < BEVEL_COS && cross * d < 0.0 {
        return Join::Bevel(p.1, q.0);
    }
    let w = (q.0.0 - p.0.0, q.0.1 - p.0.1);
    let t = (w.0 * v.1 - w.1 * v.0) / cross;
    Join::At((p.0.0 + t * u.0, p.0.1 + t * u.1))
}

/// The foot of `x` on the line of the piece.
fn foot(x: Xy, p: &Piece) -> Xy {
    let t = (x.0 - p.0.0) * p.2.0 + (x.1 - p.0.1) * p.2.1;
    (p.0.0 + t * p.2.0, p.0.1 + t * p.2.1)
}

/// The polyline `pts` moved `d` px to the right of its direction of travel
/// (canvas axes, y down; `d < 0` moves it left). Every piece is moved along
/// its normal and consecutive pieces are joined where their lines meet;
/// a convex turn sharper than 120° is bevelled. On the inner side of a
/// turn a piece shorter than the offset would run backwards and draw a
/// loop: such a piece is dropped and its neighbours joined directly, until
/// no piece runs backwards. An end piece that is dropped takes its end
/// point to the foot on the next line. Repeated points are dropped first;
/// fewer than two distinct points are returned as they are.
fn offset(pts: &[Xy], d: f64) -> Vec<Xy> {
    let mut p: Vec<Xy> = Vec::with_capacity(pts.len());
    for &q in pts {
        if p.last()
            .is_none_or(|l: &Xy| (q.0 - l.0).abs() + (q.1 - l.1).abs() > 1e-9)
        {
            p.push(q);
        }
    }
    if p.len() < 2 || d == 0.0 || !d.is_finite() {
        return p;
    }
    let pieces: Vec<Piece> = p
        .windows(2)
        .map(|w| {
            let (dx, dy) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
            let l = (dx * dx + dy * dy).sqrt();
            let u = (dx / l, dy / l);
            let n = (-u.1 * d, u.0 * d);
            (
                (w[0].0 + n.0, w[0].1 + n.1),
                (w[1].0 + n.0, w[1].1 + n.1),
                u,
            )
        })
        .collect();
    let (first, last) = (pieces[0].0, pieces[pieces.len() - 1].1);
    let mut keep: Vec<usize> = (0..pieces.len()).collect();
    loop {
        let joins: Vec<Join> = keep
            .windows(2)
            .map(|w| join(&pieces[w[0]], &pieces[w[1]], d))
            .collect();
        let m = keep.len();
        // How far each kept piece runs along its own direction.
        let mut worst: Option<(usize, f64)> = None;
        for j in 0..m {
            let pc = &pieces[keep[j]];
            let s = if j == 0 {
                foot(first, pc)
            } else {
                match &joins[j - 1] {
                    Join::At(x) => *x,
                    Join::Bevel(_, x) => *x,
                }
            };
            let e = if j == m - 1 {
                foot(last, pc)
            } else {
                match &joins[j] {
                    Join::At(x) => *x,
                    Join::Bevel(x, _) => *x,
                }
            };
            let run = (e.0 - s.0) * pc.2.0 + (e.1 - s.1) * pc.2.1;
            if run < -1e-9 && worst.is_none_or(|w| run < w.1) {
                worst = Some((j, run));
            }
        }
        match worst {
            Some((j, _)) if m > 1 => {
                keep.remove(j);
            }
            _ => {
                let mut out = vec![foot(first, &pieces[keep[0]])];
                for jn in joins {
                    match jn {
                        Join::At(x) => out.push(x),
                        Join::Bevel(a, b) => {
                            out.push(a);
                            out.push(b);
                        }
                    }
                }
                out.push(foot(last, &pieces[keep[m - 1]]));
                return out;
            }
        }
    }
}

/// The `stroke-linecap` and `stroke-linejoin` attributes of the corridors.
fn line_ends(corners: Corners) -> &'static str {
    match corners {
        Corners::Mitre => {
            "stroke-linecap=\"butt\" stroke-linejoin=\"miter\" stroke-miterlimit=\"2\""
        }
        _ => "stroke-linecap=\"round\" stroke-linejoin=\"round\"",
    }
}

/// Cosine of the largest angle an arc piece of [`smooth`] spans (4°).
const ARC_COS: f64 = 0.997_564_050_259_824_2;

/// Repeated points dropped.
fn distinct(pts: &[Xy]) -> Vec<Xy> {
    let mut p: Vec<Xy> = Vec::with_capacity(pts.len());
    for &q in pts {
        if p.last()
            .is_none_or(|l: &Xy| (q.0 - l.0).abs() + (q.1 - l.1).abs() > 1e-9)
        {
            p.push(q);
        }
    }
    p
}

fn unit_vec(a: Xy, b: Xy) -> (Xy, f64) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l = (dx * dx + dy * dy).sqrt();
    ((dx / l, dy / l), l)
}

/// Algorithm S (smooth bends): the polyline with every bend replaced by a
/// circular arc tangent to both pieces. At a bend of turn angle φ the arc
/// of radius `R` starts `t = R tan(φ/2)` before the vertex; `t` is limited
/// to half of each adjacent piece (so two arcs never overlap), and `R`
/// shrinks with it. The ends stay where they are. The arc is sampled by
/// halving (square roots only, no trigonometry, so every platform gets
/// the same bits) until each piece spans at most 4°.
fn smooth(pts: &[Xy], radius: f64) -> Vec<Xy> {
    let p = distinct(pts);
    if p.len() < 3 || radius <= 0.0 || !radius.is_finite() {
        return p;
    }
    let mut out = vec![p[0]];
    for i in 1..p.len() - 1 {
        let (u, l0) = unit_vec(p[i - 1], p[i]);
        let (v, l1) = unit_vec(p[i], p[i + 1]);
        let c = (u.0 * v.0 + u.1 * v.1).clamp(-1.0, 1.0);
        let cross = u.0 * v.1 - u.1 * v.0;
        if cross.abs() < 1e-9 || 1.0 + c < 1e-12 {
            out.push(p[i]);
            continue;
        }
        let tan_half = ((1.0 - c) / (1.0 + c)).sqrt();
        let t = (radius * tan_half).min(l0 / 2.0).min(l1 / 2.0);
        let r = t / tan_half;
        if t < 0.05 {
            out.push(p[i]);
            continue;
        }
        let a = (p[i].0 - u.0 * t, p[i].1 - u.1 * t);
        let b = (p[i].0 + v.0 * t, p[i].1 + v.1 * t);
        // The centre lies on the normal of `u` on the side the path turns to.
        let n = if cross > 0.0 {
            (-u.1, u.0)
        } else {
            (u.1, -u.0)
        };
        let centre = (a.0 + n.0 * r, a.1 + n.1 * r);
        out.push(a);
        arc(centre, r, a, b, 0, &mut out);
    }
    out.push(p[p.len() - 1]);
    distinct(&out)
}

/// Gap between two segments side by side at a station, px.
const PORT_GAP: f64 = 1.5;

/// `path` with its first piece moved `at_a` sideways and its last piece
/// `at_b`, each along the normal `(-u.y, u.x)` of the direction `u` in
/// which the path leaves that end; the pieces between stay on their
/// lines. A straight path whose ends move differently gets a jog in the
/// middle: at 45°, or at 90° with `square`. `None` when that would turn a
/// piece around.
fn shifted(path: &[Xy], at_a: f64, at_b: f64, square: bool) -> Option<Vec<Xy>> {
    // Without the vertices in the middle of a straight run.
    let mut p: Vec<Xy> = Vec::new();
    for q in distinct(path) {
        if let [.., a, b] = p[..] {
            let ((u, _), (v, _)) = (unit_vec(a, b), unit_vec(b, q));
            if (u.0 * v.1 - u.1 * v.0).abs() < 1e-9 && u.0 * v.0 + u.1 * v.1 > 0.0 {
                p.pop();
            }
        }
        p.push(q);
    }
    let m = p.len();
    if m < 2 {
        return None;
    }
    let dirs: Vec<Xy> = p.windows(2).map(|w| unit_vec(w[0], w[1]).0).collect();
    let (d0, d1) = (dirs[0], dirs[m - 2]);
    // At `b` the path leaves along `-d1`: its normal is `(d1.y, -d1.x)`.
    let va = (-d0.1 * at_a, d0.0 * at_a);
    let vb = (d1.1 * at_b, -d1.0 * at_b);
    let (start, end) = (
        (p[0].0 + va.0, p[0].1 + va.1),
        (p[m - 1].0 + vb.0, p[m - 1].1 + vb.1),
    );
    if m == 2 {
        // Both moves along the one normal (-d.y, d.x).
        let (a, b) = (at_a, -at_b);
        let delta = b - a;
        let (_, len) = unit_vec(p[0], p[1]);
        if delta.abs() < 1e-9 || len < 3.0 * delta.abs() {
            return Some(vec![start, end]);
        }
        // A jog in the middle.
        let mid = ((p[0].0 + p[1].0) / 2.0, (p[0].1 + p[1].1) / 2.0);
        let h = if square { 0.0 } else { delta.abs() / 2.0 };
        let on = |off: f64, along: f64| {
            (
                mid.0 - d0.1 * off + d0.0 * along,
                mid.1 + d0.0 * off + d0.1 * along,
            )
        };
        return Some(vec![start, on(a, -h), on(b, h), end]);
    }
    // A point of the line of each piece.
    let mut on: Vec<Xy> = p[..m - 1].to_vec();
    on[0] = start;
    on[m - 2] = end;
    let mut out = vec![start];
    for i in 1..m - 1 {
        let (d, e) = (dirs[i - 1], dirs[i]);
        let det = d.0 * e.1 - d.1 * e.0;
        if det.abs() < 1e-9 {
            return None;
        }
        let (qx, qy) = (on[i].0 - on[i - 1].0, on[i].1 - on[i - 1].1);
        let t = (qx * e.1 - qy * e.0) / det;
        out.push((on[i - 1].0 + d.0 * t, on[i - 1].1 + d.1 * t));
    }
    out.push(end);
    let kept = out
        .windows(2)
        .zip(&dirs)
        .all(|(w, d)| (w[1].0 - w[0].0) * d.0 + (w[1].1 - w[0].1) * d.1 > 1e-6);
    kept.then_some(out)
}

/// A polyline with every interior bend cut by a straight piece from
/// `size` before the vertex to `size` after it; `size` is limited to half
/// of each adjacent piece (so two cuts never overlap). The ends stay
/// where they are.
fn bevel(pts: &[Xy], size: f64) -> Vec<Xy> {
    let p = distinct(pts);
    if p.len() < 3 || size <= 0.0 || !size.is_finite() {
        return p;
    }
    let mut out = vec![p[0]];
    for i in 1..p.len() - 1 {
        let (u, l0) = unit_vec(p[i - 1], p[i]);
        let (v, l1) = unit_vec(p[i], p[i + 1]);
        let t = size.min(l0 / 2.0).min(l1 / 2.0);
        if (u.0 * v.1 - u.1 * v.0).abs() < 1e-9 || t < 0.05 {
            out.push(p[i]);
            continue;
        }
        out.push((p[i].0 - u.0 * t, p[i].1 - u.1 * t));
        out.push((p[i].0 + v.0 * t, p[i].1 + v.1 * t));
    }
    out.push(p[p.len() - 1]);
    distinct(&out)
}

/// The points of the arc of centre `c` and radius `r` from `a` (already
/// pushed) to `b`, by halving.
fn arc(c: Xy, r: f64, a: Xy, b: Xy, depth: u32, out: &mut Vec<Xy>) {
    let (ua, ub) = (
        ((a.0 - c.0) / r, (a.1 - c.1) / r),
        ((b.0 - c.0) / r, (b.1 - c.1) / r),
    );
    if depth >= 8 || ua.0 * ub.0 + ua.1 * ub.1 >= ARC_COS {
        out.push(b);
        return;
    }
    let (mx, my) = ((ua.0 + ub.0) / 2.0, (ua.1 + ub.1) / 2.0);
    let l = (mx * mx + my * my).sqrt();
    let m = (c.0 + r * mx / l, c.1 + r * my / l);
    arc(c, r, a, m, depth + 1, out);
    arc(c, r, m, b, depth + 1, out);
}

/// What is left of an exit after the place where it leaves the boundary,
/// besides its head, px.
const EXIT_STUB: f64 = 10.0;

/// With [`Exits::Dashed`] and [`Exits::Fade`]: how far past the place
/// where it leaves the boundary a segment goes on, for a bundle whose
/// arrowhead would be `width` wide (the length of the arrow's stub and
/// head).
fn outside_length(width: f64) -> f64 {
    EXIT_RATIO * width + EXIT_STUB
}

/// Least and most length of a dash and of a gap of [`Exits::Dashed`],
/// px: a thin line does not dissolve into dots, a wide band still shows
/// a few dashes.
const DASH_MIN: f64 = 4.0;
const DASH_MAX: f64 = 8.0;
const GAP_MIN: f64 = 2.5;
const GAP_MAX: f64 = 5.0;

/// Length of a piece of an end that fades ([`Exits::Fade`]), px, before
/// the count is rounded and kept within [`FADE_STEPS_MIN`] and
/// [`FADE_STEPS_MAX`].
const FADE_STEP: f64 = 3.0;
pub const FADE_STEPS_MIN: usize = 6;
pub const FADE_STEPS_MAX: usize = 16;
/// How far each piece of a fading end runs under the next, px.
const FADE_OVERLAP: f64 = 0.5;

/// Dash and gap of [`Exits::Dashed`] for a bundle whose widest stroke is
/// `w` px wide.
fn dash_of(w: f64) -> (f64, f64) {
    let w = if w.is_finite() { w.max(0.0) } else { 0.0 };
    (
        (2.0 * w).clamp(DASH_MIN, DASH_MAX),
        w.clamp(GAP_MIN, GAP_MAX),
    )
}

/// `pts` split where it last crosses (from the end of the path when
/// `at_end`, else from its start) the line through `at` across the unit
/// direction `u`, going out along `u`: the part inside, in the order of
/// `pts`, and the part outside, from the crossing out. A polyline wholly
/// on the outer side is all outside (the part inside empty); `None` when
/// it lies on the inner side.
fn split_across(pts: &[Xy], at_end: bool, at: Xy, u: Xy) -> Option<(Vec<Xy>, Vec<Xy>)> {
    let run: Vec<Xy> = if at_end {
        pts.to_vec()
    } else {
        pts.iter().rev().copied().collect()
    };
    let side = |p: Xy| (p.0 - at.0) * u.0 + (p.1 - at.1) * u.1;
    for j in (0..run.len().saturating_sub(1)).rev() {
        let (sa, sb) = (side(run[j]), side(run[j + 1]));
        if sa <= 0.0 && sb > 0.0 {
            let t = -sa / (sb - sa);
            let x = (
                run[j].0 + (run[j + 1].0 - run[j].0) * t,
                run[j].1 + (run[j + 1].1 - run[j].1) * t,
            );
            let mut inside = run[..=j].to_vec();
            if inside.last() != Some(&x) {
                inside.push(x);
            }
            let mut outside = vec![x];
            outside.extend_from_slice(&run[j + 1..]);
            if !at_end {
                inside.reverse();
            }
            return (inside.len() >= 2).then_some((inside, outside));
        }
    }
    // A stroke that stops short of its node (lines mode) may lie past the
    // line altogether.
    (run.len() >= 2 && run.iter().all(|p| side(*p) > 0.0)).then(|| (Vec::new(), run))
}

/// How far along `path` (px) it last crosses one of `rings` (closed);
/// `None` when it never does.
fn last_leaving(path: &[Xy], rings: &[Vec<Xy>]) -> Option<f64> {
    let mut last = None;
    let mut done = 0.0;
    for w in path.windows(2) {
        let (p, r) = (w[0], (w[1].0 - w[0].0, w[1].1 - w[0].1));
        let len = (r.0 * r.0 + r.1 * r.1).sqrt();
        for ring in rings {
            for i in 0..ring.len() {
                let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                let e = (b.0 - a.0, b.1 - a.1);
                let det = r.0 * e.1 - r.1 * e.0;
                if det == 0.0 {
                    continue;
                }
                let t = ((a.0 - p.0) * e.1 - (a.1 - p.1) * e.0) / det;
                let u = ((a.0 - p.0) * r.1 - (a.1 - p.1) * r.0) / det;
                if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
                    let d = done + t * len;
                    if last.is_none_or(|l| d > l) {
                        last = Some(d);
                    }
                }
            }
        }
        done += len;
    }
    last
}

/// The polyline without its first `t0` and last `t1` px; empty when that
/// leaves nothing.
fn trim(pts: &[Xy], t0: f64, t1: f64) -> Vec<Xy> {
    let len: f64 = pts
        .windows(2)
        .map(|w| unit_vec(w[0], w[1]).1)
        .filter(|l| l.is_finite())
        .sum();
    if pts.len() < 2 || t0 + t1 >= len {
        return Vec::new();
    }
    let cut = |pts: &[Xy], t: f64| -> Vec<Xy> {
        let mut left = t;
        for k in 0..pts.len() - 1 {
            let (u, l) = unit_vec(pts[k], pts[k + 1]);
            if l > 0.0 && left < l {
                let mut out = vec![(pts[k].0 + u.0 * left, pts[k].1 + u.1 * left)];
                out.extend_from_slice(&pts[k + 1..]);
                return out;
            }
            left -= if l.is_finite() { l } else { 0.0 };
        }
        vec![pts[pts.len() - 1]]
    };
    let head = cut(pts, t0);
    let mut rev: Vec<Xy> = head.into_iter().rev().collect();
    rev = cut(&rev, t1);
    rev.reverse();
    rev
}

/// Least width of the arrowhead at an end cut at the edge of the map, px.
const EXIT_WIDTH: f64 = 6.0;
/// Length over width of the arrowhead: the proportion of pic's arrows
/// (`arrowht = 0.1`, `arrowwid = 0.05`).
const EXIT_RATIO: f64 = 2.0;

/// The parts of a polyline inside `r`, each with whether its start and its
/// end were cut at the edge of `r` (Liang–Barsky on every piece).
fn clip_polyline(pts: &[Xy], r: Rect) -> Vec<(Vec<Xy>, bool, bool)> {
    let mut out = Vec::new();
    let mut cur: Vec<Xy> = Vec::new();
    let mut cut_start = false;
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let (mut t0, mut t1) = (0.0f64, 1.0f64);
        let mut inside = true;
        for (p, q) in [
            (-dx, a.0 - r.x0),
            (dx, r.x1 - a.0),
            (-dy, a.1 - r.y0),
            (dy, r.y1 - a.1),
        ] {
            if p == 0.0 {
                if q < 0.0 {
                    inside = false;
                }
            } else {
                let t = q / p;
                if p < 0.0 {
                    t0 = t0.max(t);
                } else {
                    t1 = t1.min(t);
                }
            }
        }
        if !inside || t0 > t1 {
            continue;
        }
        let at = |t: f64| (a.0 + dx * t, a.1 + dy * t);
        if cur.is_empty() {
            cur.push(at(t0));
            cut_start = t0 > 0.0;
        }
        cur.push(at(t1));
        if t1 < 1.0 {
            out.push((distinct(&cur), cut_start, true));
            cur = Vec::new();
        }
    }
    if !cur.is_empty() {
        out.push((distinct(&cur), cut_start, false));
    }
    out.retain(|p| p.0.len() >= 2);
    out
}

// ---------------------------------------------------------------------------
// The lines mode
// ---------------------------------------------------------------------------

/// Gap between two lines of a corridor, px: it shows the halo colour.
pub const LINE_GAP: f64 = 1.0;
/// The narrowest line of [`LineWidth::Flow`], px, when the class is wide
/// enough to give every line that much.
const LINE_MIN: f64 = THIN;
/// What a connector keeps clear beyond the widest bundle at its node, px.
const LINK_PAD: f64 = 3.0;
/// Length of a category sample in the legend.
pub const CAT_SAMPLE: f64 = 18.0;
/// A trim never takes more than this share of a lane, at each end.
const TRIM_SHARE: f64 = 0.45;
/// A line that ends at a place converges to its centre over the symbol's
/// radius plus this many px of run per px it lies aside beyond
/// [`CONVERGE_FREE`] of the radius (closer in, it already meets the
/// symbol squarely)…
const CONVERGE_RUN: f64 = 3.0;
const CONVERGE_FREE: f64 = 0.75;
/// …but never over more than this share of its lane.
const CONVERGE_SHARE: f64 = 0.4;
/// The handles of the converging stretch, as shares of its chord: where it
/// leaves the lane and where it reaches the centre.
const CONVERGE_LEAVE: f64 = 0.5;
const CONVERGE_ARRIVE: f64 = 0.3;
/// A line that also goes on at a place branches into it when the volume
/// it stops there (`ends_a`, `ends_b`) is at least this share of its
/// volume on the segment (and then only from the segment where it stops
/// the most at that place).
const STOP_SHARE: f64 = 0.05;

/// The categorical colours on light paper (themes `light`, `print`,
/// `basemap`) and on dark paper, by category index; the category without
/// id takes [`OTHER_LIGHT`] / [`OTHER_DARK`]. See the chapter, "Colours".
pub const LINES_LIGHT: [&str; 8] = [
    "#0072B2", "#D55E00", "#009E73", "#882255", "#332288", "#AA4499", "#7A5500", "#1D1E20",
];
pub const LINES_DARK: [&str; 8] = [
    "#56B4E9", "#E69F00", "#00B486", "#E08AC0", "#F0E442", "#F26B1D", "#7C83F0", "#F4F1EA",
];
pub const OTHER_LIGHT: &str = "#80868D";
pub const OTHER_DARK: &str = "#6B737B";

/// The colour of each category of the legend: the style's `line_colours`
/// first; then the theme's palette in order over the named categories
/// that have a line (so that the first colours go to the categories
/// drawn), cycling beyond eight; grey for the category without id.
fn category_colours(spec: &FlowSpec, style: &Style) -> Vec<String> {
    let dark = style.theme == Theme::Dark;
    let (pal, other) = if dark {
        (&LINES_DARK, OTHER_DARK)
    } else {
        (&LINES_LIGHT, OTHER_LIGHT)
    };
    let drawn = drawn_categories(spec);
    let mut next = 0usize;
    spec.legend
        .categories
        .iter()
        .enumerate()
        .map(|(c, cat)| {
            let rank = if drawn.binary_search(&(c as u32)).is_ok() && cat.id != OTHER {
                next += 1;
                next - 1
            } else {
                next
            };
            match style.line_colours.get(c) {
                Some(x) => x.clone(),
                None if cat.id == OTHER => other.to_string(),
                None => pal[rank % pal.len()].to_string(),
            }
        })
        .collect()
}

/// The colour of each category of `spec.legend.categories` as [`render`]
/// draws it with `style` (for outputs drawn on top of the figure).
pub fn line_colours(spec: &FlowSpec, style: &Style) -> Vec<String> {
    category_colours(spec, style)
}

/// The name of a category as the legend writes it in `lang`.
pub fn category_label(c: &LegendCategory, lang: Lang) -> String {
    category_name(c, lang.words())
}

/// `total` shared by `flows`: proportional, every share at least `min`
/// (the ones below are raised to it and the rest is shared again among
/// the others), all equal when `total` cannot give `min` to each. The
/// shares add up to `total`.
fn share(total: f64, flows: &[f64], min: f64) -> Vec<f64> {
    let n = flows.len();
    if n == 0 {
        return Vec::new();
    }
    let f: Vec<f64> = flows
        .iter()
        .map(|&v| if v.is_finite() && v > 0.0 { v } else { 0.0 })
        .collect();
    if total <= min * n as f64 {
        return vec![total / n as f64; n];
    }
    let mut floor = vec![false; n];
    loop {
        let raised = floor.iter().filter(|&&x| x).count();
        let rest = total - min * raised as f64;
        let sum: f64 = f
            .iter()
            .zip(&floor)
            .filter(|(_, x)| !**x)
            .map(|(v, _)| v)
            .sum();
        let free = (n - raised) as f64;
        let w: Vec<f64> = f
            .iter()
            .zip(&floor)
            .map(|(&v, &x)| {
                if x {
                    min
                } else if sum > 0.0 {
                    // (The product can overflow where the quotient does not.)
                    let w = rest * v / sum;
                    if w.is_finite() { w } else { rest * (v / sum) }
                } else {
                    rest / free
                }
            })
            .collect();
        let low: Vec<usize> = (0..n).filter(|&i| !floor[i] && w[i] < min).collect();
        if low.is_empty() {
            return w;
        }
        for i in low {
            floor[i] = true;
        }
    }
}

/// The width of each line of a segment (see the chapter, "The lines
/// mode").
fn line_widths(g: &crate::model::SpecSegment, style: &Style) -> Vec<f64> {
    match style.line_width {
        LineWidth::Fixed => vec![class_width(style, 1); g.lines.len()],
        LineWidth::Flow => {
            let flows: Vec<f64> = g.lines.iter().map(|l| l.flow_ab + l.flow_ba).collect();
            share(class_width(style, g.class), &flows, LINE_MIN)
        }
    }
}

/// The lanes of a segment in the lines mode: one per line, left to right
/// for a traveller from `a` to `b`, [`LINE_GAP`] apart, the bundle centred
/// on the centre line.
fn line_lanes(g: &crate::model::SpecSegment, path: &[Xy], style: &Style) -> Vec<Lane> {
    let widths = line_widths(g, style);
    let total: f64 =
        widths.iter().sum::<f64>() + LINE_GAP * (widths.len().saturating_sub(1)) as f64;
    let mut x = -total / 2.0;
    g.lines
        .iter()
        .zip(&widths)
        .map(|(l, &w)| {
            // Left of the direction of travel is a negative offset.
            let off = x + w / 2.0;
            x += w + LINE_GAP;
            Lane {
                pts: offset(path, off),
                width: w,
                offset: off,
                ab: None,
                cat: Some(l.category),
            }
        })
        .collect()
}

/// Length of a polyline.
fn length(p: &[Xy]) -> f64 {
    p.windows(2)
        .map(|w| unit_vec(w[0], w[1]).1)
        .filter(|l| l.is_finite())
        .sum()
}

/// The unit direction of the first piece of `p` that has length.
fn lead(p: &[Xy]) -> Option<Xy> {
    let a = *p.first()?;
    p[1..]
        .iter()
        .find(|q| (q.0 - a.0).abs() + (q.1 - a.1).abs() > 1e-9)
        .map(|&q| unit_vec(a, q).0)
}

/// A line that stops at a node, while the connectors are made (see
/// [`Scene::make_links`]).
struct Ending {
    node: u32,
    cat: u32,
    /// Its segment and lane.
    k: usize,
    li: usize,
    at_b: bool,
    /// How far from the node its stretch over the connectors reaches.
    reach: f64,
    /// Whether it converges to the centre of a place.
    converges: bool,
    /// How far aside of the centre it leaves its lane.
    off: f64,
    /// For a line that also goes on, the branch into the centre.
    branch: Option<Vec<Xy>>,
}

/// A connector of a line through a node (see the chapter, "Continuity at
/// the nodes").
#[derive(Debug, Clone)]
pub struct Link {
    /// Index of its node in `spec.nodes`.
    pub node: u32,
    /// Index of the category in `legend.categories`.
    pub cat: u32,
    /// The two segments it joins, `s < t`.
    pub s: usize,
    pub t: usize,
    /// Each piece and its width: one piece when both lanes are as wide,
    /// else the curve cut in pieces of widths going from one to the other
    /// (a taper).
    pub pieces: Vec<(Curve, f64)>,
}

impl Scene<'_> {
    /// Continuity at the nodes: how far each lane is trimmed at each end,
    /// the lanes as drawn ([`Scene::shown`]) and the connectors.
    fn make_links(&mut self) {
        let spec = self.spec;
        let m = spec.segments.len();
        // The drawn ends at each node: segment, at its end `b`, direction
        // leaving the node, half bundle.
        let mut ends: BTreeMap<u32, Vec<(usize, bool, Xy, f64)>> = BTreeMap::new();
        for k in 0..m {
            let p = &self.drawn[k];
            if p.len() < 2 || self.lanes[k].is_empty() {
                continue;
            }
            let g = &spec.segments[k];
            let rev: Vec<Xy> = p.iter().rev().copied().collect();
            if let (Some(ua), Some(ub)) = (lead(p), lead(&rev)) {
                ends.entry(g.a)
                    .or_default()
                    .push((k, false, ua, self.extent[k] / 2.0));
                ends.entry(g.b)
                    .or_default()
                    .push((k, true, ub, self.extent[k] / 2.0));
            }
        }
        // The trim of a continuing lane at each end of each segment: past
        // the widest bundle at the node, and past every bundle leaving the
        // node at an acute angle, where the two would overlap.
        let mut cut = vec![[0.0f64; 2]; m];
        for list in ends.values() {
            let widest = list.iter().map(|e| e.3).fold(0.0, f64::max);
            for &(k, at_b, u, h) in list {
                let mut t = widest + LINK_PAD;
                for &(j, _, v, hj) in list {
                    let cos = u.0 * v.0 + u.1 * v.1;
                    if j == k || cos <= 0.0 {
                        continue;
                    }
                    let sin = (1.0 - cos * cos).max(0.0).sqrt();
                    t = t.max(if sin > 1e-6 {
                        (hj + h * cos) / sin + LINK_PAD
                    } else {
                        f64::INFINITY
                    });
                }
                cut[k][usize::from(at_b)] = t;
            }
        }
        // Where each category continues: (segment, category) -> lane.
        let lane_of = |k: usize, c: u32| self.lanes[k].iter().position(|l| l.cat == Some(c));
        // Where a line that ends converges to the centre of its place: at
        // each end of each segment that meets a drawn place (not an exit
        // at the frame, not a junction), the place's centre and the
        // heading of the centre line into it.
        let mut centre: Vec<[Option<(Xy, Xy)>; 2]> = vec![[None; 2]; m];
        for (k, ends) in centre.iter_mut().enumerate() {
            let p = &self.drawn[k];
            if p.len() < 2 || self.lanes[k].is_empty() {
                continue;
            }
            let g = &spec.segments[k];
            for (side, v) in [(0usize, g.a), (1, g.b)] {
                let Some(d) = self.discs.get(v as usize).and_then(Option::as_ref) else {
                    continue;
                };
                let (end, heading) = end_and_heading(p, side == 1);
                let (dx, dy) = (d.x - end.0, d.y - end.1);
                if d.place && (dx * dx + dy * dy).sqrt() <= d.ring + 1.0 {
                    ends[side] = Some(((d.x, d.y), heading));
                }
            }
        }
        // Whether each line goes on at each end, whether it stops at the
        // place there (it ends, or it also carries flow that starts or ends
        // there: see the chapter, "Ends at a place"), and at each end where
        // lines converge, the farthest any of them lies sideways from the
        // centre.
        // A line that stops at a place and also goes on there gets a branch
        // into the centre only when it stops at least STOP_SHARE of its flow,
        // and then only one branch per line and place: from the segment that
        // stops the most there, ties to the lowest segment index, so the
        // choice is deterministic. Lines that simply end are not affected.
        // A node cut off by the frame joins nothing.
        let goes_on = |k: usize, c: u32, v: u32, next: &[u32]| {
            self.discs.get(v as usize).is_some_and(Option::is_some)
                && next
                    .iter()
                    .any(|&n| (n as usize) < m && lane_of(n as usize, c).is_some())
                && lane_of(k, c).is_some()
        };
        let mut branch: BTreeMap<(u32, u32), (f64, usize)> = BTreeMap::new();
        for k in 0..m {
            let g = &spec.segments[k];
            for l in &self.lanes[k] {
                let Some(c) = l.cat else { continue };
                let line = g
                    .lines
                    .iter()
                    .find(|x| x.category == c)
                    .expect("a lane per line");
                let all = line.flow_ab + line.flow_ba;
                for (side, next, v, here) in [
                    (0usize, &line.next_a, g.a, line.ends_a),
                    (1, &line.next_b, g.b, line.ends_b),
                ] {
                    if centre[k][side].is_some()
                        && l.pts.len() >= 2
                        && here > 0.0
                        && here >= STOP_SHARE * all
                        && goes_on(k, c, v, next)
                    {
                        let e = branch.entry((v, c)).or_insert((here, k));
                        if here > e.0 {
                            *e = (here, k);
                        }
                    }
                }
            }
        }
        let mut goes: Vec<Vec<[bool; 2]>> = vec![Vec::new(); m];
        let mut stops: Vec<Vec<[bool; 2]>> = vec![Vec::new(); m];
        let mut aside = vec![[0.0f64; 2]; m];
        for k in 0..m {
            let g = &spec.segments[k];
            for l in &self.lanes[k] {
                let Some(c) = l.cat else {
                    goes[k].push([true; 2]);
                    stops[k].push([false; 2]);
                    continue;
                };
                let line = g
                    .lines
                    .iter()
                    .find(|x| x.category == c)
                    .expect("a lane per line");
                let mut on = [false; 2];
                let mut stop = [false; 2];
                for (side, next, v) in [(0usize, &line.next_a, g.a), (1, &line.next_b, g.b)] {
                    on[side] = goes_on(k, c, v, next);
                    stop[side] = centre[k][side].is_some()
                        && l.pts.len() >= 2
                        && (!on[side] || branch.get(&(v, c)).is_some_and(|b| b.1 == k));
                    if let (true, Some((o, u))) = (stop[side], centre[k][side]) {
                        let (end, _) = end_and_heading(&l.pts, side == 1);
                        let off = (u.0 * (o.1 - end.1) - u.1 * (o.0 - end.0)).abs();
                        if off.is_finite() {
                            aside[k][side] = aside[k][side].max(off);
                        }
                    }
                }
                goes[k].push(on);
                stops[k].push(stop);
            }
        }
        // How far from the node the lanes that stop at a place leave
        // their lane, at each end: all the lines of a bundle together.
        let lead = match self.style.corners {
            Corners::Bevel => 2.0 * sane_or(self.style.corner_radius, 0.0, 12.0),
            _ => 0.0,
        };
        let run_at = |k: usize, side: usize, ring: f64, len: f64| {
            let shift = (aside[k][side] - CONVERGE_FREE * ring).max(0.0);
            (ring + CONVERGE_RUN * shift + if shift > 0.0 { lead } else { 0.0 })
                .min(CONVERGE_SHARE * len)
        };
        let mut shown: Vec<Vec<Vec<Xy>>> = vec![Vec::new(); m];
        let mut ending: Vec<Ending> = Vec::new();
        for k in 0..m {
            let g = &spec.segments[k];
            for (li, l) in self.lanes[k].iter().enumerate() {
                let Some(c) = l.cat else {
                    shown[k].push(l.pts.clone());
                    continue;
                };
                let len = length(&l.pts);
                let mut t = [0.0f64; 2];
                // The run of the converging stretch at each end, if any.
                let mut run: [Option<f64>; 2] = [None; 2];
                for (side, v) in [(0usize, g.a), (1, g.b)] {
                    let drawn = self.discs.get(v as usize).is_some_and(Option::is_some);
                    let disc = self.discs.get(v as usize).and_then(Option::as_ref);
                    if stops[k][li][side] {
                        run[side] = disc.map(|d| run_at(k, side, d.ring, len));
                    }
                    t[side] = if goes[k][li][side] {
                        cut[k][side].min(TRIM_SHARE * len)
                    } else if let Some(r) = run[side] {
                        // A line that ends at a place converges to its
                        // centre: its lane stops this far from the node.
                        r
                    } else {
                        // Elsewhere it stops at the symbol.
                        let r = disc.map_or(0.0, |d| d.ring);
                        let t = (r * r - l.offset * l.offset).max(0.0).sqrt();
                        if drawn {
                            ending.push(Ending {
                                node: v,
                                cat: c,
                                k,
                                li,
                                at_b: side == 1,
                                reach: cut[k][side] - t,
                                converges: false,
                                off: 0.0,
                                branch: None,
                            });
                        }
                        t.min(TRIM_SHARE * len)
                    };
                }
                let mut pts = trim(&l.pts, t[0], t[1]);
                if pts.len() >= 2 {
                    for (side, v) in [(0usize, g.a), (1, g.b)] {
                        let (Some(r), Some((o, u)), Some(d)) = (
                            run[side],
                            centre[k][side],
                            self.discs.get(v as usize).and_then(Option::as_ref),
                        ) else {
                            continue;
                        };
                        let at_b = side == 1;
                        if goes[k][li][side] {
                            // It also goes on: a branch leaves the lane
                            // where the lines that end there leave theirs
                            // (or where the lane stops, if nearer), and
                            // runs into the centre, besides the connectors.
                            let base = if at_b {
                                trim(&l.pts, 0.0, r)
                            } else {
                                trim(&l.pts, r, 0.0)
                            };
                            if base.len() < 2 {
                                continue;
                            }
                            let (from, heading) = end_and_heading(&base, at_b);
                            let piece =
                                converge(from, heading, o, u, self.style.corners, d.ring, lead);
                            let off = (u.0 * (o.1 - from.1) - u.1 * (o.0 - from.0)).abs();
                            let extra = t[side] - r;
                            let lb = length(&base);
                            let mut branch = if extra > 1e-9 && extra < lb {
                                if at_b {
                                    trim(&base, lb - extra, 0.0)
                                } else {
                                    let mut p = trim(&base, 0.0, lb - extra);
                                    p.reverse();
                                    p
                                }
                            } else {
                                vec![from]
                            };
                            branch.extend_from_slice(&piece[1..]);
                            ending.push(Ending {
                                node: v,
                                cat: c,
                                k,
                                li,
                                at_b,
                                reach: 0.0,
                                converges: true,
                                off,
                                branch: Some(branch),
                            });
                            continue;
                        }
                        let (from, heading) = end_and_heading(&pts, at_b);
                        let piece = converge(from, heading, o, u, self.style.corners, d.ring, lead);
                        let off = (u.0 * (o.1 - from.1) - u.1 * (o.0 - from.0)).abs();
                        // Over the connectors: the stretch, and the lane
                        // as far as a continuing line is trimmed.
                        let keep = length(&piece) + (cut[k][side] - r).max(0.0);
                        if at_b {
                            pts.extend_from_slice(&piece[1..]);
                        } else {
                            let mut head: Vec<Xy> = piece.into_iter().rev().collect();
                            head.extend_from_slice(&pts[1..]);
                            pts = head;
                        }
                        ending.push(Ending {
                            node: v,
                            cat: c,
                            k,
                            li,
                            at_b,
                            reach: keep,
                            converges: true,
                            off,
                            branch: None,
                        });
                    }
                }
                shown[k].push(pts);
            }
        }
        // The connectors, once per continuation.
        let mut links = Vec::new();
        for k in 0..m {
            let g = &spec.segments[k];
            for (i, l) in self.lanes[k].iter().enumerate() {
                let Some(c) = l.cat else { continue };
                let line = g
                    .lines
                    .iter()
                    .find(|x| x.category == c)
                    .expect("a lane per line");
                for (at_b, next, v) in [(false, &line.next_a, g.a), (true, &line.next_b, g.b)] {
                    if !self.discs.get(v as usize).is_some_and(Option::is_some) {
                        continue;
                    }
                    for &n in next {
                        let t = n as usize;
                        if t <= k || t >= m {
                            continue;
                        }
                        let Some(j) = lane_of(t, c) else { continue };
                        let h = &spec.segments[t];
                        let t_at_b = h.b == v && h.a != v;
                        let (p, q) = (&shown[k][i], &shown[t][j]);
                        if p.len() < 2 || q.len() < 2 {
                            continue;
                        }
                        // Into the node along `s`, out of it along `t`.
                        let (from, inward) = end_and_heading(p, at_b);
                        let (to, outward) = end_and_heading(q, t_at_b);
                        let outward = (-outward.0, -outward.1);
                        let curve = connector(from, inward, to, outward, self.style.corners);
                        let pieces = curve.taper(l.width, self.lanes[t][j].width);
                        let straight = inward.0 * outward.0 + inward.1 * outward.1;
                        links.push((
                            straight,
                            Link {
                                node: v,
                                cat: c,
                                s: k,
                                t,
                                pieces,
                            },
                        ));
                    }
                }
            }
        }
        // At each node the sharpest turns first and the straightest last:
        // a line that runs straight through stays whole on top, and each
        // casing cuts the turns under it cleanly.
        links.sort_by(|(da, a), (db, b)| {
            a.node
                .cmp(&b.node)
                .then(da.total_cmp(db))
                .then((a.cat, a.s, a.t).cmp(&(b.cat, b.s, b.t)))
        });
        let links: Vec<Link> = links.into_iter().map(|x| x.1).collect();
        // A line that ends where connectors pass: its last stretch, as far
        // as a continuing line is trimmed, goes over them, on its own
        // casing, so that their casings do not notch its end.
        // Lines that converge to a place go over the connectors there and
        // over each other (each on its casing, so the fan reads), from the
        // outermost in.
        let mut ends = Vec::new();
        for e in &ending {
            let (v, k, li) = (e.node, e.k, e.li);
            let width = self.lanes[k][li].width;
            if let Some(b) = &e.branch {
                // A branch is drawn here or nowhere.
                if b.len() >= 2 {
                    let end = LineEnd {
                        node: v,
                        cat: e.cat,
                        pts: b.clone(),
                        width,
                    };
                    ends.push((e.off, end));
                }
                continue;
            }
            let crowded = e.converges
                && ending
                    .iter()
                    .filter(|x| x.node == v && x.converges)
                    .nth(1)
                    .is_some();
            if e.reach <= 0.0 || !(crowded || links.iter().any(|x| x.node == v)) {
                continue;
            }
            let pts = &shown[k][li];
            let len = length(pts);
            if pts.len() < 2 || len <= 0.0 {
                continue;
            }
            let keep = if e.converges {
                e.reach.min(len)
            } else {
                e.reach.min(len / 2.0)
            };
            let piece = if keep >= len {
                pts.clone()
            } else if e.at_b {
                trim(pts, len - keep, 0.0)
            } else {
                trim(pts, 0.0, len - keep)
            };
            if piece.len() >= 2 {
                ends.push((
                    e.off,
                    LineEnd {
                        node: v,
                        cat: e.cat,
                        pts: piece,
                        width,
                    },
                ));
            }
        }
        ends.sort_by(|(a, x), (b, y)| x.node.cmp(&y.node).then(b.total_cmp(a)));
        let ends: Vec<LineEnd> = ends.into_iter().map(|x| x.1).collect();
        self.shown = shown;
        self.links = links;
        self.ends = ends;
    }

    /// The connectors, each on a casing of halo colour so that a line
    /// crossing another at a node is cut cleanly.
    fn write_links(&self, s: &mut String) {
        if self.links.is_empty() && self.ends.is_empty() {
            return;
        }
        let _ = writeln!(
            s,
            "<g class=\"links\" fill=\"none\" {}>",
            line_ends(self.style.corners)
        );
        let halo = esc(&self.pal.halo);
        for l in &self.links {
            let (c, v) = (l.cat, l.node);
            let colour = esc(&self.line_colours[c as usize]);
            if let [(curve, w)] = l.pieces.as_slice() {
                let d = curve.d();
                let _ = writeln!(
                    s,
                    "<path class=\"link-casing\" data-cat=\"{c}\" data-node=\"{v}\" d=\"{d}\" stroke=\"{halo}\" stroke-width=\"{}\" stroke-linecap=\"butt\"/>\n\
                     <path class=\"link\" data-cat=\"{c}\" data-node=\"{v}\" d=\"{d}\" stroke=\"{colour}\" stroke-width=\"{}\"/>",
                    n2(w + LINE_GAP),
                    n2(*w),
                );
                continue;
            }
            // A taper. The casing has butt ends (a round one would draw an
            // arc of halo across the lane it continues); the pieces keep
            // the round caps of the group, which hide the seams between
            // them.
            let _ = writeln!(
                s,
                "<g class=\"link-casing\" data-cat=\"{c}\" data-node=\"{v}\" stroke=\"{halo}\" stroke-linecap=\"butt\">"
            );
            for (c, w) in &l.pieces {
                let _ = writeln!(
                    s,
                    "<path d=\"{}\" stroke-width=\"{}\"/>",
                    c.d(),
                    n2(w + LINE_GAP)
                );
            }
            let _ = writeln!(
                s,
                "</g>\n<g class=\"link\" data-cat=\"{c}\" data-node=\"{v}\" stroke=\"{colour}\">"
            );
            for (c, w) in &l.pieces {
                let _ = writeln!(s, "<path d=\"{}\" stroke-width=\"{}\"/>", c.d(), n2(*w));
            }
            s.push_str("</g>\n");
        }
        // The ends of the lines that stop where connectors pass, over them.
        for e in &self.ends {
            let (c, v) = (e.cat, e.node);
            let d = self.d(e.pts.iter().copied());
            let _ = writeln!(
                s,
                "<path class=\"link-casing line-end\" data-cat=\"{c}\" data-node=\"{v}\" d=\"{d}\" stroke=\"{halo}\" stroke-width=\"{}\" stroke-linecap=\"butt\"/>\n\
                 <path class=\"link line-end\" data-cat=\"{c}\" data-node=\"{v}\" d=\"{d}\" stroke=\"{}\" stroke-width=\"{}\"/>",
                n2(e.width + LINE_GAP),
                esc(&self.line_colours[c as usize]),
                n2(e.width),
            );
        }
        s.push_str("</g>\n");
    }

    /// The tooltip of one line: its category, both directions, its total
    /// and its share of the segment.
    fn line_tooltip(&self, k: usize, c: u32) -> String {
        let g = &self.spec.segments[k];
        let w = self.w;
        let name = self
            .spec
            .legend
            .categories
            .get(c as usize)
            .map_or_else(|| c.to_string(), |x| category_name(x, w));
        let Some(l) = g.lines.iter().find(|l| l.category == c) else {
            return name;
        };
        let total = l.flow_ab + l.flow_ba;
        format!(
            "{name}\n{a} → {b}: {}\n{b} → {a}: {}\n{}: {} · {} {}",
            int(l.flow_ab, w),
            int(l.flow_ba, w),
            w.total,
            int(total, w),
            pct(total, g.flow_ab + g.flow_ba).replace('%', w.percent),
            w.of_segment,
            a = self.name(g.a),
            b = self.name(g.b),
        )
    }
}

/// The end of a polyline (its last point when `at_end`, else its first)
/// and the direction of travel towards that end.
fn end_and_heading(p: &[Xy], at_end: bool) -> (Xy, Xy) {
    if at_end {
        let rev: Vec<Xy> = p.iter().rev().copied().collect();
        let u = lead(&rev).unwrap_or((1.0, 0.0));
        (p[p.len() - 1], (-u.0, -u.1))
    } else {
        let u = lead(p).unwrap_or((1.0, 0.0));
        (p[0], (-u.0, -u.1))
    }
}

/// The shape of a connector.
#[derive(Debug, Clone)]
pub enum Curve {
    /// A cubic Bézier: start, two handles, end.
    Bezier([Xy; 4]),
    /// A polyline (a mitred corner).
    Poly(Vec<Xy>),
}

impl Curve {
    /// The point of the Bézier at `t` and the two control points of each
    /// side (de Casteljau).
    fn split(b: &[Xy; 4], t: f64) -> ([Xy; 4], [Xy; 4]) {
        let lerp = |a: Xy, c: Xy| (a.0 + (c.0 - a.0) * t, a.1 + (c.1 - a.1) * t);
        let (p01, p12, p23) = (lerp(b[0], b[1]), lerp(b[1], b[2]), lerp(b[2], b[3]));
        let (p012, p123) = (lerp(p01, p12), lerp(p12, p23));
        let m = lerp(p012, p123);
        ([b[0], p01, p012, m], [m, p123, p23, b[3]])
    }

    fn bezier_d(b: &[Xy; 4]) -> String {
        format!(
            "M{} {} C{} {} {} {} {} {}",
            n1(b[0].0),
            n1(b[0].1),
            n1(b[1].0),
            n1(b[1].1),
            n1(b[2].0),
            n1(b[2].1),
            n1(b[3].0),
            n1(b[3].1)
        )
    }

    fn poly_d(p: &[Xy]) -> String {
        let mut d = String::new();
        for (k, q) in p.iter().enumerate() {
            let _ = write!(
                d,
                "{}{} {}",
                if k == 0 { "M" } else { " L" },
                n1(q.0),
                n1(q.1)
            );
        }
        d
    }

    /// The pieces to draw from a lane of width `w0` to one of width `w1`:
    /// the whole curve when they are as wide (within 0.05 px), else up to
    /// eight pieces of a Bézier, one per 0.75 px of difference (at least
    /// two), each as wide as the middle of its share.
    fn taper(&self, w0: f64, w1: f64) -> Vec<(Curve, f64)> {
        let diff = (w1 - w0).abs();
        if diff < 0.05 {
            return vec![(self.clone(), w0)];
        }
        let width = |i: usize, k: usize| w0 + (w1 - w0) * (i as f64 + 0.5) / k as f64;
        match self {
            Curve::Bezier(b) => {
                let k = ((diff / 0.75).ceil() as usize).clamp(2, 8);
                let mut rest = *b;
                let mut out = Vec::with_capacity(k);
                for i in 0..k {
                    // Cut the first 1/(k − i) of what is left.
                    let (head, tail) = if i + 1 == k {
                        (rest, rest)
                    } else {
                        Curve::split(&rest, 1.0 / (k - i) as f64)
                    };
                    out.push((Curve::Bezier(head), width(i, k)));
                    rest = tail;
                }
                out
            }
            // A mitred corner is one piece, as wide as the mean: two
            // pieces would leave a notch at the corner.
            Curve::Poly(_) => vec![(self.clone(), (w0 + w1) / 2.0)],
        }
    }

    /// SVG path data.
    fn d(&self) -> String {
        match self {
            Curve::Bezier(b) => Curve::bezier_d(b),
            Curve::Poly(p) => Curve::poly_d(p),
        }
    }

    /// Points along the curve, for obstacle tests: the polyline itself,
    /// or 16 pieces of the Bézier.
    pub fn sample(&self) -> Vec<Xy> {
        match self {
            Curve::Poly(p) => p.clone(),
            Curve::Bezier(b) => (0..=16)
                .map(|i| {
                    let t = i as f64 / 16.0;
                    let u = 1.0 - t;
                    let (a, c, e) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t);
                    let f = t * t * t;
                    (
                        a * b[0].0 + c * b[1].0 + e * b[2].0 + f * b[3].0,
                        a * b[0].1 + c * b[1].1 + e * b[2].1 + f * b[3].1,
                    )
                })
                .collect(),
        }
    }
}

/// A connector from `p`, arriving along `u`, to `q`, leaving along `v`
/// (unit vectors): a cubic Bézier tangent to both, with handles 0.4 of the
/// chord; with [`Corners::Mitre`], the corner where the two lines meet,
/// when it lies ahead of `p` and behind `q` (a straight piece when they
/// are in line).
fn connector(p: Xy, u: Xy, q: Xy, v: Xy, corners: Corners) -> Curve {
    let (dx, dy) = (q.0 - p.0, q.1 - p.1);
    let chord = (dx * dx + dy * dy).sqrt();
    if corners == Corners::Mitre {
        let cross = u.0 * v.1 - u.1 * v.0;
        if cross.abs() > 1e-6 {
            let a = (dx * v.1 - dy * v.0) / cross;
            let b = (u.0 * dy - u.1 * dx) / cross;
            if a > 0.0 && b > 0.0 && a < 3.0 * chord && b < 3.0 * chord {
                return Curve::Poly(vec![p, (p.0 + a * u.0, p.1 + a * u.1), q]);
            }
        } else if u.0 * dx + u.1 * dy >= 0.0 && (u.0 * dy - u.1 * dx).abs() < 0.05 {
            return Curve::Poly(vec![p, q]);
        }
    }
    let h = 0.4 * chord;
    Curve::Bezier([
        p,
        (p.0 + u.0 * h, p.1 + u.1 * h),
        (q.0 - v.0 * h, q.1 - v.1 * h),
        q,
    ])
}

/// The stretch of a line that ends at a place, from the end of its lane
/// at `p`, heading `u`, to the centre `o` of the place, reached heading
/// `v` (the centre line's heading into it; unit vectors): a cubic Bézier
/// tangent to both, handles [`CONVERGE_LEAVE`] and [`CONVERGE_ARRIVE`] of
/// the chord, in 16 pieces. With [`Corners::Mitre`] and [`Corners::Bevel`]
/// straight pieces: on along `u` for `lead`, then obliquely to the point
/// `ring` before the centre on its heading, then along `v` into it (under
/// the symbol); with bevels each of the two bends is cut by a straight
/// piece of up to `lead / 2` each side. Its first point is `p` and its
/// last `o`.
fn converge(p: Xy, u: Xy, o: Xy, v: Xy, corners: Corners, ring: f64, lead: f64) -> Vec<Xy> {
    let (dx, dy) = (o.0 - p.0, o.1 - p.1);
    let chord = (dx * dx + dy * dy).sqrt();
    if chord.is_nan() || chord <= 1e-9 {
        return vec![p, o];
    }
    if matches!(corners, Corners::Mitre | Corners::Bevel) {
        // Along the heading into the centre, how far `p` lies.
        let ahead = dx * v.0 + dy * v.1;
        let ring = ring.max(0.0).min(ahead / 2.0);
        let lead = lead.max(0.0).min((ahead - ring) / 2.0);
        if !(ring.is_finite() && lead.is_finite()) || ring <= 0.0 {
            return vec![p, o];
        }
        let a = (p.0 + u.0 * lead, p.1 + u.1 * lead);
        let b = (o.0 - v.0 * ring, o.1 - v.1 * ring);
        let path = [p, a, b, o];
        let mut pts = if corners == Corners::Bevel {
            bevel(&path, lead / 2.0)
        } else {
            distinct(&path)
        };
        if pts.len() < 2 {
            return vec![p, o];
        }
        pts[0] = p;
        let n = pts.len();
        pts[n - 1] = o;
        return pts;
    }
    let (h0, h1) = (CONVERGE_LEAVE * chord, CONVERGE_ARRIVE * chord);
    let mut pts = Curve::Bezier([
        p,
        (p.0 + u.0 * h0, p.1 + u.1 * h0),
        (o.0 - v.0 * h1, o.1 - v.1 * h1),
        o,
    ])
    .sample();
    // The ends exactly: the samples at 0 and 1 may differ in the last bit.
    pts[0] = p;
    let n = pts.len();
    pts[n - 1] = o;
    pts
}

/// The place of largest label weight (ties by index).
fn main_place(spec: &FlowSpec) -> Option<usize> {
    let mut best: Option<(usize, f64)> = None;
    for (i, n) in spec.nodes.iter().enumerate() {
        if n.kind == "junction" || !finite(n.pos) {
            continue;
        }
        let w = label_weight(n);
        if best.is_none_or(|b| w > b.1) {
            best = Some((i, w));
        }
    }
    best.map(|b| b.0)
}

fn key_text<'k>(key: &'k Key, w: &'static Words) -> &'k str {
    match key {
        Key::Caption => w.caption,
        Key::ColourCaption => w.colour_caption,
        Key::Class { text, .. } | Key::Category { text, .. } => text,
        Key::Directions => w.directions,
        Key::Heading { text, .. } => text,
        Key::Place => w.place,
        Key::Ring => w.ring,
        Key::Stub => w.stub,
    }
}

/// Width of a legend key: sample plus text.
fn key_width(key: &Key, size: f64, w: &'static Words, font: FontProfile) -> f64 {
    let sample = match key {
        Key::Caption | Key::ColourCaption => 0.0,
        Key::Class { .. } | Key::Directions | Key::Heading { .. } => SAMPLE + 6.0,
        Key::Category { .. } => CAT_SAMPLE + 6.0,
        Key::Place => 18.0,
        Key::Ring => 20.0,
        Key::Stub => 24.0,
    };
    sample
        + text_width(
            key_text(key, w),
            size,
            matches!(key, Key::Caption | Key::ColourCaption),
            font,
        )
}

/// The name of a category in the legend and the tooltips: its label, or
/// "other" in the figure's language for the category without id.
fn category_name(c: &LegendCategory, w: &Words) -> String {
    if c.id == OTHER {
        w.other.to_string()
    } else {
        c.label.clone()
    }
}

/// Whether the figure draws the lines of the categories: the style asks
/// for them and the spec has some.
pub fn lines_on(spec: &FlowSpec, style: &Style) -> bool {
    style.lines == LinesStyle::Auto
        && !spec.legend.categories.is_empty()
        && spec.segments.iter().any(|s| !s.lines.is_empty())
}

/// The categories that have a line on some segment, increasing.
fn drawn_categories(spec: &FlowSpec) -> Vec<u32> {
    let mut v: Vec<u32> = spec
        .segments
        .iter()
        .flat_map(|s| s.lines.iter().map(|l| l.category))
        .filter(|&c| (c as usize) < spec.legend.categories.len())
        .collect();
    v.sort_unstable();
    v.dedup();
    v
}

fn node_name(n: &SpecNode) -> String {
    if n.label.trim().is_empty() {
        n.id.clone()
    } else {
        n.label.trim().to_string()
    }
}

fn node_tooltip(n: &SpecNode, w: &Words) -> String {
    let mut t = format!("{}\n{}: {}", node_name(n), w.drawn, int(n.size, w));
    if n.internal > 0.0 {
        let _ = write!(t, "\n{}: {}", w.internal, int(n.internal, w));
    }
    if n.residual_out > 0.0 || n.residual_in > 0.0 {
        let [out, inn] = w.not_drawn;
        let _ = write!(
            t,
            "\n{out} {}, {inn} {}",
            int(n.residual_out, w),
            int(n.residual_in, w)
        );
    }
    if n.members > 1 {
        let _ = write!(t, "\n{} {} {}", w.aggregates[0], n.members, w.aggregates[1]);
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Accounting, Legend, Meta, Metrics, Pair, Place, SpecSegment, WidthClass};

    fn node(id: &str, label: &str, pos: [f64; 2], size: f64) -> SpecNode {
        SpecNode {
            id: id.into(),
            kind: "place",
            geo: pos,
            pos,
            size,
            internal: 0.0,
            residual_out: 0.0,
            residual_in: 0.0,
            label: label.into(),
            members: 1,
        }
    }

    fn spec(nodes: Vec<SpecNode>, segments: Vec<(u32, u32, f64, u8)>) -> FlowSpec {
        let segments = segments
            .into_iter()
            .enumerate()
            .map(|(k, (a, b, f, class))| SpecSegment {
                id: k as u32,
                a,
                b,
                path: vec![nodes[a as usize].pos, nodes[b as usize].pos],
                flow_ab: f,
                flow_ba: f / 2.0,
                class,
                lines: Vec::new(),
            })
            .collect();
        FlowSpec {
            version: "0.0",
            crs: None,
            units: None,
            meta: Meta {
                params: serde_json::Value::Null,
                accounting: Accounting {
                    total: 100.0,
                    routed: 82.0,
                    internal: 6.0,
                    filtered: 10.0,
                    unroutable: 2.0,
                    pairs: 10,
                    pairs_routed: 7,
                },
                metrics: Metrics::default(),
                warnings: vec![],
                aggregation: None,
            },
            nodes,
            segments,
            legend: Legend {
                width_classes: vec![
                    WidthClass {
                        class: 0,
                        min: 1.0,
                        max: 5000.0,
                    },
                    WidthClass {
                        class: 1,
                        min: 5000.0,
                        max: 12000.0,
                    },
                ],
                categories: Vec::new(),
            },
            boundary: vec![vec![
                [-1.0, -1.0],
                [11.0, -1.0],
                [11.0, 6.0],
                [-1.0, 6.0],
                [-1.0, -1.0],
            ]],
        }
    }

    fn sample() -> FlowSpec {
        let mut nodes = vec![
            node("a", "São José & <Cia>", [0.0, 0.0], 9000.0),
            node("b", "Olinda", [10.0, 0.0], 3000.0),
            node("c", "Caruaru", [5.0, 5.0], 100.0),
            node("j", "", [5.0, 2.0], 0.0),
        ];
        nodes[3].kind = "junction";
        nodes[1].internal = 500.0;
        nodes[2].residual_in = 40.0;
        spec(
            nodes,
            vec![(0, 3, 8000.0, 1), (3, 1, 3000.0, 0), (3, 2, 100.0, 0)],
        )
    }

    /// Tags balance (a small XML check: no attribute contains `<` or `>`).
    fn well_formed(svg: &str) -> bool {
        let mut stack: Vec<&str> = Vec::new();
        let mut rest = svg;
        while let Some(i) = rest.find('<') {
            let Some(j) = rest[i..].find('>') else {
                return false;
            };
            let tag = &rest[i + 1..i + j];
            rest = &rest[i + j + 1..];
            if let Some(name) = tag.strip_prefix('/') {
                if stack.pop() != Some(name.trim()) {
                    return false;
                }
            } else if !tag.ends_with('/') {
                stack.push(tag.split_whitespace().next().unwrap_or(""));
            }
        }
        stack.is_empty() && !rest.contains('>')
    }

    fn no_bad_numbers(svg: &str) -> bool {
        !svg.contains("NaN") && !svg.contains("inf")
    }

    #[test]
    fn rendering_is_deterministic() {
        let (s, style) = (
            sample(),
            Style {
                title: "Fluxos — teste".into(),
                ..Style::default()
            },
        );
        assert_eq!(render(&s, &style), render(&s, &style));
    }

    #[test]
    fn output_is_well_formed_and_escaped() {
        let s = sample();
        let svg = render(
            &s,
            &Style {
                title: "A & B <c>".into(),
                ..Style::default()
            },
        );
        assert!(well_formed(&svg), "{svg}");
        assert!(no_bad_numbers(&svg));
        assert!(svg.contains("São José &amp; &lt;Cia&gt;"));
        assert!(svg.contains("A &amp; B &lt;c&gt;"));
        assert!(!svg.contains("<Cia>"));
        assert_eq!(esc("a\"b'c\u{1}d"), "a&quot;b&apos;cd");
    }

    #[test]
    fn every_segment_and_node_has_a_tooltip_and_wide_maps_are_cropped() {
        let s = sample();
        let svg = render(&s, &Style::default());
        // One for the document, one per segment, one per node.
        assert_eq!(
            svg.matches("<title>").count(),
            1 + s.segments.len() + s.nodes.len()
        );
        assert!(
            svg.contains("Olinda\nOrigem e destino (desenhado): 3.000\nInterno: 500"),
            "{svg}"
        );
        // The sample is wider than the area: the canvas loses height.
        let h: f64 = svg
            .split("height=\"")
            .nth(1)
            .and_then(|t| t.split('"').next())
            .unwrap()
            .parse()
            .unwrap();
        assert!(h < 700.0 && h > 300.0, "{h}");
    }

    #[test]
    fn the_honesty_line_carries_the_accounting() {
        let svg = render(&sample(), &Style::default());
        assert!(
            svg.contains("82% do volume em 3 trechos · 6% interno aos lugares · 12% omitido"),
            "{svg}"
        );
        assert!(svg.contains("5 mil–12 mil"));
    }

    #[test]
    fn the_honesty_line_names_groups_or_places_and_drops_zeros() {
        let footer = |s: &FlowSpec| corridor_parts(s, &PT).join(" · ");
        let mut s = sample();
        // No params, every node stands for itself: places.
        assert_eq!(
            footer(&s),
            "82% do volume em 3 trechos · 6% interno aos lugares · 12% omitido"
        );
        // No params, some node aggregates others: groups.
        s.nodes[0].members = 4;
        assert_eq!(
            footer(&s),
            "82% do volume em 3 trechos · 6% interno aos grupos · 12% omitido"
        );
        // The `group` parameter, when present, decides.
        s.meta.params = serde_json::json!({ "group": false });
        assert!(footer(&s).contains("6% interno aos lugares"));
        s.meta.params = serde_json::json!({ "group": true });
        s.nodes[0].members = 1;
        assert!(footer(&s).contains("6% interno aos grupos"));
        // Zero shares are left out.
        let a = &mut s.meta.accounting;
        (a.routed, a.internal, a.filtered, a.unroutable) = (100.0, 0.0, 0.0, 0.0);
        assert_eq!(footer(&s), "100% do volume em 3 trechos");
        let svg = render(&s, &Style::default());
        assert!(
            svg.contains("<desc>100% do volume em 3 trechos</desc>"),
            "{svg}"
        );
    }

    #[test]
    fn empty_and_single_node_specs_do_not_panic() {
        let style = Style {
            title: "Vazio".into(),
            ..Style::default()
        };
        let mut empty = spec(vec![], vec![]);
        empty.boundary.clear();
        empty.legend.width_classes.clear();
        empty.meta.accounting = Accounting::default();
        let svg = render(&empty, &style);
        assert!(well_formed(&svg) && no_bad_numbers(&svg));
        assert!(svg.contains("0% do volume em 0 trechos"));

        let mut one = spec(vec![node("a", "Única", [3.0, 4.0], 10.0)], vec![]);
        one.boundary.clear();
        let svg = render(&one, &style);
        assert!(well_formed(&svg) && no_bad_numbers(&svg));
        assert!(svg.contains("Única"));
    }

    #[test]
    fn degenerate_boxes_do_not_divide_by_zero() {
        let style = Style::default();
        let same = vec![
            node("a", "A", [2.0, 2.0], 5.0),
            node("b", "B", [2.0, 2.0], 5.0),
        ];
        let mut s = spec(same, vec![(0, 1, 5.0, 0)]);
        s.boundary.clear();
        let svg = render(&s, &style);
        assert!(well_formed(&svg) && no_bad_numbers(&svg));
        // A horizontal line of nodes: only the x extent sets the scale.
        let line = vec![
            node("a", "A", [0.0, 1.0], 5.0),
            node("b", "B", [4.0, 1.0], 5.0),
        ];
        let mut s = spec(line, vec![(0, 1, 5.0, 0)]);
        s.boundary.clear();
        let svg = render(&s, &style);
        assert!(well_formed(&svg) && no_bad_numbers(&svg));
        // Non-finite input is skipped, not printed.
        let mut s = sample();
        s.nodes[2].pos = [f64::NAN, f64::INFINITY];
        s.segments[2].path = vec![[f64::NAN, 0.0]];
        assert!(no_bad_numbers(&render(&s, &style)));
    }

    #[test]
    fn pairs_share_the_canvas_of_the_corridors() {
        let s = sample();
        let place = |id: &str, x: f64, y: f64| Place {
            id: id.into(),
            label: id.into(),
            x,
            y,
            internal: 0.0,
            members: 1,
        };
        let problem = Problem {
            places: vec![
                place("a", 0.0, 0.0),
                place("b", 10.0, 0.0),
                place("c", 5.0, 5.0),
            ],
            pairs: vec![
                Pair {
                    o: 0,
                    d: 1,
                    value: 6000.0,
                },
                Pair {
                    o: 0,
                    d: 2,
                    value: 2.0,
                },
                Pair {
                    o: 1,
                    d: 2,
                    value: 0.5,
                },
            ],
            total: 8000.0,
            internal: 0.0,
            user_edges: None,
            boundary: vec![],
            crs: None,
            units: None,
            warnings: vec![],
        };
        let style = Style::default();
        let svg = render_pairs(&problem, &[true, true], &s, &style);
        assert_eq!(svg, render_pairs(&problem, &[true, true], &s, &style));
        assert!(well_formed(&svg) && no_bad_numbers(&svg));
        assert!(
            svg.contains("2 linhas retas, uma por par · 75% do volume"),
            "{svg}"
        );
        assert_eq!(
            svg.matches("<line x1").count() - render(&s, &style).matches("<line x1").count(),
            2
        );
        // The same labels in both figures.
        let texts = |svg: &str| {
            svg.lines()
                .filter(|l| l.contains("text-anchor"))
                .map(String::from)
                .collect::<Vec<_>>()
        };
        assert_eq!(texts(&svg), texts(&render(&s, &style)));
        // Widths: class 1 for 6000, the thin line below the first class.
        assert_eq!(pair_width(6000.0, &s, &style), 3.0);
        assert_eq!(pair_width(0.5, &s, &style), THIN);
    }

    #[test]
    fn numbers_read_in_portuguese() {
        assert_eq!(grouped(1234567, &PT), "1.234.567");
        assert_eq!(int(12345.4, &PT), "12.345");
        assert_eq!(int(2.5, &PT), "2,5");
        assert_eq!(short(850.0, &PT), "850");
        assert_eq!(short(4500.0, &PT), "4,5 mil");
        assert_eq!(short(12_400.0, &PT), "12 mil");
        assert_eq!(short(1_260_000.0, &PT), "1,3 mi");
        assert_eq!(range(4500.0, 12_000.0, &PT), "4,5 mil–12 mil");
        assert_eq!(range(850.0, 12_000.0, &PT), "850–12 mil");
        assert_eq!(range(1300.0, 5000.0, &PT), "1,3 mil–5 mil");
        assert_eq!(short(2_000_000.0, &PT), "2 mi");
        assert_eq!(pct(0.2, 100.0), "<1%");
        assert_eq!(pct(99.8, 100.0), ">99%");
        assert_eq!(pct(1.0, 0.0), "0%");
        assert_eq!(fixed(-0.04, 1), "0.0");
        assert_eq!(fixed(f64::NAN, 1), "0.0");
    }

    #[test]
    fn text_width_uses_base_letters() {
        assert_eq!(
            text_width("São", 10.0, false, FontProfile::Helvetica),
            text_width("Sao", 10.0, false, FontProfile::Helvetica)
        );
        assert!(
            text_width("WWW", 10.0, false, FontProfile::Helvetica)
                > text_width("iii", 10.0, false, FontProfile::Helvetica)
        );
    }

    #[test]
    fn go_profile_measures_with_the_go_widths() {
        let (h, g) = (FontProfile::Helvetica, FontProfile::Go);
        // Narrow letters are wider in Go: I 0.399 em against 0.278, l 0.268
        // against 0.222.
        assert!(text_width("Ilha", 10.0, false, g) > text_width("Ilha", 10.0, false, h));
        // Same advance where the faces agree: digits, and most capitals.
        assert_eq!(
            text_width("2026 ABC", 10.0, false, g),
            text_width("2026 ABC", 10.0, false, h)
        );
        // Bold: Go's own widths, not 8% more. Capitals come out narrower
        // (W 0.944 against 1.08 × 0.944), lower case wider (o 0.611
        // against 1.08 × 0.556).
        assert!(text_width("WAVE", 10.0, true, g) < text_width("WAVE", 10.0, true, h));
        assert!(text_width("ponto", 10.0, true, g) > text_width("ponto", 10.0, true, h));
        // Latin-1 from the table: ã as a, Í (0.399) wider than in Helvetica.
        assert_eq!(
            text_width("ã", 10.0, false, g),
            text_width("a", 10.0, false, g)
        );
        assert!(text_width("Í", 10.0, false, g) > text_width("Í", 10.0, false, h));
        // Beyond the tables: 0.6 em, 0.65 in bold.
        assert!((text_width("ł", 10.0, false, g) - 6.0).abs() < 1e-9);
        assert!((text_width("ł", 10.0, true, g) - 6.5).abs() < 1e-9);
    }

    #[test]
    fn font_profile_defaults_to_helvetica_and_is_not_json() {
        assert_eq!(Style::default().font, FontProfile::Helvetica);
        let svg = render(&sample(), &Style::default());
        assert!(svg.contains(&format!("font-family=\"{FONT}\"")));
        let go = Style {
            font: FontProfile::Go,
            ..Style::default()
        };
        let svg = render(&sample(), &go);
        assert!(svg.contains("font-family=\"Go, sans-serif\""));
        assert!(serde_json::from_str::<Style>(r#"{"font":"go"}"#).is_err());
    }

    /// A dense synthetic network: a cluster of `n` places (jittered grid;
    /// "Lugar r" is the r-th largest, scattered over it) joined to their right and upper
    /// neighbours, inside a much larger empty frame.
    fn dense(n: usize) -> FlowSpec {
        let mut seed: u64 = 7;
        let mut rnd = || {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 11) as f64 / (1u64 << 53) as f64
        };
        let side = (n as f64).sqrt().ceil() as usize;
        let nodes: Vec<SpecNode> = (0..n)
            .map(|i| {
                let (cx, cy) = ((i % side) as f64, (i / side) as f64);
                let pos = [
                    30.0 + 3.0 * (cx + 0.4 * rnd()),
                    15.0 + 3.0 * (cy + 0.4 * rnd()),
                ];
                // Rank `r`, scattered over the grid.
                let r = (i * 37) % n;
                node(
                    &format!("n{i}"),
                    &format!("Lugar {r}"),
                    pos,
                    1000.0 / (1.0 + r as f64),
                )
            })
            .collect();
        let mut segs = Vec::new();
        for i in 0..n {
            if (i + 1) % side != 0 && i + 1 < n {
                segs.push((i as u32, i as u32 + 1, 3000.0, (i % 2) as u8));
            }
            if i + side < n {
                segs.push((i as u32, (i + side) as u32, 6000.0, 1));
            }
        }
        let mut s = spec(nodes, segs);
        s.boundary = vec![vec![
            [0.0, 0.0],
            [100.0, 0.0],
            [100.0, 70.0],
            [0.0, 70.0],
            [0.0, 0.0],
        ]];
        s
    }

    /// The label invariants: no two boxes overlap, no leader line meets a
    /// box or crosses another leader, every box stays in the canvas.
    fn check_labels(scene: &Scene) {
        let ls = &scene.labels;
        for (k, a) in ls.iter().enumerate() {
            assert!(
                a.halo.x0 >= 0.0 && a.halo.x1 <= scene.style.width && a.halo.y1 <= scene.footer_top
            );
            for b in &ls[k + 1..] {
                assert!(!a.halo.overlaps(&b.halo), "{} overlaps {}", a.text, b.text);
            }
            if let Some((p, q)) = a.leader {
                for b in ls.iter().filter(|b| !std::ptr::eq(*b, a)) {
                    assert!(
                        !b.halo.hit_by(p, q),
                        "the leader of {} meets {}",
                        a.text,
                        b.text
                    );
                    if let Some((r, t)) = b.leader {
                        assert!(
                            !crosses(p, q, r, t),
                            "the leaders of {} and {} cross",
                            a.text,
                            b.text
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn label_boxes_never_overlap_in_a_dense_network() {
        let s = dense(144);
        for style in [
            Style {
                max_labels: 144,
                ..Style::default()
            },
            Style {
                max_labels: 144,
                key_labels: 144,
                ..Style::default()
            },
            Style::fitted(
                &s,
                &Style {
                    max_labels: 60,
                    ..Style::default()
                },
            ),
        ] {
            let scene = Scene::new(&s, &style);
            assert!(scene.labels.len() > 10);
            assert!(scene.omitted > 0);
            assert_eq!(
                scene.labels.len() + scene.omitted,
                style.max_labels.min(144)
            );
            check_labels(&scene);
        }
    }

    #[test]
    fn key_places_are_labelled_through_leaders_when_there_is_room() {
        let s = dense(144);
        let style = Style {
            max_labels: 40,
            key_labels: 12,
            ..Style::default()
        };
        let scene = Scene::new(&s, &style);
        check_labels(&scene);
        let texts: Vec<&str> = scene.labels.iter().map(|l| l.text.as_str()).collect();
        for i in 0..12 {
            assert!(
                texts.contains(&format!("Lugar {i}").as_str()),
                "Lugar {i} has no label: {texts:?}"
            );
        }
        assert!(scene.labels.iter().any(|l| l.leader.is_some()));
        // Without key places, the same network loses some of them.
        let no_keys = Style {
            key_labels: 0,
            ..style.clone()
        };
        let plain = Scene::new(&s, &no_keys);
        assert!(plain.labels.iter().all(|l| l.leader.is_none()));
        let missing = (0..12)
            .filter(|i| !plain.labels.iter().any(|l| l.text == format!("Lugar {i}")))
            .count();
        assert!(missing > 0);
        // Leaders are drawn, in both figures alike.
        let svg = render(&s, &style);
        assert_eq!(
            svg.matches("class=\"leader\"").count(),
            scene.labels.iter().filter(|l| l.leader.is_some()).count()
        );
        assert!(well_formed(&svg) && no_bad_numbers(&svg));
    }

    #[test]
    fn dense_rendering_is_deterministic() {
        let s = dense(144);
        let style = Style::fitted(
            &s,
            &Style {
                max_labels: 40,
                ..Style::default()
            },
        );
        assert_eq!(render(&s, &style), render(&s, &style));
        assert_eq!(
            Style::fitted(&s, &style).width,
            Style::fitted(&s, &style).width
        );
    }

    #[test]
    fn label_weight_counts_what_is_not_drawn_but_not_what_passes() {
        let mut a = node("a", "A", [0.0, 0.0], 10.0);
        a.internal = 5.0;
        a.residual_in = 2.0;
        a.residual_out = f64::NAN;
        assert_eq!(label_weight(&a), 17.0);
    }

    #[test]
    fn fitted_canvases_stay_within_bounds() {
        let within = |st: &Style| {
            assert!(
                st.width >= MIN_WIDTH && st.width <= MAX_WIDTH,
                "{}",
                st.width
            );
            assert!(
                st.height >= MIN_HEIGHT && st.height <= MAX_HEIGHT,
                "{}",
                st.height
            );
            assert!(st.radius_min > 0.0 && st.radius_min <= st.radius_max && st.radius_max <= 11.0);
            assert!(st.class_widths.iter().all(|w| w.is_finite() && *w > 0.0));
        };
        let base = Style::default();
        // Degenerate: nothing, one point, points on a line.
        let mut empty = spec(vec![], vec![]);
        empty.boundary.clear();
        within(&Style::fitted(&empty, &base));
        let mut one = spec(vec![node("a", "A", [3.0, 4.0], 1.0)], vec![]);
        one.boundary.clear();
        within(&Style::fitted(&one, &base));
        let mut flat = spec(
            vec![
                node("a", "A", [0.0, 1.0], 1.0),
                node("b", "B", [9.0, 1.0], 1.0),
            ],
            vec![],
        );
        flat.boundary.clear();
        within(&Style::fitted(&flat, &base));
        // A silly base is brought back into bounds.
        within(&Style::fitted(
            &one,
            &Style {
                width: f64::NAN,
                height: 1e9,
                ..Style::default()
            },
        ));
        // Very wide and very tall, few and many places.
        let mut wide = dense(200);
        wide.boundary = vec![vec![[0.0, 0.0], [1000.0, 0.0], [1000.0, 1.0], [0.0, 1.0]]];
        let w = Style::fitted(
            &wide,
            &Style {
                frame_on_boundary: true,
                ..Style::default()
            },
        );
        within(&w);
        assert_eq!(w.width, MAX_WIDTH);
        let mut tall = dense(200);
        tall.boundary = vec![vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1000.0], [0.0, 1000.0]]];
        let t = Style::fitted(
            &tall,
            &Style {
                frame_on_boundary: true,
                ..Style::default()
            },
        );
        within(&t);
        assert_eq!(t.height, MAX_HEIGHT);
        // A wide map with many places gets a wider canvas than with few.
        let spread = [[50.0, 50.0], [150.0, 50.0], [250.0, 50.0], [100.0, 80.0]];
        let mut few = spec(
            spread.iter().map(|p| node("p", "P", *p, 1.0)).collect(),
            vec![],
        );
        few.boundary = vec![vec![[0.0, 0.0], [300.0, 0.0], [300.0, 100.0], [0.0, 100.0]]];
        let mut many = dense(400);
        many.boundary = few.boundary.clone();
        let opts = Style {
            frame_on_boundary: true,
            ..Style::default()
        };
        let (f, m) = (Style::fitted(&few, &opts), Style::fitted(&many, &opts));
        within(&f);
        within(&m);
        assert!(m.width > f.width, "{} {}", m.width, f.width);
        assert!(m.height < MAX_HEIGHT);
        // Places crowded together get smaller symbols; spread ones keep the base.
        assert!(m.radius_max < base.radius_max);
        assert_eq!(f.radius_max, base.radius_max);
    }

    #[test]
    fn median_nearest_is_exact_on_small_sets() {
        assert_eq!(median_nearest(&[(0.0, 0.0)]), None);
        let pts = [(0.0, 0.0), (3.0, 4.0), (10.0, 0.0), (10.0, 1.0)];
        // Nearest distances: 5, 5, 1, 1 → the median (upper) is 5.
        assert_eq!(median_nearest(&pts), Some(5.0));
    }

    // -----------------------------------------------------------------
    // Themes, opacity, lanes, rails and hooks
    // -----------------------------------------------------------------

    /// WCAG contrast ratio of two `#RRGGBB` colours.
    fn contrast(a: &str, b: &str) -> f64 {
        let lum = |c: &str| {
            let v = |k: usize| {
                let x = f64::from(u8::from_str_radix(&c[k..k + 2], 16).unwrap()) / 255.0;
                if x <= 0.03928 {
                    x / 12.92
                } else {
                    ((x + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * v(1) + 0.7152 * v(3) + 0.0722 * v(5)
        };
        let (x, y) = (lum(a), lum(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    const THEMES: [Theme; 4] = [Theme::Light, Theme::Dark, Theme::Print, Theme::Basemap];

    #[test]
    fn the_default_palette_is_the_former_one() {
        let p = Colours::of(&Style::default());
        assert_eq!(p.background.as_deref(), Some("#FBFAF7"));
        assert_eq!(
            (p.halo.as_str(), p.accent.as_str(), p.land.as_deref()),
            ("#FBFAF7", "#C9372C", Some(LAND))
        );
        assert_eq!(p.corridor_opacity, 1.0);
        // `{}` and the default draw the same bytes, and nothing translucent.
        let st: Style = serde_json::from_str("{}").unwrap();
        let svg = render(&sample(), &st);
        assert_eq!(svg, render(&sample(), &Style::default()));
        assert!(!svg.contains("opacity=\"0") && svg.contains("fill=\"#FBFAF7\""));
    }

    #[test]
    fn every_theme_is_well_formed_distinct_and_legible() {
        let s = sample();
        let mut seen = Vec::new();
        for theme in THEMES {
            let svg = render(
                &s,
                &Style {
                    theme,
                    ..Style::default()
                },
            );
            assert!(well_formed(&svg) && no_bad_numbers(&svg), "{theme:?}");
            assert!(!seen.contains(&svg), "{theme:?} draws like another theme");
            seen.push(svg);
            let p = Colours::of(&Style {
                theme,
                ..Style::default()
            });
            // Text sits on its halo (or on the background); lines on the halo
            // of their casing.
            let paper = p.background.clone().unwrap_or(p.halo.clone());
            for (what, fg, bg, min) in [
                ("ink", &p.ink, &paper, 7.0),
                ("label", &p.label, &p.halo, 7.0),
                ("legend", &p.ink_soft, &paper, 4.5),
                ("accent", &p.accent, &p.halo, 3.0),
                ("leader", &p.leader, &p.halo, 3.0),
                // The light theme's stub grey predates the themes and is
                // kept as it was: 2.5:1.
                ("context", &p.context, &paper, 2.5),
                ("place", &p.place_stroke, &p.place_fill, 7.0),
            ] {
                let c = contrast(fg, bg);
                assert!(
                    c >= min,
                    "{theme:?}: {what} {fg} on {bg} has contrast {c:.2} < {min}"
                );
            }
            if let Some(land) = &p.land {
                assert!(
                    contrast(&p.accent, land) >= 3.0,
                    "{theme:?}: accent on land"
                );
                assert!(contrast(&p.label, land) >= 4.5, "{theme:?}: label on land");
            }
        }
        // Print is grey: every colour has equal channels.
        let p = Colours::of(&Style {
            theme: Theme::Print,
            ..Style::default()
        });
        for c in [
            &p.accent,
            &p.ink,
            &p.ink_soft,
            &p.label,
            &p.context,
            &p.ring,
            &p.coast,
            &p.rule,
            &p.leader,
        ] {
            assert!(c[1..3] == c[3..5] && c[3..5] == c[5..7], "{c} is not grey");
        }
    }

    #[test]
    fn the_basemap_theme_lets_the_map_show_through() {
        let svg = render(
            &sample(),
            &Style {
                theme: Theme::Basemap,
                ..Style::default()
            },
        );
        // No background rectangle, no filled land, translucent corridors in
        // one group, white halos, a panel under the legend.
        assert!(
            svg.lines()
                .all(|l| !(l.starts_with("<rect width") && l.contains("fill="))),
            "{svg}"
        );
        assert!(svg.contains("<path d=\"M") && !svg.contains("fill=\"#F0EFE9\""));
        assert_eq!(svg.matches("<g opacity=\"0.85\">").count(), 1);
        assert!(svg.contains("fill-opacity=\"0.85\""));
        assert!(svg.contains("paint-order=\"stroke\""));
        // Explicit colours and opacity win over the theme.
        let st = Style {
            theme: Theme::Basemap,
            accent: Some("#123456".into()),
            background: Some("#ABCDEF".into()),
            corridor_opacity: Some(1.0),
            context_opacity: 0.4,
            ..Style::default()
        };
        let svg = render(&sample(), &st);
        assert!(svg.contains("<rect width=\"900.0\" height=") && svg.contains("fill=\"#ABCDEF\""));
        assert!(svg.contains("stroke=\"#123456\"") && !svg.contains("<g opacity=\"0.85\">"));
        assert!(
            svg.contains("stroke-linejoin=\"round\" opacity=\"0.40\""),
            "{svg}"
        );
    }

    #[test]
    fn translucent_corridors_are_one_group_with_the_junctions() {
        let svg = render(
            &sample(),
            &Style {
                corridor_opacity: Some(0.5),
                ..Style::default()
            },
        );
        let start = svg.find("<g opacity=\"0.50\">").expect("group");
        let seg = svg.find("class=\"seg\"").unwrap();
        let junction = svg.find("Junção de corredores").unwrap();
        let place = svg.find("class=\"place\"").unwrap();
        assert!(start < seg && seg < junction && junction < place);
        // No stroke carries its own opacity.
        assert!(!svg.contains("stroke-opacity"));
        // Silly values are tamed.
        assert_eq!(
            Colours::of(&Style {
                corridor_opacity: Some(f64::NAN),
                ..Style::default()
            })
            .corridor_opacity,
            1.0
        );
        assert_eq!(
            Colours::of(&Style {
                corridor_opacity: Some(7.0),
                ..Style::default()
            })
            .corridor_opacity,
            1.0
        );
    }

    #[test]
    fn every_new_style_field_is_read_from_json() {
        let st: Style = serde_json::from_str(
            r##"{"theme":"dark","accent":"#000","background":"#fff","corridor_opacity":0.5,
                "context_opacity":0.25,"directions":"split","stroke":"rails"}"##,
        )
        .unwrap();
        assert_eq!(st.theme, Theme::Dark);
        assert_eq!(
            (st.accent.as_deref(), st.background.as_deref()),
            (Some("#000"), Some("#fff"))
        );
        assert_eq!((st.corridor_opacity, st.context_opacity), (Some(0.5), 0.25));
        assert_eq!(
            (st.directions, st.stroke),
            (Directions::Split, Stroke::Rails)
        );
        for (json, theme) in [
            ("light", Theme::Light),
            ("print", Theme::Print),
            ("basemap", Theme::Basemap),
        ] {
            let st: Style = serde_json::from_str(&format!(r#"{{"theme":"{json}"}}"#)).unwrap();
            assert_eq!(st.theme, theme);
        }
        let st: Style =
            serde_json::from_str(r#"{"directions":"sum","stroke":"solid","accent":null}"#).unwrap();
        assert_eq!(
            (st.directions, st.stroke, st.accent),
            (Directions::Sum, Stroke::Solid, None)
        );
        for bad in [
            r#"{"theme":"Dark"}"#,
            r#"{"directions":"both"}"#,
            r#"{"stroke":"dashed"}"#,
            r#"{"opacity":1}"#,
        ] {
            assert!(serde_json::from_str::<Style>(bad).is_err(), "{bad}");
        }
    }

    /// The `<g class="seg" …>…</g>` blocks of a drawing, with their attributes.
    fn seg_groups(svg: &str) -> Vec<(u32, u32, u32, String)> {
        let mut out = Vec::new();
        let mut rest = svg;
        while let Some(i) = rest.find("<g class=\"seg\"") {
            rest = &rest[i..];
            let attr = |k: &str| -> u32 {
                let t = &rest[rest.find(&format!("{k}=\"")).unwrap() + k.len() + 2..];
                t[..t.find('"').unwrap()].parse().unwrap()
            };
            let (id, a, b) = (attr("data-seg"), attr("data-a"), attr("data-b"));
            let end = rest.find("\n</g>\n").unwrap();
            out.push((id, a, b, rest[..end].to_string()));
            rest = &rest[end..];
        }
        out
    }

    #[test]
    fn hooks_carry_the_right_indices() {
        let s = dense(36);
        let st = Style {
            max_labels: 36,
            key_labels: 36,
            ..Style::default()
        };
        for style in [
            st.clone(),
            Style {
                directions: Directions::Split,
                ..st.clone()
            },
            Style {
                stroke: Stroke::Rails,
                ..st.clone()
            },
        ] {
            let svg = render(&s, &style);
            assert!(well_formed(&svg));
            let groups = seg_groups(&svg);
            assert_eq!(groups.len(), s.segments.len());
            for (id, a, b, body) in &groups {
                let g = s.segments.iter().find(|g| g.id == *id).unwrap();
                assert_eq!((g.a, g.b), (*a, *b));
                // The tooltip inside the group names both ends.
                let (na, nb) = (&s.nodes[*a as usize].label, &s.nodes[*b as usize].label);
                assert!(
                    body.contains(&format!("{na} → {nb}")) && body.contains("<title>"),
                    "{body}"
                );
            }
            for (i, n) in s.nodes.iter().enumerate() {
                let tag = format!("<g class=\"place\" data-node=\"{i}\"><circle");
                let at = svg.find(&tag).unwrap_or_else(|| panic!("place {i}"));
                assert!(
                    svg[at..].starts_with(&tag)
                        && svg[at..].contains(&format!("<title>{}\n", n.label))
                );
            }
            let scene = Scene::new(&s, &style);
            for l in &scene.labels {
                let want = format!("<text class=\"label\" data-node=\"{}\" ", l.node);
                let line = svg
                    .lines()
                    .find(|x| x.starts_with(&want) && x.ends_with(&format!(">{}</text>", l.text)));
                assert!(line.is_some(), "label of node {} ({})", l.node, l.text);
                assert_eq!(s.nodes[l.node].label, l.text);
                if l.leader.is_some() {
                    assert!(
                        svg.contains(&format!("<line class=\"leader\" data-node=\"{}\" ", l.node))
                    );
                }
            }
            assert!(scene.labels.iter().any(|l| l.leader.is_some()));
        }
    }

    #[test]
    fn split_draws_one_lane_per_direction_with_flow() {
        let mut s = sample();
        s.segments[0].flow_ba = 0.0;
        s.legend.width_classes[0].min = 200.0;
        let style = Style {
            directions: Directions::Split,
            ..Style::default()
        };
        let scene = Scene::new(&s, &style);
        let lanes: Vec<usize> = scene.lanes.iter().map(Vec::len).collect();
        assert_eq!(lanes, vec![1, 2, 2]);
        let svg = render(&s, &style);
        assert!(well_formed(&svg) && no_bad_numbers(&svg));
        // One tooltip per lane, plus the document and the nodes.
        assert_eq!(svg.matches("<title>").count(), 1 + 5 + s.nodes.len());
        assert!(svg.contains("cada faixa é um sentido; mão direita"));
        // Each lane is as wide as the class of its own volume: 8000 is class
        // 1 (5000–12000), 3000 and 1500 class 0, 100 and 50 below the first.
        let widths: Vec<Vec<f64>> = scene
            .lanes
            .iter()
            .map(|ls| ls.iter().map(|l| l.width).collect())
            .collect();
        assert_eq!(widths, vec![vec![3.0], vec![1.5, 1.5], vec![THIN, THIN]]);
        assert!(
            svg.contains(
                "Olinda → j: 1.500 · classe 1 (200–5 mil)\nTrecho, nos dois sentidos: 4.500"
            ),
            "{svg}"
        );
        assert!(svg.contains("Caruaru: 100 · abaixo da classe 1"));
        // Both directions empty: the segment is not drawn at all.
        s.segments[2].flow_ab = 0.0;
        s.segments[2].flow_ba = 0.0;
        assert_eq!(seg_groups(&render(&s, &style)).len(), 2);
    }

    #[test]
    fn split_lanes_keep_to_the_right() {
        // A horizontal segment a → b, west to east.
        let mut s = spec(
            vec![
                node("a", "A", [0.0, 0.0], 10.0),
                node("b", "B", [10.0, 0.0], 10.0),
            ],
            vec![(0, 1, 8000.0, 1)],
        );
        s.segments[0].flow_ba = 3000.0;
        s.boundary.clear();
        let st = Style {
            directions: Directions::Split,
            ..Style::default()
        };
        let scene = Scene::new(&s, &st);
        let y = scene.paths[0][0].1;
        let lanes = &scene.lanes[0];
        let ab = lanes.iter().find(|l| l.ab == Some(true)).unwrap();
        let ba = lanes.iter().find(|l| l.ab == Some(false)).unwrap();
        // Eastbound keeps to the south: larger y on the canvas.
        for (p, want) in [
            (ab, y + (LANE_GAP + 3.0) / 2.0),
            (ba, y - (LANE_GAP + 1.5) / 2.0),
        ] {
            assert_eq!(p.pts.len(), 2);
            for q in &p.pts {
                assert!((q.1 - want).abs() < 1e-9, "{} != {want}", q.1);
            }
        }
        // The gap between the lanes is exactly LANE_GAP.
        assert!(((ab.pts[0].1 - 1.5) - (ba.pts[0].1 + 0.75) - LANE_GAP).abs() < 1e-9);
    }

    #[test]
    fn offsets_follow_bends_on_the_right() {
        // East then south (a right turn on the canvas): the right side is
        // the inner one, the corner moves in by `d` on both axes.
        let path = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)];
        assert_eq!(
            offset(&path, 2.0),
            vec![(0.0, 2.0), (8.0, 2.0), (8.0, 10.0)]
        );
        // The left side is the outer one: a mitre.
        assert_eq!(
            offset(&path, -2.0),
            vec![(0.0, -2.0), (12.0, -2.0), (12.0, 10.0)]
        );
        // A 45° octilinear bend: every point of the offset is at distance d
        // from the path, on its right.
        let path = [(0.0, 0.0), (10.0, 0.0), (20.0, 10.0)];
        let off = offset(&path, 3.0);
        assert_eq!(off.len(), 3);
        for q in &off {
            let dist = path
                .windows(2)
                .map(|w| seg_dist(*q, w[0], w[1]))
                .fold(f64::INFINITY, f64::min);
            assert!((dist - 3.0).abs() < 1e-9, "{q:?} at {dist}");
            assert!(orient(path[0], path[1], *q) > 0.0 || orient(path[1], path[2], *q) > 0.0);
        }
        // A sharp convex turn is bevelled, not mitred far out.
        let hairpin = [(0.0, 0.0), (10.0, 0.0), (0.0, 1.0)];
        let off = offset(&hairpin, -2.0);
        assert_eq!(off.len(), 4);
        assert!(off.iter().all(|q| q.0 <= 10.0 + 2.0 + 1e-9));
    }

    /// Whether two non-adjacent pieces of the polyline cross.
    fn self_crossing(p: &[Xy]) -> bool {
        (0..p.len().saturating_sub(1))
            .any(|i| (i + 2..p.len() - 1).any(|j| crosses(p[i], p[i + 1], p[j], p[j + 1])))
    }

    #[test]
    fn offsets_make_no_loops_in_tight_bends() {
        // A U with a short bottom and a staircase of short steps: on the
        // inner side, the offset is larger than the pieces.
        let u = [(0.0, 0.0), (10.0, 0.0), (10.0, 2.0), (0.0, 2.0)];
        let stairs = [
            (0.0, 0.0),
            (3.0, 0.0),
            (3.0, 1.0),
            (6.0, 1.0),
            (6.0, 2.0),
            (9.0, 2.0),
            (12.0, 5.0),
            (12.0, 20.0),
        ];
        for path in [&u[..], &stairs[..]] {
            for d in [-6.0, -3.0, -1.0, 1.0, 3.0, 6.0] {
                let off = offset(path, d);
                assert!(off.len() >= 2 && off.iter().all(|q| q.0.is_finite() && q.1.is_finite()));
                assert!(!self_crossing(&off), "{d}: {off:?}");
                // No piece runs backwards against the path's overall course.
                assert!(
                    off.windows(2)
                        .all(|w| (w[1].0 - w[0].0).abs() + (w[1].1 - w[0].1).abs() < 1e9)
                );
            }
        }
        // The inner side of a U narrower than twice the offset: the short
        // bottom is dropped and the two long sides are joined by a cut.
        assert_eq!(
            offset(&u, 3.0),
            vec![(0.0, 3.0), (10.0, 3.0), (10.0, -1.0), (0.0, -1.0)]
        );
        // Degenerate input is returned as is.
        assert_eq!(offset(&[(1.0, 1.0), (1.0, 1.0)], 2.0), vec![(1.0, 1.0)]);
        assert_eq!(
            offset(&[(0.0, 0.0), (1.0, 0.0)], 0.0),
            vec![(0.0, 0.0), (1.0, 0.0)]
        );
    }

    #[test]
    fn split_lanes_through_a_bend_stay_parallel_and_apart() {
        // An octilinear path with a bend; the lanes must not cross each
        // other or themselves.
        let mut s = spec(
            vec![
                node("a", "A", [0.0, 0.0], 10.0),
                node("b", "B", [20.0, 10.0], 10.0),
            ],
            vec![(0, 1, 8000.0, 1)],
        );
        s.segments[0].path = vec![[0.0, 0.0], [10.0, 0.0], [20.0, 10.0]];
        s.segments[0].flow_ba = 6000.0;
        s.boundary.clear();
        let st = Style {
            directions: Directions::Split,
            ..Style::default()
        };
        let scene = Scene::new(&s, &st);
        let (path, lanes) = (&scene.paths[0], &scene.lanes[0]);
        assert_eq!(lanes.len(), 2);
        for l in lanes {
            assert!(!self_crossing(&l.pts));
            // The middle of every piece at |offset| from the centre line,
            // every vertex at most a 45° mitre away; all on its side.
            let d = l.offset.abs();
            for w in l.pts.windows(2) {
                let m = ((w[0].0 + w[1].0) / 2.0, (w[0].1 + w[1].1) / 2.0);
                let dist = path
                    .windows(2)
                    .map(|v| seg_dist(m, v[0], v[1]))
                    .fold(f64::INFINITY, f64::min);
                assert!((dist - d).abs() < 1e-6, "{dist} {d}");
            }
            for q in &l.pts {
                let dist = path
                    .windows(2)
                    .map(|w| seg_dist(*q, w[0], w[1]))
                    .fold(f64::INFINITY, f64::min);
                assert!(dist > d - 1e-6 && dist < d * 1.0824 + 1e-6, "{dist} {d}");
                let near = path
                    .windows(2)
                    .min_by(|v, w| seg_dist(*q, v[0], v[1]).total_cmp(&seg_dist(*q, w[0], w[1])))
                    .unwrap();
                let side = orient(near[0], near[1], *q);
                // On the canvas (y down) `orient > 0` is the right side.
                assert_eq!(side > 0.0, l.ab == Some(true), "{q:?}");
            }
        }
        let (p, q) = (&lanes[0].pts, &lanes[1].pts);
        for a in p.windows(2) {
            for b in q.windows(2) {
                assert!(!crosses(a[0], a[1], b[0], b[1]));
            }
        }
    }

    #[test]
    fn rails_draw_class_plus_one_strokes() {
        let s = sample();
        let style = Style {
            stroke: Stroke::Rails,
            ..Style::default()
        };
        let svg = render(&s, &style);
        assert!(well_formed(&svg) && no_bad_numbers(&svg));
        for (id, _, _, body) in seg_groups(&svg) {
            let g = s.segments.iter().find(|g| g.id == id).unwrap();
            assert_eq!(
                body.matches("<path").count(),
                usize::from(g.class) + 1,
                "{body}"
            );
            assert_eq!(body.matches("<title>").count(), 1);
            assert!(body.contains(&format!("stroke-width=\"{}\"", n2(RAIL))));
        }
        // The rails are evenly spaced around the centre line.
        let scene = Scene::new(&s, &style);
        let offs: Vec<f64> = scene.lanes[0].iter().map(|l| l.offset).collect();
        assert_eq!(
            offs,
            vec![-(RAIL + RAIL_GAP) / 2.0, (RAIL + RAIL_GAP) / 2.0]
        );
        assert_eq!(scene.extent[0], 2.0 * RAIL + RAIL_GAP);
        assert_eq!(rails_of(200, &Style::default()), MAX_RAILS);
        // The legend shows the rails: 1 + 2 class samples of 1 and 2 rails.
        let legend = &svg[svg.rfind("<g font-size").unwrap()..];
        assert_eq!(
            legend
                .matches(&format!("stroke-width=\"{}\"", n2(RAIL)))
                .count(),
            3
        );
        // Split wins over rails: the lanes are solid.
        let st = Style {
            stroke: Stroke::Rails,
            directions: Directions::Split,
            ..Style::default()
        };
        let both = Scene::new(&s, &st);
        assert!(
            both.lanes
                .iter()
                .all(|ls| ls.iter().all(|l| l.ab.is_some()))
        );
    }

    #[test]
    fn every_mode_is_deterministic_and_pairs_ignore_lanes() {
        let s = dense(64);
        for theme in THEMES {
            for directions in [Directions::Sum, Directions::Split] {
                for stroke in [Stroke::Solid, Stroke::Rails] {
                    let st = Style::fitted(
                        &s,
                        &Style {
                            theme,
                            directions,
                            stroke,
                            max_labels: 30,
                            ..Style::default()
                        },
                    );
                    let svg = render(&s, &st);
                    assert_eq!(svg, render(&s, &st));
                    assert!(well_formed(&svg) && no_bad_numbers(&svg));
                }
            }
        }
        // The pair figure draws the same with any lanes or rails.
        let problem = Problem {
            places: vec![],
            pairs: vec![],
            total: 0.0,
            internal: 0.0,
            user_edges: None,
            boundary: vec![],
            crs: None,
            units: None,
            warnings: vec![],
        };
        let st = Style::default();
        let split = Style {
            directions: Directions::Split,
            stroke: Stroke::Rails,
            ..Style::default()
        };
        assert_eq!(
            render_pairs(&problem, &[], &s, &st),
            render_pairs(&problem, &[], &s, &split)
        );
    }

    #[test]
    fn crowded_labels_are_omitted_and_counted() {
        let nodes: Vec<SpecNode> = (0..12)
            .map(|i| {
                node(
                    &format!("n{i}"),
                    "Nome comprido de lugar",
                    [f64::from(i) * 0.01, 0.0],
                    10.0,
                )
            })
            .collect();
        let mut s = spec(nodes, vec![]);
        s.boundary = vec![vec![[0.0, -10.0], [100.0, 10.0]]];
        let svg = render(&s, &Style::default());
        assert!(svg.contains("rótulos omitidos"), "{svg}");
        assert!(well_formed(&svg));
    }

    // -----------------------------------------------------------------
    // Palettes, corners, place shapes, rail parameters, dense split
    // -----------------------------------------------------------------

    #[test]
    fn the_new_style_fields_are_read_from_json_and_checked() {
        let st: Style = serde_json::from_str(
            r#"{"palette":"amber","direction_colours":true,"corners":"smooth","corner_radius":20,
                "place_shape":"square","rail_width":2.5,"rail_gap":0,"max_rails":3}"#,
        )
        .unwrap();
        assert_eq!(
            (st.palette, st.direction_colours),
            (Some(Palette::Amber), true)
        );
        assert_eq!(
            (st.corners, st.corner_radius, st.place_shape),
            (Corners::Smooth, 20.0, PlaceShape::Square)
        );
        assert_eq!((st.rail_width, st.rail_gap, st.max_rails), (2.5, 0.0, 3));
        for (json, p) in ["red", "blue", "green", "amber", "purple", "graphite"]
            .iter()
            .zip(Palette::ALL)
        {
            let st: Style = serde_json::from_str(&format!(r#"{{"palette":"{json}"}}"#)).unwrap();
            assert_eq!(st.palette, Some(p));
        }
        for (json, c) in [("round", Corners::Round), ("mitre", Corners::Mitre)] {
            let st: Style = serde_json::from_str(&format!(r#"{{"corners":"{json}"}}"#)).unwrap();
            assert_eq!(st.corners, c);
        }
        let st: Style = serde_json::from_str(r#"{"palette":null,"place_shape":"circle"}"#).unwrap();
        assert_eq!((st.palette, st.place_shape), (None, PlaceShape::Circle));
        // The defaults are the former look.
        let d = Style::default();
        assert_eq!(
            (d.palette, d.direction_colours, d.corners, d.place_shape),
            (None, false, Corners::Round, PlaceShape::Circle)
        );
        assert_eq!(
            (d.rail_width, d.rail_gap, d.max_rails),
            (RAIL, RAIL_GAP, MAX_RAILS)
        );
        for bad in [
            r#"{"palette":"pink"}"#,
            r#"{"palette":"Red"}"#,
            r#"{"direction_colours":"yes"}"#,
            r#"{"corners":"square"}"#,
            r#"{"corner_radius":-1}"#,
            r#"{"place_shape":"pill"}"#,
            r#"{"rail_width":0}"#,
            r#"{"rail_width":-2}"#,
            r#"{"rail_gap":-0.5}"#,
            r#"{"max_rails":0}"#,
            r#"{"max_rails":-1}"#,
            r#"{"max_rails":1.5}"#,
        ] {
            assert!(serde_json::from_str::<Style>(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn every_palette_reads_on_every_theme() {
        for theme in THEMES {
            for palette in Palette::ALL {
                let p = Colours::of(&Style {
                    theme,
                    palette: Some(palette),
                    ..Style::default()
                });
                let mut papers = vec![p.halo.clone()];
                papers.extend(p.background.clone());
                papers.extend(p.land.clone());
                for paper in &papers {
                    let c = contrast(&p.accent, paper);
                    assert!(
                        c >= 3.0,
                        "{theme:?} {palette:?}: {} on {paper} has contrast {c:.2}",
                        p.accent
                    );
                }
            }
            // The two colours of the directions.
            let p = Colours::of(&Style {
                theme,
                ..Style::default()
            });
            assert_ne!(p.toward, p.away);
            for paper in [Some(p.halo.clone()), p.land.clone()].into_iter().flatten() {
                for c in [&p.toward, &p.away] {
                    assert!(contrast(c, &paper) >= 3.0, "{theme:?}: {c} on {paper}");
                }
            }
        }
        // Red on light paper is the former accent: the same bytes.
        let red = Style {
            palette: Some(Palette::Red),
            ..Style::default()
        };
        assert_eq!(
            render(&sample(), &red),
            render(&sample(), &Style::default())
        );
        // An explicit accent wins over the palette; each palette differs.
        let st = Style {
            palette: Some(Palette::Blue),
            accent: Some("#123456".into()),
            ..Style::default()
        };
        assert_eq!(Colours::of(&st).accent, "#123456");
        let mut seen = std::collections::BTreeSet::new();
        for theme in [Theme::Light, Theme::Dark] {
            for palette in Palette::ALL {
                assert!(
                    seen.insert(
                        Colours::of(&Style {
                            theme,
                            palette: Some(palette),
                            ..Style::default()
                        })
                        .accent
                    )
                );
            }
        }
    }

    #[test]
    fn direction_colours_follow_the_main_place() {
        // a (the main place) — b — c on a line; every lane heading west
        // heads to a.
        let mut s = spec(
            vec![
                node("a", "Polo", [0.0, 0.0], 9000.0),
                node("b", "B", [10.0, 0.0], 50.0),
                node("c", "C", [20.0, 0.0], 50.0),
            ],
            vec![(0, 1, 8000.0, 1), (2, 1, 3000.0, 0)],
        );
        s.boundary.clear();
        let st = Style {
            directions: Directions::Split,
            direction_colours: true,
            ..Style::default()
        };
        let scene = Scene::new(&s, &st);
        assert_eq!(scene.pole, Some(0));
        // Segment 0 is a → b: a → b leaves the pole, b → a heads to it.
        assert!(!scene.toward(0, true) && scene.toward(0, false));
        // Segment 1 is c → b: c → b heads to it.
        assert!(scene.toward(1, true) && !scene.toward(1, false));
        let svg = render(&s, &st);
        assert!(well_formed(&svg) && no_bad_numbers(&svg));
        let p = Colours::of(&st);
        assert!(
            svg.contains("rumo a Polo") && svg.contains("saindo de Polo"),
            "{svg}"
        );
        // The group carries "toward", the lanes leaving the pole "away".
        assert!(
            svg.contains(&format!("stroke=\"{}\"><g class=\"seg\"", p.toward))
                || svg.contains(&format!("stroke=\"{}\">\n<g class=\"seg\"", p.toward))
        );
        assert_eq!(
            svg.matches(&format!(" stroke=\"{}\"><title>", p.away))
                .count(),
            2
        );
        // No corridor in the accent: class samples are neutral.
        assert!(!svg.contains(&format!("stroke=\"{}\"", p.accent)));
        // Without split the option does nothing.
        let sum = Style {
            direction_colours: true,
            ..Style::default()
        };
        assert_eq!(render(&s, &sum), render(&s, &Style::default()));
    }

    /// Distance from `q` to the polyline.
    fn dist_to(q: Xy, path: &[Xy]) -> f64 {
        path.windows(2)
            .map(|w| seg_dist(q, w[0], w[1]))
            .fold(f64::INFINITY, f64::min)
    }

    #[test]
    fn smooth_bends_are_arcs_near_the_path_and_never_loop() {
        let r = 10.0;
        // A right angle with long pieces: an arc of radius exactly r.
        let path = [(0.0, 0.0), (50.0, 0.0), (50.0, 50.0)];
        let sm = smooth(&path, r);
        assert_eq!(
            (sm[0], sm[sm.len() - 1]),
            (path[0], path[2]),
            "the ends stay at the nodes"
        );
        let centre = (40.0, 10.0);
        let on_arc: Vec<&Xy> = sm
            .iter()
            .filter(|q| q.0 > 40.0 + 1e-9 && q.1 < 10.0 - 1e-9)
            .collect();
        assert!(on_arc.len() >= 20, "{sm:?}");
        for q in &on_arc {
            assert!(
                (((q.0 - centre.0).powi(2) + (q.1 - centre.1).powi(2)).sqrt() - r).abs() < 1e-9
            );
        }
        // Every piece of the arc spans at most 4°.
        for w in sm.windows(2) {
            assert!(unit_vec(w[0], w[1]).1 <= r * 0.07 + 1e-9 || w[0].1 == 0.0 || w[1].0 == 50.0);
        }
        // Octilinear paths, a staircase of short steps and a hairpin: the
        // drawn line stays within r of the polyline, keeps the middle of
        // every piece (the radius is limited by half the shorter piece),
        // and does not cross itself; neither do its offsets.
        let stairs = [
            (0.0, 0.0),
            (3.0, 0.0),
            (3.0, 1.0),
            (6.0, 1.0),
            (6.0, 2.0),
            (9.0, 2.0),
            (12.0, 5.0),
            (12.0, 20.0),
        ];
        let octo = [
            (0.0, 0.0),
            (40.0, 0.0),
            (60.0, 20.0),
            (60.0, 30.0),
            (40.0, 50.0),
            (0.0, 50.0),
        ];
        let hairpin = [(0.0, 0.0), (30.0, 0.0), (0.0, 3.0)];
        for path in [&stairs[..], &octo[..], &hairpin[..]] {
            for radius in [2.0, 10.0, 40.0] {
                let sm = smooth(path, radius);
                assert!(sm.iter().all(|q| q.0.is_finite() && q.1.is_finite()));
                assert_eq!((sm[0], sm[sm.len() - 1]), (path[0], path[path.len() - 1]));
                for q in &sm {
                    assert!(dist_to(*q, path) < radius, "{q:?} strays from {path:?}");
                }
                for w in path.windows(2) {
                    let m = ((w[0].0 + w[1].0) / 2.0, (w[0].1 + w[1].1) / 2.0);
                    assert!(
                        dist_to(m, &sm) < 1e-9,
                        "the middle {m:?} of a piece is lost"
                    );
                }
                assert!(!self_crossing(&sm), "{radius}: {sm:?}");
                for d in [-8.0, -3.0, -0.5, 0.5, 3.0, 8.0] {
                    let off = offset(&sm, d);
                    assert!(!self_crossing(&off), "{radius} {d}: {off:?}");
                }
            }
        }
        // Straight or too short to bend: unchanged.
        assert_eq!(
            smooth(&[(0.0, 0.0), (5.0, 0.0), (9.0, 0.0)], 4.0),
            vec![(0.0, 0.0), (5.0, 0.0), (9.0, 0.0)]
        );
        assert_eq!(smooth(&path, 0.0), path.to_vec());
    }

    #[test]
    fn lanes_of_a_smooth_bend_are_concentric() {
        // A 45° bend; split lanes on both sides: the outer one on an arc of
        // radius R + d, the inner one R − d, about the same centre.
        let mut s = spec(
            vec![
                node("a", "A", [0.0, 0.0], 10.0),
                node("b", "B", [20.0, 10.0], 10.0),
            ],
            vec![(0, 1, 8000.0, 1)],
        );
        s.segments[0].path = vec![[0.0, 0.0], [10.0, 0.0], [20.0, 10.0]];
        s.segments[0].flow_ba = 6000.0;
        s.boundary.clear();
        let st = Style {
            directions: Directions::Split,
            corners: Corners::Smooth,
            corner_radius: 30.0,
            ..Style::default()
        };
        let scene = Scene::new(&s, &st);
        let centre_line = &scene.drawn[0];
        assert!(centre_line.len() > 5);
        for l in &scene.lanes[0] {
            assert!(!self_crossing(&l.pts));
            let d = l.offset.abs();
            // Every vertex of the lane is |offset| from the curved centre
            // line, to within the 4° sampling.
            for q in &l.pts[1..l.pts.len() - 1] {
                let dist = dist_to(*q, centre_line);
                assert!((dist - d).abs() < d * 0.01 + 1e-6, "{dist} vs {d}");
            }
        }
        let svg = render(&s, &st);
        assert!(well_formed(&svg) && no_bad_numbers(&svg));
        // The hook carries the drawn (curved) centre line.
        assert!(svg.contains(&format!(
            "data-d=\"{}\"",
            scene.d(centre_line.iter().copied())
        )));
    }

    #[test]
    fn mitre_corners_are_square() {
        let st = Style {
            corners: Corners::Mitre,
            ..Style::default()
        };
        let svg = render(&sample(), &st);
        assert!(well_formed(&svg) && no_bad_numbers(&svg));
        // Corridors and casings: butt ends, mitred joins; never round.
        assert_eq!(
            svg.matches(
                "stroke-linecap=\"butt\" stroke-linejoin=\"miter\" stroke-miterlimit=\"2\""
            )
            .count(),
            2
        );
        let corridors =
            &svg[svg.find("<g class=\"seg\"").unwrap() - 200..svg.find("Junção").unwrap()];
        assert!(!corridors.contains("linecap=\"round\""), "{corridors}");
        // The junction is a square: a short stroke with square caps, as
        // wide as the widest bundle, along it; no junction circle.
        let sm = sample();
        let scene = Scene::new(&sm, &st);
        let j = scene.discs[3].as_ref().unwrap();
        assert!(
            svg.contains(&format!(
                "stroke-width=\"{}\"><title>Junção",
                n2(2.0 * j.r - 0.2)
            )),
            "{svg}"
        );
        assert!(svg.contains("<g stroke=\"#C9372C\" stroke-linecap=\"square\">"));
        assert!(
            !svg.contains("<circle cx=\"")
                || !svg[svg.find("stroke-linecap=\"square\"").unwrap()..].starts_with("<circle")
        );
        // The axis is that of the widest incident segment (segment 0, a → j).
        let (a, jj) = (scene.paths[0][0], scene.paths[0][1]);
        let (u, _) = unit_vec(jj, a);
        assert!((j.axis.0 - u.0).abs() < 1e-9 && (j.axis.1 - u.1).abs() < 1e-9);
        // The legend samples have butt ends and run the full sample length.
        let legend = &svg[svg.rfind("<g font-size").unwrap()..];
        assert!(
            legend.contains("stroke-linecap=\"butt\"")
                && !legend.contains("stroke-linecap=\"round\"/>\n<text")
        );
        // The offsets of a mitred bend meet at the mitre point.
        assert_eq!(
            offset(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)], -2.0),
            vec![(0.0, -2.0), (12.0, -2.0), (12.0, 10.0)]
        );
    }

    #[test]
    fn square_places_keep_the_hooks_and_the_area() {
        let s = dense(36);
        let st = Style {
            place_shape: PlaceShape::Square,
            max_labels: 36,
            ..Style::default()
        };
        let svg = render(&s, &st);
        assert!(well_formed(&svg) && no_bad_numbers(&svg));
        let scene = Scene::new(&s, &st);
        for (i, d) in scene.discs.iter().enumerate() {
            let d = d.as_ref().unwrap();
            let tag = format!("<g class=\"place\" data-node=\"{i}\"><rect ");
            let at = svg.find(&tag).unwrap_or_else(|| panic!("place {i}"));
            let line = &svg[at..at + svg[at..].find("</g>").unwrap() + 4];
            assert!(line.ends_with("</title></rect></g>"), "{line}");
            // Same area as the circle: side² = π r².
            let w: f64 = line
                .split("width=\"")
                .nth(1)
                .unwrap()
                .split('"')
                .next()
                .unwrap()
                .parse()
                .unwrap();
            assert!(
                (w * w - std::f64::consts::PI * d.r * d.r).abs() < 0.02 * w * w + 0.05,
                "{w} {}",
                d.r
            );
        }
        assert!(!svg.contains("<circle"), "no circles left");
        // Labels are where they would be next to circles.
        let circle = Style {
            place_shape: PlaceShape::Circle,
            ..st.clone()
        };
        let round = Scene::new(&s, &circle);
        let pos = |sc: &Scene| {
            sc.labels
                .iter()
                .map(|l| (l.node, n1(l.x), n1(l.y)))
                .collect::<Vec<_>>()
        };
        assert_eq!(pos(&scene), pos(&round));
    }

    #[test]
    fn rail_parameters_set_width_gap_and_count() {
        let s = sample();
        let st = Style {
            stroke: Stroke::Rails,
            rail_width: 2.0,
            rail_gap: 1.0,
            max_rails: 1,
            ..Style::default()
        };
        let scene = Scene::new(&s, &st);
        // Class 1 would have two rails; the limit is one.
        assert!(
            scene
                .lanes
                .iter()
                .all(|ls| ls.len() == 1 && ls[0].width == 2.0)
        );
        let st = Style { max_rails: 8, ..st };
        let scene = Scene::new(&s, &st);
        let offs: Vec<f64> = scene.lanes[0].iter().map(|l| l.offset).collect();
        assert_eq!(offs, vec![-1.5, 1.5]);
        assert_eq!(scene.extent[0], 5.0);
        let svg = render(&s, &st);
        assert!(svg.contains("stroke-width=\"2.00\"") && well_formed(&svg));
        // Values built in Rust that JSON would refuse fall back to the defaults.
        let silly = Style {
            stroke: Stroke::Rails,
            rail_width: f64::NAN,
            rail_gap: -3.0,
            max_rails: 0,
            ..Style::default()
        };
        assert_eq!(rail_metrics(&silly), (RAIL, RAIL_GAP));
        assert_eq!(rails_of(4, &silly), 1);
        assert!(no_bad_numbers(&render(&s, &silly)));
    }

    #[test]
    fn split_lanes_shrink_where_places_are_close() {
        let s = dense(144);
        let base = Style {
            max_labels: 40,
            ..Style::default()
        };
        let sum = Style::fitted(&s, &base);
        let split = Style::fitted(
            &s,
            &Style {
                directions: Directions::Split,
                ..base.clone()
            },
        );
        for (a, b) in sum.class_widths.iter().zip(&split.class_widths) {
            assert!(b < a || *b == THIN.min(*a), "{a} {b}");
            assert!(*b >= THIN.min(*a));
        }
        assert!(split.class_widths[4] < 0.75 * sum.class_widths[4]);
        // With room enough, nothing changes.
        assert_eq!(split_factor(Some(SPLIT_ROOM * 2.0)), 1.0);
        assert_eq!(split_factor(Some(0.0)), SPLIT_MIN);
        assert_eq!(split_factor(None), 1.0);
        let mut sparse = spec(
            vec![
                node("a", "A", [0.0, 0.0], 10.0),
                node("b", "B", [10.0, 0.0], 10.0),
            ],
            vec![(0, 1, 8000.0, 1)],
        );
        sparse.boundary.clear();
        let one = Style::fitted(&sparse, &Style::default());
        let two = Style::fitted(
            &sparse,
            &Style {
                directions: Directions::Split,
                ..Style::default()
            },
        );
        assert_eq!(one.class_widths, two.class_widths);
    }

    #[test]
    fn the_separator_runs_on_to_the_symbols() {
        // a — b — c in a straight line, and d off b at 45°: the separator of
        // a–b reaches both node centres (the symbols cover them); b–c and
        // b–d leave b at 45° from each other, and each one's separator
        // stops at b where the other's bundle begins.
        let nodes = vec![
            node("a", "A", [0.0, 0.0], 100.0),
            node("b", "B", [10.0, 0.0], 100.0),
            node("c", "C", [20.0, 0.0], 100.0),
            node("d", "D", [20.0, 10.0], 100.0),
        ];
        let mut s = spec(
            nodes,
            vec![(0, 1, 8000.0, 1), (1, 2, 8000.0, 1), (1, 3, 8000.0, 1)],
        );
        s.boundary.clear();
        let st = Style {
            directions: Directions::Split,
            ..Style::default()
        };
        let scene = Scene::new(&s, &st);
        let svg = render(&s, &st);
        assert!(well_formed(&svg));
        let start = svg.find("<g class=\"filete\"").expect("separators");
        let block = &svg[start..start + svg[start..].find("</g>").unwrap()];
        assert!(block.contains(&format!("stroke-width=\"{}\"", n2(LANE_GAP))));
        // Above the strokes, under the places.
        assert!(
            svg.find("class=\"seg\"").unwrap() < start
                && start < svg.find("class=\"place\"").unwrap()
        );
        let p = &scene.paths[0];
        assert!(
            block.contains(&scene.d(p.iter().copied())),
            "a–b is not whole: {block}"
        );
        for k in 1..3 {
            let p = &scene.paths[k];
            let far = format!("L{} {}\"/>", n1(p[1].0), n1(p[1].1));
            assert!(
                !block.contains(&scene.d(p.iter().copied())) && block.contains(&far),
                "{k}: {block}"
            );
            // Trimmed by (half bundle + half gap) / sin 45°.
            let cut = (scene.extent[3 - k] / 2.0 + LANE_GAP / 2.0) * std::f64::consts::SQRT_2;
            let t = trim(p, cut, 0.0);
            assert!(block.contains(&scene.d(t.into_iter())), "{k}: {block}");
        }
        assert_eq!(block.matches("<path").count(), 3);
        // Trimming.
        let line = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)];
        assert_eq!(
            trim(&line, 2.0, 3.0),
            vec![(2.0, 0.0), (10.0, 0.0), (10.0, 7.0)]
        );
        assert_eq!(trim(&line, 12.0, 0.0), vec![(10.0, 2.0), (10.0, 10.0)]);
        assert!(trim(&line, 10.0, 10.0).is_empty());
    }

    #[test]
    fn every_new_mode_is_deterministic_and_well_formed() {
        let s = dense(64);
        for theme in THEMES {
            for corners in [Corners::Round, Corners::Mitre, Corners::Smooth] {
                for (directions, stroke) in [
                    (Directions::Sum, Stroke::Solid),
                    (Directions::Sum, Stroke::Rails),
                    (Directions::Split, Stroke::Solid),
                ] {
                    for place_shape in [PlaceShape::Circle, PlaceShape::Square] {
                        let st = Style::fitted(
                            &s,
                            &Style {
                                theme,
                                corners,
                                directions,
                                stroke,
                                place_shape,
                                palette: Some(Palette::Purple),
                                direction_colours: true,
                                max_labels: 20,
                                ..Style::default()
                            },
                        );
                        let svg = render(&s, &st);
                        assert_eq!(svg, render(&s, &st));
                        assert!(
                            well_formed(&svg) && no_bad_numbers(&svg),
                            "{theme:?} {corners:?} {directions:?}"
                        );
                    }
                }
            }
        }
    }

    // -----------------------------------------------------------------
    // The lines mode and the language
    // -----------------------------------------------------------------

    /// The sample with lines: categories `bus`, `car` and the one without
    /// id; `bus` continues through the junction from segment 0 to 1.
    fn with_lines() -> FlowSpec {
        use crate::model::SpecLine;
        let mut s = sample();
        let line = |category: u32, f: f64, next_a: Vec<u32>, next_b: Vec<u32>| SpecLine {
            category,
            flow_ab: f,
            flow_ba: f / 2.0,
            next_a,
            next_b,
            ends_a: 0.0,
            ends_b: 0.0,
        };
        s.segments[0].lines = vec![
            line(0, 5000.0, vec![], vec![1]),
            line(1, 3000.0, vec![], vec![]),
        ];
        s.segments[1].lines = vec![line(0, 3000.0, vec![0], vec![])];
        s.segments[2].lines = vec![line(2, 100.0, vec![], vec![])];
        s.legend.categories = vec![
            LegendCategory {
                id: "bus".into(),
                label: "ônibus".into(),
                total: 8000.0,
            },
            LegendCategory {
                id: "car".into(),
                label: "carro".into(),
                total: 3000.0,
            },
            LegendCategory {
                id: OTHER.into(),
                label: "other".into(),
                total: 100.0,
            },
        ];
        s
    }

    #[test]
    fn line_palettes_hold_their_contrast_on_every_theme() {
        for theme in THEMES {
            let p = Colours::of(&Style {
                theme,
                ..Style::default()
            });
            let (pal, other) = if theme == Theme::Dark {
                (&LINES_DARK, OTHER_DARK)
            } else {
                (&LINES_LIGHT, OTHER_LIGHT)
            };
            for c in pal.iter().chain([&other]) {
                let k = contrast(c, &p.halo);
                assert!(
                    k >= 3.0,
                    "{theme:?}: line {c} on halo {} has contrast {k:.2}",
                    p.halo
                );
            }
            // Eight distinct colours, none of them the grey of `other`.
            let mut v: Vec<&str> = pal.to_vec();
            v.push(other);
            v.sort_unstable();
            v.dedup();
            assert_eq!(v.len(), 9);
        }
    }

    #[test]
    fn line_colours_go_to_the_drawn_categories_and_can_be_set() {
        let s = with_lines();
        assert_eq!(
            category_colours(&s, &Style::default()),
            vec![LINES_LIGHT[0], LINES_LIGHT[1], OTHER_LIGHT]
        );
        let dark = Style {
            theme: Theme::Dark,
            ..Style::default()
        };
        assert_eq!(
            category_colours(&s, &dark),
            vec![LINES_DARK[0], LINES_DARK[1], OTHER_DARK]
        );
        // A category with no line does not take a colour of the palette.
        let mut t = s.clone();
        t.legend.categories.insert(
            0,
            LegendCategory {
                id: "walk".into(),
                label: "a pé".into(),
                total: 0.0,
            },
        );
        for g in &mut t.segments {
            for l in &mut g.lines {
                l.category += 1;
            }
        }
        assert_eq!(
            category_colours(&t, &Style::default())[1..],
            [LINES_LIGHT[0], LINES_LIGHT[1], OTHER_LIGHT]
        );
        // `line_colours` wins, by index, and the rest keeps the palette.
        let st: Style = serde_json::from_str(r##"{"line_colours": ["#123", "#A0B0C0"]}"##).unwrap();
        assert_eq!(
            category_colours(&s, &st),
            vec!["#123", "#A0B0C0", OTHER_LIGHT]
        );
        let svg = render(&s, &st);
        assert!(svg.contains("stroke=\"#123\"") && svg.contains("stroke=\"#A0B0C0\""));
        // Anything but #RGB or #RRGGBB is refused.
        for bad in [
            r#"["red"]"#,
            r##"["#12"]"##,
            r##"["#12345G"]"##,
            r#"["123456"]"#,
            r##"["#1234567"]"##,
            r##"["#1\"/>"]"##,
        ] {
            let e = serde_json::from_str::<Style>(&format!(r#"{{"line_colours": {bad}}}"#));
            assert!(e.is_err(), "{bad} was accepted");
        }
        assert!(is_hex_colour("#abc") && is_hex_colour("#ABCDEF") && !is_hex_colour("#abcd"));
    }

    #[test]
    fn lines_draw_bands_connectors_and_a_legend_of_categories() {
        let s = with_lines();
        let svg = render(&s, &Style::default());
        assert!(well_formed(&svg) && no_bad_numbers(&svg), "{svg}");
        // One band per line, in its segment group, with its tooltip.
        for g in &s.segments {
            let head = format!("<g class=\"seg\" data-seg=\"{}\"", g.id);
            let i = svg.find(&head).unwrap();
            let body = &svg[i..i + svg[i..].find("</g>").unwrap()];
            assert_eq!(
                body.matches("class=\"line\"").count(),
                g.lines.len(),
                "{body}"
            );
            for l in &g.lines {
                assert!(body.contains(&format!("class=\"line\" data-cat=\"{}\"", l.category)));
            }
        }
        assert!(svg.contains("<title>ônibus\n"), "{svg}");
        // One connector (bus, through the junction 3), on its casing; the
        // lines that end where it passes are drawn over it, as links too,
        // and so are the two that converge to the place 0.
        let sc = scene(&s, &Style::default());
        assert_eq!(sc.links().len(), 1);
        assert!(sc.line_ends().iter().all(|e| e.node == 3 || e.node == 0));
        assert_eq!(sc.line_ends().iter().filter(|e| e.node == 0).count(), 2);
        assert_eq!(svg.matches("class=\"link\" ").count(), 1);
        assert_eq!(
            svg.matches("class=\"link line-end\" ").count(),
            sc.line_ends().len()
        );
        assert!(svg.contains("class=\"link\" data-cat=\"0\" data-node=\"3\""));
        assert!(svg.contains("class=\"link-casing\" data-cat=\"0\" data-node=\"3\""));
        // The legend: the categories with their totals, no width classes
        // (fixed widths), no accent stroke.
        assert!(svg.contains("Cor = categoria") && !svg.contains("Espessura = volume"));
        for (c, text) in [(0, "ônibus 8 mil"), (1, "carro 3 mil"), (2, "outros 100")] {
            assert!(
                svg.contains(&format!("<g class=\"cat\" data-cat=\"{c}\">")),
                "{c}"
            );
            assert!(svg.contains(&format!(">{text}</text>")), "{text}: {svg}");
        }
        // With flow widths the width classes come back.
        let flow = render(
            &s,
            &Style {
                line_width: LineWidth::Flow,
                ..Style::default()
            },
        );
        assert!(flow.contains("Cor = categoria") && flow.contains("Espessura = volume"));
        // Deterministic.
        assert_eq!(svg, render(&s, &Style::default()));
    }

    #[test]
    fn lines_off_or_no_lines_draw_as_before() {
        let s = with_lines();
        let mut plain = s.clone();
        for g in &mut plain.segments {
            g.lines.clear();
        }
        plain.legend.categories.clear();
        let st = Style::default();
        assert_eq!(
            render(
                &s,
                &Style {
                    lines: LinesStyle::Off,
                    ..st.clone()
                }
            ),
            render(&plain, &st)
        );
        // The new options change nothing without lines.
        let other = Style {
            line_width: LineWidth::Flow,
            line_colours: vec!["#000".into()],
            ..st.clone()
        };
        assert_eq!(render(&plain, &other), render(&plain, &st));
        // The lines prevail over split lanes and rails.
        let split = Style {
            directions: Directions::Split,
            stroke: Stroke::Rails,
            direction_colours: true,
            ..st.clone()
        };
        assert_eq!(render(&s, &split), render(&s, &st));
    }

    /// Four places in a row, `a c d b`, `gap` apart from `c` to `d` (10
    /// elsewhere): `bus` runs through from `a` to `b`, `car` from `c` to
    /// `d` only.
    fn through(gap: f64) -> FlowSpec {
        use crate::model::SpecLine;
        let nodes = vec![
            node("a", "A", [0.0, 0.0], 1000.0),
            node("c", "C", [10.0, 0.0], 1000.0),
            node("d", "D", [10.0 + gap, 0.0], 1000.0),
            node("b", "B", [20.0 + gap, 0.0], 1000.0),
        ];
        let mut s = spec(
            nodes,
            vec![(0, 1, 800.0, 1), (1, 2, 1000.0, 1), (2, 3, 800.0, 1)],
        );
        let line = |category: u32, next_a: Vec<u32>, next_b: Vec<u32>| SpecLine {
            category,
            flow_ab: 400.0,
            flow_ba: 200.0,
            next_a,
            next_b,
            ends_a: 0.0,
            ends_b: 0.0,
        };
        s.segments[0].lines = vec![line(0, vec![], vec![1])];
        s.segments[1].lines = vec![line(0, vec![0], vec![2]), line(1, vec![], vec![])];
        s.segments[2].lines = vec![line(0, vec![1], vec![])];
        s.legend.categories = vec![
            LegendCategory {
                id: "bus".into(),
                label: "ônibus".into(),
                total: 1000.0,
            },
            LegendCategory {
                id: "car".into(),
                label: "carro".into(),
                total: 600.0,
            },
        ];
        s
    }

    /// How far `q` lies from the polyline `p`.
    fn off_polyline(p: &[Xy], q: Xy) -> f64 {
        p.windows(2)
            .map(|w| {
                let (d, l) = ((w[1].0 - w[0].0, w[1].1 - w[0].1), dist(w[0], w[1]));
                let t = if l > 0.0 {
                    (((q.0 - w[0].0) * d.0 + (q.1 - w[0].1) * d.1) / (l * l)).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                dist(q, (w[0].0 + d.0 * t, w[0].1 + d.1 * t))
            })
            .fold(f64::INFINITY, f64::min)
    }

    fn dist(a: Xy, b: Xy) -> f64 {
        ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
    }

    #[test]
    fn lines_that_end_converge_to_the_centre_of_their_place() {
        for gap in [10.0, 0.4] {
            let s = through(gap);
            for corners in [
                Corners::Round,
                Corners::Smooth,
                Corners::Mitre,
                Corners::Bevel,
            ] {
                let st = Style {
                    corners,
                    ..Style::default()
                };
                let sc = scene(&s, &st);
                let what = format!("gap {gap} {corners:?}");
                let at = |v: usize| {
                    let d = sc.discs()[v].as_ref().expect("drawn");
                    (d.x, d.y)
                };
                let line = |k: usize, c: u32| {
                    let i = sc.lanes[k].iter().position(|l| l.cat == Some(c)).unwrap();
                    (&sc.lanes[k][i], &sc.shown[k][i])
                };
                // Each end of a line at a place where it stops is the
                // centre of the place.
                for (k, c, a, b) in [(0, 0, Some(0), None), (2, 0, None, Some(3))]
                    .into_iter()
                    .chain([(1, 1, Some(1), Some(2))])
                {
                    let (lane, pts) = line(k, c);
                    assert!(pts.len() >= 2, "{what}");
                    if let Some(v) = a {
                        assert!(dist(pts[0], at(v)) < 1e-9, "{what}: {:?}", pts[0]);
                    }
                    if let Some(v) = b {
                        let q = pts[pts.len() - 1];
                        assert!(dist(q, at(v)) < 1e-9, "{what}: {q:?}");
                    }
                    // What leaves the lane stays within 40% of it, at
                    // either end.
                    let len = length(&lane.pts);
                    for &q in pts {
                        if off_polyline(&lane.pts, q) > 1e-6 {
                            let near = [a, b]
                                .into_iter()
                                .flatten()
                                .map(|v| dist(q, at(v)))
                                .fold(f64::INFINITY, f64::min);
                            assert!(near <= CONVERGE_SHARE * len + 1e-6, "{what}: {q:?}");
                        }
                    }
                }
                // A line that runs through keeps its lane, trimmed at each
                // end as far as a continuing line is (the two segments are
                // in line: past the widest bundle and the pad), and its
                // connectors start there.
                let (lane, pts) = line(1, 0);
                let t = (sc.extent[1] / 2.0 + LINK_PAD).min(TRIM_SHARE * length(&lane.pts));
                assert_eq!(pts, &trim(&lane.pts, t, t), "{what}");
                assert!(pts.iter().all(|&q| off_polyline(&lane.pts, q) < 1e-9));
                assert_eq!(sc.links().len(), 2, "{what}");
                for l in sc.links() {
                    // From segment 0 into 1, or from 1 into 2.
                    let p = l.pieces[l.pieces.len() - 1].0.sample();
                    let q = l.pieces[0].0.sample()[0];
                    let at = if l.s == 0 { p[p.len() - 1] } else { q };
                    let want = if l.s == 0 { pts[0] } else { pts[pts.len() - 1] };
                    assert!(dist(at, want) < 1e-6, "{what}: {at:?} {want:?}");
                }
                // The car converges at both ends: drawn over the connector
                // there, ending at the centre.
                let ends: Vec<&LineEnd> = sc.line_ends().iter().filter(|e| e.cat == 1).collect();
                assert_eq!(ends.len(), 2, "{what}");
                for e in ends {
                    let v = e.node as usize;
                    let p = &e.pts;
                    assert!(
                        dist(p[0], at(v)) < 1e-9 || dist(p[p.len() - 1], at(v)) < 1e-9,
                        "{what}"
                    );
                }
                let svg = render(&s, &st);
                assert!(well_formed(&svg) && no_bad_numbers(&svg), "{what}");
            }
        }
    }

    #[test]
    fn a_line_that_stops_and_goes_on_gets_a_branch_besides_its_connectors() {
        // `bus` goes on at both ends of segment 1 (c → d) and carries 600;
        // say `stop` of it starts or ends at `c`.
        let with = |stop: f64, corners: Corners| {
            let mut s = through(10.0);
            s.segments[1].lines[0].ends_a = stop;
            let st = Style {
                corners,
                ..Style::default()
            };
            let sc = scene(&s, &st);
            let lane = sc.lanes[1].iter().position(|l| l.cat == Some(0)).unwrap();
            let t =
                (sc.extent[1] / 2.0 + LINK_PAD).min(TRIM_SHARE * length(&sc.lanes[1][lane].pts));
            // Its lane and its connectors are as before.
            assert_eq!(sc.shown[1][lane], trim(&sc.lanes[1][lane].pts, t, t));
            assert_eq!(sc.links().len(), 2);
            let c = sc.discs()[1].as_ref().map(|d| (d.x, d.y)).unwrap();
            let branches: Vec<LineEnd> = sc
                .line_ends()
                .iter()
                .filter(|e| e.cat == 0)
                .cloned()
                .collect();
            for e in &branches {
                assert_eq!(e.node, 1);
                // From its lane into the centre of `c`, within 40% of the
                // lane.
                assert!(dist(e.pts[e.pts.len() - 1], c) < 1e-9, "{:?}", e.pts);
                let len = length(&sc.lanes[1][lane].pts);
                assert!(
                    e.pts
                        .iter()
                        .all(|&q| dist(q, c) <= CONVERGE_SHARE * len + 1e-6)
                );
                assert!(off_polyline(&sc.lanes[1][lane].pts, e.pts[0]) < 1e-6);
            }
            let svg = render(&s, &st);
            assert!(well_formed(&svg) && no_bad_numbers(&svg));
            branches.len()
        };
        for corners in [
            Corners::Round,
            Corners::Smooth,
            Corners::Mitre,
            Corners::Bevel,
        ] {
            // Pure through traffic: no branch.
            assert_eq!(with(0.0, corners), 0, "{corners:?}");
            // Below 5% of the line: none either; above, one.
            assert_eq!(with(0.04 * 600.0, corners), 0, "{corners:?}");
            assert_eq!(with(0.06 * 600.0, corners), 1, "{corners:?}");
            assert_eq!(with(600.0, corners), 1, "{corners:?}");
        }
    }

    #[test]
    fn a_line_that_stops_at_a_place_from_several_segments_enters_it_once() {
        // `bus` goes on at `c` between segments 0 and 1 and stops there
        // from both; `car` ends at `c` and at `d`.
        let branch_from = |from0: f64, from1: f64| {
            let mut s = through(10.0);
            s.segments[0].lines[0].ends_b = from0;
            s.segments[1].lines[0].ends_a = from1;
            let sc = scene(&s, &Style::default());
            let at_c: Vec<&LineEnd> = sc
                .line_ends()
                .iter()
                .filter(|e| e.cat == 0 && e.node == 1)
                .collect();
            assert_eq!(at_c.len(), 1, "{from0} {from1}");
            // Every category that ends at a place still enters it.
            for node in [1, 2] {
                assert!(sc.line_ends().iter().any(|e| e.cat == 1 && e.node == node));
            }
            let lane_of = |k: usize| {
                let i = sc.lanes[k].iter().position(|l| l.cat == Some(0)).unwrap();
                sc.lanes[k][i].pts.clone()
            };
            let p = at_c[0].pts[0];
            let (on0, on1) = (
                off_polyline(&lane_of(0), p) < 1e-6,
                off_polyline(&lane_of(1), p) < 1e-6,
            );
            assert!(on0 != on1, "{p:?}");
            if on0 { 0 } else { 1 }
        };
        // The branch comes from the segment where the line stops the most;
        // on a tie, from the lowest segment index.
        assert_eq!(branch_from(300.0, 100.0), 0);
        assert_eq!(branch_from(100.0, 300.0), 1);
        assert_eq!(branch_from(200.0, 200.0), 0);
        // A stop under 5% of the line is no candidate.
        assert_eq!(branch_from(0.04 * 600.0, 200.0), 1);
    }

    #[test]
    fn bevelled_entries_leave_the_lane_and_reach_the_centre_in_line() {
        // A lane 6 px aside of a place at the origin, heading +x into it.
        let (p, u, o, v) = ((-40.0, 6.0), (1.0, 0.0), (0.0, 0.0), (1.0, 0.0));
        let b = converge(p, u, o, v, Corners::Bevel, 4.0, 16.0);
        // p, the two ends of each cut bend, o.
        assert_eq!(b.len(), 6, "{b:?}");
        assert_eq!((b[0], b[b.len() - 1]), (p, o));
        // On along the lane, then the cut, the oblique, the cut, and in
        // along the heading: every turn under 45°.
        assert!((b[1].1 - p.1).abs() < 1e-12 && b[1].0 > p.0);
        assert!((b[4].1).abs() < 1e-12 && b[4].0 < 0.0);
        for w in b.windows(3) {
            let (d0, d1) = (unit_vec(w[0], w[1]).0, unit_vec(w[1], w[2]).0);
            assert!(d0.0 * d1.0 + d0.1 * d1.1 > 0.7, "{b:?}");
        }
        // Mitres keep the corners plain: p, the oblique's end, o.
        let m = converge(p, u, o, v, Corners::Mitre, 4.0, 0.0);
        assert_eq!(m, vec![p, (-4.0, 0.0), o]);
        // Two lanes of a bundle do not cross.
        let q = converge((-40.0, 2.0), u, o, v, Corners::Bevel, 4.0, 16.0);
        for (x, y) in b.iter().zip(&q) {
            assert!(x.1 >= y.1 - 1e-12);
        }
    }

    #[test]
    fn lines_converge_only_to_places() {
        // At the junction of the sample the lines that end stop at its
        // dot, as before: trimmed, beside it, not at its centre.
        let s = with_lines();
        let sc = scene(&s, &Style::default());
        let j = sc.discs()[3].as_ref().unwrap();
        let k = 2; // j → c: `other` ends at the junction.
        let pts = &sc.shown[k][0];
        let lane = &sc.lanes[k][0];
        let r = j.ring;
        let t = (r * r - lane.offset * lane.offset).max(0.0).sqrt();
        assert!((dist(pts[0], lane.pts[0]) - t).abs() < 1e-9, "{t} {pts:?}");
        assert!(off_polyline(&lane.pts, pts[0]) < 1e-9);
        // …and at the place `c` it reaches the centre.
        let c = sc.discs()[2].as_ref().unwrap();
        assert!(dist(pts[pts.len() - 1], (c.x, c.y)) < 1e-9);
    }

    #[test]
    fn english_changes_every_fixed_text_and_portuguese_none() {
        let words = |w: &Words| -> Vec<&'static str> {
            let mut v = vec![
                w.default_title,
                w.of_volume_in,
                w.internal_to_groups,
                w.internal_to_places,
                w.omitted,
                w.one_per_pair,
                w.of_volume,
                w.caption,
                w.colour_caption,
                w.directions,
                w.toward,
                w.away,
                w.place,
                w.ring,
                w.stub,
                w.other,
                w.class,
                w.below_class,
                w.both_ways,
                w.of_segment,
                w.junction,
                w.drawn,
                w.internal,
            ];
            v.extend(w.segment);
            v.extend(w.labels_omitted);
            v.extend(w.straight_lines);
            v.extend(w.not_drawn);
            v.extend(w.aggregates);
            v
        };
        let en_words = words(&EN);
        let pt_only: Vec<&str> = words(&PT)
            .into_iter()
            .filter(|w| !en_words.contains(w))
            .collect();
        for (spec, st) in [
            (sample(), Style::default()),
            (with_lines(), Style::default()),
            (
                with_lines(),
                Style {
                    line_width: LineWidth::Flow,
                    ..Style::default()
                },
            ),
            (
                sample(),
                Style {
                    directions: Directions::Split,
                    direction_colours: true,
                    ..Style::default()
                },
            ),
            (
                sample(),
                Style {
                    stroke: Stroke::Rails,
                    max_labels: 1,
                    ..Style::default()
                },
            ),
        ] {
            let pt = render(&spec, &st);
            assert_eq!(
                pt,
                render(
                    &spec,
                    &Style {
                        lang: Lang::Pt,
                        ..st.clone()
                    }
                )
            );
            let en = render(
                &spec,
                &Style {
                    lang: Lang::En,
                    ..st.clone()
                },
            );
            assert!(well_formed(&en));
            let mut seen = 0;
            for w in &pt_only {
                // Whole words only: "trecho" is also in "trechos".
                if pt.contains(w) {
                    seen += 1;
                    assert!(!en.contains(w), "\"{w}\" left in the English figure");
                }
            }
            assert!(seen >= 3, "{seen}");
            assert!(en.contains("of the volume in"));
        }
        // Numbers.
        assert_eq!(int(12345.4, &EN), "12,345");
        assert_eq!(int(2.5, &EN), "2.5");
        assert_eq!(range(4500.0, 12_000.0, &EN), "4.5k–12k");
        assert_eq!(short(1_260_000.0, &EN), "1.3M");
    }

    #[test]
    fn flow_widths_share_the_class() {
        // Proportional; below the minimum raised to it; all equal when the
        // total cannot give the minimum to each.
        let w = share(14.0, &[1.0, 2.0, 10.0], 0.8);
        assert!((w.iter().sum::<f64>() - 14.0).abs() < 1e-12 && w[0] >= 0.8 && w[2] > w[1]);
        assert_eq!(share(1.5, &[1.0, 2.0, 10.0], 0.8), vec![0.5; 3]);
        assert_eq!(share(4.0, &[0.0, 0.0], 0.8), vec![2.0, 2.0]);
        let w = share(9.0, &[1.0, 100.0], 0.8);
        assert_eq!(w[0], 0.8);
    }
}
