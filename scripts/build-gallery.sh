#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
OUT_DIR="${1:-$REPO_ROOT/website/public/gallery}"
TMP_ROOT="$REPO_ROOT/.tmp"
STAGING="$TMP_ROOT/gallery-web"

cleanup() {
  rm -rf "$STAGING"
  rmdir "$TMP_ROOT" 2>/dev/null || true
}
trap cleanup EXIT

if ! nsh component list | grep -q '^web .*installed'; then
  nsh component add web
fi

if [ "$(uname -s)" = "Linux" ]; then
  export AR_wasm32_unknown_unknown="${AR_wasm32_unknown_unknown:-llvm-ar}"
fi

rm -rf "$STAGING"
mkdir -p "$STAGING"

(cd "$REPO_ROOT/examples/gallery" && nsh package --target web . --out "$STAGING")

INDEX_FILE="$(find "$STAGING" -maxdepth 3 -type f -name index.html | head -n 1 || true)"
if [ -z "$INDEX_FILE" ]; then
  echo "error: nsh package --target web did not produce index.html in $STAGING" >&2
  exit 1
fi
SRC_DIR="$(dirname "$INDEX_FILE")"

find "$SRC_DIR" -type f \( -name '*.br' -o -name '*.gz' \) -delete

rm -rf "$OUT_DIR"
mkdir -p "$OUT_DIR"
cp -R "$SRC_DIR"/. "$OUT_DIR"/

TARGET_INDEX="$OUT_DIR/index.html"
if ! grep -qi 'name="robots"' "$TARGET_INDEX"; then
  if ! grep -qi '<head' "$TARGET_INDEX"; then
    echo "error: <head> tag not found in $TARGET_INDEX" >&2
    exit 1
  fi
  awk '
    !done && tolower($0) ~ /<head[^>]*>/ {
      sub(/<head[^>]*>/, "&<meta name=\"robots\" content=\"noindex, follow\">")
      done = 1
    }
    { print }
  ' "$TARGET_INDEX" > "$TARGET_INDEX.next"
  mv "$TARGET_INDEX.next" "$TARGET_INDEX"
fi

echo "Gallery web build written to $OUT_DIR"
