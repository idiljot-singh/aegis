#!/usr/bin/env sh
# Converts STATUS.md and every docs/**/*.md to DOCX in review/docs-docx/ (gitignored), same folder layout.
# Mermaid diagrams are rendered to PNG with mermaid-cli (npx) using the local Chrome; set CHROME to override, PATHSEP=: off Windows.
set -e
cd "$(dirname "$0")/.."
out=review/docs-docx
tmp=review/.mermaid
chrome="${CHROME:-C:/Program Files/Google/Chrome/Application/chrome.exe}"
mkdir -p "$tmp"
printf '{"executablePath":"%s","protocolTimeout":300000}' "$chrome" > "$tmp/puppeteer.json"
for f in STATUS.md $(find docs -name '*.md'); do
  d="$out/$(dirname "$f")"
  mkdir -p "$d"
  src="$f"
  if grep -q '```mermaid' "$f"; then
    mkdir -p "$tmp/$(dirname "$f")"
    src="$tmp/$f"
    # Headless Chrome flakes now and then (screenshot timeout, profile lock); try three times.
    for try in 1 2 3; do
      PUPPETEER_SKIP_DOWNLOAD=1 npx -y @mermaid-js/mermaid-cli@11.4.2 -q -p "$tmp/puppeteer.json" -i "$f" -o "$src" -e png -s 2 && break
      [ "$try" = 3 ] && exit 1
      echo "retry $f" >&2
    done
  fi
  pandoc "$src" -f gfm -t docx --toc --resource-path="$(dirname "$src")${PATHSEP:-;}$(dirname "$f")" -o "$d/$(basename "$f" .md).docx"
done
echo "$(find "$out" -name '*.docx' | wc -l) files in $out"
