#!/bin/sh
# Draws the icons (tools/make_icons.swift) into packaging/ and makes the Windows .ico
# files from them (PNG-compressed entries, 16 to 256 pixels). The macOS .icns are made
# when bundling (tools/bundle_macos.sh). Run after changing the design; the results are
# committed, so a build needs neither Swift nor this script.
set -e
cd "$(dirname "$0")/.."
TMP="target/icons"
mkdir -p "$TMP" packaging/macos packaging/windows
swift tools/make_icons.swift "$TMP"
cp "$TMP/icon_1024.png" packaging/macos/icon_1024.png
cp "$TMP/kibble_doc_1024.png" packaging/macos/kibble_doc_1024.png
cp "$TMP/icon_windows_1024.png" packaging/windows/icon_1024.png
ico() {
  for s in 16 24 32 48 64 128 256; do sips -z $s $s "$1" --out "$TMP/ico_$s.png" >/dev/null; done
  python3 - "$2" "$TMP" <<'PY'
import struct, sys
out, tmp = sys.argv[1], sys.argv[2]
sizes = [16, 24, 32, 48, 64, 128, 256]
pngs = [open(f"{tmp}/ico_{s}.png", "rb").read() for s in sizes]
head = struct.pack("<HHH", 0, 1, len(sizes))
at = 6 + 16 * len(sizes)
entries = b""
for s, data in zip(sizes, pngs):
    entries += struct.pack("<BBBBHHII", s % 256, s % 256, 0, 0, 1, 32, len(data), at)
    at += len(data)
open(out, "wb").write(head + entries + b"".join(pngs))
print(out)
PY
}
ico packaging/windows/icon_1024.png packaging/windows/kibble-481.ico
ico packaging/macos/kibble_doc_1024.png packaging/windows/kibble-document.ico
