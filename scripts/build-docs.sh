#!/usr/bin/env bash
# Render the Markdown docs to styled, self-contained HTML in ONE folder, docs/html/ (zip that folder to share it).
#   docs/guide/*.md      -> docs/html/*.html            (README.md -> index.html; opened by BioNet's Help menu)
#   docs/companion/*.md  -> docs/html/companion/*.html
# Every page embeds its images and style, so a page also works on its own. The Markdown stays the source. Needs pandoc.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
src="$root/docs/_html"
command -v pandoc >/dev/null || { echo "pandoc not found" >&2; exit 1; }
render() { # <source dir> <output dir>
  mkdir -p "$2"
  for md in "$1"/*.md; do
    name="$(basename "${md%.md}")"; [ "$name" = README ] && name=index
    title="$(sed -n 's/^# *//p;T;q' "$md")"
    pandoc -f gfm -t html5 --embed-resources --standalone --resource-path "$1" --template "$src/template.html" \
      --lua-filter "$src/links.lua" --toc --toc-depth=2 --metadata "pagetitle=${title:-BioNet}" "$md" -o "$2/$name.html"
    echo "$2/$name.html"
  done
}
rm -rf "$root/docs/html"
render "$root/docs/guide" "$root/docs/html"
cp -R "$root/docs/guide/img" "$root/docs/html/img"
[ -d "$root/docs/companion" ] && render "$root/docs/companion" "$root/docs/html/companion"
du -sh "$root/docs/html"
