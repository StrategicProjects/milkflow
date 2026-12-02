#!/usr/bin/env bash
# Gallery of style variations: writes out/galeria/*.svg and an index.html
# (a grid of thumbnails, each with the command that drew it; no external
# dependency). Run from the root of the workspace:
#
#   tools/galeria.sh            # MILK_DATA=dir to say where the public data is
#
# Data: the synthetic city (exemplos/cidade.json, made by tools/cidade.py),
# and the public files rmr_municipios.json and regic_pe.json from MILK_DATA
# (default: data/, else ../../../data/ when run from a scratch copy).
set -euo pipefail

ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT"
OUT=out/galeria
DATA=${MILK_DATA:-data}
if [ ! -f "$DATA/rmr_municipios.json" ] && [ -f ../../../data/rmr_municipios.json ]; then
  DATA=../../../data
fi
for f in "$DATA/rmr_municipios.json" "$DATA/regic_pe.json"; do
  [ -f "$f" ] || { echo "galeria: falta $f (defina MILK_DATA)" >&2; exit 1; }
done

cargo build --release -q -p milkflow-cli
BIN=${CARGO_TARGET_DIR:-target}/release/milkflow
[ -f exemplos/cidade.json ] || python3 tools/cidade.py exemplos/cidade.json

rm -rf "$OUT"
mkdir -p "$OUT/tmp"

# The city's flows have a mode (category): the sections on corridors draw
# them with --lines off; the lines section draws the lines.
CIDADE="exemplos/cidade.json --lines off"
LINHAS=exemplos/cidade.json
RMR=$DATA/rmr_municipios.json
REGIC="$DATA/regic_pe.json --k 1 --frame boundary --labels 40"
# Origin–destination by zone (732 zones in 133 groups). Not a public file:
# its section is drawn only where the file is.
ZONAS=$DATA/rmr_zonas.json

# Sections of the index: "id|Title|Note".
SECTIONS=()
# Entries: "section|file|caption|command".
ENTRIES=()

section() { SECTIONS+=("$1|$2|$3"); }

# fig SECTION NAME VIEW(geo|esq) CAPTION INPUT-AND-OPTIONS...
fig() {
  local sec=$1 name=$2 view=$3 caption=$4
  shift 4
  local extra=()
  [ "$view" = esq ] && extra=(--schematic)
  # Word splitting of "$@" is intended: inputs carry their own options.
  # shellcheck disable=SC2068
  "$BIN" $@ ${extra[@]+"${extra[@]}"} --title "$caption" --out "$OUT/tmp" --name "$name" > /dev/null
  local src=$OUT/tmp/$name-corredores.svg
  [ "$view" = esq ] && src=$OUT/tmp/$name-esquematico.svg
  if [ ! -f "$src" ]; then
    echo "galeria: $name não tem desenho esquemático" >&2
    return
  fi
  mv "$src" "$OUT/$name.svg"
  local cmd="milkflow $* ${extra[*]+${extra[*]}}"
  cmd=${cmd//$DATA\//data/}
  ENTRIES+=("$sec|$name.svg|$caption|${cmd% }")
  echo "  $name"
}

# page SECTION NAME CAPTION INPUT-AND-OPTIONS...: the interactive page
# (NAME.html), with the corridor figure as its thumbnail.
page() {
  local sec=$1 name=$2 caption=$3
  shift 3
  # shellcheck disable=SC2068
  "$BIN" $@ --html --title "$caption" --out "$OUT/tmp" --name "$name" > /dev/null
  mv "$OUT/tmp/$name.html" "$OUT/$name.html"
  mv "$OUT/tmp/$name-corredores.svg" "$OUT/$name-miniatura.svg"
  local cmd="milkflow $* --html"
  cmd=${cmd//$DATA\//data/}
  ENTRIES+=("$sec|$name.html|$caption|$cmd|$name-miniatura.svg")
  echo "  $name (página)"
}

# mapa SECTION NAME CAPTION INPUT-AND-OPTIONS...: the corridors over a
# MapLibre GL map (NAME.html, tools/maplibre.py), geographic and pinned.
mapa() {
  local sec=$1 name=$2 caption=$3
  shift 3
  # shellcheck disable=SC2068
  "$BIN" $@ --pin --title "$caption" --out "$OUT/tmp" --name "$name" > /dev/null
  python3 tools/maplibre.py "$OUT/$name.html" "$caption" \
    "geográfico=$OUT/tmp/$name-spec.json" "posições fixas=$OUT/tmp/$name-esquematico-spec.json"
  mv "$OUT/tmp/$name-corredores.svg" "$OUT/$name-miniatura.svg"
  local cmd="milkflow $* --pin && tools/maplibre.py $name.html \"...\" geográfico=$name-spec.json \"posições fixas\"=$name-esquematico-spec.json"
  cmd=${cmd//$DATA\//data/}
  ENTRIES+=("$sec|$name.html|$caption|$cmd|$name-miniatura.svg")
  echo "  $name (MapLibre)"
}

echo "galeria: desenhando em $OUT"

section temas "Temas × paletas" "Os quatro temas com a cor do próprio tema e com duas paletas. A cor tem um único papel: o destaque dos corredores."
for theme in light dark print basemap; do
  fig temas "tema-$theme" geo "Tema $theme" $CIDADE --theme $theme
  for pal in blue amber; do
    fig temas "tema-$theme-$pal" geo "Tema $theme, paleta $pal" $CIDADE --theme $theme --palette $pal
  done
done
for pal in green purple graphite; do
  fig temas "paleta-$pal" geo "Paleta $pal" $CIDADE --palette $pal
done

section traco "Traço e sentidos" "Uma faixa sólida, trilhos paralelos, uma faixa por sentido (mão direita) numa só cor ou em duas cores seguras para daltônicos (rumo ao lugar principal e saindo dele)."
fig traco traco-solid geo "Faixa sólida" $CIDADE
fig traco traco-rails geo "Trilhos" $CIDADE --stroke rails
fig traco traco-rails-largos geo "Trilhos de 2,5 px, vão de 1 px, no máximo 3" $CIDADE --stroke rails --rail-width 2.5 --rail-gap 1 --max-rails 3
fig traco traco-split geo "Uma faixa por sentido" $CIDADE --directions split
fig traco traco-split-cores geo "Uma faixa por sentido, duas cores" $CIDADE --directions split --direction-colours
fig traco rmr-split geo "RMR, uma faixa por sentido" $RMR --directions split
fig traco rmr-split-cores geo "RMR, duas cores por sentido" $RMR --directions split --direction-colours
fig traco rmr-split-cores-esq esq "RMR esquemático, duas cores" $RMR --directions split --direction-colours
fig traco rmr-split-escuro esq "RMR esquemático, escuro, duas cores" $RMR --directions split --direction-colours --theme dark

section cantos "Cantos: redondo, em esquadria, suave" "No esquemático as dobras dos caminhos viram arcos (suave) com raio limitado pela metade do trecho mais curto ao lado; em esquadria as junções e pontas são retas e os lugares podem ser quadrados."
for t in solid rails split; do
  case $t in
    solid) o=""; tt="faixa" ;;
    rails) o="--stroke rails"; tt="trilhos" ;;
    split) o="--directions split"; tt="sentidos" ;;
  esac
  fig cantos "cantos-round-$t" esq "Redondo, $tt" $CIDADE $o
  fig cantos "cantos-mitre-$t" esq "Esquadria, $tt" $CIDADE --corners mitre $o
  fig cantos "cantos-smooth-$t" esq "Suave (raio 16), $tt" $CIDADE --corners smooth --corner-radius 16 $o
done
for r in 6 32 80; do
  fig cantos "cantos-smooth-r$r" esq "Suave, raio $r" $CIDADE --corners smooth --corner-radius $r
done
fig cantos cantos-mitre-quadrado esq "Esquadria com lugares quadrados" $CIDADE --corners mitre --place-shape square
fig cantos cantos-smooth-trilhos-escuro esq "Suave, trilhos, escuro, verde" $CIDADE --corners smooth --corner-radius 24 --stroke rails --theme dark --palette green
fig cantos regic-smooth esq "REGIC PE, suave (raio 20)" $REGIC --corners smooth --corner-radius 20
fig cantos regic-mitre esq "REGIC PE, esquadria, lugares quadrados" $REGIC --corners mitre --place-shape square

section parametros "Parâmetros que mudam o desenho" "--mu pesa os desvios contra a tinta (maior guarda mais trechos); --k é o número de pares por lugar que desenham o esqueleto (0: todos); --max-stretch limita o desvio de um par de projeto."
for mu in 1 4 16; do
  fig parametros "mu-$mu" geo "--mu $mu" $CIDADE --mu $mu
done
for k in 1 3 0; do
  fig parametros "k-$k" geo "--k $k" $CIDADE --k $k
done
for t in 1.2 2; do
  fig parametros "stretch-$t" geo "--max-stretch $t" $CIDADE --max-stretch $t
done

section modos "Geográfico e esquemático" "O mesmo dado nos dois modos: posições reais, ou octilinear (0°, 45°, 90°)."
fig modos cidade-geo geo "Cidade inventada, geográfico" $CIDADE
fig modos cidade-esq esq "Cidade inventada, esquemático" $CIDADE
fig modos rmr-geo geo "RMR, geográfico" $RMR
fig modos rmr-esq esq "RMR, esquemático" $RMR
fig modos regic-geo geo "REGIC PE, geográfico" $REGIC
fig modos regic-esq esq "REGIC PE, esquemático" $REGIC

section fixo "Posições fixas (--pin)" "Um meio-termo entre o geográfico e o esquemático: cada lugar fica no seu ponto do mapa (o contorno continua atrás) e só os trechos são dobrados em 0°, 45° e 90°. Lembra mais o mapa; em troca, não tem as garantias do esquemático (dois trechos podem sair de um lugar na mesma direção ou se cruzar; o que não deu para evitar sai num aviso)."
fig fixo regic-fixo esq "REGIC PE, posições fixas, cantos suaves" $REGIC --pin --corners smooth --corner-radius 14
fig fixo regic-fixo-reto esq "REGIC PE, posições fixas, cantos redondos" $REGIC --pin
fig fixo regic-fixo-sentidos esq "REGIC PE, posições fixas, duas cores por sentido" $REGIC --pin --corners smooth --corner-radius 14 --directions split --direction-colours
fig fixo rmr-fixo esq "RMR, posições fixas" $RMR --pin --corners smooth --corner-radius 14
fig fixo cidade-fixo esq "Cidade inventada, posições fixas" $CIDADE --pin --corners smooth --corner-radius 14
fig fixo linhas-fixo esq "Linhas, posições fixas" $LINHAS --pin
fig fixo regic-fixo-escuro esq "REGIC PE, posições fixas, escuro, trilhos" $REGIC --pin --corners smooth --corner-radius 14 --theme dark --stroke rails --palette amber
fig fixo regic-orto esq "REGIC PE, só horizontais e verticais, cantos em arco (raio 10)" $REGIC --ortho --corners smooth --corner-radius 10
fig fixo regic-orto-chanfro esq "REGIC PE, só horizontais e verticais, cantos chanfrados (8 px)" $REGIC --ortho --corners bevel --corner-radius 8
fig fixo regic-orto-reto esq "REGIC PE, só horizontais e verticais, cantos vivos" $REGIC --ortho --corners mitre
fig fixo rmr-orto esq "RMR, só horizontais e verticais" $RMR --ortho --corners smooth --corner-radius 10
fig fixo regic-fixo-chanfro esq "REGIC PE, posições fixas, cantos chanfrados" $REGIC --pin --corners bevel --corner-radius 8
fig fixo regic-fixo-esmaecido esq "REGIC PE, posições fixas, esmaecimento por volume (--fade 0.7)" $REGIC --pin --corners smooth --corner-radius 14 --fade 0.7
fig fixo regic-fixo-esmaecido-sentidos esq "REGIC PE, posições fixas, sentidos, escuro, esmaecimento 0.6" $REGIC --pin --fade 0.6 --directions split --direction-colours --theme dark

if [ -f "$ZONAS" ]; then
  section zonas "Origem e destino por zona (RMR)" "A matriz por zona da Região Metropolitana do Recife: as 732 zonas uma a uma e agrupadas nas 133 macrozonas (--group), nos três modos."
  fig zonas zonas-todas geo "732 zonas, geográfico" $ZONAS
  fig zonas zonas-grupo-geo geo "133 macrozonas, geográfico" $ZONAS --group
  fig zonas zonas-grupo-fixo esq "133 macrozonas, posições fixas" $ZONAS --group --pin --corners smooth --corner-radius 12
  fig zonas zonas-grupo-esq esq "133 macrozonas, esquemático" $ZONAS --group
  fig zonas zonas-grupo-sentidos esq "133 macrozonas, posições fixas, duas cores por sentido" $ZONAS --group --pin --corners smooth --corner-radius 12 --directions split --direction-colours
  fig zonas zonas-grupo-escuro esq "133 macrozonas, posições fixas, escuro" $ZONAS --group --pin --corners smooth --corner-radius 12 --theme dark --palette amber
fi

section interativo "Páginas interativas" "Com --html sai uma página autocontida: zoom, foco num lugar ou num trecho e dicas ricas ao passar o mouse (volumes por sentido, parte do total, as principais ligações do lugar e os maiores pares do trecho, com barras). Clique na miniatura para abrir a página."
page interativo pagina-regic "REGIC PE, geográfico e posições fixas" $REGIC --pin --corners smooth --corner-radius 14
page interativo pagina-linhas "Cidade inventada, linhas por categoria" $LINHAS --schematic
page interativo pagina-rmr "RMR por município, duas cores por sentido" $RMR --schematic --directions split --direction-colours
if [ -f "$ZONAS" ]; then
  page interativo pagina-zonas "RMR, 133 macrozonas" $ZONAS --group --pin --corners smooth --corner-radius 12
fi

section maplibre "Sobre um mapa (MapLibre GL)" "Os mesmos corredores como camadas de um mapa MapLibre GL, com zoom, arrasto e os números ao passar o mouse; um botão troca entre o traçado geográfico e o de posições fixas. A página precisa de rede: carrega o MapLibre de um CDN e o mapa de fundo do OpenFreeMap. Feita por tools/maplibre.py a partir do contrato de desenho (spec.json)."
mapa maplibre mapa-regic "REGIC PE sobre MapLibre" $DATA/regic_pe.json --k 1
mapa maplibre mapa-rmr "RMR por município sobre MapLibre" $RMR
if [ -f "$ZONAS" ]; then
  mapa maplibre mapa-zonas "RMR, 133 macrozonas sobre MapLibre" $ZONAS --group
fi

section linhas "Linhas por categoria" "Com uma categoria em cada fluxo (aqui, o modo de transporte), cada categoria vira uma linha colorida ao longo dos corredores, como num mapa de metrô: a ordem das linhas evita cruzamentos, conectores ligam a mesma linha de um trecho ao seguinte sob o símbolo do lugar, e a paleta é segura para daltônicos. Largura fixa (padrão) ou repartida pelo volume (--line-width flow)."
fig linhas linhas-geo geo "Linhas, geográfico" $LINHAS
fig linhas linhas-esq esq "Linhas, esquemático" $LINHAS
fig linhas linhas-fluxo-geo geo "Linhas com largura pelo volume, geográfico" $LINHAS --line-width flow
fig linhas linhas-fluxo-esq esq "Linhas com largura pelo volume, esquemático" $LINHAS --line-width flow
fig linhas linhas-escuro esq "Linhas, tema escuro" $LINHAS --theme dark
fig linhas linhas-suave esq "Linhas, cantos suaves (raio 16)" $LINHAS --corners smooth --corner-radius 16
fig linhas linhas-esquadria esq "Linhas, esquadria" $LINHAS --corners mitre
fig linhas linhas-max3 esq "No máximo 3 categorias (as menores viram outros)" $LINHAS --max-categories 3
fig linhas linhas-cores esq "Cores escolhidas (--line-colours)" $LINHAS --line-colours "#1D1E20,#C9372C,#1F5FAD"

section english "English" "Every fixed text of the figure (legend, honesty line, tooltips) and of the interactive page in English, with --lang en; numbers as 12,345 and 4.5k."
fig english en-lines esq "Lines, schematic" $LINHAS --lang en
fig english en-lines-dark geo "Lines, geographic, dark" $LINHAS --lang en --theme dark
fig english en-rmr geo "RMR, corridors" $RMR --lang en
fig english en-regic esq "REGIC PE, schematic, split lanes" $REGIC --lang en --directions split --direction-colours

rm -rf "$OUT/tmp"

# The index.
esc() { local s=$1; s=${s//&/&amp;}; s=${s//</&lt;}; s=${s//>/&gt;}; s=${s//\"/&quot;}; printf '%s' "$s"; }
{
  cat <<'HEAD'
<!doctype html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>milkflow — galeria de estilos</title>
<style>
  :root { --ink: #1D1E20; --soft: #5E636A; --line: #E2E0DA; --paper: #FBFAF7; }
  body { margin: 0; padding: 24px 16px 48px; background: var(--paper); color: var(--ink);
         font: 15px/1.45 'Helvetica Neue', Helvetica, Arial, sans-serif; }
  main { max-width: 1400px; margin: 0 auto; }
  h1 { font-size: 26px; margin: 0 0 4px; }
  h2 { font-size: 19px; margin: 36px 0 2px; border-top: 1px solid var(--line); padding-top: 18px; }
  p.note { color: var(--soft); margin: 0 0 14px; max-width: 70em; }
  nav a { margin-right: 14px; color: var(--ink); }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(300px, 1fr)); gap: 18px; }
  figure { margin: 0; background: #fff; border: 1px solid var(--line); border-radius: 6px; padding: 8px; }
  figure a { display: block; }
  figure img { display: block; width: 100%; height: 300px; object-fit: contain; background: #F3F2EE; }
  figcaption { font-size: 13px; margin-top: 6px; }
  figcaption b { display: block; }
  code { display: block; font: 11.5px/1.35 ui-monospace, Menlo, Consolas, monospace; color: var(--soft);
         white-space: pre-wrap; word-break: break-word; margin-top: 3px; }
</style>
</head>
<body>
<main>
<h1>milkflow — galeria de estilos</h1>
<p class="note">Paletas, traços, sentidos, cantos, parâmetros, posições fixas, zonas, páginas interativas, mapas MapLibre, linhas por categoria e textos em inglês. Clique numa miniatura para abrir o SVG (ou a página).
Dados: uma cidade inventada (sintética, <code style="display:inline">tools/cidade.py</code>), a Região Metropolitana do Recife por município e a rede urbana do IBGE (REGIC) em Pernambuco.</p>
HEAD
  printf '<nav>'
  for s in "${SECTIONS[@]}"; do IFS='|' read -r id title _ <<< "$s"; printf '<a href="#%s">%s</a>' "$id" "$(esc "$title")"; done
  printf '</nav>\n'
  for s in "${SECTIONS[@]}"; do
    IFS='|' read -r id title note <<< "$s"
    printf '<h2 id="%s">%s</h2>\n<p class="note">%s</p>\n<div class="grid">\n' "$id" "$(esc "$title")" "$(esc "$note")"
    for e in "${ENTRIES[@]}"; do
      IFS='|' read -r sec file caption cmd thumb <<< "$e"
      [ "$sec" = "$id" ] || continue
      printf '<figure><a href="%s"><img src="%s" alt="%s" loading="lazy"></a><figcaption><b>%s</b><code>%s</code></figcaption></figure>\n' \
        "$file" "${thumb:-$file}" "$(esc "$caption")" "$(esc "$caption")" "$(esc "$cmd")"
    done
    printf '</div>\n'
  done
  printf '</main>\n</body>\n</html>\n'
} > "$OUT/index.html"

echo "galeria: ${#ENTRIES[@]} figuras e $OUT/index.html"
