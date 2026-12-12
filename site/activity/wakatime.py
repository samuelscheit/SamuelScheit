"""Read WakaTime days incrementally. Never persist entities, paths or account data."""

import json
import math
import os
import re
import sys
from collections import Counter
from datetime import date, timedelta
from urllib.error import URLError
from urllib.parse import urlencode
from urllib.request import HTTPRedirectHandler, Request, build_opener

from records import LABEL_STAMP, LABELS, project

LANGUAGES = set(LABELS["languages"])
CATEGORIES = LABELS["categories"]


def duration(value):
    if isinstance(value, bool) or not isinstance(value, (int, float)) or not math.isfinite(value) or value < 0:
        raise ValueError("Invalid WakaTime duration")
    return value


def language(name):
    if not name or name in ("Other", "Unknown", "Text", "Other Language"):
        return "Unassigned"
    return name if name in LANGUAGES else "Other"


def finish(total, projects, languages, categories):
    if total > 25 * 3600 + 1:
        raise ValueError("Overlapping WakaTime periods")

    def compact(mapping):
        return {k: round(v) for k, v in sorted(mapping.items()) if k and round(v)}

    return [round(total), compact(projects), compact(languages), compact(categories)]


def from_heartbeats(heartbeats, timeout, writes_only=False):
    """Credit each gap to its starting heartbeat. The final beat adds no tail."""
    total = 0
    projects, languages, categories = Counter(), Counter(), Counter()
    events = [e for e in heartbeats if not writes_only or e.get("is_write")]
    events.sort(key=lambda e: duration(e["time"]))
    for i, current in enumerate(events[:-1]):
        gap = events[i + 1]["time"] - current["time"]
        if not 0 < gap <= timeout:
            continue
        total += gap
        projects[project(current.get("project"))] += gap
        languages[language(current.get("language"))] += gap
        categories[CATEGORIES.get(current.get("category"), "Other")] += gap
    return finish(total, projects, languages, categories)


def day_stream(file):
    # The export is a single JSON object. Decode just its header and then
    # one array element at a time, independent of whitespace or line breaks.
    decoder = json.JSONDecoder()
    with file.open(encoding="utf-8-sig") as src:
        head = src.read(65536)
        match = re.search(r'(?:,|\{)\s*"days"\s*:\s*\[', head)
        if not match:
            raise ValueError("No WakaTime days in the export header")
        header = json.loads(head[: match.start()] + "}") if head[: match.start()].strip() else {}
        yield header.get("user", {})
        data = head[match.end() :]
        first = True
        while True:
            data = data.lstrip()
            if not data:
                data = src.read(1024 * 1024)
                if not data:
                    raise ValueError("Truncated WakaTime export")
                continue
            if data[0] == "]":
                if (data[1:] + src.read(65536)).strip() != "}" or src.read(1):
                    raise ValueError("Invalid WakaTime export footer")
                return
            if not first:
                if data[0] != ",":
                    raise ValueError("Missing WakaTime day separator")
                data = data[1:].lstrip()
            while True:
                try:
                    record, offset = decoder.raw_decode(data)
                    break
                except json.JSONDecodeError as err:
                    more = src.read(2 * 1024 * 1024)
                    if not more or len(data) > 96 * 1024 * 1024:
                        raise ValueError("Invalid or truncated WakaTime day") from err
                    data = (data + more).lstrip()
            yield record
            data = data[offset:]
            first = False


def from_dump(file):
    stream = day_stream(file)
    user = next(stream)
    timeout = int(user.get("timeout", 15))
    if timeout < 1 or timeout > 120 or user.get("timezone", "Europe/Berlin") != "Europe/Berlin":
        raise ValueError("Check the configured WakaTime timeout and time zone")
    days = {}
    for item in stream:
        day = date.fromisoformat(item["date"]).isoformat()
        if day in days:
            raise ValueError("Duplicate day in WakaTime export")
        days[day] = from_heartbeats(item["heartbeats"], timeout * 60, user.get("writes_only", False))
    if not days:
        raise ValueError("WakaTime export contains no days")
    return {"timeout": timeout, "through": max(days), "days": days}


def from_summary(row):
    projects, languages, categories = Counter(), Counter(), Counter()
    for data, target, normalize in (
        ("projects", projects, project),
        ("languages", languages, language),
        ("categories", categories, lambda v: CATEGORIES.get(v, "Other")),
    ):
        for entry in row[data]:
            target[normalize(entry.get("name"))] += duration(entry["total_seconds"])
    return finish(duration(row["grand_total"]["total_seconds"]), projects, languages, categories)


class NoRedirect(HTTPRedirectHandler):
    def redirect_request(self, *args):
        return None


def supplement(report, today, token):
    """OAuth is optional. Re-fetch the most recent partial day, never append twice."""
    start = date.fromisoformat(report["through"])
    if start > today:
        raise ValueError("WakaTime export ends in the future")
    days = report["days"].copy()
    while start <= today:
        end = min(start + timedelta(days=6), today)
        params = urlencode({"start": start.isoformat(), "end": end.isoformat(), "timezone": "Europe/Berlin"})
        req = Request(
            "https://api.wakatime.com/api/v1/users/current/summaries?" + params,
            headers={
                "Authorization": "Bearer " + token,
                "User-Agent": "samuelscheit.com/activity",
                "Accept": "application/json",
            },
        )
        with build_opener(NoRedirect).open(req, timeout=20) as res:
            data = json.load(res)
        dates = set()
        for row in data["data"]:
            day = date.fromisoformat(row["range"]["date"])
            if not start <= day <= end or day in dates:
                raise ValueError("Unexpected WakaTime response range")
            dates.add(day)
            days[day.isoformat()] = from_summary(row)
        if len(dates) != (end - start).days + 1:
            raise ValueError("Incomplete WakaTime response")
        start = end + timedelta(days=1)
    return {**report, "days": days, "through": max(days)}


def atomic_json(path, value):
    path.parent.mkdir(parents=True, mode=0o700, exist_ok=True)
    tmp = path.with_suffix("." + str(os.getpid()) + ".tmp")
    try:
        tmp.write_text(json.dumps(value, ensure_ascii=False, separators=(",", ":"), allow_nan=False) + "\n")
        tmp.replace(path)
    finally:
        tmp.unlink(missing_ok=True)


def import_time(file, cache, today, token=None):
    existing = json.loads(cache.read_text()) if cache.exists() else {}
    if file:
        meta = file.stat()
        stamp = [meta.st_size, meta.st_mtime_ns, LABEL_STAMP]
        if stamp != existing.get("stamp"):
            report = from_dump(file)
            if report["through"] < existing.get("exportDate", ""):
                raise ValueError("Older WakaTime export would overwrite newer data")
            existing = {"stamp": stamp, "exportDate": report["through"], **report}
            atomic_json(cache, existing)
    if not existing:
        raise ValueError("Supply the local WakaTime JSON dump with --wakatime")
    if token:
        try:
            newer = supplement(existing, today, token)
        except (URLError, TimeoutError, ValueError, KeyError, TypeError):
            print("WakaTime refresh failed. Retaining last verified time totals.", file=sys.stderr)
        else:
            existing = newer
            atomic_json(cache, existing)
    return {key: existing[key] for key in ("timeout", "through", "exportDate", "days")}
