#!/usr/bin/env python3
"""Use the shared SDK locally while keeping CI's Git submodule pin portable."""
import argparse
import os
import shutil
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SDK = Path("vendor/nativeview")
CONFIG = Path(".cargo/nativeview-local.toml")
LOCK = Path(".cargo/nativeview-local/Cargo.lock")


def git(*args):
    return subprocess.check_output(["git", *args], text=True).strip()


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def link(path):
    source = path.resolve(strict=True)
    require((source / "packages/nativeview/Cargo.toml").is_file(), "Expected the NativeView root")
    require(Path(git("-C", source, "rev-parse", "--show-toplevel")) == source, "Use the repository root")
    require(not source.is_relative_to(ROOT), "Use the external primary checkout")
    if SDK.is_symlink():
        require(SDK.resolve() == source, "Existing link points elsewhere")
    elif SDK.exists():
        require(SDK.is_dir() and not any(SDK.iterdir()), "Preserve your work and deinitialize the submodule first")
        SDK.rmdir()
    SDK.parent.mkdir(exist_ok=True)
    git("config", "--local", "submodule.vendor/nativeview.update", "none")
    git("config", "--local", "submodule.vendor/nativeview.active", "false")
    git("update-index", "--skip-worktree", SDK)
    if not SDK.is_symlink():
        SDK.symlink_to(os.path.relpath(source, SDK.parent), target_is_directory=True)
    LOCK.parent.mkdir(exist_ok=True)
    if not LOCK.exists():
        shutil.copyfile("Cargo.lock", LOCK)
    CONFIG.write_text('[resolver]\nlockfile-path = ".cargo/nativeview-local/Cargo.lock"\n')
    subprocess.run(["cargo", "metadata", "--offline", "--format-version", "1",
                    "--filter-platform", "aarch64-apple-darwin", "--features", "web,native"],
                   stdout=subprocess.DEVNULL, check=True)


def pin(revision):
    require(SDK.is_symlink(), "Run link first")
    sha = git("-C", SDK, "rev-parse", "--verify", "--end-of-options", revision+"^{commit}")
    require(not git("diff", "--cached", "--name-only"), "Finish staged changes first")
    subprocess.run(["git", "-C", SDK, "merge-base", "--is-ancestor", sha, "origin/main"], check=True)
    if sha == git("rev-parse", "HEAD:vendor/nativeview"):
        return
    # Give Git a detached HEAD for the gitlink only. No sources are copied or switched.
    with tempfile.TemporaryDirectory() as work:
        metadata = Path(work) / SDK / ".git"
        (metadata / "objects").mkdir(parents=True)
        (metadata / "refs").mkdir()
        (metadata / "HEAD").write_text(sha + "\n")
        git("update-index", "--no-skip-worktree", SDK)
        try:
            subprocess.run(["git", "--work-tree", work, "commit", "--only", SDK, "-F", "-"],
                input=f"build: pin NativeView to {sha[:12]}\n\nUse the published SDK revision {sha} for the website and iOS releases.\n",
                text=True, check=True)
        finally:
            git("update-index", "--skip-worktree", SDK)
    require(git("rev-parse", "HEAD:vendor/nativeview") == sha, "Check recorded gitlink")


if __name__ == "__main__":
    os.chdir(ROOT)
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="action")
    commands.add_parser("link").add_argument("checkout", type=Path)
    commands.add_parser("pin").add_argument("revision")
    args = parser.parse_args()
    require(git("ls-files", "--stage", SDK).startswith("160000 "), "Expected a Git submodule pin")
    if args.action == "link":
        link(args.checkout)
    if args.action == "pin":
        pin(args.revision)
    print("Release pin", git("rev-parse", "HEAD:vendor/nativeview"))
    print("Local SDK", SDK.resolve())
