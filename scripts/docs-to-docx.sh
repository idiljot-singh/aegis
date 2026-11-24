#!/usr/bin/env sh
# Converts STATUS.md and every docs/**/*.md to DOCX in review/docs-docx/ (gitignored), same folder layout.
# ponytail: Mermaid blocks stay as code text; render them with mermaid-cli if diagrams are needed in Word.
set -e
cd "$(dirname "$0")/.."
out=review/docs-docx
for f in STATUS.md $(find docs -name '*.md'); do
  d="$out/$(dirname "$f")"
  mkdir -p "$d"
  pandoc "$f" -f gfm -t docx --toc --resource-path="$(dirname "$f")" -o "$d/$(basename "$f" .md).docx"
done
echo "$(find "$out" -name '*.docx' | wc -l) files in $out"
