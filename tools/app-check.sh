#!/usr/bin/env bash
# Start the real desktop app on a virtual screen and take screenshots as it goes, to check
# changes to the window by eye where there is no display (a cloud session, CI).
#
#   tools/app-check.sh <out-dir> [shots=3] [seconds-between=40]
#
# Screenshots go to <out-dir>/shot-1.png, ... and the app's output to <out-dir>/app.log.
# Set VITE_CARDSMITH_DEMO to start the app straight on a built card and drive it (see
# `demo` in apps/desktop/src/state/card-panel.svelte.ts and CLAUDE.md), and CARDSMITH_TEMPLATES / CARDSMITH_FONTS /
# CARDSMITH_CACHE to point it at the local fixtures, for example:
#
#   R=$PWD CARDSMITH_TEMPLATES=$R/fixtures/local/imported CARDSMITH_FONTS=$R/fixtures/local/fonts \
#     CARDSMITH_CACHE=$R/fixtures/local/cache \
#     VITE_CARDSMITH_DEMO='{"template":"normal","card":"Llanowar Elves","tier":"none"}' \
#     tools/app-check.sh out/app-check 3 40
#
# The first run after a change to the Rust side rebuilds the app (a couple of minutes): give it
# more seconds between shots then. Needs xvfb-run and ImageMagick's `import`.
set -euo pipefail
out="${1:?usage: tools/app-check.sh <out-dir> [shots] [seconds-between]}"
shots="${2:-3}"
gap="${3:-40}"
root="$(cd "$(dirname "$0")/.." && pwd)"
mkdir -p "$out"
out="$(cd "$out" && pwd)"

# Not already inside a virtual screen: start one and run this script again inside it.
if [ -z "${DISPLAY:-}" ] && [ -z "${APP_CHECK_INNER:-}" ]; then
    exec env APP_CHECK_INNER=1 xvfb-run -a -s "-screen 0 1300x820x24" "$0" "$out" "$shots" "$gap"
fi

# What an earlier check left running would hold the dev server's port.
pkill -f "vite" 2>/dev/null || true
pkill -f "target/debug/cardsmith" 2>/dev/null || true

cd "$root"
pnpm dev > "$out/app.log" 2>&1 &
app=$!
for i in $(seq 1 "$shots"); do
    sleep "$gap"
    import -window root "$out/shot-$i.png" 2>/dev/null && echo "$out/shot-$i.png"
done
pkill -P "$app" 2>/dev/null || true
kill "$app" 2>/dev/null || true
pkill -f "target/debug/cardsmith" 2>/dev/null || true
pkill -f "vite" 2>/dev/null || true
