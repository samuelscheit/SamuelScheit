#!/bin/zsh
# Fast local-only activity collector (Spotify recently-played, WakaTime cache, local AI logs).
# Designed to run every 30 minutes via launchd without touching the git checkout.
set -euo pipefail

export PATH="/opt/homebrew/bin:/usr/local/bin:$HOME/.local/bin:$HOME/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin"

REPO="${SCHEIT_REPO:-${0:A:h:h:h}}"
BIN="${SCHEIT_BIN:-$HOME/.local/bin/scheit}"
LOG_DIR="$HOME/.local/share/samuelscheit/activity/logs"
mkdir -p "$LOG_DIR"

if [[ ! -x "$BIN" ]]; then
    (cd "$REPO" && cargo build --locked --release -p scheit)
    mkdir -p "${BIN:h}"
    cp "$REPO/target/release/scheit" "$BIN"
fi

echo "[$(date -u +%Y-%m-%dT%H:%M:%SZ)] collect start"
"$BIN" --repo "$REPO" collect
echo "[$(date -u +%Y-%m-%dT%H:%M:%SZ)] collect done"
