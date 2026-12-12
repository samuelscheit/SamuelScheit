"""Small synthetic fixtures for the optional local collector. No real histories."""

import json
import sqlite3
import unittest
from contextlib import closing
from datetime import UTC, date, datetime
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

from aggregate import Ledger, collect_files, collect_pi, hour_day
from collect import snapshot
from records import codex_events, model_group, project
from usage_cache import index, open_cache
from wakatime import from_dump, from_heartbeats, import_time, supplement

try:
    from compression import zstd
except ImportError:
    zstd = None


def event(kind, payload, day="2026-03-01", second=0):
    return {"timestamp": f"{day}T08:00:{second:02}Z", "type": kind, "payload": payload}


def point(total, last=None, second=0):
    return event(
        "event_msg",
        {
            "type": "token_count",
            "info": {
                "total_token_usage": total,
                "last_token_usage": last,
            },
        },
        second=second,
    )


def counts(inp, cached, out, write=0):
    return {
        "input_tokens": inp,
        "cached_input_tokens": cached,
        "cache_write_input_tokens": write,
        "output_tokens": out,
        "reasoning_output_tokens": out // 2,
        "total_tokens": inp + out,
    }


class ActivityTests(unittest.TestCase):
    def setUp(self):
        tmp = TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.home = Path(tmp.name)
        self.db = open_cache(self.home / "cache.sqlite")
        self.addCleanup(self.db.close)

    def transcript(self, name, records, compress=False):
        target = self.home / name
        target.parent.mkdir(parents=True, exist_ok=True)
        data = b"".join(json.dumps(x).encode() + b"\n" for x in records)
        target.write_bytes(zstd.compress(data) if compress else data)
        return target

    def test_codex_reports_only_new_usage_including_one_cache_and_reasoning_partition(self):
        a, b = counts(10, 4, 2, 2), counts(19, 5, 7, 3)
        f = self.transcript(
            "a.jsonl",
            [
                event("turn_context", {"model": "gpt-5.5"}),
                point(a, a),
                point(a, a),
                point(b),
                point(counts(0, 0, 0), counts(0, 0, 0)),
                point(a, a, 4),
                event("event_msg", {"type": "token_count", "info": None}),
            ],
        )
        with f.open("ab") as out:
            out.write(b'{"type":"event_msg","payload":{"type":"token_count"')
        _, _, _, rows, checks = codex_events(f, "/owner/myrodex-workspace", None)
        self.assertEqual(
            [r[2:] for r in rows], [("GPT-5.5", 4, 2, 2, 4), ("GPT-5.5", 7, 5, 1, 1), ("GPT-5.5", 4, 2, 2, 4)]
        )
        self.assertEqual(checks, {"fallback_delta": 1, "repeated_status": 1, "partial": 1})

    def test_forks_drop_copied_prefix_repeats_keep_independent_calls_and_invalidate_cache(self):
        a, b = counts(100, 50, 20), counts(200, 100, 40)

        def file(sid, parent, rows, folder="sessions"):
            return self.transcript(
                ".codex/" + folder + "/" + sid + ".jsonl",
                [
                    event(
                        "session_meta",
                        {
                            "id": sid,
                            "parent_thread_id": parent,
                            "cwd": "/client/NeverExportMe",
                            "base_instructions": "PRIVATE PROMPT",
                        },
                    ),
                    *rows,
                ],
            )

        file("a", None, [point(a, a)])
        file("b", "a", [point(a, a, 1), point(b, a, 2)])
        child = file("c", "b", [point(a, a, 3), point(b, a, 4)], "archived_sessions")
        file("d", None, [point(a, a, 5)])
        self.assertEqual(index(self.home, self.db), (4, 0))
        self.assertEqual(index(self.home, self.db), (0, 0))
        stats = Ledger()
        collect_files(self.db, stats)
        self.assertEqual(stats.audit["codex_tokens"], 3 * 120)
        self.assertEqual(stats.audit["codex_inherited"], 3)
        self.assertEqual(sum(r[5] for day in stats.days.values() for r in day.values()), 3)
        self.assertNotIn("NeverExportMe", json.dumps(stats.days))
        self.assertNotIn(b"PRIVATE PROMPT", (self.home / "cache.sqlite").read_bytes())
        child.unlink()
        self.assertEqual(index(self.home, self.db), (0, 1))
        file("a", None, [point(a, a), point(b, a, 1)])
        self.assertEqual(index(self.home, self.db), (1, 0))

    @unittest.skipUnless(zstd, "Compressed files require Python 3.14+")
    def test_zstd_archive_and_live_log_precedence(self):
        row = point(counts(10, 8, 2), counts(10, 8, 2))
        self.transcript(".codex/archived_sessions/thread.jsonl.zst", [row], True)
        self.assertEqual(index(self.home, self.db), (1, 0))
        self.transcript(".codex/archived_sessions/thread.jsonl", [row])
        self.assertEqual(index(self.home, self.db), (1, 1))
        self.assertEqual(self.db.execute("SELECT SUM(n) FROM logs").fetchone()[0], 1)

    def test_claude_stream_final_usage_only_and_nested_agent_copy(self):
        def message(value, identity):
            return {
                "type": "assistant",
                "sessionId": "abc",
                "cwd": "/work/native-view-engine",
                "timestamp": "2026-03-01T10:00:00Z",
                "message": {
                    "id": identity,
                    "model": "claude-opus-5-5",
                    "usage": {
                        "input_tokens": 100,
                        "cache_read_input_tokens": 340,
                        "cache_creation_input_tokens": 100,
                        "output_tokens": value,
                    },
                },
            }

        self.transcript(".claude/projects/code/a.jsonl", [message(1, "a"), message(12, "a")])
        self.transcript(
            ".claude/projects/code/a/subagents/child/r/agent-1.jsonl", [message(12, "a"), message(2, "b")]
        )
        index(self.home, self.db)
        stats = Ledger()
        collect_files(self.db, stats)
        self.assertEqual(stats.days["2026-03-01"]["nativeview"][:5], [200, 14, 200, 680, 2])
        self.assertEqual(stats.audit["claude_copied"], 1)

    def test_imported_claude_ignored_and_pi_copies_collapsed(self):
        path = self.home / "metrics.db"
        with closing(sqlite3.connect(path)) as db:
            db.executescript("""
              CREATE TABLE sessions(id,source,cwd,started_at);
              CREATE TABLE requests(session_id,entry_id,ts,model,input,output,cache_write,cache_read,kind,provider);
              INSERT INTO sessions VALUES('p','pi','/foo/law-formalization',1),('p2','pi','/clone',2),
                  ('a','agy','/client',1),('b','agy','/client',1),('c','claude-code','/client',1);
              INSERT INTO requests SELECT id,'1',1772352000000,'opus',1,2,3,4,'turn','a' FROM sessions;
              INSERT INTO requests VALUES ('p','2',1772352000000,'none',1,2,3,4,'turn','faux'),
                  ('p','3',1772352000000,'none',1,2,3,4,'tool: search','a');
            """)
        before = path.read_bytes()
        stats = Ledger()
        collect_pi(path, stats)
        self.assertEqual(stats.audit["pi_tokens"], 10)
        self.assertEqual(stats.audit["pi_copied"], 1)
        self.assertEqual(stats.audit["agy_tokens"], 20)
        self.assertEqual(stats.audit["claude_tokens"], 0)
        self.assertEqual(before, path.read_bytes())

    def test_matching_is_deliberately_conservative(self):
        self.assertEqual(project("/old/.t3/worktrees/law-formalization/t3-947"), "tenorm")
        self.assertEqual(project("/private/other/myrodex-workspace/api"), "myrodex")
        self.assertEqual(project("respondchat/respond"), "respond")
        self.assertEqual(project("myrodex-unrelated"), "")
        self.assertEqual(project("/client/app"), "")
        self.assertEqual(model_group("private-gateway-a19c12"), "Other")

    def test_timeouts_midnight_dst_and_excluding_wakatime_token_counters(self):
        data = [
            {"time": t, "project": "respond", "ai_input_tokens": 6789, "is_write": True, "language": "TypeScript"}
            for t in (601, 0, 601, 1202, 1802)
        ]
        data.append({"time": 1, "project": "private-client", "language": "SecretName"})
        row = from_heartbeats(data, 600)
        self.assertEqual(row, [1201, {"respond": 601}, {"Other": 600, "TypeScript": 601}, {"Other": 1201}])
        self.assertEqual(from_heartbeats(data, 600, True)[0], 600)
        self.assertEqual(from_heartbeats([{"time": 1}], 600)[0], 0)
        for value in [-1, False, float("nan")]:
            with self.assertRaises(ValueError):
                from_heartbeats([{"time": value}], 600)
        for stamp, expected in [
            ("2026-03-28T23:10:00Z", "2026-03-29"),
            ("2026-03-29T22:10:00Z", "2026-03-30"),
            ("2026-10-25T22:10:00Z", "2026-10-25"),
        ]:
            self.assertEqual(hour_day(int(datetime.fromisoformat(stamp).timestamp()) // 3600), expected)

    def test_streamed_dump_omits_user_and_never_partially_replaces_good_data(self):
        file = self.home / "export.json"
        data = {
            "user": {"timezone": "Europe/Berlin", "timeout": 10, "email": "nobody@example.org"},
            "days": [
                {
                    "date": "2026-01-01",
                    "heartbeats": [{"time": 10, "entity": "secret.py", "blob": "a" * 100000}, {"time": 60}],
                },
                {"date": "2026-01-02", "heartbeats": [{"time": 61}]},
            ],
        }
        file.write_text(json.dumps(data))
        cache = self.home / "time.json"
        result = import_time(file, cache, date(2026, 1, 2))
        self.assertEqual(result["days"]["2026-01-01"][0], 50)
        self.assertEqual(result["days"]["2026-01-02"][0], 0)
        for s in ("nobody", "secret", "blob"):
            self.assertNotIn(s, cache.read_text())
        old = cache.read_bytes()
        file.write_text(json.dumps(data)[:-8])
        with self.assertRaises(ValueError):
            import_time(file, cache, date(2026, 1, 2))
        self.assertEqual(old, cache.read_bytes())
        data["days"].append(data["days"][0])
        file.write_text(json.dumps(data, indent=2))
        with self.assertRaises(ValueError):
            from_dump(file)

    def test_oauth_overwrites_partial_day_and_requires_complete_range(self):
        day = {
            "range": {"date": "2026-01-01"},
            "grand_total": {"total_seconds": 123},
            "projects": [{"name": "myrodex", "total_seconds": 123}],
            "languages": [],
            "categories": [],
        }
        report = {"through": "2026-01-01", "days": {"2026-01-01": [8, {}, {}, {}]}}
        from io import BytesIO

        with patch("wakatime.build_opener") as client:
            client.return_value.open.side_effect = lambda *a, **kw: BytesIO(json.dumps({"data": [day]}).encode())
            result = supplement(report, date(2026, 1, 1), "test-only")
            self.assertEqual(result["days"]["2026-01-01"][0], 123)
            with self.assertRaises(ValueError):
                supplement(report, date(2026, 1, 2), "test-only")
        self.assertEqual(report["days"]["2026-01-01"][0], 8)

    def test_unavailable_wakatime_keeps_published_time(self):
        from contextlib import redirect_stderr
        from io import StringIO
        from urllib.error import URLError

        file = self.home / "dump.json"
        file.write_text('{"days":[{"date":"2026-01-01","heartbeats":[{"time":1},{"time":31}]}]}')
        cache = self.home / "summary.json"
        previous = import_time(file, cache, date(2026, 1, 1))
        saved = cache.read_bytes()
        with patch("wakatime.supplement", side_effect=URLError("test-only")), redirect_stderr(StringIO()) as log:
            later = import_time(file, cache, date(2026, 1, 2), "test-only")
        self.assertIn("Retaining", log.getvalue())
        self.assertEqual(later, previous)
        self.assertEqual(saved, cache.read_bytes())

    def test_rebuild_uses_the_same_totals_and_an_appended_event_is_counted_once(self):
        f = self.transcript(".codex/sessions/local.jsonl", [point(counts(10, 4, 2), counts(10, 4, 2))])
        index(self.home, self.db)
        initial = Ledger()
        collect_files(self.db, initial)
        restored = Ledger()
        collect_files(self.db, restored)
        self.assertEqual(initial.days, restored.days)
        self.assertEqual(initial.audit, restored.audit)
        with f.open("a") as out:
            out.write(json.dumps(point(counts(25, 6, 5), counts(15, 2, 3), 2)) + "\n")
        self.assertEqual(index(self.home, self.db), (1, 0))
        changed = Ledger()
        collect_files(self.db, changed)
        self.assertEqual(changed.audit["codex_calls"], 2)
        self.assertEqual(changed.audit["codex_tokens"], 30)
        self.assertEqual(sum(r[5] for day in changed.days.values() for r in day.values()), 1)

    def test_daily_boundaries_and_session_starts(self):
        meter = Ledger()
        for when in ("2026-01-01T12:00:00+00:00", "2026-01-02T12:00:00+00:00", "2026-01-08T12:00:00+00:00"):
            meter.add(
                "pi", "a", "tenorm", int(datetime.fromisoformat(when).timestamp() * 1000), "Opus", [10, 20, 30, 40]
            )
        track = {
            "days": {"2026-01-01": [70, {}, {}, {}]},
            "through": "2026-01-01",
            "exportDate": "2026-01-01",
            "timeout": 10,
        }
        result = snapshot(meter, track, datetime(2026, 1, 8, 22, tzinfo=UTC))
        self.assertEqual(result["windows"]["7"]["usage"], [20, 40, 60, 80, 2, 0])
        self.assertEqual(result["windows"]["all"]["usage"][5], 1)
        self.assertEqual(result["windows"]["7"]["time"], {})
        self.assertEqual(result["windows"]["all"]["models"], {"Opus": 300})
        self.assertEqual(sum(result["windows"]["7"]["tokens"].values()), 200)
