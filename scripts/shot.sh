#!/bin/sh
# Headless Linux screenshot of macrocosm_gpui's window: builds the app, runs it on a virtual X display (Xvfb) with
# Mesa's software Vulkan (lavapipe) standing in for a GPU, waits for it to draw, and prints the screen as a base64 PNG
# between BEGIN and END lines (and optionally copies it to SHOTS_DIR if set). Needs xvfb, libvulkan1,
# mesa-vulkan-drivers, and imagemagick. Set CARGO_TARGET_DIR to reuse an existing gpui target dir; WAIT is the seconds
# before capture (default 20).
set -eu
cd "$(dirname "$0")/.."
make build-compose >&2
bin="${CARGO_TARGET_DIR:-$(pwd)/../gpui_dsl/target}/debug/macrocosm"
icd=$(ls /usr/share/vulkan/icd.d/lvp_icd.*.json 2>/dev/null | head -n 1 || true)
if [ -z "$icd" ]; then
  echo "shot: no lavapipe in /usr/share/vulkan/icd.d: install mesa-vulkan-drivers" >&2
  exit 2
fi
out=$(mktemp -d)
VK_ICD_FILENAMES="$icd" WAIT="${WAIT:-20}" BIN="$bin" OUT="$out" xvfb-run -a -s "-screen 0 1440x1000x24 -wr" sh -c '
  import -window root "$OUT/pre.png"
  echo "shot: empty screen mean $(convert "$OUT/pre.png" -format "%[fx:mean]" info:)" >&2
  RUST_LOG="${RUST_LOG:-info}" RUST_BACKTRACE=1 "$BIN" >"$OUT/app.log" 2>&1 &
  pid=$!
  sleep "$WAIT"
  if kill -0 "$pid" 2>/dev/null; then
    echo "shot: app alive at capture; libraries loaded:" >&2
    grep -oE "[^/ ]*(vulkan|lvp|X11|xcb|wayland|asound)[^/ ]*\.so[^ ]*" "/proc/$pid/maps" | sort -u >&2 || true
    echo "shot: sockets open: $(ls -l /proc/$pid/fd 2>/dev/null | grep -c socket)" >&2
    echo "shot: threads (name wchan):" >&2
    for t in /proc/$pid/task/*; do echo "  $(cat $t/comm) $(cat $t/wchan)"; done >&2
  else wait "$pid"; echo "shot: app exited before capture, status $?" >&2; fi
  if command -v xwininfo >/dev/null 2>&1; then
    echo "shot: x11 tree:" >&2
    xwininfo -root -tree >&2 || true
  fi
  if import -window "macrocosm" "$OUT/shot.png" 2>/dev/null && [ -s "$OUT/shot.png" ]; then
    echo "shot: captured window macrocosm" >&2
  else
    import -window root "$OUT/shot.png"
  fi
  echo "shot: app screen $(identify "$OUT/shot.png") mean $(convert "$OUT/shot.png" -format "%[fx:mean]" info:)" >&2
  kill "$pid" 2>/dev/null || true
'
if [ ! -s "$out/shot.png" ]; then
  echo "shot: no picture; the app said:" >&2
  cat "$out/app.log" >&2
  exit 3
fi
convert "$out/shot.png" -resize 60% -colors 128 "$out/small.png"
if [ -n "${SHOTS_DIR:-}" ]; then
  mkdir -p "$SHOTS_DIR"
  cp "$out/shot.png" "$SHOTS_DIR/shot.png"
fi
echo "-----BEGIN SHOT-----"
base64 "$out/small.png"
echo "-----END SHOT-----"
echo "shot: app log:" >&2
cat "$out/app.log" >&2
rm -rf "$out"
