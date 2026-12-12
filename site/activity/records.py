"""Private, local usage readers. Discard text, commands and arguments at ingestion."""

import json
import re
import sqlite3
from collections import Counter
from datetime import datetime
from hashlib import blake2b
from pathlib import Path

# Only public write-ups can have a named breakdown. Match whole directory
# components, including T3 and Codex worktree parents. Never guess from "app".
LABELS = json.loads(Path(__file__).with_name("labels.json").read_text())
LABEL_STAMP = blake2b(json.dumps(LABELS).encode(), digest_size=12).hexdigest()
ALIASES = LABELS["projects"]
PROJECTS = {name: slug for slug, names in ALIASES.items() for name in names}
MODELS = [(re.compile(pattern), name) for pattern, name in LABELS["models"]]


def project(path):
    for part in reversed(str(path or "").lower().replace("\\", "/").split("/")):
        if part in PROJECTS:
            return PROJECTS[part]
    return ""


def model_group(raw):
    name = str(raw or "").lower().split("/")[-1]
    return next((label for pattern, label in MODELS if pattern.match(name)), "Other")


def fp(value):
    return blake2b(str(value).encode(), digest_size=16).hexdigest()


def millis(value):
    return round(datetime.fromisoformat(value).timestamp() * 1000)


def whole(value):
    if value is None:
        return 0
    if isinstance(value, bool) or not isinstance(value, int) or value < 0:
        raise ValueError("Invalid token count")
    return value


def readonly(path):
    conn = sqlite3.connect(Path(path).resolve().as_uri() + "?mode=ro", uri=True, timeout=4)
    conn.execute("PRAGMA query_only=ON")
    return conn


def open_log(file):
    if file.suffix == ".zst":
        from compression import zstd

        return zstd.open(file, "rb")
    return file.open("rb")


def events(file, marks, checks):
    with open_log(file) as src:
        for line in src:
            # Skip response bodies and tool output without parsing them.
            prefix = line[:240]
            if not any(mark in prefix for mark in marks):
                continue
            try:
                yield json.loads(line)
            except (ValueError, UnicodeError):
                if line.endswith(b"\n"):
                    raise
                checks["partial"] += 1


def vector(item):
    return tuple(
        whole(item.get(k))
        for k in ("input_tokens", "cached_input_tokens", "cache_write_input_tokens", "output_tokens")
    )


def codex_events(file, cwd, fallback):
    """Use one last-usage vector per advancing counter, never add running totals.

    A rate-limit update can repeat the last request. A fork can copy a prefix
    with new timestamps. The cumulative vector and per-turn vector survive
    that copy, unlike either timestamp or line ordinal.
    """
    checks = Counter()
    seen_total = None
    model = model_group(fallback)
    slug = project(cwd)
    rows = []
    sid = parent = None
    for event in events(file, (b'"session_meta"', b'"turn_context"', b'"token_count"'), checks):
        payload = event.get("payload") or {}
        kind = event.get("type")
        if kind == "session_meta" and sid is None:
            sid = payload.get("id") or payload.get("session_id")
            parent = (
                payload.get("forked_from_id")
                or payload.get("parent_thread_id")
                or (payload.get("history_base") or {}).get("thread_id")
            )
            slug = slug or project(payload.get("cwd"))
            continue
        if kind == "turn_context":
            if payload.get("model"):
                model = model_group(payload["model"])
            continue
        if kind != "event_msg" or payload.get("type") != "token_count" or not payload.get("info"):
            continue
        info = payload["info"]
        last = info.get("last_token_usage")
        cum = info.get("total_token_usage")
        total = vector(cum) if cum else None
        if total is not None and seen_total == total:
            checks["repeated_status"] += 1
            continue
        prior, seen_total = seen_total, total
        if last:
            delta = vector(last)
        elif prior and total and all(x >= y for x, y in zip(total, prior)):
            delta = tuple(x - y for x, y in zip(total, prior))
            checks["fallback_delta"] += 1
        else:
            checks["no_delta"] += 1
            continue
        inp, cached, write, out = delta
        if not (inp + out):
            continue
        if cached + write > inp:
            checks["overlapping_cache"] += 1
        # Both cache fields are part of Codex input. Reasoning is already
        # contained in output. Older backends may over-report cache writes.
        cached = min(inp, cached)
        write = min(inp - cached, write)
        stamp = millis(event["timestamp"])
        key = fp((total, delta)) if total else fp((stamp, delta))
        rows.append((key, stamp, model, inp - cached - write, out, write, cached))
    return fp(sid or file.stem), fp(parent) if parent else "", slug, rows, dict(checks)


def claude_events(file):
    checks = Counter()
    rows = {}
    slug = ""
    sid = None
    agent = "subagents" in file.parts
    for event in events(file, (b'"assistant"', b'"user"'), checks):
        if event.get("type") not in ("assistant", "user"):
            continue
        sid = sid or event.get("sessionId")
        slug = slug or project(event.get("cwd"))
        message = event.get("message") or {}
        if event["type"] != "assistant" or message.get("model") == "<synthetic>":
            continue
        usage = message.get("usage")
        identity = message.get("id") or event.get("uuid")
        if not usage or not identity:
            continue
        counts = [
            whole(usage.get(k))
            for k in ("input_tokens", "output_tokens", "cache_creation_input_tokens", "cache_read_input_tokens")
        ]
        if not sum(counts):
            continue
        key = fp(identity)
        stamp = millis(event["timestamp"])
        if key in rows:
            checks["stream_parts"] += 1
            stamp = rows[key][1]
        rows[key] = (key, stamp, model_group(message.get("model")), *counts)
    key = str(sid or file.stem) + ("/" + file.stem if agent else "")
    return fp(key), "", slug, list(rows.values()), dict(checks)
