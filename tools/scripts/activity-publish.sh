#!/bin/zsh
# Weekly activity publisher: refreshes GitHub + local activity in a clean detached worktree,
# commits updated public aggregates and profile SVGs, and pushes to main to trigger Pages deploy.
set -euo pipefail

export PATH="/opt/homebrew/bin:/usr/local/bin:$HOME/.local/bin:$HOME/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin"

REPO="${SCHEIT_REPO:-${0:A:h:h:h}}"
BIN="${SCHEIT_BIN:-$HOME/.local/bin/scheit}"
STATE_DIR="$HOME/.local/share/samuelscheit/activity"
LOCK_DIR="$STATE_DIR/publish.lock"
mkdir -p "$STATE_DIR/logs"

if ! mkdir "$LOCK_DIR" 2>/dev/null; then
    echo "[$(date -u +%Y-%m-%dT%H:%M:%SZ)] another publish is already running; skipping"
    exit 0
fi

WORKTREE=""
cleanup() {
    if [[ -n "$WORKTREE" ]]; then
        git -C "$REPO" worktree remove --force "$WORKTREE" 2>/dev/null || rm -rf "$WORKTREE"
    fi
    rmdir "$LOCK_DIR" 2>/dev/null || true
}
trap cleanup EXIT

if [[ ! -x "$BIN" ]]; then
    (cd "$REPO" && cargo build --locked --release -p scheit)
    mkdir -p "${BIN:h}"
    cp "$REPO/target/release/scheit" "$BIN"
fi

echo "[$(date -u +%Y-%m-%dT%H:%M:%SZ)] publish start"
for _ in 1 2 3 4 5 6; do
    if git -C "$REPO" fetch --quiet origin main; then
        break
    fi
    sleep 10
done
git -C "$REPO" fetch --quiet origin main

WORKTREE="$(mktemp -d "${TMPDIR:-/tmp}/scheit-publish.XXXXXX")"
git -C "$REPO" worktree add --quiet --detach "$WORKTREE" origin/main

"$BIN" --repo "$WORKTREE" refresh --no-build

PATHS=(
    site/data/activity.json
    site/data/calendar.json
    site/data/projects.json
    README.md
    profile
)

if [[ -z "$(git -C "$WORKTREE" status --porcelain -- "${PATHS[@]}")" ]]; then
    echo "[$(date -u +%Y-%m-%dT%H:%M:%SZ)] no changes to publish"
    exit 0
fi

STAMP="$(date +%Y-%m-%d)"
git -C "$WORKTREE" add -- "${PATHS[@]}"
git -C "$WORKTREE" commit -m "chore(activity): weekly activity snapshot ($STAMP)"
git -C "$WORKTREE" push origin HEAD:refs/heads/main
echo "[$(date -u +%Y-%m-%dT%H:%M:%SZ)] published weekly snapshot ($STAMP)"
