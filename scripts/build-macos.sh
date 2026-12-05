#!/usr/bin/env bash
# Faithful macOS (Apple Silicon / aarch64-apple-darwin) build of Stash desktop.
# GPL-3.0-or-later. No behavior changes vs the Windows build; only packaging differs.
# Requires: Rust stable >=1.85, Node, Xcode Command Line Tools, Homebrew; `brew install rust node mpv`.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

command -v cargo >/dev/null || { echo "Rust not found. Install: brew install rust  (or https://rustup.rs)"; exit 1; }
command -v npm   >/dev/null || { echo "Node not found. Install: brew install node"; exit 1; }
command -v npx   >/dev/null || { echo "npx not found (comes with Node)."; exit 1; }

# libmpv (client API 2.x) is loaded at run time as libmpv.2.dylib.
# Discovery order: $STASH_MPV_LIBRARY -> beside the program -> Homebrew (/opt/homebrew/lib, /opt/homebrew/opt/mpv/lib, /usr/local/lib, /usr/local/opt/mpv/lib).
if [ -z "${STASH_MPV_LIBRARY:-}" ]; then
  if command -v brew >/dev/null && [ -f "$(brew --prefix mpv 2>/dev/null)/lib/libmpv.2.dylib" ]; then
    echo "Using Homebrew libmpv.2.dylib (also auto-detected at launch)."
  else
    echo "NOTE: libmpv not found. Install: brew install mpv  (or set STASH_MPV_LIBRARY to a libmpv.2.dylib)."
  fi
fi

# Stash Account + sync, matching the Windows release build. (account::built_on() also honors runtime STASH_ACCOUNTS=1.)
export STASH_ACCOUNTS="${STASH_ACCOUNTS:-1}"

echo "== Build UI (SvelteKit -> apps/desktop/ui/dist) =="
( cd "$ROOT/apps/desktop/ui" && npm install && npm run build )

echo "== Tauri macOS bundle: .app + .dmg (ad-hoc signed) =="
( cd "$ROOT/apps/desktop/src-tauri" && npx @tauri-apps/cli@2 build )

echo "Built:"
echo "  $ROOT/target/release/bundle/macos/Stash.app"
echo "  $ROOT/target/release/bundle/dmg/Stash_*_aarch64.dmg"
echo
echo "Audio needs libmpv.2.dylib at run time: brew install mpv (auto-detected) or STASH_MPV_LIBRARY=/path/to/libmpv.2.dylib"
echo "Local run on this machine needs no Gatekeeper step. For distribution to other Macs, sign with a Developer ID"
echo "  and notarize via APPLE_ID / APPLE_PASSWORD / APPLE_TEAM_ID (or APPLE_API_KEY*); then Gatekeeper accepts it."
