// milk — the interactive layer of the flow map page.
//
// Plain JavaScript, no library, no network. It reads the data block
// (`#milk-data`, see chapter 11 of the Rust crate) and hooks into the
// figures only through `g.seg[data-seg]`, `g.place[data-node]`,
// `text.label[data-node]`, `.leader[data-node]` and `.leader-casing[data-node]`. Text from the data is
// always inserted with `textContent`.
(function () {
  'use strict';

  var SVGNS = 'http://www.w3.org/2000/svg';
  var D = JSON.parse(document.getElementById('milk-data').textContent);
  var N = D.nodes.label.length;
  var S = D.segs.a.length;
  var P = D.pairs.o.length;
  var TOP = 10;
  var MAX_K = 40;
  // In the lines mode: the categories, and the lines of each segment.
  var C = D.cats ? D.cats.label.length : 0;
  var LINES = D.segs.lines || null;

  // -------------------------------------------------------------- words

  // Every text the script writes, by language (`lang` in the data block).
  var WORDS = {
    pt: {
      locale: 'pt-BR',
      startHere: 'Começam aqui', endHere: 'Terminam aqui', internal: 'Interno', notDrawn: 'Não desenhado',
      startHereLc: 'começam aqui', endHereLc: 'terminam aqui', internalLc: 'interno', notDrawnLc: 'não desenhado',
      group: function (m) { return 'Grupo de ' + m + ' lugares'; },
      groupOf: function (m, names, more) { return 'Grupo de ' + m + ': ' + names + (more ? ' e mais ' + more : ''); },
      clickPlace: 'Clique para ver só os fluxos deste lugar.',
      segment: 'Trecho', total: 'Total', classOf: function (c, n) { return c + ' de ' + n; }, klass: 'Classe',
      pairsThrough: 'Pares que passam', toOrFrom: function (n) { return 'De ou para ' + n; },
      ofFocusSeg: 'Dos pares do trecho em foco',
      topLinks: 'Principais ligações (ida e volta)', topPairs: 'Maiores pares que passam',
      ofDrawn: 'Do volume desenhado', others: function (n) { return 'e mais ' + n; },
      close: 'Fechar', closeLabel: 'Fechar o foco (Esc)', none: 'Nenhum.',
      cover: function (shown, n, share, what) {
        return (shown < n ? 'Os ' + shown + ' maiores de ' + n : (n === 1 ? 'O único' : 'Todos os ' + n)) + ' somam ' + share + ' ' + what + '.';
      },
      widthNote: 'A largura de cada trecho mostra só o volume deste lugar, nas classes da legenda.',
      mainDest: 'Principais destinos', fromHere: 'do que sai daqui',
      mainOrig: 'Principais origens', toHere: 'do que chega aqui',
      segNote: function (total, c, n, pairs) {
        return 'Total ' + total + ', classe ' + c + ' de ' + n + '; ' + pairs + ' pares passam por aqui. O trecho é um corredor de agregação, não uma rota observada.';
      },
      biggestPairs: 'Maiores pares', ofSegVolume: 'do volume do trecho', inGroup: ' em ',
      lines: 'Linhas', linesHint: 'Clique numa linha (aqui ou na legenda) para ver só ela.',
      line: 'Linha', segments: function (n) { return n === 1 ? '1 trecho' : n + ' trechos'; },
      ofRouted: 'do volume nos corredores', lineUndo: 'Clique de novo, Esc ou um clique fora desfaz.',
      lineNote: 'A largura das linhas não muda: o destaque só esmaece as outras.'
    },
    en: {
      locale: 'en',
      startHere: 'Start here', endHere: 'End here', internal: 'Internal', notDrawn: 'Not drawn',
      startHereLc: 'start here', endHereLc: 'end here', internalLc: 'internal', notDrawnLc: 'not drawn',
      group: function (m) { return 'Group of ' + m + ' places'; },
      groupOf: function (m, names, more) { return 'Group of ' + m + ': ' + names + (more ? ' and ' + more + ' more' : ''); },
      clickPlace: 'Click to see the flows of this place alone.',
      segment: 'Segment', total: 'Total', classOf: function (c, n) { return c + ' of ' + n; }, klass: 'Class',
      pairsThrough: 'Pairs through it', toOrFrom: function (n) { return 'From or to ' + n; },
      ofFocusSeg: 'Of the pairs of the segment in focus',
      topLinks: 'Main links (both directions)', topPairs: 'Largest pairs through it',
      ofDrawn: 'Of the volume drawn', others: function (n) { return 'and ' + n + ' more'; },
      close: 'Close', closeLabel: 'Close the focus (Esc)', none: 'None.',
      cover: function (shown, n, share, what) {
        return (shown < n ? 'The ' + shown + ' largest of ' + n : (n === 1 ? 'The only one' : 'All ' + n)) + ' make ' + share + ' ' + what + '.';
      },
      widthNote: 'The width of each segment shows only the volume of this place, in the classes of the legend.',
      mainDest: 'Main destinations', fromHere: 'of what leaves here',
      mainOrig: 'Main origins', toHere: 'of what arrives here',
      segNote: function (total, c, n, pairs) {
        return 'Total ' + total + ', class ' + c + ' of ' + n + '; ' + pairs + ' pairs run through it. A segment is a corridor of aggregation, not an observed route.';
      },
      biggestPairs: 'Largest pairs', ofSegVolume: 'of the volume of the segment', inGroup: ' in ',
      lines: 'Lines', linesHint: 'Click a line (here or in the legend) to see it alone.',
      line: 'Line', segments: function (n) { return n === 1 ? '1 segment' : n + ' segments'; },
      ofRouted: 'of the volume in the corridors', lineUndo: 'Click again, Esc or a click outside undoes it.',
      lineNote: 'The width of the lines does not change: the highlight only fades the others.'
    },
    es: {
      locale: 'es',
      startHere: 'Empiezan aquí', endHere: 'Terminan aquí', internal: 'Interno', notDrawn: 'No dibujado',
      startHereLc: 'empiezan aquí', endHereLc: 'terminan aquí', internalLc: 'interno', notDrawnLc: 'no dibujado',
      group: function (m) { return 'Grupo de ' + m + ' lugares'; },
      groupOf: function (m, names, more) { return 'Grupo de ' + m + ': ' + names + (more ? ' y ' + more + ' más' : ''); },
      clickPlace: 'Haga clic para ver solo los flujos de este lugar.',
      segment: 'Tramo', total: 'Total', classOf: function (c, n) { return c + ' de ' + n; }, klass: 'Clase',
      pairsThrough: 'Pares que pasan', toOrFrom: function (n) { return 'Desde o hacia ' + n; },
      ofFocusSeg: 'De los pares del tramo en foco',
      topLinks: 'Principales enlaces (ida y vuelta)', topPairs: 'Mayores pares que pasan',
      ofDrawn: 'Del volumen dibujado', others: function (n) { return 'y ' + n + ' más'; },
      close: 'Cerrar', closeLabel: 'Cerrar el foco (Esc)', none: 'Ninguno.',
      cover: function (shown, n, share, what) {
        return (shown < n ? 'Los ' + shown + ' mayores de ' + n : (n === 1 ? 'El único' : 'Los ' + n)) + ' suman ' + share + ' ' + what + '.';
      },
      widthNote: 'El ancho de cada tramo muestra solo el volumen de este lugar, en las clases de la leyenda.',
      mainDest: 'Principales destinos', fromHere: 'de lo que sale de aquí',
      mainOrig: 'Principales orígenes', toHere: 'de lo que llega aquí',
      segNote: function (total, c, n, pairs) {
        return 'Total ' + total + ', clase ' + c + ' de ' + n + '; ' + pairs + ' pares pasan por aquí. El tramo es un corredor de agregación, no una ruta observada.';
      },
      biggestPairs: 'Mayores pares', ofSegVolume: 'del volumen del tramo', inGroup: ' en ',
      lines: 'Líneas', linesHint: 'Haga clic en una línea (aquí o en la leyenda) para ver solo esa.',
      line: 'Línea', segments: function (n) { return n === 1 ? '1 tramo' : n + ' tramos'; },
      ofRouted: 'del volumen en los corredores', lineUndo: 'Otro clic, Esc o un clic fuera lo deshace.',
      lineNote: 'El ancho de las líneas no cambia: el resalte solo atenúa las demás.'
    },
    fr: {
      locale: 'fr',
      startHere: 'Partent d\u2019ici', endHere: 'Arrivent ici', internal: 'Interne', notDrawn: 'Non dessiné',
      startHereLc: 'partent d\u2019ici', endHereLc: 'arrivent ici', internalLc: 'interne', notDrawnLc: 'non dessiné',
      group: function (m) { return 'Groupe de ' + m + ' lieux'; },
      groupOf: function (m, names, more) { return 'Groupe de ' + m + ' : ' + names + (more ? ' et ' + more + ' de plus' : ''); },
      clickPlace: 'Cliquez pour ne voir que les flux de ce lieu.',
      segment: 'Tronçon', total: 'Total', classOf: function (c, n) { return c + ' sur ' + n; }, klass: 'Classe',
      pairsThrough: 'Paires qui passent', toOrFrom: function (n) { return 'Depuis ou vers ' + n; },
      ofFocusSeg: 'Des paires du tronçon sélectionné',
      topLinks: 'Principales liaisons (aller et retour)', topPairs: 'Plus grandes paires qui passent',
      ofDrawn: 'Du volume dessiné', others: function (n) { return 'et ' + n + ' de plus'; },
      close: 'Fermer', closeLabel: 'Fermer la sélection (Échap)', none: 'Aucun.',
      cover: function (shown, n, share, what) {
        return (shown < n ? 'Les ' + shown + ' plus grands sur ' + n : (n === 1 ? 'Le seul' : 'Les ' + n)) + ' totalisent ' + share + ' ' + what + '.';
      },
      widthNote: 'La largeur de chaque tronçon montre seulement le volume de ce lieu, dans les classes de la légende.',
      mainDest: 'Principales destinations', fromHere: 'de ce qui part d\u2019ici',
      mainOrig: 'Principales origines', toHere: 'de ce qui arrive ici',
      segNote: function (total, c, n, pairs) {
        return 'Total ' + total + ', classe ' + c + ' sur ' + n + ' ; ' + pairs + ' paires passent par ici. Le tronçon est un corridor d\u2019agrégation, pas un itinéraire observé.';
      },
      biggestPairs: 'Plus grandes paires', ofSegVolume: 'du volume du tronçon', inGroup: ' dans ',
      lines: 'Lignes', linesHint: 'Cliquez sur une ligne (ici ou dans la légende) pour ne voir qu\u2019elle.',
      line: 'Ligne', segments: function (n) { return n === 1 ? '1 tronçon' : n + ' tronçons'; },
      ofRouted: 'du volume dans les corridors', lineUndo: 'Un nouveau clic, Échap ou un clic à l\u2019extérieur annule.',
      lineNote: 'La largeur des lignes ne change pas : la mise en évidence ne fait qu\u2019estomper les autres.'
    }
  };
  var W = WORDS[D.lang] || WORDS.pt;

  // ---------------------------------------------------------------- data

  // Pair k runs through D.pairs.seg[off[k] .. off[k + 1]].
  var off = new Int32Array(P + 1);
  for (var k = 0; k < P; k++) off[k + 1] = off[k] + D.pairs.len[k];

  // Routed volume that leaves / reaches each place, and its pairs.
  var outV = new Float64Array(N), inV = new Float64Array(N);
  var byPlace = [];
  for (var i = 0; i < N; i++) byPlace.push([]);
  for (k = 0; k < P; k++) {
    var o = D.pairs.o[k], d = D.pairs.d[k], v = D.pairs.v[k];
    outV[o] += v; inV[d] += v;
    byPlace[o].push(k); byPlace[d].push(k);
  }

  // The pairs through each segment, built on first use.
  var bySeg = null;
  function segPairs(s) {
    if (!bySeg) {
      bySeg = [];
      for (var t = 0; t < S; t++) bySeg.push([]);
      for (var q = 0; q < P; q++) {
        for (var j = off[q]; j < off[q + 1]; j++) {
          var g = D.pairs.seg[j];
          if (g < S) bySeg[g].push(q);
        }
      }
    }
    return bySeg[s] || [];
  }

  // --------------------------------------------------------- formatting

  var nf0 = new Intl.NumberFormat(W.locale, { maximumFractionDigits: 0 });
  var nf1 = new Intl.NumberFormat(W.locale, { maximumFractionDigits: 1 });
  function num(x) {
    if (!isFinite(x)) return '–';
    return Math.abs(x) < 10 && Math.abs(x - Math.round(x)) >= 0.05 ? nf1.format(x) : nf0.format(x);
  }
  var PCT = W.locale === 'fr' ? '\u00a0%' : '%';
  function pct(part, total) {
    if (!(total > 0)) return '0' + PCT;
    var p = 100 * part / total;
    if (p > 0 && p < 0.5) return '<1' + PCT;
    if (p > 99.5 && p < 100) return '>99' + PCT;
    return nf0.format(p) + PCT;
  }
  function classOf(x) {
    var c = 0;
    for (var j = 0; j < D.breaks.length; j++) if (D.breaks[j] <= x) c++;
    return c;
  }
  var nClasses = D.breaks.length + 1;
  function name(i) { return D.nodes.label[i]; }
  function fold(s) {
    return String(s).normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase();
  }

  // -------------------------------------------------------- small DOM kit

  function el(tag, cls, text) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text !== undefined) e.textContent = text;
    return e;
  }
  function sv(tag, attrs) {
    var e = document.createElementNS(SVGNS, tag);
    for (var a in attrs) if (Object.prototype.hasOwnProperty.call(attrs, a)) e.setAttribute(a, attrs[a]);
    return e;
  }
  function each(list, f) { Array.prototype.forEach.call(list, f); }
  function intAttr(e, a) { var x = parseInt(e.getAttribute(a), 10); return isNaN(x) ? -1 : x; }
  function numAttr(e, a, or) { var x = parseFloat(e.getAttribute(a)); return isFinite(x) ? x : or; }

  // --------------------------------------------------------------- views

  var views = {};
  var current = null;
  var focus = null; // {type: 'place', i} | {type: 'seg', s} | {type: 'cat', c}
  var focusVol = null; // volume of the focus on each segment

  each(document.querySelectorAll('.figure[data-view]'), function (fig) {
    var key = fig.getAttribute('data-view');
    var conf = null;
    for (var j = 0; j < D.views.length; j++) if (D.views[j].key === key) conf = D.views[j];
    var svg = fig.querySelector('svg');
    if (!svg || !conf) return;
    views[key] = setup(fig, svg, conf);
    if (!current && !fig.hidden) current = views[key];
  });
  if (!current) for (var kk in views) { current = views[kk]; break; }

  function widthOf(view, c) {
    var w = view.conf.widths;
    if (!w.length) return 1.5;
    return w[Math.min(c, w.length - 1)];
  }

  function setup(fig, svg, conf) {
    var view = {
      fig: fig, svg: svg, conf: conf, seg: [], place: [], label: [], leader: [],
      centre: [], radius: [], circles: [], rects: [], texts: [], lines: [], k: 1, tx: 0, ty: 0,
      zoom: null, hl: null, hlTop: null, clip: null
    };
    for (var i = 0; i < N; i++) { view.place.push([]); view.label.push([]); view.leader.push([]); }
    for (var s = 0; s < S; s++) view.seg.push([]);

    svg.setAttribute('role', 'group');
    svg.setAttribute('aria-label', D.title + ' (' + conf.name + ')');
    each(svg.querySelectorAll('.seg title, .place title'), function (t) { t.parentNode.removeChild(t); });

    each(svg.querySelectorAll('g.seg'), function (g) {
      var s = intAttr(g, 'data-seg');
      if (s >= 0 && s < S) view.seg[s].push(g);
    });
    each(svg.querySelectorAll('g.place'), function (g) {
      var i = intAttr(g, 'data-node');
      if (i >= 0 && i < N) view.place[i].push(g);
    });
    each(svg.querySelectorAll('text.label'), function (t) {
      var i = intAttr(t, 'data-node');
      if (i >= 0 && i < N) view.label[i].push(t);
    });
    each(svg.querySelectorAll('.leader, .leader-casing'), function (l) {
      var i = intAttr(l, 'data-node');
      if (i >= 0 && i < N) view.leader[i].push(l);
    });

    // Places: the centre and radius of each, a hit area, a keyboard hook.
    for (i = 0; i < N; i++) {
      var gs = view.place[i];
      if (!gs.length) continue;
      var hook = gs[gs.length - 1];
      var c = null, r = 0;
      for (var j = 0; j < gs.length; j++) {
        each(gs[j].querySelectorAll('circle'), function (ci) {
          var rr = numAttr(ci, 'r', 0);
          if (!c || rr < r) { c = [numAttr(ci, 'cx', 0), numAttr(ci, 'cy', 0)]; r = rr; }
        });
        // A square symbol (`place_shape: square`): its centre and half side.
        each(gs[j].querySelectorAll('rect'), function (re) {
          var hw = numAttr(re, 'width', 0) / 2;
          if (!c || hw < r) { c = [numAttr(re, 'x', 0) + hw, numAttr(re, 'y', 0) + numAttr(re, 'height', 0) / 2]; r = hw; }
        });
      }
      if (!c) {
        try { var b = hook.getBBox(); c = [b.x + b.width / 2, b.y + b.height / 2]; r = Math.max(b.width, b.height) / 2; } catch (e) { c = [0, 0]; }
      }
      view.centre[i] = c;
      view.radius[i] = r;
      var hit = sv('circle', { cx: c[0], cy: c[1], r: Math.max(r + 3, 8), 'class': 'hit' });
      hook.appendChild(hit);
      hook.classList.add('place-hook');
      hook.setAttribute('tabindex', '0');
      hook.setAttribute('role', 'button');
      hook.setAttribute('aria-label', placeSummary(i));
    }
    // Segments: a wider invisible stroke to hover and click.
    for (s = 0; s < S; s++) {
      var groups = view.seg[s];
      if (!groups.length) continue;
      var last = groups[groups.length - 1];
      var cd = centreLine(last);
      if (!cd) continue;
      var w = widthOf(view, D.segs['class'][s]);
      last.appendChild(sv('path', { d: cd, 'class': 'hit', 'stroke-width': Math.max(w + 8, 12) }));
    }
    makeZoomable(view);
    bindPointer(view);
    return view;
  }

  // Everything that scales with the map goes into one group; symbols and
  // text keep their size on screen.
  function makeZoomable(view) {
    var svg = view.svg;
    var hooks = svg.querySelectorAll('g.seg, g.place, text.label, .leader, .leader-casing');
    if (!hooks.length) return;
    var tops = [];
    each(hooks, function (h) {
      var t = h;
      while (t.parentNode && t.parentNode !== svg) t = t.parentNode;
      if (t.parentNode === svg && tops.indexOf(t) < 0) tops.push(t);
    });
    tops.sort(function (a, b) { return a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING ? -1 : 1; });
    // The visible window: each top layer's own clip, else its extent.
    var box = null;
    tops.forEach(function (t) {
      var b = null;
      var cp = t.getAttribute('clip-path');
      var m = cp && /url\(#([^)]+)\)/.exec(cp);
      var clipEl = m && document.getElementById(m[1]);
      try {
        b = t.getBBox();
        b = { x0: b.x, y0: b.y, x1: b.x + b.width, y1: b.y + b.height };
        if (clipEl && clipEl.firstElementChild) {
          var cb = clipEl.firstElementChild.getBBox();
          b = { x0: cb.x, y0: cb.y, x1: cb.x + cb.width, y1: cb.y + cb.height };
        }
      } catch (e) { b = null; }
      if (!b || !(b.x1 > b.x0) || !(b.y1 > b.y0)) return;
      box = box ? { x0: Math.min(box.x0, b.x0), y0: Math.min(box.y0, b.y0), x1: Math.max(box.x1, b.x1), y1: Math.max(box.y1, b.y1) } : b;
    });
    // The window starts below any text above the drawing (a title).
    var top = Infinity, above = -Infinity;
    each(hooks, function (h) { try { var hb = h.getBBox(); if (hb.width || hb.height) top = Math.min(top, hb.y); } catch (e) { /* not rendered */ } });
    each(svg.querySelectorAll('text'), function (t) {
      if (tops.some(function (x) { return x.contains(t); })) return;
      try { var tb = t.getBBox(); if (tb.y + tb.height <= top) above = Math.max(above, tb.y + tb.height); } catch (e) { /* not rendered */ }
    });
    if (box && isFinite(above) && above + 4 > box.y0 && above + 4 < box.y1) box.y0 = above + 4;
    var outer = sv('g', {});
    var zoom = sv('g', { 'class': 'milk-zoom' });
    svg.insertBefore(outer, tops[0]);
    outer.appendChild(zoom);
    tops.forEach(function (t) { zoom.appendChild(t); });
    if (box) {
      var id = 'milk-clip-' + view.conf.key;
      var clip = sv('clipPath', { id: id });
      clip.appendChild(sv('rect', { x: box.x0 - 2, y: box.y0 - 2, width: box.x1 - box.x0 + 4, height: box.y1 - box.y0 + 4 }));
      svg.insertBefore(clip, outer);
      outer.setAttribute('clip-path', 'url(#' + id + ')');
      view.clip = box;
    }
    view.zoom = zoom;

    // The highlight layers: corridors above the corridors, marks on top.
    var segs = svg.querySelectorAll('g.seg');
    var lastSeg = segs[segs.length - 1];
    view.hl = sv('g', { 'class': 'milk-hl', fill: 'none', 'stroke-linecap': 'round', 'stroke-linejoin': 'round' });
    var parent = lastSeg ? lastSeg.parentNode : zoom;
    if (lastSeg && parent !== zoom && !parent.querySelector('.place')) {
      parent.parentNode.insertBefore(view.hl, parent.nextSibling);
    } else if (lastSeg) {
      parent.insertBefore(view.hl, lastSeg.nextSibling);
    } else {
      zoom.appendChild(view.hl);
    }
    view.hlTop = sv('g', { 'class': 'milk-hl' });
    zoom.appendChild(view.hlTop);

    // What keeps its screen size: every circle (the symbols are circles),
    // labels and leaders about their place, other short lines (marks
    // drawn next to a symbol) about the nearest place.
    each(zoom.querySelectorAll('circle'), function (ci) { view.circles.push([ci, numAttr(ci, 'r', 0)]); });
    // Square symbols keep their size about their centre, as circles do.
    each(zoom.querySelectorAll('rect'), function (re) {
      var w = numAttr(re, 'width', 0), h = numAttr(re, 'height', 0);
      view.rects.push([re, numAttr(re, 'x', 0) + w / 2, numAttr(re, 'y', 0) + h / 2, w, h, numAttr(re, 'rx', 0)]);
    });
    for (var i = 0; i < N; i++) {
      var c = view.centre[i];
      if (!c) continue;
      view.label[i].forEach(function (t) { registerText(view, t, c); });
      view.leader[i].forEach(function (l) { registerLine(view, l, c); });
    }
    each(zoom.querySelectorAll('line:not(.leader):not(.leader-casing)'), function (l) {
      var x = numAttr(l, 'x1', 0), y = numAttr(l, 'y1', 0), best = null, bd = Infinity;
      for (var j = 0; j < N; j++) {
        var cj = view.centre[j];
        if (!cj) continue;
        var dd = (cj[0] - x) * (cj[0] - x) + (cj[1] - y) * (cj[1] - y);
        if (dd < bd) { bd = dd; best = cj; }
      }
      if (best && bd < 40 * 40) registerLine(view, l, best);
    });
  }

  function registerLine(view, l, c) {
    view.lines.push([l, c, numAttr(l, 'x1', 0), numAttr(l, 'y1', 0), numAttr(l, 'x2', 0), numAttr(l, 'y2', 0)]);
  }

  function registerText(view, t, c) {
    var fs = numAttr(t, 'font-size', 0);
    if (!fs) {
      try { fs = parseFloat(getComputedStyle(t).fontSize) || 11; } catch (e) { fs = 11; }
    }
    view.texts.push([t, c, numAttr(t, 'x', 0), numAttr(t, 'y', 0), fs]);
  }

  function applyZoom(view) {
    if (!view.zoom) return;
    var k = view.k;
    view.zoom.setAttribute('transform', k === 1 && !view.tx && !view.ty ? '' : 'translate(' + view.tx + ' ' + view.ty + ') scale(' + k + ')');
    view.circles.forEach(function (e) { e[0].setAttribute('r', e[1] / k); });
    view.rects.forEach(function (e) {
      e[0].setAttribute('x', e[1] - e[3] / 2 / k);
      e[0].setAttribute('y', e[2] - e[4] / 2 / k);
      e[0].setAttribute('width', e[3] / k);
      e[0].setAttribute('height', e[4] / k);
      e[0].setAttribute('rx', e[5] / k);
    });
    view.texts.forEach(function (e) {
      var c = e[1];
      e[0].setAttribute('x', c[0] + (e[2] - c[0]) / k);
      e[0].setAttribute('y', c[1] + (e[3] - c[1]) / k);
      e[0].setAttribute('font-size', e[4] / k);
    });
    view.lines.forEach(function (e) {
      var c = e[1];
      e[0].setAttribute('x1', c[0] + (e[2] - c[0]) / k);
      e[0].setAttribute('y1', c[1] + (e[3] - c[1]) / k);
      e[0].setAttribute('x2', c[0] + (e[4] - c[0]) / k);
      e[0].setAttribute('y2', c[1] + (e[5] - c[1]) / k);
    });
  }

  function zoomAt(view, ux, uy, factor) {
    var k = Math.max(1, Math.min(MAX_K, view.k * factor));
    if (k === 1) { view.k = 1; view.tx = 0; view.ty = 0; applyZoom(view); return; }
    var cx = (ux - view.tx) / view.k, cy = (uy - view.ty) / view.k;
    view.tx = ux - cx * k;
    view.ty = uy - cy * k;
    view.k = k;
    clampPan(view);
    applyZoom(view);
  }

  // Half of the visible window, at most, may fall outside the zoomed map.
  function clampPan(view) {
    var b = view.clip;
    if (!b) return;
    var k = view.k, mx = (b.x1 - b.x0) / 2, my = (b.y1 - b.y0) / 2;
    view.tx = Math.min(b.x0 * (1 - k) + mx, Math.max(b.x1 * (1 - k) - mx, view.tx));
    view.ty = Math.min(b.y0 * (1 - k) + my, Math.max(b.y1 * (1 - k) - my, view.ty));
  }

  function centreOf(view) {
    var b = view.clip;
    if (b) return [(b.x0 + b.x1) / 2, (b.y0 + b.y1) / 2];
    var vb = view.svg.viewBox.baseVal;
    return [vb.x + vb.width / 2, vb.y + vb.height / 2];
  }

  function toUser(view, x, y) {
    var m = view.svg.getScreenCTM();
    if (!m) return [x, y];
    var p = view.svg.createSVGPoint();
    p.x = x; p.y = y;
    p = p.matrixTransform(m.inverse());
    return [p.x, p.y];
  }

  // Show place `i` on screen, when zoomed in.
  function reveal(view, i) {
    var c = view.centre[i];
    if (!c || view.k === 1) return;
    var m = centreOf(view);
    view.tx = m[0] - c[0] * view.k;
    view.ty = m[1] - c[1] * view.k;
    clampPan(view);
    applyZoom(view);
  }

  // ------------------------------------------------------------ pointer

  function target(e) {
    var t = e.target;
    if (!t || !t.closest) return null;
    var p = t.closest('g.place');
    if (p) { var i = intAttr(p, 'data-node'); if (i >= 0 && i < N) return { type: 'place', i: i }; }
    var g = t.closest('g.seg');
    // In the lines mode, the line under the pointer: the hit areas lie on
    // top (and those of neighbours overlap), so the first drawn element
    // under them decides the segment as well as the line.
    var ln = t.closest('.line');
    if (!ln && g && LINES && e.clientX !== undefined && document.elementsFromPoint) {
      var under = document.elementsFromPoint(e.clientX, e.clientY);
      for (var u = 0; u < under.length; u++) {
        var cl = under[u].classList;
        if (!cl || cl.contains('hit')) continue;
        if (cl.contains('line') && under[u].closest('g.seg')) { ln = under[u]; g = ln.closest('g.seg'); }
        break;
      }
    }
    if (g) {
      var s = intAttr(g, 'data-seg');
      var c = ln ? intAttr(ln, 'data-cat') : -1;
      if (s >= 0 && s < S) return { type: 'seg', s: s, c: c };
    }
    var k = t.closest('g.cat');
    if (k) { var cc = intAttr(k, 'data-cat'); if (cc >= 0 && cc < C) return { type: 'cat', c: cc }; }
    return null;
  }

  function bindPointer(view) {
    var svg = view.svg;
    var pointers = {};
    var drag = null; // {x, y, tx, ty, moved}
    var pinch = null; // {d, k}
    var suppressClick = false;

    svg.addEventListener('wheel', function (e) {
      if (!view.zoom) return;
      e.preventDefault();
      var dy = e.deltaY * (e.deltaMode === 1 ? 16 : e.deltaMode === 2 ? 400 : 1);
      var u = toUser(view, e.clientX, e.clientY);
      zoomAt(view, u[0], u[1], Math.exp(-dy * 0.002));
      hideTip();
    }, { passive: false });

    svg.addEventListener('pointerdown', function (e) {
      if (e.button !== 0 && e.pointerType === 'mouse') return;
      pointers[e.pointerId] = [e.clientX, e.clientY];
      var ids = Object.keys(pointers);
      if (ids.length === 1) {
        drag = { x: e.clientX, y: e.clientY, tx: view.tx, ty: view.ty, moved: false, id: e.pointerId };
        suppressClick = false;
      } else if (ids.length === 2) {
        var a = pointers[ids[0]], b = pointers[ids[1]];
        pinch = { d: Math.hypot(a[0] - b[0], a[1] - b[1]) || 1, k: view.k };
        drag = null;
        suppressClick = true;
      }
    });
    svg.addEventListener('pointermove', function (e) {
      if (pointers[e.pointerId]) pointers[e.pointerId] = [e.clientX, e.clientY];
      var ids = Object.keys(pointers);
      if (pinch && ids.length === 2) {
        var a = pointers[ids[0]], b = pointers[ids[1]];
        var dd = Math.hypot(a[0] - b[0], a[1] - b[1]) || 1;
        var u = toUser(view, (a[0] + b[0]) / 2, (a[1] + b[1]) / 2);
        zoomAt(view, u[0], u[1], (pinch.k * dd / pinch.d) / view.k);
        hideTip();
        return;
      }
      if (drag && drag.id === e.pointerId && view.zoom) {
        var dx = e.clientX - drag.x, dy = e.clientY - drag.y;
        if (!drag.moved && Math.hypot(dx, dy) > 4 && view.k > 1) {
          drag.moved = true;
          suppressClick = true;
          try { svg.setPointerCapture(e.pointerId); } catch (err) { /* ignore */ }
          svg.classList.add('grabbing');
          hideTip();
        }
        if (drag.moved) {
          var m = svg.getScreenCTM();
          var sx = m ? m.a : 1, sy = m ? m.d : 1;
          view.tx = drag.tx + dx / sx;
          view.ty = drag.ty + dy / sy;
          clampPan(view);
          applyZoom(view);
          return;
        }
      }
      if (e.pointerType === 'mouse') hover(view, e);
    });
    function up(e) {
      delete pointers[e.pointerId];
      if (Object.keys(pointers).length < 2) pinch = null;
      if (drag && drag.id === e.pointerId) drag = null;
      svg.classList.remove('grabbing');
    }
    svg.addEventListener('pointerup', up);
    svg.addEventListener('pointercancel', up);
    svg.addEventListener('pointerleave', function (e) { if (e.pointerType === 'mouse') { hideTip(); hoverOff(view); } });
    svg.addEventListener('click', function (e) {
      if (suppressClick) { suppressClick = false; return; }
      var t = target(e);
      if (!t) { clearFocus(); hideTip(); return; }
      if (t.type === 'cat') { toggleCat(t.c); return; }
      if (t.type === 'place') setFocus({ type: 'place', i: t.i });
      else setFocus({ type: 'seg', s: t.s });
      showTip(t, e.clientX, e.clientY);
    });
    svg.addEventListener('focusin', function (e) {
      var g = e.target.closest && e.target.closest('g.place');
      if (!g) return;
      var i = intAttr(g, 'data-node');
      var r = g.getBoundingClientRect();
      showTip({ type: 'place', i: i }, r.right, r.bottom);
    });
    svg.addEventListener('focusout', function () { hideTip(); });
    svg.addEventListener('keydown', function (e) {
      if (e.key !== 'Enter' && e.key !== ' ') return;
      var g = e.target.closest && e.target.closest('g.place');
      if (!g) return;
      e.preventDefault();
      setFocus({ type: 'place', i: intAttr(g, 'data-node') });
    });
  }

  var hovered = null;
  function hover(view, e) {
    var t = target(e);
    hoverOff(view);
    if (!t || t.type === 'cat') { hideTip(); return; }
    if (t.type === 'seg') {
      hovered = view.seg[t.s];
      hovered.forEach(function (g) { g.classList.add('seg-hover'); });
      view.svg.classList.add('milk-hover');
    }
    showTip(t, e.clientX, e.clientY);
  }
  function hoverOff(view) {
    if (hovered) hovered.forEach(function (g) { g.classList.remove('seg-hover'); });
    hovered = null;
    view.svg.classList.remove('milk-hover');
  }

  // ------------------------------------------------------------- tooltip

  var tip = document.getElementById('milk-tip');
  function row(table, a, b) {
    var tr = el('tr');
    tr.appendChild(el('td', '', a));
    tr.appendChild(el('td', 'n', b));
    table.appendChild(tr);
  }
  function placeSummary(i) {
    var parts = [name(i), W.startHereLc + ' ' + num(outV[i]), W.endHereLc + ' ' + num(inV[i])];
    if (D.nodes.internal[i] > 0) parts.push(W.internalLc + ' ' + num(D.nodes.internal[i]));
    return parts.join('; ');
  }
  function membersText(i) {
    var m = D.nodes.members[i];
    if (!(m > 1)) return null;
    var names = D.nodes.names && D.nodes.names[i];
    if (!names || !names.length) return W.group(nf0.format(m));
    var shown = names.slice(0, 12).join(', ');
    var more = m - Math.min(12, names.length);
    return W.groupOf(nf0.format(m), shown, more > 0 ? nf0.format(more) : null);
  }
  // A small square of a category's colour.
  function swatch(c) {
    var b = el('span', 'swatch');
    b.style.background = D.cats.colour[c];
    return b;
  }
  function catName(c) { return D.cats.label[c]; }
  // The largest partners of a place (both directions added) and the
  // largest pairs through a segment, kept once computed.
  var partnersOf = {}, topPairsOf = {};
  function partners(i) {
    if (!partnersOf[i]) {
      var sum = {};
      byPlace[i].forEach(function (q) {
        var other = D.pairs.o[q] === i ? D.pairs.d[q] : D.pairs.o[q];
        sum[other] = (sum[other] || 0) + D.pairs.v[q];
      });
      var list = Object.keys(sum).map(function (j) { return [+j, sum[j]]; });
      list.sort(function (x, y) { return y[1] - x[1] || x[0] - y[0]; });
      partnersOf[i] = list;
    }
    return partnersOf[i];
  }
  function topPairs(s) {
    if (!topPairsOf[s]) {
      var list = segPairs(s).slice();
      list.sort(function (x, y) { return D.pairs.v[y] - D.pairs.v[x] || x - y; });
      topPairsOf[s] = list;
    }
    return topPairsOf[s];
  }
  // A ranked list with bars: rows of [text, value], bars relative to the
  // first, shares relative to `total`.
  function tipRank(title, rows, total, more) {
    var box = el('div', 'rank');
    box.appendChild(el('div', 'rank-title', title));
    var max = rows.length ? rows[0][1] : 0;
    rows.forEach(function (r) {
      var line = el('div', 'rank-row');
      line.appendChild(el('span', 'who', r[0]));
      var bar = el('span', 'meter');
      var fill = el('span', 'meter-fill');
      fill.style.width = (max > 0 ? Math.max(2, Math.round(100 * r[1] / max)) : 0) + '%';
      bar.appendChild(fill);
      line.appendChild(bar);
      line.appendChild(el('span', 'n', num(r[1])));
      line.appendChild(el('span', 'n pct', pct(r[1], total)));
      box.appendChild(line);
    });
    if (more > 0) box.appendChild(el('div', 'note', W.others(nf0.format(more))));
    return box;
  }
  var TIP_ROWS = 4;
  function fillTip(t) {
    tip.textContent = '';
    var table = el('table');
    if (t.type === 'place') {
      var i = t.i;
      tip.appendChild(el('strong', '', name(i)));
      row(table, W.startHere, num(outV[i]));
      row(table, W.endHere, num(inV[i]));
      if (D.nodes.internal[i] > 0) row(table, W.internal, num(D.nodes.internal[i]));
      var res = D.nodes.res_out[i] + D.nodes.res_in[i];
      if (res > 0) row(table, W.notDrawn, num(res));
      tip.appendChild(table);
      var ps = partners(i);
      if (ps.length) {
        tip.appendChild(tipRank(W.topLinks, ps.slice(0, TIP_ROWS).map(function (e) { return [name(e[0]), e[1]]; }),
          outV[i] + inV[i], ps.length - TIP_ROWS));
      }
      var mt = membersText(i);
      if (mt) tip.appendChild(el('div', 'note', mt));
      if (!focus || focus.type !== 'place' || focus.i !== i) tip.appendChild(el('div', 'note', W.clickPlace));
    } else {
      var s = t.s, a = D.segs.a[s], b = D.segs.b[s];
      tip.appendChild(el('strong', '', W.segment + ' ' + name(a) + ' — ' + name(b)));
      row(table, name(a) + ' → ' + name(b), num(D.segs.ab[s]));
      row(table, name(b) + ' → ' + name(a), num(D.segs.ba[s]));
      row(table, W.total, num(D.segs.ab[s] + D.segs.ba[s]));
      row(table, W.klass, W.classOf(D.segs['class'][s] + 1, nClasses));
      row(table, W.ofDrawn, pct(D.segs.ab[s] + D.segs.ba[s], D.acc.routed));
      row(table, W.pairsThrough, nf0.format(D.segs.pairs[s]));
      if (focus && focusVol && !(focus.type === 'seg' && focus.s === s)) {
        var label = focus.type === 'place' ? W.toOrFrom(name(focus.i)) : W.ofFocusSeg;
        row(table, label, num(focusVol[s] || 0));
      }
      tip.appendChild(table);
      var tp = topPairs(s);
      if (tp.length > 1) {
        tip.appendChild(tipRank(W.topPairs, tp.slice(0, TIP_ROWS).map(function (q) {
          return [name(D.pairs.o[q]) + ' → ' + name(D.pairs.d[q]), D.pairs.v[q]];
        }), D.segs.ab[s] + D.segs.ba[s], tp.length - TIP_ROWS));
      }
      // The lines of the segment, left to right from its first end: the
      // category, its two directions and its total.
      if (LINES && LINES[s] && LINES[s].length) {
        var lt = el('table', 'lines');
        LINES[s].forEach(function (x) {
          var tr = el('tr');
          if (x[0] === t.c) tr.className = 'here';
          var td = el('td');
          td.appendChild(swatch(x[0]));
          td.appendChild(document.createTextNode(catName(x[0])));
          tr.appendChild(td);
          tr.appendChild(el('td', 'n', num(x[1]) + ' / ' + num(x[2])));
          tr.appendChild(el('td', 'n', num(x[1] + x[2])));
          lt.appendChild(tr);
        });
        tip.appendChild(lt);
        tip.appendChild(el('div', 'note', name(a) + ' → ' + name(b) + ' / ' + name(b) + ' → ' + name(a) + ' · ' + W.total));
      }
    }
  }
  function showTip(t, x, y) {
    fillTip(t);
    tip.hidden = false;
    var w = tip.offsetWidth, h = tip.offsetHeight;
    var left = x + 14, top = y + 14;
    if (left + w > window.innerWidth - 4) left = Math.max(4, x - w - 14);
    if (top + h > window.innerHeight - 4) top = Math.max(4, y - h - 14);
    tip.style.left = left + 'px';
    tip.style.top = top + 'px';
  }
  function hideTip() { tip.hidden = true; }

  // --------------------------------------------------------------- focus

  var panel = document.getElementById('milk-panel');
  var panelHint = panel.cloneNode(true);

  function setFocus(f) {
    focus = f;
    render();
  }
  // The line focus: one category alone, the others faded.
  function toggleCat(c) {
    if (focus && focus.type === 'cat' && focus.c === c) clearFocus();
    else setFocus({ type: 'cat', c: c });
  }
  function lineButtons() {
    var frag = document.createDocumentFragment();
    frag.appendChild(el('h3', '', W.lines));
    var ul = el('ol', 'cats');
    for (var c = 0; c < C; c++) {
      if (!(D.cats.total[c] > 0)) continue;
      var li = el('li');
      var b = el('button');
      b.type = 'button';
      b.setAttribute('data-cat', c);
      b.setAttribute('aria-pressed', focus && focus.type === 'cat' && focus.c === c ? 'true' : 'false');
      b.appendChild(swatch(c));
      b.appendChild(document.createTextNode(catName(c)));
      (function (cc) { b.addEventListener('click', function () { toggleCat(cc); }); })(c);
      var w = el('span', 'who');
      w.appendChild(b);
      li.appendChild(w);
      li.appendChild(el('span', 'num', num(D.cats.total[c])));
      li.appendChild(el('span', 'pct', pct(D.cats.total[c], D.acc.routed)));
      ul.appendChild(li);
    }
    frag.appendChild(ul);
    if (!focus) frag.appendChild(el('p', 'hint', W.linesHint));
    return frag;
  }
  function clearFocus() {
    if (!focus) return;
    focus = null;
    focusVol = null;
    render();
  }

  // The focus as numbers: volume per segment, places to show, lists.
  function computeFocus() {
    if (focus.type === 'cat') return { vol: null, full: {}, semi: {}, info: {} };
    var vol = new Float64Array(S);
    var full = {}, semi = {};
    var info = {};
    var list, j, q, sumAll = 0;
    if (focus.type === 'place') {
      var i = focus.i;
      list = byPlace[i];
      var dest = {}, orig = {};
      for (j = 0; j < list.length; j++) {
        q = list[j];
        var v = D.pairs.v[q];
        for (var t = off[q]; t < off[q + 1]; t++) vol[D.pairs.seg[t]] += v;
        if (D.pairs.o[q] === i) dest[D.pairs.d[q]] = (dest[D.pairs.d[q]] || 0) + v;
        else orig[D.pairs.o[q]] = (orig[D.pairs.o[q]] || 0) + v;
      }
      info.dest = ranked(dest);
      info.orig = ranked(orig);
      full[i] = true;
      info.dest.slice(0, TOP).forEach(function (e) { full[e[0]] = true; });
      info.orig.slice(0, TOP).forEach(function (e) { full[e[0]] = true; });
      info.dest.concat(info.orig).forEach(function (e) { if (!full[e[0]]) semi[e[0]] = true; });
    } else {
      var s = focus.s;
      list = segPairs(s);
      var pairs = [];
      for (j = 0; j < list.length; j++) {
        q = list[j];
        for (var u = off[q]; u < off[q + 1]; u++) vol[D.pairs.seg[u]] += D.pairs.v[q];
        pairs.push(q);
        sumAll += D.pairs.v[q];
      }
      pairs.sort(function (x, y) { return D.pairs.v[y] - D.pairs.v[x] || x - y; });
      info.pairs = pairs;
      info.sum = sumAll;
      pairs.slice(0, TOP).forEach(function (q2) { full[D.pairs.o[q2]] = true; full[D.pairs.d[q2]] = true; });
      pairs.forEach(function (q2) {
        if (!full[D.pairs.o[q2]]) semi[D.pairs.o[q2]] = true;
        if (!full[D.pairs.d[q2]]) semi[D.pairs.d[q2]] = true;
      });
    }
    return { vol: vol, full: full, semi: semi, info: info };
  }
  function ranked(map) {
    var out = [];
    for (var key in map) if (Object.prototype.hasOwnProperty.call(map, key)) out.push([+key, map[key]]);
    out.sort(function (a, b) { return b[1] - a[1] || a[0] - b[0]; });
    return out;
  }

  function clearView(view) {
    view.svg.classList.remove('milk-on', 'milk-cat');
    each(view.svg.querySelectorAll('.on, .semi, .cat-on'), function (e) { e.classList.remove('on', 'semi', 'cat-on'); });
    if (view.hl) view.hl.textContent = '';
    if (view.hlTop) {
      view.texts = view.texts.filter(function (e) { return e[0].parentNode !== view.hlTop; });
      view.circles = view.circles.filter(function (e) { return e[0].parentNode !== view.hlTop; });
      view.hlTop.textContent = '';
    }
  }

  function mark(view, i, cls) {
    view.place[i].forEach(function (g) { g.classList.add(cls); });
    view.label[i].forEach(function (t) { t.classList.add(cls); });
    view.leader[i].forEach(function (l) { l.classList.add(cls); });
  }

  // The centre line of a segment group: `data-d`, or its first stroke.
  function centreLine(g) {
    var d = g.getAttribute('data-d');
    if (d) return d;
    var p = g.querySelector('path:not(.hit)');
    return p ? p.getAttribute('d') : null;
  }

  function drawFocus(view, F) {
    clearView(view);
    if (focus && focus.type === 'cat') {
      // The lines, connectors and legend key of the category stay; the
      // rest fades (CSS).
      view.svg.classList.add('milk-cat');
      each(view.svg.querySelectorAll('[data-cat="' + focus.c + '"]'), function (e) { e.classList.add('cat-on'); });
      return;
    }
    if (!focus || !view.hl) return;
    view.svg.classList.add('milk-on');
    // Corridors: the focus's own volume, in the figure's classes.
    for (var s = 0; s < S; s++) {
      if (!(F.vol[s] > 0)) continue;
      var groups = view.seg[s];
      if (!groups.length) continue;
      // One stroke on the centre line, however many lanes or rails the
      // figure draws for the segment.
      var d = centreLine(groups[groups.length - 1]);
      if (!d) continue;
      var w = widthOf(view, classOf(F.vol[s]));
      if (focus.type === 'seg' && focus.s === s) view.hl.appendChild(sv('path', { d: d, stroke: '#1F2328', 'stroke-width': w + 4 }));
      view.hl.appendChild(sv('path', { d: d, stroke: D.accent, 'stroke-width': w }));
    }
    // Places.
    var key;
    for (key in F.semi) if (Object.prototype.hasOwnProperty.call(F.semi, key)) mark(view, +key, 'semi');
    for (key in F.full) if (Object.prototype.hasOwnProperty.call(F.full, key)) {
      var i = +key;
      mark(view, i, 'on');
      var c = view.centre[i];
      if (!c) continue;
      if (focus.type === 'place' && focus.i === i) {
        var ring = sv('circle', { cx: c[0], cy: c[1], r: view.radius[i] + 4, 'class': 'ring', 'stroke-width': 2 });
        view.hlTop.appendChild(ring);
        view.circles.push([ring, view.radius[i] + 4]);
      }
      if (!view.label[i].length) {
        var t = sv('text', {
          x: c[0] + view.radius[i] + 3, y: c[1] + 4, 'font-size': 11, fill: '#33363A',
          stroke: D.halo, 'stroke-width': 3, 'paint-order': 'stroke', 'stroke-linejoin': 'round'
        });
        t.textContent = name(i);
        view.hlTop.appendChild(t);
        registerText(view, t, c);
      }
    }
    applyZoom(view);
  }

  function render() {
    hideTip();
    var F = focus ? computeFocus() : null;
    focusVol = F ? F.vol : null;
    for (var key in views) if (Object.prototype.hasOwnProperty.call(views, key)) {
      var v = views[key];
      if (v === current) drawFocus(v, F); else clearView(v);
    }
    fillPanel(F);
  }

  // --------------------------------------------------------------- panel

  function closeButton() {
    var b = el('button', 'close', W.close);
    b.type = 'button';
    b.setAttribute('aria-label', W.closeLabel);
    b.addEventListener('click', clearFocus);
    return b;
  }
  function placeButton(i) {
    var b = el('button', '', name(i));
    b.type = 'button';
    b.addEventListener('click', function () { setFocus({ type: 'place', i: i }); if (current) reveal(current, i); });
    return b;
  }
  function listItem(who, value, share) {
    var li = el('li');
    var w = el('span', 'who');
    if (typeof who === 'number') w.appendChild(placeButton(who)); else w.appendChild(who);
    li.appendChild(w);
    li.appendChild(el('span', 'num', num(value)));
    li.appendChild(el('span', 'pct', share));
    return li;
  }
  function rankedList(title, items, total, what) {
    var frag = document.createDocumentFragment();
    frag.appendChild(el('h3', '', title));
    if (!items.length) { frag.appendChild(el('p', 'hint', W.none)); return frag; }
    var ol = el('ol');
    var top = items.slice(0, TOP), covered = 0;
    top.forEach(function (e) { covered += e[1]; ol.appendChild(listItem(e[0], e[1], pct(e[1], total))); });
    frag.appendChild(ol);
    var n = items.length;
    frag.appendChild(el('p', 'cover', W.cover(top.length, top.length < n ? nf0.format(n) : n, pct(covered, total), what)));
    return frag;
  }

  function fillPanel(F) {
    panel.textContent = '';
    if (!focus) {
      each(panelHint.childNodes, function (c) { panel.appendChild(c.cloneNode(true)); });
      if (C) panel.appendChild(lineButtons());
      return;
    }
    panel.appendChild(closeButton());
    if (focus.type === 'cat') {
      var c = focus.c;
      var h2 = el('h2');
      h2.appendChild(swatch(c));
      h2.appendChild(document.createTextNode(W.line + ' ' + catName(c)));
      panel.appendChild(h2);
      var nSeg = 0;
      if (LINES) LINES.forEach(function (ls) { if (ls.some(function (x) { return x[0] === c; })) nSeg++; });
      panel.appendChild(el('p', '', W.total + ' ' + num(D.cats.total[c]) + ' · ' + pct(D.cats.total[c], D.acc.routed) + ' ' + W.ofRouted + ' · ' + W.segments(nSeg) + '.'));
      panel.appendChild(el('p', 'hint', W.lineNote + ' ' + W.lineUndo));
      panel.appendChild(lineButtons());
    } else if (focus.type === 'place') {
      var i = focus.i;
      panel.appendChild(el('h2', '', name(i)));
      panel.appendChild(el('p', '', W.startHere + ' ' + num(outV[i]) + ' · ' + W.endHereLc + ' ' + num(inV[i]) + '.'));
      var extra = [];
      if (D.nodes.internal[i] > 0) extra.push(W.internalLc + ' ' + num(D.nodes.internal[i]));
      var res = D.nodes.res_out[i] + D.nodes.res_in[i];
      if (res > 0) extra.push(W.notDrawnLc + ' ' + num(res));
      if (extra.length) panel.appendChild(el('p', 'hint', extra.join(' · ').replace(/^./, function (ch) { return ch.toUpperCase(); }) + '.'));
      var mt = membersText(i);
      if (mt) panel.appendChild(el('p', 'hint', mt));
      panel.appendChild(el('p', 'hint', W.widthNote));
      panel.appendChild(rankedList(W.mainDest, F.info.dest, outV[i], W.fromHere));
      panel.appendChild(rankedList(W.mainOrig, F.info.orig, inV[i], W.toHere));
    } else {
      var s = focus.s, a = D.segs.a[s], b = D.segs.b[s];
      var h = el('h2');
      h.appendChild(document.createTextNode(W.segment + ' '));
      h.appendChild(placeButton(a));
      h.appendChild(document.createTextNode(' — '));
      h.appendChild(placeButton(b));
      panel.appendChild(h);
      panel.appendChild(el('p', '', name(a) + ' → ' + name(b) + ': ' + num(D.segs.ab[s]) + ' · ' + name(b) + ' → ' + name(a) + ': ' + num(D.segs.ba[s]) + '.'));
      panel.appendChild(el('p', 'hint', W.segNote(num(D.segs.ab[s] + D.segs.ba[s]), D.segs['class'][s] + 1, nClasses, nf0.format(F.info.pairs.length))));
      var items = F.info.pairs.map(function (q) {
        var w = el('span');
        w.appendChild(placeButton(D.pairs.o[q]));
        w.appendChild(document.createTextNode(' → '));
        w.appendChild(placeButton(D.pairs.d[q]));
        return [w, D.pairs.v[q]];
      });
      panel.appendChild(rankedList(W.biggestPairs, items, F.info.sum, W.ofSegVolume));
    }
  }

  // -------------------------------------------------------------- search

  var input = document.getElementById('milk-q');
  var listBox = document.getElementById('milk-list');
  var entries = [];
  for (i = 0; i < N; i++) {
    if (D.nodes.junction[i]) continue;
    entries.push({ i: i, text: name(i), key: fold(name(i)), via: null });
    var names = D.nodes.names && D.nodes.names[i];
    if (names && D.nodes.members[i] > 1) {
      names.forEach(function (m) { if (m !== name(i)) entries.push({ i: i, text: m, key: fold(m), via: name(i) }); });
    }
  }
  var found = [], active = -1;
  function search() {
    var q = fold(input.value.trim());
    found = [];
    if (q) {
      var starts = [], inside = [];
      entries.forEach(function (e) {
        var at = e.key.indexOf(q);
        if (at === 0) starts.push(e); else if (at > 0) inside.push(e);
      });
      var byOwn = function (a, b) { return (a.via ? 1 : 0) - (b.via ? 1 : 0) || a.key.localeCompare(b.key); };
      starts.sort(byOwn); inside.sort(byOwn);
      found = starts.concat(inside).slice(0, 12);
    }
    active = found.length ? 0 : -1;
    drawList();
  }
  function drawList() {
    listBox.textContent = '';
    if (!found.length) {
      listBox.hidden = true;
      input.setAttribute('aria-expanded', 'false');
      input.removeAttribute('aria-activedescendant');
      return;
    }
    found.forEach(function (e, j) {
      var li = el('li');
      li.id = 'milk-opt-' + j;
      li.setAttribute('role', 'option');
      li.setAttribute('aria-selected', j === active ? 'true' : 'false');
      li.appendChild(document.createTextNode(e.text));
      if (e.via) li.appendChild(el('small', '', W.inGroup + e.via));
      li.addEventListener('mousedown', function (ev) { ev.preventDefault(); choose(j); });
      listBox.appendChild(li);
    });
    listBox.hidden = false;
    input.setAttribute('aria-expanded', 'true');
    if (active >= 0) input.setAttribute('aria-activedescendant', 'milk-opt-' + active);
  }
  function choose(j) {
    var e = found[j];
    if (!e) return;
    input.value = e.text;
    found = [];
    drawList();
    setFocus({ type: 'place', i: e.i });
    if (current) reveal(current, e.i);
  }
  if (input) {
    input.addEventListener('input', search);
    input.addEventListener('keydown', function (e) {
      if (e.key === 'ArrowDown' && found.length) { active = (active + 1) % found.length; drawList(); e.preventDefault(); }
      else if (e.key === 'ArrowUp' && found.length) { active = (active - 1 + found.length) % found.length; drawList(); e.preventDefault(); }
      else if (e.key === 'Enter') { if (found.length) choose(Math.max(0, active)); e.preventDefault(); }
      else if (e.key === 'Escape') {
        if (found.length) { found = []; drawList(); } else { input.value = ''; clearFocus(); }
        e.stopPropagation();
      }
    });
    input.addEventListener('blur', function () { found = []; drawList(); });
  }

  // --------------------------------------------------- buttons and keys

  each(document.querySelectorAll('button[data-view]'), function (b) {
    b.addEventListener('click', function () {
      var key = b.getAttribute('data-view');
      if (!views[key]) return;
      each(document.querySelectorAll('button[data-view]'), function (x) { x.setAttribute('aria-pressed', x === b ? 'true' : 'false'); });
      for (var k2 in views) if (Object.prototype.hasOwnProperty.call(views, k2)) views[k2].fig.hidden = k2 !== key;
      current = views[key];
      render();
    });
  });
  function zoomButton(what) {
    if (!current) return;
    var c = centreOf(current);
    if (what === 'in') zoomAt(current, c[0], c[1], 1.6);
    else if (what === 'out') zoomAt(current, c[0], c[1], 1 / 1.6);
    else { current.k = 1; current.tx = 0; current.ty = 0; applyZoom(current); }
  }
  each(document.querySelectorAll('button[data-zoom]'), function (b) {
    b.addEventListener('click', function () { zoomButton(b.getAttribute('data-zoom')); });
  });
  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape') { hideTip(); clearFocus(); return; }
    var tag = e.target && e.target.tagName;
    if (tag === 'INPUT' || tag === 'TEXTAREA' || e.ctrlKey || e.metaKey || e.altKey) return;
    if (e.key === '+' || e.key === '=') zoomButton('in');
    else if (e.key === '-') zoomButton('out');
    else if (e.key === '0') zoomButton('reset');
  });
  document.addEventListener('click', function (e) {
    // A click outside the figures and the panel ends the focus.
    var t = e.target;
    if (!t || !t.closest) return;
    // A button the click itself took out of the panel (re-rendered) counts
    // as inside.
    if (!t.isConnected) return;
    if (t.closest('svg') || t.closest('.panel') || t.closest('.bar')) return;
    clearFocus();
  });

  // For tests and for the curious: the state, read-only.
  window.milk = {
    data: D,
    focus: function () { return focus; },
    view: function () { return current && current.conf.key; },
    zoom: function () { return current ? { k: current.k, tx: current.tx, ty: current.ty } : null; }
  };
  // In the lines mode the panel at rest lists the lines.
  if (C) render();
})();
