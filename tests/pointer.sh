#!/usr/bin/env bash
# Run on an isolated 1360x856 X11 display without a window manager, at 1x scale.
set -euo pipefail
sandbox=$(mktemp -d)
export XDG_CONFIG_HOME="$sandbox/config"
mkdir "$sandbox/Notes"
echo 'The first note' >"$sandbox/Notes/A.md"
echo 'The second note' >"$sandbox/Notes/B.md"
target/debug/folio "$sandbox/Notes" &
app=$!
trap 'kill "$app" 2>/dev/null || true; rm -rf "$sandbox"' EXIT
id=$(timeout 20 xdotool search --sync --pid "$app" --name Folio | head -1)
xdotool windowmap "$id" windowfocus "$id" windowsize "$id" 1320 808
sleep 2
move() { xdotool mousemove --window "$id" "$1" "$2" sleep .12; }
# Drag the explorer wider and click the otherwise empty right edge next to B.
move 272 270
xdotool mousedown 1 sleep .15
move 315 270
move 360 270
xdotool mouseup 1 sleep .4
move 339 119
xdotool click 1 sleep .35 key ctrl+e sleep .4 type --delay 55 'Selected B. '
sleep 1
grep -qF 'Selected B.' "$sandbox/Notes/B.md"
grep -qx 'The first note' "$sandbox/Notes/A.md"
# Give the graph a known, stationary single node by using a fresh vault.
kill "$app"
wait "$app" || true
mkdir "$sandbox/Single"
echo 'Single' >"$sandbox/Single/Only.md"
target/debug/folio "$sandbox/Single" &
app=$!
id=$(timeout 20 xdotool search --sync --pid "$app" --name Folio | head -1)
xdotool windowmap "$id" windowfocus "$id" windowsize "$id" 1320 808
sleep 2
xdotool key ctrl+g sleep 1
# Check the actual purple node location, independent of the keyboard state.
pixel() {
    import -window "$id" -crop "1x1+$1+$2" +repage -depth 8 rgb:- | od -An -tx1 | tr -d ' \n'
}
test "$(pixel 673 430)" = b39afa
# A label miss, a node drag and a real click must leave us in exactly one editor.
move 706 438
xdotool click 1 sleep .25
test "$(pixel 673 430)" = b39afa
move 673 430
xdotool mousedown 1 sleep .12
move 758 480
test "$(pixel 758 480)" = b39afa
test "$(pixel 673 430)" != b39afa
xdotool mouseup 1 sleep 3 key 0 sleep .2
test "$(pixel 673 430)" = b39afa
move 673 430
xdotool click 1 sleep .4
test "$(pixel 673 430)" != b39afa
xdotool key ctrl+e sleep .4 type --delay 55 'Clicked node. '
sleep 1
grep -qF 'Clicked node.' "$sandbox/Single/Only.md"
echo 'Pointer checks passed'
