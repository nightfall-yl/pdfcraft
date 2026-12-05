#!/usr/bin/env bash
# Regenerate PdfCraft's app icons from assets/app-icon/pdfcraft-master.icns, and the Windows PDF
# file icon from assets/app-icon/pdfcraft-document.svg.
#
# The .icns is the master: its largest embedded PNG is the source for every PNG, the .ico, the
# rebuilt .icns and the web favicon. The supplied artwork is 256 px, so the 512 and 1024 px
# outputs are upscaled.
#
# Needs: macOS (sips and iconutil), python3 (stdlib only, for the .ico), and optionally resvg
# (brew install resvg) for the Windows document icon. The outputs are committed, so building and
# packaging never need these tools. After running it, update the sha256 values in ATTRIBUTION.toml,
# then `cargo xtask assets --write`.
#
#   packaging/icons.sh [path/to/master.icns]
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DIR="$ROOT/assets/app-icon"
MASTER="${1:-$DIR/pdfcraft-master.icns}"
ID="ai.storyteller.pdfcraft"
WEB="$ROOT/apps/pdfcraft-web"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

for tool in sips iconutil python3; do
  command -v "$tool" >/dev/null || { echo "error: $tool not found (macOS)" >&2; exit 1; }
done
[[ -f "$MASTER" ]] || { echo "error: master icon not found: $MASTER" >&2; exit 1; }

# Pull the largest PNG representation out of the .icns. Extract it before writing any output so
# rebuilding pdfcraft.icns never reads the file it replaces.
python3 - "$MASTER" "$TMP/master.png" <<'PY'
import struct, sys

src, out = sys.argv[1], sys.argv[2]
data = open(src, "rb").read()
if data[:4] != b"icns":
    sys.exit(f"error: {src} is not an .icns file")
offset = 8
best = None
while offset + 8 <= len(data):
    length = struct.unpack(">I", data[offset + 4:offset + 8])[0]
    payload = data[offset + 8:offset + length]
    if payload[:8] == b"\x89PNG\r\n\x1a\n":
        width, height = struct.unpack(">II", payload[16:24])
        if best is None or width > best[0]:
            best = (width, height, payload)
    if length < 8:
        break
    offset += length
if best is None:
    sys.exit(f"error: {src} has no PNG representation")
open(out, "wb").write(best[2])
PY

render() {
  sips -z "$2" "$2" "$1" --out "$3" >/dev/null
}

# Pack PNG files into a Windows .ico with PNG-compressed entries.
pack_ico() {
  local out="$1"
  shift
  python3 - "$out" "$@" <<'PY'
import struct, sys

out, pngs = sys.argv[1], sys.argv[2:]
blobs = [open(path, "rb").read() for path in pngs]
head = struct.pack("<HHH", 0, 1, len(blobs))
entries, data, offset = b"", b"", 6 + 16 * len(blobs)
for blob in blobs:
    width, height = struct.unpack(">II", blob[16:24])  # IHDR
    entries += struct.pack("<BBBBHHII", width % 256, height % 256, 0, 0, 1, 32, len(blob), offset)
    data += blob
    offset += len(blob)
open(out, "wb").write(head + entries + data)
PY
}

# 1024 px PNG: the runtime Dock icon on macOS (apps/pdfcraft/src/main.rs).
render "$TMP/master.png" 1024 "$DIR/pdfcraft-1024.png"

# Linux hicolor theme (also the runtime icon on Windows and Linux).
for s in 16 24 32 48 64 128 256 512; do
  mkdir -p "$DIR/hicolor/${s}x${s}/apps"
  render "$TMP/master.png" "$s" "$DIR/hicolor/${s}x${s}/apps/$ID.png"
done
# The master is raster, so there is no scalable variant to install.
rm -rf "$DIR/hicolor/scalable"

# Windows .ico: 16-256 px. The document icon has its own resource in pdfcraft.exe; the app icon
# remains the first/default icon.
ICO_PNGS=()
for s in 16 20 24 32 40 48 64 128 256; do
  render "$TMP/master.png" "$s" "$TMP/pdfcraft-$s.png"
  ICO_PNGS+=("$TMP/pdfcraft-$s.png")
done
pack_ico "$DIR/pdfcraft.ico" "${ICO_PNGS[@]}"

# Browser tab icon for the web build.
WEB_PNGS=()
for s in 16 32 48; do
  render "$TMP/master.png" "$s" "$TMP/favicon-$s.png"
  WEB_PNGS+=("$TMP/favicon-$s.png")
done
pack_ico "$WEB/favicon.ico" "${WEB_PNGS[@]}"

# macOS .icns from a full iconset.
SET="$TMP/pdfcraft.iconset"
mkdir -p "$SET"
for s in 16 32 128 256 512; do
  render "$TMP/master.png" "$s" "$SET/icon_${s}x${s}.png"
  render "$TMP/master.png" $((s * 2)) "$SET/icon_${s}x${s}@2x.png"
done
iconutil -c icns -o "$TMP/pdfcraft.icns" "$SET"
cp "$TMP/pdfcraft.icns" "$DIR/pdfcraft.icns"

# The Windows PDF file icon still comes from its vector master.
if command -v resvg >/dev/null; then
  DOC_PNGS=()
  for s in 16 20 24 32 40 48 64 128 256; do
    resvg -w "$s" -h "$s" "$DIR/pdfcraft-document.svg" "$TMP/document-$s.png" </dev/null
    DOC_PNGS+=("$TMP/document-$s.png")
  done
  pack_ico "$DIR/pdfcraft-document.ico" "${DOC_PNGS[@]}"
else
  echo "warning: resvg not found; pdfcraft-document.ico left as committed" >&2
fi

echo "icons written to $DIR and $WEB/favicon.ico"
