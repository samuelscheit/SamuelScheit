"""Local incremental cache. Only normalized usage facts are persisted."""

import json
import os
import sqlite3
import zlib
from concurrent.futures import ProcessPoolExecutor
from contextlib import closing
from pathlib import Path

from records import LABEL_STAMP, claude_events, codex_events, fp, readonly


def log_files(home):
    codex = home / ".codex"
    known = {}
    if (codex / "state_5.sqlite").is_file():
        with closing(readonly(codex / "state_5.sqlite")) as db:
            for path, cwd, model in db.execute("SELECT rollout_path, cwd, model FROM threads"):
                known[Path(path)] = (cwd, model)
    # Archived rollouts may be moved, compressed or removed from the thread index.
    files = set(known)
    for folder in ("sessions", "archived_sessions"):
        for file in (codex / folder).rglob("*.jsonl*"):
            if file.name.endswith((".jsonl", ".jsonl.zst")):
                files.add(file.with_suffix("") if file.suffix == ".zst" else file)
    for file in sorted(files):
        target = file if file.is_file() else Path(str(file) + ".zst")
        if target.is_file():
            yield "codex", target, *known.get(file, ("", None))
    claude = home / ".claude/projects"
    for file in sorted(claude.rglob("*.jsonl")):
        if len(file.relative_to(claude).parts) == 2 or "subagents" in file.relative_to(claude).parts:
            yield "claude", file, "", None


def read_one(job):
    key, stamp, source, file, cwd, fallback = job
    sid, parent, slug, rows, checks = (
        codex_events(file, cwd, fallback) if source == "codex" else claude_events(file)
    )
    first = rows[0][1] if rows else 0
    return (
        key,
        stamp,
        source,
        sid,
        parent,
        slug,
        first,
        len(rows),
        json.dumps(checks),
        zlib.compress(json.dumps(rows, separators=(",", ":")).encode(), 1),
    )


def open_cache(file):
    file.parent.mkdir(parents=True, mode=0o700, exist_ok=True)
    conn = sqlite3.connect(file, timeout=15)
    file.chmod(0o600)
    # This database is a disposable local index. Batch replacement writes,
    # particularly when a project mapping changes across the entire archive.
    conn.execute("PRAGMA journal_mode=WAL")
    conn.execute("PRAGMA synchronous=NORMAL")
    conn.execute("PRAGMA cache_size=-32768")
    conn.execute("""CREATE TABLE IF NOT EXISTS logs(
        key TEXT PRIMARY KEY, stamp TEXT, source TEXT, sid TEXT, parent TEXT,
        slug TEXT, first INTEGER, n INTEGER, checks TEXT, entries BLOB
    )""")
    conn.execute("CREATE TABLE IF NOT EXISTS rollups(name TEXT PRIMARY KEY,stamp TEXT,summary BLOB)")
    return conn


def index(home, db, progress=None):
    existing = dict(db.execute("SELECT key, stamp FROM logs"))
    jobs = []
    for source, file, cwd, fallback in log_files(home):
        stat = file.stat()
        key = fp(file)
        stamp = fp((stat.st_size, stat.st_mtime_ns, cwd, fallback, LABEL_STAMP))
        if existing.pop(key, None) != stamp:
            jobs.append((key, stamp, source, file, cwd, fallback))
    saved = 0

    def save(items):
        nonlocal saved
        for item in items:
            db.execute(
                """INSERT INTO logs VALUES (?,?,?,?,?,?,?,?,?,?)
                ON CONFLICT(key) DO UPDATE SET stamp=excluded.stamp, source=excluded.source,
                sid=excluded.sid, parent=excluded.parent, slug=excluded.slug, first=excluded.first,
                n=excluded.n, checks=excluded.checks, entries=excluded.entries""",
                item,
            )
            saved += 1
            if saved % 500 == 0:
                db.commit()
                if progress:
                    progress(saved, len(jobs))

    if len(jobs) > 40:
        with ProcessPoolExecutor(max_workers=min(5, os.cpu_count() or 2)) as pool:
            save(pool.map(read_one, jobs, chunksize=8, buffersize=24))
    else:
        save(map(read_one, jobs))
    db.executemany("DELETE FROM logs WHERE key=?", ((k,) for k in existing))
    db.commit()
    return saved, len(existing)
