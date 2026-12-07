#!/usr/bin/env bash
# Capture macOS Retina PNG screenshots of the live composed macrocosm window
# by driving its Streamable HTTP MCP server and running screencapture -x -o -l.
#
# Usage:
#   1. Start the composed app in another terminal:  make run-compose
#   2. Capture all 5 README screenshots:            make readme-shots
#
# Environment overrides:
#   MCP_URL  Streamable HTTP MCP endpoint (default: http://127.0.0.1:7420/mcp)
#   APP      macOS window owner process name (default: macrocosm)
#   OUT_DIR  Output directory relative to macrocosm_gpui/ (default: docs/screenshots)
#   SETTLE   Seconds to wait after switching views before capture (default: 0.7)
#
# Note: Your terminal needs System Settings > Privacy & Security > Screen Recording,
# or screencapture will capture only the desktop wallpaper. For headless Linux
# capture, see scripts/shot.sh.
set -euo pipefail

cd "$(dirname "$0")/.."

if [ "$(uname -s)" != "Darwin" ]; then
  echo "readme_shots: macOS (Darwin) with screencapture is required; for headless Linux see scripts/shot.sh" >&2
  exit 1
fi

MCP_URL="${MCP_URL:-http://127.0.0.1:7420/mcp}"
APP="${APP:-macrocosm}"
OUT_DIR="${OUT_DIR:-docs/screenshots}"
SETTLE="${SETTLE:-0.7}"

wid=$(swift - "$APP" <<'SWIFT'
import CoreGraphics
let owner = CommandLine.arguments[1]
let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as! [[String: Any]]
for w in list where (w[kCGWindowOwnerName as String] as? String) == owner
                 && (w[kCGWindowLayer as String] as? Int) == 0 {
  print(w[kCGWindowNumber as String] as! Int); break
}
SWIFT
)

if [ -z "$wid" ]; then
  echo "readme_shots: no on-screen window owned by '$APP'." >&2
  echo "  Start the composed app first with 'make run-compose' (or set APP=)." >&2
  echo "  Also ensure your terminal has Screen Recording permission in System Settings." >&2
  exit 1
fi

tmp_dir=$(mktemp -d "${TMPDIR:-/tmp}/macrocosm-readme-shots.XXXXXX")
trap 'rm -rf "$tmp_dir"' EXIT

hdr_file="$tmp_dir/headers.txt"
body_file="$tmp_dir/body.txt"
req_id=0

extract_mcp_payload() {
  local ct
  ct=$(awk 'tolower($0) ~ /^content-type:/ { sub(/^[^:]*:[[:space:]]*/, ""); print tolower($0); exit }' "$hdr_file" | tr -d '\r')
  if [[ "$ct" == *text/event-stream* ]] || grep -q '^data:' "$body_file"; then
    awk '/^data:/ { sub(/^data:[[:space:]]*/, ""); print }' "$body_file" | tr -d '\r'
  else
    cat "$body_file"
  fi
}

# Streamable HTTP MCP handshake: initialize -> Mcp-Session-Id -> notifications/initialized
init_payload='{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"readme_shots","version":"0.1.0"}}}'
init_code=$(curl -sS -D "$hdr_file" -o "$body_file" -w '%{http_code}' \
  -X POST "$MCP_URL" \
  -H "Content-Type: application/json" \
  -H "Accept: application/json, text/event-stream" \
  --data "$init_payload") || {
  echo "readme_shots: failed to reach MCP server at $MCP_URL (is 'make run-compose' running?)" >&2
  exit 1
}

case "$init_code" in
  2??) ;;
  *)
    echo "readme_shots: MCP initialize returned HTTP $init_code from $MCP_URL" >&2
    cat "$body_file" >&2
    exit 1
    ;;
esac

sid=$(awk 'tolower($0) ~ /^mcp-session-id:/ { sub(/^[^:]*:[[:space:]]*/, ""); print; exit }' "$hdr_file" | tr -d '\r')
if [ -z "$sid" ]; then
  echo "readme_shots: missing Mcp-Session-Id header from $MCP_URL (is 'make run-compose' running?)" >&2
  exit 1
fi

notif_code=$(curl -sS -D "$hdr_file" -o "$body_file" -w '%{http_code}' \
  -X POST "$MCP_URL" \
  -H "Content-Type: application/json" \
  -H "Accept: application/json, text/event-stream" \
  -H "Mcp-Session-Id: $sid" \
  --data '{"jsonrpc":"2.0","method":"notifications/initialized"}')

case "$notif_code" in
  2??) ;;
  *)
    echo "readme_shots: MCP notifications/initialized returned HTTP $notif_code" >&2
    cat "$body_file" >&2
    exit 1
    ;;
esac

mcp_call() {
  local tool="$1"
  local args="$2"
  req_id=$((req_id + 1))

  local req_body
  req_body=$(printf '{"jsonrpc":"2.0","id":%d,"method":"tools/call","params":{"name":"%s","arguments":%s}}' \
    "$req_id" "$tool" "$args")

  local http_code
  http_code=$(curl -sS -D "$hdr_file" -o "$body_file" -w '%{http_code}' \
    -X POST "$MCP_URL" \
    -H "Content-Type: application/json" \
    -H "Accept: application/json, text/event-stream" \
    -H "Mcp-Session-Id: $sid" \
    --data "$req_body")

  case "$http_code" in
    2??) ;;
    *)
      echo "readme_shots: MCP tool '$tool' returned HTTP $http_code" >&2
      cat "$body_file" >&2
      exit 1
      ;;
  esac

  local payload
  payload=$(extract_mcp_payload)
  if [ -z "$payload" ]; then
    echo "readme_shots: empty MCP response body for tool '$tool'" >&2
    exit 1
  fi
  if printf '%s\n' "$payload" | grep -Eq '"error"[[:space:]]*:[[:space:]]*\{|"isError"[[:space:]]*:[[:space:]]*true'; then
    echo "readme_shots: MCP tool '$tool' returned an error:" >&2
    printf '%s\n' "$payload" >&2
    exit 1
  fi
}

mkdir -p "$OUT_DIR"
captured=()

snap() {
  local name="$1"
  local out="$OUT_DIR/$name.png"
  sleep "$SETTLE"
  screencapture -x -o -l "$wid" "$out"
  if [ ! -s "$out" ]; then
    echo "readme_shots: captured empty file at $out (check Screen Recording permission)" >&2
    exit 1
  fi

  local bytes dims=""
  bytes=$(wc -c < "$out" | tr -d '[:space:]')
  if command -v sips >/dev/null 2>&1; then
    local w h
    w=$(sips -g pixelWidth "$out" 2>/dev/null | awk '/pixelWidth:/ { print $2 }')
    h=$(sips -g pixelHeight "$out" 2>/dev/null | awk '/pixelHeight:/ { print $2 }')
    if [ -n "$w" ] && [ -n "$h" ]; then
      dims="${w}x${h}, "
    fi
  fi
  echo "readme_shots: captured $out (${dims}${bytes} bytes)"
  captured+=("$out")
}

echo "readme_shots: capturing 5 Retina PNGs from '$APP' (wid=$wid) via $MCP_URL ..."

# 1. BIO Dark — Enzo (hero)
mcp_call ui_set_console_mode '{"mode":"bio"}'
mcp_call ui_set_appearance '{"appearance":"dark"}'
mcp_call ui_set_view '{"target":"pedals"}'
mcp_call ui_select_pedal '{"pedal":"Enzo"}'
snap bio-dark-enzo

# 2. TOKYO Light — Polymoon
mcp_call ui_set_console_mode '{"mode":"tokyo"}'
mcp_call ui_set_appearance '{"appearance":"light"}'
mcp_call ui_select_pedal '{"pedal":"Polymoon"}'
snap tokyo-light-polymoon

# 3. ORBITAL Dark — Mercury7
mcp_call ui_set_console_mode '{"mode":"orbital"}'
mcp_call ui_set_appearance '{"appearance":"dark"}'
mcp_call ui_select_pedal '{"pedal":"Mercury7"}'
snap orbital-dark-mercury7

# 4. Macros — BIO Dark
mcp_call ui_set_console_mode '{"mode":"bio"}'
mcp_call ui_set_appearance '{"appearance":"dark"}'
mcp_call ui_set_view '{"target":"macros"}'
snap macros-dark

# 5. Main Menu -> ML10X Loops — BIO Dark
mcp_call ui_set_view '{"target":"menu","menu_tab":"loops"}'
snap menu-loops-dark

# Restore clean default view (pedals / Enzo / bio / dark)
mcp_call ui_set_view '{"target":"pedals"}'
mcp_call ui_select_pedal '{"pedal":"Enzo"}'
mcp_call ui_set_console_mode '{"mode":"bio"}'
mcp_call ui_set_appearance '{"appearance":"dark"}'

echo ""
echo "readme_shots: captured ${#captured[@]} screenshots into $OUT_DIR/:"
for f in "${captured[@]}"; do
  echo "  - $f"
done
echo "Tip: optionally compress with 'oxipng -o 4 $OUT_DIR/*.png' or 'pngquant'."
