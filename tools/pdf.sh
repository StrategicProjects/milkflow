#!/usr/bin/env bash
# Compile a standalone TikZ figure written by `milkflow --tikz standalone`
# (or by milkflow::tikz::render with `standalone: true`) into a PDF.
#
#   tools/pdf.sh FIGURE.tex [OUT.pdf] [--engine lualatex|pdflatex]
#
# The core library never produces PDF (plan, decision D7): this script is
# the whole PDF path. It runs the engine (lualatex by default, else
# pdflatex) in a fresh temporary directory, under the directory of the
# output, with -no-shell-escape and -halt-on-error, and copies only the PDF
# back. OUT.pdf defaults to FIGURE.pdf next to the input. The time of the
# compilation is printed on stderr.
set -euo pipefail

usage() { echo "usage: $0 FIGURE.tex [OUT.pdf] [--engine lualatex|pdflatex]" >&2; exit 2; }

engine=""
args=()
while [ $# -gt 0 ]; do
  case "$1" in
    --engine) [ $# -ge 2 ] || usage; engine="$2"; shift 2 ;;
    -h|--help) usage ;;
    *) args+=("$1"); shift ;;
  esac
done
[ ${#args[@]} -ge 1 ] && [ ${#args[@]} -le 2 ] || usage
tex="${args[0]}"
[ -f "$tex" ] || { echo "$0: no such file: $tex" >&2; exit 1; }
out="${args[1]:-${tex%.tex}.pdf}"

if [ -z "$engine" ]; then
  if command -v lualatex >/dev/null 2>&1; then engine=lualatex
  elif command -v pdflatex >/dev/null 2>&1; then engine=pdflatex
  else echo "$0: neither lualatex nor pdflatex is on PATH" >&2; exit 1; fi
fi
case "$engine" in lualatex|pdflatex) ;; *) echo "$0: unknown engine $engine" >&2; exit 2 ;; esac
command -v "$engine" >/dev/null 2>&1 || { echo "$0: $engine is not on PATH" >&2; exit 1; }

outdir="$(cd "$(dirname "$out")" && pwd)"
work="$(mktemp -d "$outdir/.milkflow-pdf.XXXXXX")"
trap 'rm -rf "$work"' EXIT
cp "$tex" "$work/figure.tex"

start=$(date +%s)
if ! (cd "$work" && "$engine" -interaction=nonstopmode -halt-on-error -no-shell-escape figure.tex >figure.out 2>&1); then
  echo "$0: $engine failed; the end of its log:" >&2
  tail -n 30 "$work/figure.log" >&2 2>/dev/null || tail -n 30 "$work/figure.out" >&2
  exit 1
fi
end=$(date +%s)
cp "$work/figure.pdf" "$out"
echo "$engine: $out ($((end - start)) s)" >&2
