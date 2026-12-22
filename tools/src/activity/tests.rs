use super::*;
use super::{
    ledger::Ledger,
    records::Tokens,
    wakatime::{Time, from_beats, parse},
};
use chrono::Days;
use portfolio::activity::day;
use serde_json::{Value, json};
use std::fs;
use tempfile::tempdir;
fn iso(s: &str) -> NaiveDate {
    day(s).unwrap()
}
fn write(home: &Path, name: &str, rows: Vec<Value>) -> PathBuf {
    let p = home.join(name);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    let mut body = rows
        .iter()
        .map(Value::to_string)
        .collect::<Vec<_>>()
        .join("\n")
        .into_bytes();
    if name.ends_with(".zst") {
        body = zstd::stream::encode_all(body.as_slice(), 1).unwrap()
    }
    fs::write(&p, body).unwrap();
    p
}
fn counts([input, cached, write, out]: Tokens) -> Value {
    json!({"input_tokens":input,"cached_input_tokens":cached,"cache_write_input_tokens":write,
        "output_tokens":out,"reasoning_output_tokens":out/2,"total_tokens":input+out})
}
fn call(total: Tokens, last: Option<Tokens>, s: u8) -> Value {
    json!({"type":"event_msg","timestamp":format!("2026-03-01T08:00:{s:02}Z"),"payload":{
        "type":"token_count","info":{"total_token_usage":counts(total),"last_token_usage":last.map(counts)}}})
}
#[test]
fn codex_credits_new_input_once_and_ignores_partial_tails() {
    let tmp = tempdir().unwrap();
    let a = [10, 4, 2, 2];
    let b = [19, 5, 3, 7];
    let p = write(
        tmp.path(),
        "rollout.jsonl",
        vec![
            json!({"type":"turn_context","payload":{"model":"gpt-5.5-codex"}}),
            call(a, Some(a), 0),
            call(a, Some(a), 1),
            call(b, None, 2),
            call(a, Some(a), 4),
            call([31, 2, 1, 1], Some([11, 9, 13, 2]), 5),
        ],
    );
    let mut bytes = fs::read(&p).unwrap();
    bytes.extend(b"\n{\"type\":\"event_msg\",\"payload\":{\"type\":\"token_count\"");
    fs::write(&p, &bytes).unwrap();
    let log = records::read(&p, "codex", "/owner/myrodex-workspace", "").unwrap();
    assert_eq!(
        log.calls.iter().map(|r| r.3).collect::<Vec<_>>(),
        [[4, 2, 2, 4], [7, 5, 1, 1], [4, 2, 2, 4], [0, 2, 2, 9]]
    );
    assert!(log.calls.iter().all(|c| c.2 == "GPT-5.5"));
    for issue in [
        "repeated_status",
        "fallback_delta",
        "partial",
        "overlapping_cache",
    ] {
        assert_eq!(log.counts[issue], 1)
    }
    bytes.push(b'\n');
    fs::write(&p, bytes).unwrap();
    assert!(records::read(&p, "codex", "", "").is_err());
}
#[test]
fn archived_forks_dedup_only_inherited_prefix_and_survive_rescans() {
    let tmp = tempdir().unwrap();
    let home = tmp.path();
    let mut db = cache::open(&home.join("test.sqlite")).unwrap();
    let a = [10, 4, 0, 2];
    let b = [20, 8, 0, 4];
    let record = |id: &str, parent: Option<&str>, events: Vec<Value>| {
        let mut rows = vec![
            json!({"type":"session_meta","payload":{"id":id,"forked_from_id":parent,"cwd":"/private/tenorm/a"}}),
        ];
        rows.extend(events);
        rows
    };
    write(
        home,
        ".codex/sessions/a.jsonl",
        record("a", None, vec![call(a, Some(a), 0)]),
    );
    write(
        home,
        ".codex/sessions/b.jsonl",
        record(
            "b",
            Some("a"),
            vec![call(a, Some(a), 1), call(b, Some(a), 2)],
        ),
    );
    let c = record(
        "c",
        Some("b"),
        vec![
            call(a, Some(a), 3),
            call(b, Some(a), 4),
            call([30, 12, 0, 6], Some(a), 5),
            call(a, Some(a), 6),
        ],
    );
    write(home, ".codex/archived_sessions/c.jsonl.zst", c.clone());
    write(
        home,
        ".codex/sessions/d.jsonl",
        record("d", None, vec![call(a, Some(a), 0)]),
    );
    assert_eq!(cache::index(home, &mut db).unwrap(), (4, 0));
    let totals = |db: &mut Connection| {
        ledger::load(home, db).unwrap().days[&iso("2026-03-01")]["tenorm"].counts
    };
    assert_eq!(totals(&mut db), [30, 10, 0, 20, 5, 4]);
    assert_eq!(cache::index(home, &mut db).unwrap(), (0, 0));
    write(home, ".codex/archived_sessions/c.jsonl", c);
    assert_eq!(cache::index(home, &mut db).unwrap(), (1, 1));
    assert_eq!(totals(&mut db), [30, 10, 0, 20, 5, 4]);
    write(
        home,
        ".codex/sessions/a.jsonl",
        record("a", None, vec![call(a, Some(a), 0), call(b, Some(a), 1)]),
    );
    assert_eq!(cache::index(home, &mut db).unwrap(), (1, 0));
    assert_eq!(totals(&mut db), [30, 10, 0, 20, 5, 3]);
}
#[test]
fn streaming_claude_messages_and_subagent_copies() {
    let tmp = tempdir().unwrap();
    let home = tmp.path();
    let event = |k: &str, n: u64| {
        json!({"type":"assistant","sessionId":"abc","cwd":"/work/native-view-engine",
        "timestamp":"2026-03-01T10:00:00Z","message":{"id":k,"model":"claude-opus-5-5","usage":{"input_tokens":n}}})
    };
    write(
        home,
        ".claude/projects/code/a.jsonl",
        vec![event("a", 1), event("a", 12)],
    );
    write(
        home,
        ".claude/projects/code/a/subagents/child/r/agent-1.jsonl",
        vec![event("a", 12), event("b", 2)],
    );
    let mut db = cache::open(&home.join("cache.db")).unwrap();
    cache::index(home, &mut db).unwrap();
    let data = ledger::load(home, &mut db).unwrap();
    let row = &data.days[&iso("2026-03-01")]["nativeview"];
    assert_eq!(row.counts[..5], [14, 0, 0, 0, 2]);
    assert_eq!(row.models["Opus 5.5"], 14)
}
#[test]
fn pi_deduplicates_copies_and_filters_imports_while_agy_uses_local_ids() {
    let tmp = tempdir().unwrap();
    let home = tmp.path();
    let path = home.join(".pi/agent/metrics.db");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    Connection::open(&path).unwrap().execute_batch("
        CREATE TABLE sessions(id,source,cwd,started_at);
        CREATE TABLE requests(session_id,entry_id,ts,model,input,output,cache_write,cache_read,kind,provider);
        INSERT INTO sessions VALUES('p','pi','/foo/law-formalization',1),('p2','pi','/clone',2),
          ('a','agy','/client',1),('b','agy','/client',1),('c','claude-code','/client',1);
        INSERT INTO requests SELECT id,'1',1772352000000,'opus',1,2,3,4,'turn','a' FROM sessions;
        INSERT INTO requests VALUES ('p','2',1772352000000,'none',1,2,3,4,'turn','faux'),
                  ('p','3',1772352000000,'none',1,2,3,4,'tool: search','a');
    ").unwrap();
    let original = fs::read(&path).unwrap();
    let mut db = cache::open(&home.join("index.sqlite")).unwrap();
    let data = ledger::load(home, &mut db).unwrap();
    assert_eq!(
        data.days[&iso("2026-03-01")]["tenorm"].counts,
        [1, 2, 3, 4, 1, 1]
    );
    assert_eq!(data.days[&iso("2026-03-01")][""].counts, [2, 4, 6, 8, 2, 2]);
    assert_eq!(original, fs::read(path).unwrap());
}
#[test]
fn project_aliases_are_whole_components() {
    assert_eq!(project("/tmp/law-formalization/t3-947"), "tenorm");
    assert_eq!(project(r"C:\work\Myrodex-Workspace\app"), "myrodex");
    assert_eq!(project("/client/myrodex-testing/app"), "");
    assert_eq!(model("client/model-private"), "Other");
    assert_eq!(model("openai/GPT-5-6-mini"), "GPT-5.6");
}
fn date_stamp(utc: &str) -> Stamp {
    DateTime::parse_from_rfc3339(utc)
        .unwrap()
        .timestamp_millis()
}
#[test]
fn timeouts_halfway_rounding_and_dst() {
    for (s, d) in [
        ("2026-03-28T23:10:00Z", "2026-03-29"),
        ("2026-03-29T22:10:00Z", "2026-03-30"),
        ("2026-10-25T22:10:00Z", "2026-10-25"),
    ] {
        assert_eq!(local_day(date_stamp(s)).unwrap(), iso(d))
    }
    let mut rows:Vec<_>=[601,0,601,1202,1802].map(|n|json!({"time":n,"project":"respond","ai_input_tokens":6789,"is_write":true,"language":"TypeScript"})).into();
    rows.push(json!({"time":1,"project":"secret","language":"secret"}));
    let v = serde_json::to_value(rows).unwrap();
    let summary = from_beats(serde_json::from_value(v.clone()).unwrap(), 10, false).unwrap();
    assert_eq!(summary.0, 1201);
    assert_eq!(summary.1["respond"], 601);
    assert_eq!(summary.2["Other"], 600);
    assert_eq!(
        from_beats(serde_json::from_value(v).unwrap(), 10, true)
            .unwrap()
            .0,
        600
    );
    assert_eq!(
        from_beats(
            serde_json::from_value(json!([{"time":0},{"time":2.5}])).unwrap(),
            10,
            false
        )
        .unwrap()
        .0,
        2
    );
}
#[test]
fn streaming_dump_only_keeps_aggregates_and_validates_whole_input() {
    let tmp = tempdir().unwrap();
    let file = tmp.path().join("wakatime-input.json");
    let cache = tmp.path().join("cache.json");
    let values = json!({"user":{"email":"never-stored@secret.test","timezone":"Europe/Berlin","timeout":10},
        "days":[{"date":"2026-01-01","heartbeats":[{"time":10,"blob":"a".repeat(100000),"entity":"secret.py"},{"time":60}]},{"date":"2026-01-02","heartbeats":[{"time":61}]}]});
    let input = serde_json::to_vec_pretty(&values).unwrap();
    let data = parse(input.as_slice()).unwrap();
    assert_eq!(data.days[&iso("2026-01-01")].0, 50);
    assert_eq!(data.days[&iso("2026-01-02")].0, 0);
    let output = serde_json::to_string(&data).unwrap();
    assert!(!output.contains("secret") && !output.contains("blob") && !output.contains("entity"));
    fs::write(&cache, &output).unwrap();
    fs::write(&file, &input[..input.len() - 8]).unwrap();
    assert!(wakatime::read(Some(&file), &cache, None, iso("2026-01-03")).is_err());
    assert_eq!(fs::read_to_string(cache).unwrap(), output);
    let mut duplicate = values.clone();
    duplicate["days"][1]["date"] = json!("2026-01-01");
    assert!(parse(duplicate.to_string().as_bytes()).is_err());
    let mut tz = values;
    tz["user"]["timezone"] = json!("America/New_York");
    assert!(parse(tz.to_string().as_bytes()).is_err());
    assert!(parse([&input[..], b"tail"].concat().as_slice()).is_err());
}
#[test]
fn oauth_replaces_last_day_and_requires_complete_contiguous_response() {
    let data = parse(br#"{"days":[{"date":"2026-01-01","heartbeats":[]}]}"#.as_slice()).unwrap();
    let a = iso("2026-01-01");
    let b = a + Days::new(1);
    let row = |date: NaiveDate| {
        json!({"range":{"date":date},"grand_total":{"total_seconds":300.5},
        "projects":[{"name":"respond","total_seconds":300}],"languages":[],"categories":[]})
    };
    let next = wakatime::supplement(data.clone(), b, |_, _| {
        Ok(serde_json::from_value(json!({"data":[row(a),row(b)]}))?)
    })
    .unwrap();
    assert_eq!(next.days[&a].0, 300);
    assert_eq!(next.days[&b].1["respond"], 300);
    assert_eq!(next.export_date, a);
    // Persisted raw totals resolve aliases and labels dynamically on read
    assert_eq!(next.clone().resolve().days[&b].1["respond"], 300);

    // Legacy resolved reports (raw: false) preserve slugs not in their own alias list and "Other" language
    let mut legacy = next.clone();
    legacy.raw = false;
    legacy
        .days
        .get_mut(&b)
        .unwrap()
        .1
        .insert("spacebar".into(), 120);
    legacy
        .days
        .get_mut(&b)
        .unwrap()
        .2
        .insert("Other".into(), 60);
    let resolved_legacy = legacy.resolve();
    assert_eq!(resolved_legacy.days[&b].1["spacebar"], 120);
    assert_eq!(resolved_legacy.days[&b].2["Other"], 60);
    for invalid in [
        vec![row(a)],
        vec![row(a), row(a)],
        vec![row(a), row(b + Days::new(1))],
    ] {
        assert!(
            wakatime::supplement(data.clone(), b, |_, _| Ok(serde_json::from_value(
                json!({"data":invalid})
            )?))
            .is_err()
        )
    }
}
#[test]
fn coverage_and_session_counts_across_midnight() {
    let t = iso("2026-03-02");
    let mut track =
        parse(br#"{"days":[{"date":"2026-03-02","heartbeats":[]}]}"#.as_slice()).unwrap();
    track.days.insert(t, Time::default());
    let mut l = Ledger::default();
    for stamp in ["2026-03-01T22:59:00Z", "2026-03-01T23:01:00Z"] {
        l.add(
            "codex",
            "a",
            "tenorm",
            date_stamp(stamp),
            "GPT-6",
            [1, 0, 0, 0],
        )
        .unwrap()
    }
    let now = DateTime::parse_from_rfc3339("2026-03-08T09:00:00Z")
        .unwrap()
        .with_timezone(&Utc);
    let s = summary::snapshot(&l, &track, None, now).unwrap();
    assert_eq!(s.windows["7"].usage, [1, 0, 0, 0, 1, 0]);
    assert_eq!(s.windows["all"].usage, [2, 0, 0, 0, 2, 1]);
    assert_eq!(s.windows["7"].time.len(), 1);
    assert_eq!(s.windows["7"].tokens.len(), 7);
    assert_eq!(s.windows["7"].projects["tenorm"], [1, 0, 0, 0, 1, 0, 0]);
}

#[test]
fn spotify_imports_technical_extended_and_account_formats_with_dedup() {
    let tmp = tempdir().unwrap();
    let cache_dir = tmp.path().join("cache");
    fs::create_dir_all(&cache_dir).unwrap();

    // 1. Technical Log Information (RawCoreStream.json) — no artist names, ms_played + device
    let tech_dir = tmp.path().join("tech");
    fs::create_dir_all(&tech_dir).unwrap();
    let tech_rows = json!([
        {
            "context_time": date_stamp("2026-03-07T10:00:00Z"),
            "message_ms_played": 180_000,
            "message_content_uri": "spotify:track:abc123",
            "context_device_type": "desktop"
        },
        {
            "context_time": date_stamp("2026-03-07T10:05:00Z"),
            "message_ms_played": 10_000,
            "message_content_uri": "spotify:track:skip1",
            "context_device_type": "mobile"
        }
    ]);
    fs::write(tech_dir.join("RawCoreStream.json"), tech_rows.to_string()).unwrap();

    let report = spotify::read(Some(&tech_dir), &cache_dir, iso("2026-03-08"), false)
        .unwrap()
        .unwrap();
    let day = &report.days[&iso("2026-03-07")];
    assert_eq!(day.seconds, 190);
    assert_eq!(day.plays, 1); // only >= 30s counts as a stream
    assert_eq!(day.devices["Desktop"], 180);
    assert_eq!(day.devices["Mobile"], 10);
    assert!(day.artists.is_empty());

    // 2. Extended Streaming History overlapping the same play enriches artist without double-counting
    let ext_file = tmp.path().join("Streaming_History_Audio_2026.json");
    let ext_rows = json!([
        {
            "ts": "2026-03-07T10:00:00Z",
            "ms_played": 180_000,
            "master_metadata_album_artist_name": "Daft Punk",
            "master_metadata_track_name": "Around the World",
            "spotify_track_uri": "spotify:track:abc123",
            "platform": "osx"
        },
        {
            "ts": "2026-03-08T08:00:00Z",
            "ms_played": 240_000,
            "master_metadata_album_artist_name": "Justice",
            "master_metadata_track_name": "Genesis",
            "spotify_track_uri": "spotify:track:def456",
            "platform": "ios"
        }
    ]);
    fs::write(&ext_file, ext_rows.to_string()).unwrap();

    let report = spotify::read(Some(&ext_file), &cache_dir, iso("2026-03-08"), false)
        .unwrap()
        .unwrap();
    assert_eq!(report.days[&iso("2026-03-07")].seconds, 190);
    assert_eq!(report.days[&iso("2026-03-07")].artists["Daft Punk"], 180);
    assert_eq!(report.days[&iso("2026-03-08")].seconds, 240);
    assert_eq!(report.days[&iso("2026-03-08")].plays, 1);
    assert_eq!(report.days[&iso("2026-03-08")].artists["Justice"], 240);
    assert_eq!(report.days[&iso("2026-03-08")].devices["Mobile"], 240);

    // 3. Snapshot windowing and validation
    let mut track =
        parse(br#"{"days":[{"date":"2026-03-02","heartbeats":[]}]}"#.as_slice()).unwrap();
    track.days.insert(iso("2026-03-02"), Time::default());
    let mut l = Ledger::default();
    l.add(
        "codex",
        "a",
        "tenorm",
        date_stamp("2026-03-07T10:00:00Z"),
        "GPT-6",
        [1, 0, 0, 0],
    )
    .unwrap();
    let now = DateTime::parse_from_rfc3339("2026-03-08T09:00:00Z")
        .unwrap()
        .with_timezone(&Utc);
    let snap = summary::snapshot(&l, &track, Some(&report), now).unwrap();
    assert_eq!(snap.first_listening, Some(iso("2026-03-07")));
    assert_eq!(snap.last_listening, Some(iso("2026-03-08")));
    assert_eq!(snap.windows["all"].listening_seconds, 430);
    assert_eq!(snap.windows["all"].listening_days, 2);
    assert_eq!(snap.windows["all"].plays, 2);
    assert_eq!(snap.windows["7"].listening_seconds, 430);
    assert_eq!(snap.windows["7"].artists["Justice"], 240);
    assert_eq!(snap.windows["7"].artists["Daft Punk"], 180);
}

#[test]
fn spotify_dedups_subsecond_and_skewed_technical_rows_and_parses_osx_and_video() {
    let tmp = tempdir().unwrap();
    let cache_dir = tmp.path().join("cache");
    fs::create_dir_all(&cache_dir).unwrap();

    // Technical rows with millisecond tail (.547) and +1s rounding skew
    let tech_file = tmp.path().join("RawCoreStream_0.json");
    let tech_rows = json!([
        {
            "context_time": date_stamp("2026-12-13T00:20:04Z") + 547,
            "message_ms_played": 353_666,
            "message_content_uri": "spotify:track:t1",
            "context_device_type": "mobile"
        },
        {
            "context_time": date_stamp("2026-12-13T01:00:01Z") + 15,
            "message_ms_played": 200_000,
            "message_content_uri": "spotify:track:t2",
            "context_device_type": "desktop"
        }
    ]);
    fs::write(&tech_file, tech_rows.to_string()).unwrap();
    let r1 = spotify::read(Some(&tech_file), &cache_dir, iso("2026-12-14"), false)
        .unwrap()
        .unwrap();
    assert_eq!(r1.days[&iso("2026-12-13")].plays, 2);

    // Extended export (audio + video) with :00Z timestamps and legacy "OS X 10.15.7 [x86 8]"
    let ext_dir = tmp.path().join("Spotify Extended Streaming History");
    fs::create_dir_all(&ext_dir).unwrap();
    fs::write(
        ext_dir.join("Streaming_History_Audio_2026.json"),
        json!([
            {
                "ts": "2026-12-13T00:20:04Z",
                "ms_played": 353_666,
                "master_metadata_album_artist_name": "Icon Of Coil",
                "master_metadata_track_name": "Shelter",
                "spotify_track_uri": "spotify:track:t1",
                "platform": "ios"
            },
            {
                "ts": "2026-12-13T01:00:00Z",
                "ms_played": 200_000,
                "master_metadata_album_artist_name": "Moderat",
                "master_metadata_track_name": "Bad Kingdom",
                "spotify_track_uri": "spotify:track:t2",
                "platform": "OS X 10.15.7 [x86 8]"
            }
        ])
        .to_string(),
    )
    .unwrap();
    fs::write(
        ext_dir.join("Streaming_History_Video_2026.json"),
        json!([
            {
                "ts": "2026-12-13T12:00:00Z",
                "ms_played": 120_000,
                "master_metadata_album_artist_name": "Alligatoah",
                "master_metadata_track_name": "Die grüne Regenrinne",
                "spotify_track_uri": "spotify:track:v1",
                "platform": "osx"
            }
        ])
        .to_string(),
    )
    .unwrap();

    let r2 = spotify::read(Some(&ext_dir), &cache_dir, iso("2026-12-14"), false)
        .unwrap()
        .unwrap();
    let day = &r2.days[&iso("2026-12-13")];
    // Exactly 3 plays (no double-counting of t1 or t2)
    assert_eq!(day.plays, 3);
    assert_eq!(day.seconds, (353_666 + 200_000 + 120_000) / 1000);
    assert_eq!(day.devices["Desktop"], 320);
    assert_eq!(day.devices["Mobile"], 353);
    assert_eq!(day.artists["Icon Of Coil"], 353);
    assert_eq!(day.artists["Moderat"], 200);
    assert_eq!(day.artists["Alligatoah"], 120);

    // Re-importing technical after extended must not duplicate either
    let tech_file_2 = tmp.path().join("RawCoreStream_1.json");
    fs::write(&tech_file_2, tech_rows.to_string()).unwrap();
    let r3 = spotify::read(Some(&tech_file_2), &cache_dir, iso("2026-12-14"), false)
        .unwrap()
        .unwrap();
    assert_eq!(r3.days[&iso("2026-12-13")].plays, 3);
}
