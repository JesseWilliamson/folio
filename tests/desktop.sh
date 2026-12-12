#!/usr/bin/env bash
# Run from the project root inside a disposable X11 display.
set -euo pipefail
sandbox=$(mktemp -d)
export XDG_CONFIG_HOME="$sandbox/config"
cp -R sample "$sandbox/Harbour"
target/debug/folio "$sandbox/Harbour" &
app=$!
trap 'kill "$app" 2>/dev/null || true; rm -rf "$sandbox"' EXIT
id=$(timeout 20 xdotool search --sync --pid "$app" --name Folio | head -1)
xdotool windowmap "$id" windowfocus "$id" windowsize "$id" 1320 808
sleep 2
key() { xdotool key --clearmodifiers "$1"; sleep 0.55; }
key ctrl+n
xdotool type --delay 70 'Ideas/Field test'
key Return
xdotool type --delay 70 'Hello from Folio'
sleep 1
note="$sandbox/Harbour/Ideas/Field test.md"
grep -Fx 'Hello from Folio' "$note"
key ctrl+o
xdotool type --delay 80 'Tide tables'
key Return
key ctrl+e
xdotool type --delay 70 'Visited today. '
sleep 1
grep -F 'Visited today.' "$sandbox/Harbour/Atlas/Tide tables.md"
echo "Edited outside" >"$sandbox/Harbour/Atlas/Tide tables.md"
xdotool type --delay 70 'Local draft'
sleep 1
grep -Fx 'Edited outside' "$sandbox/Harbour/Atlas/Tide tables.md"
kill -0 "$app"
echo "Desktop smoke checks passed"
