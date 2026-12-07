#!/usr/bin/env bash
# Capture a screenshot of the running macrocosm window on macOS (gpui draws with Metal there).
# For headless Linux capture, see scripts/shot.sh.
#   bash scripts/mac-shot.sh [name]                                # saves to ${SHOTS_DIR:-./shots}/<name>.png
#   DOCKER_CONTAINER=<container> bash scripts/mac-shot.sh [name]   # also copies into <container>:${SHOTS_DIR:-/tmp/macrocosm-shots}/<name>.png
# Start the app first; APP is its process name (default macrocosm). Your terminal
# needs System Settings > Privacy & Security > Screen Recording, or screencapture returns only the wallpaper.
set -euo pipefail
name="${1:-shot}"
app="${APP:-macrocosm}"
container="${DOCKER_CONTAINER:-}"
if [ -n "$container" ]; then
  shots="${SHOTS_DIR:-/tmp/macrocosm-shots}"
else
  shots="${SHOTS_DIR:-./shots}"
fi

wid=$(swift - "$app" <<'SWIFT'
import CoreGraphics
let owner = CommandLine.arguments[1]
let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as! [[String: Any]]
for w in list where (w[kCGWindowOwnerName as String] as? String) == owner
                 && (w[kCGWindowLayer as String] as? Int) == 0 {
  print(w[kCGWindowNumber as String] as! Int); break
}
SWIFT
)
[ -n "$wid" ] || { echo "mac-shot: no window owned by '$app' on screen (start the app, or set APP=)" >&2; exit 1; }

if [ -n "$container" ]; then
  out=$(mktemp -t macrocosm-shot).png
  screencapture -x -o -l "$wid" "$out"
  docker exec "$container" mkdir -p "$shots"
  docker cp "$out" "$container:$shots/$name.png"
  rm -f "$out"
  echo "mac-shot: $container:$shots/$name.png"
else
  mkdir -p "$shots"
  out="$shots/$name.png"
  screencapture -x -o -l "$wid" "$out"
  echo "mac-shot: $out"
fi
