#!/usr/bin/env bash
# The screens of the Slint viewer on a virtual display, named as zelazo_shots.sh names the matching ones:
# bash slint_shots.sh <output directory> <fixture directory>   (needs Xvfb, xdotool, imagemagick and a built target/debug/dcmki_viewer)
set -euo pipefail
OUT=$(realpath -m "$1")
FIXTURE=$(realpath "$2")
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
BIN=${BIN:-$ROOT/target/debug/dcmki_viewer}
WIDTH=1700 HEIGHT=1000
SETTLE=${SETTLE:-3}
# Centres of the toolbar buttons and of the search box, in the window of the size above. The Slint toolbar is centred, so the
# toggle of the list is where the cluster of the file name of the first file (second.dcm) puts it, the others are for multi_frame.dcm.
FILES_TOGGLE_X=450 TOOLBAR_Y=24
ABOUT_X=830
TAGS_TOGGLE_X=870
SEARCH_X=1400 SEARCH_Y=64
SEARCH_QUERY=patient
export DISPLAY=:${COMPARE_DISPLAY:-96}
for tool in Xvfb xdotool import; do command -v "$tool" >/dev/null || { echo "missing tool: $tool" >&2; exit 1; }; done
[ -x "$BIN" ] || { echo "no binary at $BIN, build it first (cargo build)" >&2; exit 1; }
WORK=$ROOT/tmp/compare/slint_home
mkdir -p "$OUT" "$WORK"
Xvfb "$DISPLAY" -screen 0 "${WIDTH}x${HEIGHT}x24" >/dev/null 2>&1 &
XVFB=$!
trap 'kill ${APP:-0} $XVFB 2>/dev/null || true' EXIT
sleep 1
click() { xdotool mousemove "$1" "$2" click 1; sleep 1; }
# shot <name> <path or -> [action...]: a fresh start of the viewer, the actions, one picture
shot() {
    local name=$1 path=$2
    shift 2
    local args=()
    [ "$path" = "-" ] || args=("$path")
    HOME="$WORK" XDG_CONFIG_HOME="$WORK/config" XDG_CACHE_HOME="$WORK/cache" "$BIN" "${args[@]}" >"$WORK/app.log" 2>&1 &
    APP=$!
    sleep "$SETTLE"
    xdotool search --name . windowmove 0 0 windowsize "$WIDTH" "$HEIGHT" 2>/dev/null || true
    # Without a window manager nothing has the keyboard focus, and the typed text would go nowhere
    xdotool windowfocus "$(xdotool search --onlyvisible --name . | head -1)" 2>/dev/null || true
    sleep 1
    for action in "$@"; do eval "$action"; done
    import -window root "$OUT/$name.png"
    kill "$APP" 2>/dev/null || true
    wait "$APP" 2>/dev/null || true
}

shot empty__main -
shot file__single "$FIXTURE/single.dcm"
shot file__multi "$FIXTURE/multi_frame.dcm"
shot directory__list "$FIXTURE" "click $FILES_TOGGLE_X $TOOLBAR_Y"
shot about__main "$FIXTURE/multi_frame.dcm" "click $ABOUT_X $TOOLBAR_Y"
shot tags__search "$FIXTURE/multi_frame.dcm" "click $SEARCH_X $SEARCH_Y" "xdotool type --delay 50 $SEARCH_QUERY; sleep 1"
shot tags__hidden "$FIXTURE/multi_frame.dcm" "click $TAGS_TOGGLE_X $TOOLBAR_Y"
echo "wrote $(ls "$OUT"/*.png | wc -l) screens to $OUT"
