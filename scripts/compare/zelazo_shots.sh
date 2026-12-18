#!/usr/bin/env bash
# The screens of the zelazo viewer as PNG files named <group>__<screen>.png, over the fixture files: bash zelazo_shots.sh <output directory> <fixture directory>
set -euo pipefail
OUT=$(realpath -m "$1")
FIXTURE=$(realpath "$2")
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
BIN=${BIN:-$ROOT/zelazo_gui/target/debug/dcmki_viewer_zelazo}
[ -x "$BIN" ] || { echo "no binary at $BIN, build it first (cd zelazo_gui && cargo build)" >&2; exit 1; }
mkdir -p "$OUT"
shot() { "$BIN" "${@:3}" --png "$OUT/$1.png" --screen "$2" >/dev/null; }
shot empty__main file
shot file__single file "$FIXTURE/single.dcm"
shot file__multi file "$FIXTURE/multi_frame.dcm"
shot directory__list directory "$FIXTURE"
shot about__main about "$FIXTURE/multi_frame.dcm"
shot tags__search search "$FIXTURE/multi_frame.dcm"
shot tags__hidden tags_hidden "$FIXTURE/multi_frame.dcm"
echo "wrote $(ls "$OUT"/*.png | wc -l) screens to $OUT"
