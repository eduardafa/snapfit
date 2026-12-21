#!/usr/bin/env bash
# Run the locally built cosmic-comp in a window inside the current session.
# It uses dev/config instead of ~/.config, so your real settings are never touched.
# A terminal and the Cosmic Snap app open inside it; close the compositor window (or Ctrl+C here) to stop.
set -euo pipefail
# dev/ lives in the app repo; the forks are its siblings in the workspace folder.
dev="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$dev/../.." && pwd)"
export XDG_CONFIG_HOME="$dev/config"
log="$dev/nested.log"

# Use the same keyboard layout as the real desktop (copied, never written back).
real_comp="$HOME/.config/cosmic/com.system76.CosmicComp/v1"
dev_comp="$XDG_CONFIG_HOME/cosmic/com.system76.CosmicComp/v1"
if [ -f "$real_comp/xkb_config" ]; then
    mkdir -p "$dev_comp"
    cp "$real_comp/xkb_config" "$dev_comp/xkb_config"
fi

RUST_LOG="${RUST_LOG:-info}" "$root/cosmic-comp/target/debug/cosmic-comp" >"$log" 2>&1 &
comp=$!
trap 'kill $comp 2>/dev/null || true' EXIT

# The compositor logs the socket it picked, e.g. Created new socket name=Some("wayland-2")
sock=""
for _ in $(seq 50); do
    sock=$(sed -n 's/.*Created new socket.*Some("\(wayland-[0-9]*\)").*/\1/p' "$log" | head -1)
    [ -n "$sock" ] && break
    kill -0 $comp 2>/dev/null || break
    sleep 0.2
done
[ -n "$sock" ] || { echo "compositor did not start; see $log"; exit 1; }

echo "nested compositor on $sock (log: $log)"
WAYLAND_DISPLAY="$sock" cosmic-term >/dev/null 2>&1 &
app="$root/app/target/debug/cosmic-snap"
if [ -x "$app" ]; then
    WAYLAND_DISPLAY="$sock" "$app" >"$dev/app.log" 2>&1 &
fi
wait $comp
