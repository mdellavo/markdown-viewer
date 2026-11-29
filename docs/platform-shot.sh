#!/usr/bin/env bash
# Screenshots of a native window on this system, title bar and menus
# included: docs/platform-<os>-{light,dark}.png, from docs/screenshot.md
# with the contents sidebar open. The window's frame follows the page's
# theme, so both come out without changing the system's settings.
#
#   macOS: cargo build && docs/platform-shot.sh
#          (the terminal needs Screen Recording permission)
#   Linux: cargo build --features native && docs/platform-shot.sh
#          (an X11 session, ImageMagick's `import` and `xdotool`)
#   Windows: docs/platform-shot.ps1
#
# The "Platform screenshots" workflow runs this (and the PowerShell one) on
# CI's machines and uploads the images.
set -euo pipefail

cd "$(dirname "$0")/.."
bin=${BIN:-target/debug/markdown-viewer}
case "$(uname -s)" in
  Darwin) os=macos ;;
  Linux) os=linux ;;
  *) echo "on Windows, use docs/platform-shot.ps1" >&2; exit 2 ;;
esac
work=$(mktemp -d)
pid=""
cleanup() {
  if [ -n "$pid" ]; then kill "$pid" 2>/dev/null || true; wait "$pid" 2>/dev/null || true; fi
  rm -rf "$work"
}
trap cleanup EXIT

for theme in light dark; do
  # Isolated settings and state: the theme, the open sidebar and the
  # window's place and size come from here, never from your own.
  printf '{"theme":"%s","sidebar":"contents","windows":{"":{"x":80,"y":80,"width":1280,"height":800,"at":1}}}' \
    "$theme" > "$work/state.json"
  : > "$work/err"
  # GTK's menu bar takes GTK's theme, which CI's virtual screen leaves light.
  gtk_theme=${GTK_THEME:-}
  if [ "$os" = linux ] && [ "$theme" = dark ]; then gtk_theme=Adwaita:dark; fi
  GTK_THEME=$gtk_theme MARKDOWN_VIEWER_STATE="$work/state.json" MARKDOWN_VIEWER_CONFIG="$work/none.toml" \
    MARKDOWN_VIEWER_NATIVE_TEST=shot \
    "$bin" --native --watch docs/screenshot.md >/dev/null 2>"$work/err" </dev/null &
  pid=$!
  # The page reports once its diagrams and math are drawn.
  for _ in $(seq 1 180); do
    grep -q '^mdv-native-report' "$work/err" && break
    sleep 0.5
  done
  if ! grep -q '^mdv-native-report' "$work/err"; then
    echo "the window never reported:" >&2
    cat "$work/err" >&2
    exit 1
  fi
  sleep 1
  out="docs/platform-$os-$theme.png"
  if [ "$os" = macos ]; then
    id=$(sed -n 's/^mdv-native-window //p' "$work/err" | head -1)
    # -o: no shadow, -x: no sound, -l: just this window.
    screencapture -o -x -l"$id" "$out"
  else
    title=$(sed -n 's/.*"title":"\([^"]*\)".*/\1/p' "$work/err" | head -1)
    id=$(xdotool search --sync --onlyvisible --name "^${title}\$" | head -1)
    # -frame: with the window manager's title bar.
    import -frame -window "$id" "$out"
  fi
  echo "wrote $out"
  kill "$pid"
  wait "$pid" 2>/dev/null || true
  pid=""
done
