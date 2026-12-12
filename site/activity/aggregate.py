"""Combine independent usage sources. Only counters and fixed labels leave this module."""

import functools
import json
import zlib
from collections import Counter, defaultdict
from contextlib import closing
from datetime import datetime
from functools import lru_cache
from zoneinfo import ZoneInfo

from records import LABEL_STAMP, fp, model_group, project, readonly, whole

ZONE = ZoneInfo("Europe/Berlin")


@lru_cache(maxsize=65536)
def hour_day(hour):
    # All local midnights in this dataset fall on UTC hour boundaries.
    return datetime.fromtimestamp(hour * 3600, ZONE).date().isoformat()


class Ledger:
    def __init__(self):
        self.days = defaultdict(dict)
        self.sessions = set()
        self.latest = {}
        self.audit = Counter()

    def add(self, source, sid, slug, stamp, model, values):
        if not sum(values):
            return
        if not isinstance(stamp, int) or stamp < 946684800000:
            raise ValueError("Invalid request timestamp")
        day = hour_day(stamp // 3600000)
        self.latest[source] = max(stamp, self.latest.get(source, 0))
        identity = (source, sid)
        first = int(identity not in self.sessions)
        if first:
            self.sessions.add(identity)
        bucket = self.days[day]
        if slug not in bucket:
            bucket[slug] = [0, 0, 0, 0, 0, 0, Counter()]
        entry = bucket[slug]
        for i, count in enumerate(values):
            entry[i] += count
        entry[4] += 1
        entry[5] += first
        entry[6][model] += sum(values)
        self.audit[source + "_calls"] += 1
        self.audit[source + "_tokens"] += sum(values)

    def merge(self, days, latest, audit):
        for day, entries in days.items():
            for slug, values in entries.items():
                target = self.days[day].setdefault(slug, [0, 0, 0, 0, 0, 0, Counter()])
                for i in range(6):
                    target[i] += values[i]
                target[6].update(values[6])
        for source, stamp in latest.items():
            self.latest[source] = max(stamp, self.latest.get(source, 0))
        self.audit.update(audit)


def cached(cache, ledger, group, signature, read):
    # A single edited file only invalidates its group. A copied prefix and
    # its original must always be recomputed together.
    key = fp((LABEL_STAMP, signature))
    row = cache.execute("SELECT summary FROM rollups WHERE name=? AND stamp=?", (group, key)).fetchone()
    if row:
        ledger.merge(*json.loads(zlib.decompress(row[0])))
        return
    part = Ledger()
    read(part)
    totals = (part.days, part.latest, part.audit)
    cache.execute(
        "INSERT OR REPLACE INTO rollups VALUES (?,?,?)",
        (group, key, zlib.compress(json.dumps(totals, separators=(",", ":")).encode(), 1)),
    )
    ledger.merge(*totals)


def collect_files(cache, ledger):
    # Counters alone are not global request IDs. Two unrelated model calls
    # can have the same token counts. Compare copied prefixes within a fork
    # family and retain calls from unrelated sessions even when counts match.
    logs = cache.execute("""SELECT key,stamp,source,sid,parent,slug,n FROM logs
                            ORDER BY first,n DESC,key""").fetchall()
    parents = {
        sid: parent for _, _, source, sid, parent, _, _ in logs if source == "codex" and parent and sid != parent
    }
    counts = Counter(sid for _, _, _, sid, _, _, _ in logs)

    @functools.cache
    def root(sid):
        visited = set()
        while sid in parents and sid not in visited:
            visited.add(sid)
            sid = parents[sid]
        return sid

    shared = {root(parent) for parent in parents.values()}
    batches = defaultdict(list)
    for row in logs:
        _, _, source, sid, _, _, n = row
        if n:
            family = root(sid)
            # Claude uses one group because its message IDs span all files.
            group = "codex-" + family[:2] if source == "codex" else source
            batches[group].append((family, *row))

    def combine(batch, part):
        prefixes = defaultdict(set)
        messages = set()
        for family, file_id, _, source, sid, parent, slug, _ in batch:
            blob = cache.execute("SELECT entries FROM logs WHERE key=?", (file_id,)).fetchone()[0]
            codex = source == "codex"
            keys = prefixes[family] if codex and (family in shared or counts[sid] > 1) else None
            inherited = bool(parent or counts[sid] > 1)
            for key, stamp, model, *values in json.loads(zlib.decompress(blob)):
                if codex:
                    if keys is not None:
                        if inherited and key in keys:
                            part.audit["codex_inherited"] += 1
                            continue
                        inherited = False
                        keys.add(key)
                else:
                    if key in messages:
                        part.audit["claude_copied"] += 1
                        continue
                    messages.add(key)
                part.add(source, sid, slug, stamp, model, values)

    for group, batch in batches.items():
        cached(cache, ledger, group, batch, lambda part, batch=batch: combine(batch, part))
    cache.commit()


def collect_pi(path, ledger):
    if not path.is_file():
        return
    # Pi indexes both its own turns and imported transcripts. Claude is read
    # directly above. Omit tool accounting, cache warming and test providers.
    with closing(readonly(path)) as db:
        sessions = {
            sid: (source, project(cwd))
            for sid, source, cwd in db.execute("SELECT id,source,cwd FROM sessions WHERE source IN ('pi','agy')")
        }
        seen = set()
        rows = db.execute("""
            SELECT r.session_id, r.entry_id, r.ts, r.model, r.input, r.output, r.cache_write, r.cache_read
            FROM requests r JOIN sessions s ON s.id=r.session_id
            WHERE s.source IN ('pi','agy') AND r.kind='turn' AND r.provider!='faux'
            AND (r.input+r.output+r.cache_read+r.cache_write)>0
            ORDER BY r.ts, s.started_at, r.session_id
        """)
        for sid, entry, stamp, model, inp, out, write, read in rows:
            source, slug = sessions[sid]
            # AGY step IDs are local counters. Pi copies retain both the
            # original entry ID and the original millisecond timestamp.
            if source == "pi":
                ident = (stamp, entry)
                if ident in seen:
                    ledger.audit["pi_copied"] += 1
                    continue
                seen.add(ident)
            ledger.add(source, sid, slug, stamp, model_group(model), [whole(n) for n in (inp, out, write, read)])


def usage(home, cache):
    ledger = Ledger()
    collect_files(cache, ledger)
    path = home / ".pi/agent/metrics.db"
    if path.is_file():
        # A writer can commit new rows to the WAL without touching the main file.
        def identity(file):
            try:
                meta = file.stat()
                return meta.st_ino, meta.st_size, meta.st_mtime_ns
            except FileNotFoundError:
                return None

        signature = (identity(path), identity(path.with_name(path.name + "-wal")))
        cached(cache, ledger, "pi", signature, lambda part: collect_pi(path, part))
        cache.commit()
    if not ledger.days:
        raise ValueError("No usage records available. Preserving the previous snapshot.")
    return ledger
