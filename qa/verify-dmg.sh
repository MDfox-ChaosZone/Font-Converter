#!/bin/bash
# Run from either macOS packaging workflow, without opening Finder.
set -euo pipefail
image=${1:?Expected a DMG path}
hdiutil verify "$image"
volume=$(mktemp -d)
hdiutil attach -readonly -nobrowse -mountpoint "$volume" "$image"
trap 'hdiutil detach "$volume" && rmdir "$volume"' EXIT
codesign --verify --deep --strict "$volume/Font Converter.app"
test "$(readlink "$volume/Applications")" = /Applications
test -s "$volume/.background.tiff"
python3 - "$volume" <<'PY'
import sys
from pathlib import Path
from ds_store import DSStore

with DSStore.open(str(Path(sys.argv[1]) / '.DS_Store'), 'r') as store:
    root = store['.']
    if root['icvp']['backgroundType'] != 2 or not root['pBBk']:
        raise SystemExit('Finder background missing')
    left, y = store['Font Converter.app']['Iloc']
    right, other_y = store['Applications']['Iloc']
    # The built-in 640 px background has its arrow between x=266 and 392.
    if not (0 < left < 266 < 392 < right < 640 and y == other_y and 81 <= y <= 152):
        raise SystemExit('Expected app and Applications on either side of the arrow')
PY
