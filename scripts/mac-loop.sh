#!/usr/bin/env bash
# macOS look-and-try loop, run in a local terminal:
#  - when a source file is saved (here or in ../gpui_dsl/lib), it rebuilds macrocosm, restarts it, and takes a shot
#    named `latest`; the build log is saved as build.log;
#  - it carries out step requests written to <SHOTS_DIR>/request, one step per line:
#      click X Y | drag X1 Y1 X2 Y2 | wait SECONDS | shot NAME
#    X Y are pixels in a shot from its top-left; when a request finishes it creates <SHOTS_DIR>/done and writes
#    steps.log. Restart the loop after editing scripts/mac-window.swift (compiled at start).
# Pictures land at <SHOTS_DIR>/<name>.png. It moves the mouse while carrying out a request.
#   bash scripts/mac-loop.sh                                     # local mode (SHOTS_DIR defaults to ./shots)
#   BUILD=0 bash scripts/mac-loop.sh                             # requests only, while `make dev 2>&1 | tee dev.log` runs
#   DOCKER_CONTAINER=<container> bash scripts/mac-loop.sh        # optional Docker container sync (SHOTS_DIR defaults to /tmp/macrocosm-shots)
# Your terminal app needs Screen Recording and Accessibility in System Settings > Privacy & Security.
set -uo pipefail
container="${DOCKER_CONTAINER:-}"
if [ -n "$container" ]; then
  shots="${SHOTS_DIR:-/tmp/macrocosm-shots}"
else
  shots="${SHOTS_DIR:-./shots}"
fi
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="$(cd ../gpui_dsl && pwd)/target"
bin="$CARGO_TARGET_DIR/debug/macrocosm"
tmp=$(mktemp -d)
swiftc -O scripts/mac-window.swift -o "$tmp/mac-window" || exit 1
stamp="$tmp/stamp"; touch -t 200001010000 "$stamp"
pid=""
trap '[ -n "$pid" ] && kill "$pid" 2>/dev/null; rm -rf "$tmp"' EXIT

log() { echo "mac-loop: $*"; }
win() { "$tmp/mac-window" macrocosm "$@" </dev/null; }
put() {
  if [ -n "$container" ]; then
    docker cp "$1" "$container:$shots/$2" >/dev/null
  else
    cp "$1" "$shots/$2"
  fi
}

shot() {
  local id; id=$(win id) || { log "no window to shoot"; return; }
  screencapture -x -o -l "$id" "$tmp/shot.png" && put "$tmp/shot.png" "$1.png" && log "shot $1"
}

rebuild() {
  touch "$stamp"
  log "building"
  if ruby -I../gpui_dsl/lib ../gpui_dsl/exe/gpui_dsl build macrocosm.rbst >"$tmp/build.log" 2>&1; then
    if [ -n "$pid" ]; then kill "$pid" 2>/dev/null; wait "$pid" 2>/dev/null; fi
    "$bin" >"$tmp/app.log" 2>&1 &
    pid=$!
    for _ in $(seq 30); do win id >/dev/null 2>&1 && break; sleep 0.5; done
    sleep 1
    shot latest
  else
    log "build failed (build.log)"
  fi
  put "$tmp/build.log" build.log
}

if [ -n "$container" ]; then
  docker exec "$container" mkdir -p "$shots" || exit 1
else
  mkdir -p "$shots" || exit 1
fi
log "watching (shots: ${container:+$container:}$shots); ctrl-c to stop"
while :; do
  if [ "${BUILD:-1}" != 0 ] && [ -n "$(find . ../gpui_dsl/lib \( -name target -o -name build \) -prune -o \( -name '*.rbst' -o -name '*.rb' -o -name '*.svg' \) -newer "$stamp" -print -quit 2>/dev/null)" ]; then
    rebuild
  fi
  has_req=0
  if [ -n "$container" ]; then
    docker exec "$container" test -s "$shots/request" 2>/dev/null && has_req=1
  else
    [ -s "$shots/request" ] && has_req=1
  fi
  if [ "$has_req" = 1 ]; then
    if [ -n "$container" ]; then
      docker exec "$container" sh -c "cat '$shots/request'; rm -f '$shots/request' '$shots/done'" >"$tmp/request"
    else
      cat "$shots/request" >"$tmp/request"
      rm -f "$shots/request" "$shots/done"
    fi
    { while read -r verb a b d e; do
      case "$verb" in
        click) win click "$a" "$b" || log "click failed" ;;
        drag) win drag "$a" "$b" "$d" "$e" || log "drag failed" ;;
        wait) sleep "$a" ;;
        shot) shot "$a" ;;
        "" | "#"*) ;;
        *) log "unknown step: $verb" ;;
      esac
    done <"$tmp/request"; } 2>&1 | tee "$tmp/steps.log"
    put "$tmp/steps.log" steps.log
    [ -f "$tmp/app.log" ] && put "$tmp/app.log" app.log
    [ -f dev.log ] && put dev.log dev.log   # `make dev 2>&1 | tee dev.log`: the dev host's patches and build errors
    if [ -n "$container" ]; then
      docker exec "$container" touch "$shots/done"
    else
      touch "$shots/done"
    fi
  fi
  sleep 1
done
