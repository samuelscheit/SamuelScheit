"""One-way export from local counters to the public website."""

import argparse
import json
import os
import sys
import time
from collections import Counter, defaultdict
from contextlib import closing
from datetime import UTC, date, datetime, timedelta
from pathlib import Path

from aggregate import ZONE, usage
from records import ALIASES
from usage_cache import index, open_cache
from wakatime import atomic_json, import_time

SITE = Path(__file__).resolve().parents[1]


def add_counts(target, counts):
    for i, count in enumerate(counts):
        target[i] += count


def summary(ledger, tracked, through, duration=None):
    ai_start = date.fromisoformat(min(ledger.days))
    time_start = date.fromisoformat(min(tracked["days"]))
    start = through - timedelta(days=duration - 1) if duration else min(ai_start, time_start)
    period = "daily" if duration else "monthly"
    stats = [0] * 6
    projects = defaultdict(lambda: [0] * 7)
    models, categories, languages = Counter(), Counter(), Counter()
    tokens, seconds = Counter(), Counter()
    time_days = 0
    ai_days = 0
    day = start
    while day <= through:
        key = day.isoformat()
        group = key if period == "daily" else key[:7]
        if day >= ai_start or duration:
            tokens[group] += 0
        if key in ledger.days:
            ai_days += 1
            for slug, row in ledger.days[key].items():
                if slug and slug not in ALIASES:
                    raise ValueError("Unrecognized public project")
                add_counts(stats, row[:6])
                if slug:
                    add_counts(projects[slug], row[:6])
                models.update(row[6])
                tokens[group] += sum(row[:4])
        if key <= tracked["through"] and (day >= time_start or duration):
            seconds[group] += 0
        if key in tracked["days"]:
            total, coding, langs, kinds = tracked["days"][key]
            seconds[group] += total
            time_days += int(total > 0)
            languages.update(langs)
            categories.update(kinds)
            for slug, amount in coding.items():
                if slug not in ALIASES:
                    raise ValueError("Unrecognized time project")
                projects[slug][6] += amount
        day += timedelta(days=1)
    if sum(tokens.values()) != sum(stats[:4]) or sum(tokens.values()) != sum(models.values()):
        raise ValueError("Token totals do not reconcile")
    return {
        "from": start.isoformat(),
        "to": through.isoformat(),
        "period": period,
        "usage": stats,
        "aiDays": ai_days,
        "timeDays": time_days,
        "seconds": sum(seconds.values()),
        "models": dict(models.most_common()),
        "categories": dict(categories.most_common()),
        "languages": dict(languages.most_common()),
        "projects": dict(sorted(projects.items())),
        "tokens": tokens,
        "time": seconds,
    }


def snapshot(ledger, tracked, now):
    today = now.astimezone(ZONE).date()
    if max(ledger.days) > today.isoformat() or tracked["through"] > today.isoformat():
        raise ValueError("Source timestamps are ahead of the local calendar")
    return {
        "version": 1,
        "collected": now.astimezone(UTC).isoformat(timespec="seconds"),
        "sources": {
            source: datetime.fromtimestamp(ts / 1000, ZONE).date().isoformat()
            for source, ts in sorted(ledger.latest.items())
        },
        "firstAI": min(ledger.days),
        "firstTime": min(tracked["days"]),
        "lastTime": tracked["through"],
        "dumpThrough": tracked["exportDate"],
        "timeout": tracked["timeout"],
        "windows": {str(n or "all"): summary(ledger, tracked, today, n) for n in (None, 7, 30, 90)},
    }


def choose_export(home, given):
    if given:
        file = Path(given).expanduser()
        if not file.is_file():
            raise ValueError("WakaTime export not found")
        return file
    files = list((home / "Downloads").glob("wakatime-*.json"))
    if not files:
        return None
    # A shared computer can have exports from more than one account.
    if len({file.name.split(" (")[0].removesuffix(".json") for file in files}) > 1:
        raise ValueError("Several WakaTime accounts found. Select one with --wakatime")
    return max(files, key=lambda file: file.stat().st_mtime_ns)


def collect(home, cache, export, previous=None):
    cache.mkdir(exist_ok=True, parents=True, mode=0o700)
    t0 = time.monotonic()
    with closing(open_cache(cache / "logs.sqlite")) as db:
        changed, removed = index(
            home, db, lambda n, total: print(f"Indexed {n:,} of {total:,} updated usage logs", file=sys.stderr)
        )
        ledger = usage(home, db)
    now = datetime.now(ZONE)
    tracked = import_time(export, cache / "waka.json", now.date(), os.environ.get("WAKATIME_OAUTH_TOKEN"))
    result = snapshot(ledger, tracked, now)
    if previous:
        if set(previous["sources"]) - set(result["sources"]):
            raise ValueError("Usage source unavailable. Keeping existing snapshot.")
        if previous["lastTime"] > result["lastTime"] or previous["firstTime"] < result["firstTime"]:
            raise ValueError("Incomplete WakaTime history. Keeping existing snapshot.")
    totals = result["windows"]["all"]
    print(
        f"Indexed {changed:,} changed logs, removed {removed:,}. "
        f"{sum(totals['usage'][:4]):,} tokens, {totals['usage'][4]:,} calls and "
        f"{totals['seconds'] / 3600:,.1f} tracked hours in {time.monotonic() - t0:.1f}s.",
        file=sys.stderr,
    )
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--wakatime", default=os.environ.get("WAKATIME_EXPORT"))
    parser.add_argument(
        "--stdout",
        action="store_true",
        help="Pass the snapshot to an active preview without editing the saved snapshot",
    )
    parser.add_argument(
        "--if-available", action="store_true", help="Allow an ordinary build without any local activity sources"
    )
    args = parser.parse_args()
    home = Path.home()
    cache = home / ".cache/samuelscheit/activity-1"
    export = choose_export(home, args.wakatime)
    if args.if_available and (
        not (home / ".pi/agent/metrics.db").exists() or (not export and not (cache / "waka.json").exists())
    ):
        print("Using the saved activity snapshot.", file=sys.stderr)
        return
    target = SITE / "data/activity.json"
    previous = json.loads(target.read_text()) if target.is_file() else None
    result = collect(home, cache, export, previous)
    if args.stdout:
        print(json.dumps(result, ensure_ascii=False, separators=(",", ":"), allow_nan=False))
    else:
        atomic_json(target, result)


if __name__ == "__main__":
    main()
