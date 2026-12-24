use super::*;
use crate::report::{Query, export};
use ccusage_test_support::{Environment, Fixture};

const DATA: [(&str, &str, &str, &str); 20] = [
    (
        "amp",
        "AMP_DATA_DIR",
        "threads/T-a.json",
        r#"{"id":"T-a","usageLedger":{"events":[{"id":"e","timestamp":"2026-01-02T00:00:00Z","model":"gpt-5","tokens":{"input":10,"output":1}}]}}"#,
    ),
    (
        "antigravity",
        "ANTIGRAVITY_DATA_DIR",
        "conversations/s.db",
        r#"CREATE TABLE gen_metadata(idx INTEGER PRIMARY KEY,data BLOB NOT NULL);"#,
    ),
    (
        "claude",
        "CLAUDE_CONFIG_DIR",
        "projects/p/good.jsonl",
        r#"{"timestamp":"2026-01-02T00:00:00Z","message":{"id":"good","model":"claude-opus-5","usage":{"input_tokens":10,"output_tokens":1}}}"#,
    ),
    (
        "cline",
        "CLINE_DATA_DIR",
        "tasks/s/ui_messages.json",
        r#"[{"ts":1767312000000,"type":"say","say":"api_req_started","modelInfo":{"modelId":"gpt-5","providerId":"openai"},"text":"{\"tokensIn\":10,\"tokensOut\":1,\"cacheReads\":0,\"cacheWrites\":0}"}]"#,
    ),
    (
        "codebuff",
        "CODEBUFF_DATA_DIR",
        "projects/p/chats/c/chat-messages.json",
        r#"[{"role":"assistant","timestamp":"2026-01-02T00:00:00Z","metadata":{"model":"gpt-5","usage":{"inputTokens":10,"outputTokens":1}}}]"#,
    ),
    (
        "codex",
        "CODEX_HOME",
        "sessions/s.jsonl",
        r#"{"timestamp":"2026-01-02T00:00:00Z","type":"event_msg","payload":{"type":"token_count","info":{"model":"gpt-5","last_token_usage":{"input_tokens":10,"cached_input_tokens":3,"output_tokens":1,"total_tokens":11}}}}"#,
    ),
    (
        "copilot",
        "COPILOT_HOME",
        "otel/run.jsonl",
        r#"{"traceId":"t","spanId":"s","name":"chat","endTime":[1767312000,0],"attributes":{"gen_ai.operation.name":"chat","gen_ai.response.model":"gpt-5","gen_ai.usage.input_tokens":10,"gen_ai.usage.output_tokens":1}}"#,
    ),
    (
        "droid",
        "DROID_SESSIONS_DIR",
        "s.settings.json",
        r#"{"model":"gpt-5","providerLockTimestamp":"2026-01-02T00:00:00Z","tokenUsage":{"inputTokens":10,"outputTokens":1}}"#,
    ),
    (
        "dsh",
        "DSH_HOME",
        "sessions/s/session.jsonl",
        r#"{"type":"session","version":4,"id":"s","createdAt":1767312000000,"cwd":"/p"}
{"type":"request/header","seq":3,"time":1767312000000,"data":{"header":{"config":{"provider":"deepseek-official","model":"deepseek-v4-pro"}}}}
{"type":"assistant/message","seq":5,"time":1767312000000,"data":{"turn":1,"step":1,"message":{"role":"assistant"},"usage":{"inputTokens":10,"outputTokens":1}}}"#,
    ),
    (
        "gemini",
        "GEMINI_DATA_DIR",
        "project/chats/session-a.jsonl",
        r#"{"id":"msg","type":"gemini","model":"gemini-3-flash-preview","timestamp":"2026-01-02T00:00:00Z","tokens":{"input":10,"output":1}}"#,
    ),
    (
        "goose",
        "GOOSE_PATH_ROOT",
        "data/sessions/sessions.db",
        r#"CREATE TABLE sessions(id,model_config_json,provider_name,created_at,total_tokens,input_tokens,output_tokens,accumulated_total_tokens,accumulated_input_tokens,accumulated_output_tokens); INSERT INTO sessions VALUES('s','{"model_name":"gpt-5"}','openai','2026-01-02T00:00:00Z',11,10,1,0,0,0);"#,
    ),
    (
        "grok",
        "GROK_HOME",
        "sessions/p/s/updates.jsonl",
        r#"{"timestamp":1767312000,"method":"_x.ai/session/update","params":{"sessionId":"s","update":{"sessionUpdate":"turn_completed","usage":{"modelUsage":{"grok-4.5-build":{"inputTokens":10,"outputTokens":1}}}},"_meta":{"eventId":"event-1"}}}"#,
    ),
    (
        "hermes",
        "HERMES_HOME",
        "state.db",
        r#"CREATE TABLE sessions(id,model,billing_provider,started_at,message_count,input_tokens,output_tokens,cache_read_tokens,cache_write_tokens,reasoning_tokens,estimated_cost_usd,actual_cost_usd); INSERT INTO sessions VALUES('s','gpt-5','openai',1767312000,1,10,1,0,0,0,NULL,NULL);"#,
    ),
    (
        "kilo",
        "KILO_DATA_DIR",
        "kilo.db",
        r#"CREATE TABLE message(id TEXT,session_id TEXT,data TEXT); INSERT INTO message VALUES('m','s','{"id":"m","role":"assistant","providerID":"openai","modelID":"gpt-5","time":{"created":1767312000000},"tokens":{"input":10,"output":1}}');"#,
    ),
    (
        "kimi",
        "KIMI_DATA_DIR",
        "sessions/g/s/wire.jsonl",
        r#"{"type":"usage.record","model":"kimi-k2","usageScope":"turn","usage":{"inputOther":10,"output":1},"time":1767312000000}"#,
    ),
    (
        "openclaw",
        "OPENCLAW_DIR",
        "agents/main/sessions/s.jsonl",
        r#"{"type":"message","message":{"role":"assistant","model":"gpt-5","usage":{"input":10,"output":1},"timestamp":1767312000000}}"#,
    ),
    (
        "opencode",
        "OPENCODE_DATA_DIR",
        "storage/message/good.json",
        r#"{"id":"good","sessionID":"s","modelID":"gpt-5","providerID":"openai","time":{"created":1767312000000},"tokens":{"input":10,"output":1}}"#,
    ),
    (
        "pi",
        "PI_AGENT_DIR",
        "sessions/p/s.jsonl",
        r#"{"type":"message","timestamp":"2026-01-02T00:00:00Z","message":{"role":"assistant","model":"gpt-5","usage":{"input":10,"output":1}}}"#,
    ),
    (
        "qwen",
        "QWEN_DATA_DIR",
        "projects/p/chats/live.jsonl",
        r#"{"type":"assistant","model":"gpt-5","timestamp":"2026-01-02T00:00:00Z","sessionId":"s","usageMetadata":{"promptTokenCount":10,"candidatesTokenCount":1}}"#,
    ),
    (
        "zcode",
        "ZCODE_HOME",
        "cli/db/db.sqlite",
        r#"CREATE TABLE model_usage(id TEXT PRIMARY KEY,session_id TEXT,started_at INTEGER,model_id TEXT,status TEXT,input_tokens INTEGER,output_tokens INTEGER,cache_read_input_tokens INTEGER,computed_total_tokens INTEGER); CREATE TABLE session(id TEXT PRIMARY KEY,directory TEXT); INSERT INTO model_usage VALUES('m','s',1767312000000,'gpt-5','completed',10,1,0,11);"#,
    ),
];

#[test]
fn desktop_matrix() {
    crate::report::snapshots();
    let f = Fixture::new();
    let mut vars = vec![("COPILOT_OTEL_FILE_EXPORTER_PATH", None)];
    for (id, key, path, data) in DATA {
        let relative = format!("{id}/{path}");
        if data.starts_with("CREATE") {
            let db = sqlite::open(f.write_file(relative, "")).unwrap();
            db.execute(data).unwrap();
            if id == "antigravity" {
                // A protobuf generation with 10 input and one output token.
                let blob: &[u8] = &[
                    10, 26, 34, 4, 16, 10, 24, 1, 74, 10, 34, 8, 8, 128, 149, 220, 202, 6, 16, 0,
                    154, 1, 5, 103, 112, 116, 45, 53,
                ];
                let mut insert = db
                    .prepare("INSERT INTO gen_metadata(idx,data) VALUES(1,?1)")
                    .unwrap();
                insert.bind((1, blob)).unwrap();
                insert.next().unwrap();
            }
        } else {
            f.write_file(relative, data);
        }
        vars.push((key, Some(f.path(id).into_os_string())));
    }
    Environment::with_vars(vars).run(|| check_sources(&f));
}

fn check_sources(f: &Fixture) {
    let ids = crate::AGENTS.iter().map(|a| a.name).collect::<Vec<_>>();
    assert_eq!(ids.len(), 20);
    let q = Query {
        ids: ids.clone(),
        zone: "Asia/Jakarta".into(),
        collect_hours: true,
        ..Default::default()
    };
    let r = q.load().unwrap();
    let d = r.view("", "", 0, false);
    let h = r.view("", "", 3, false);
    let sessions = Query {
        sessions: true,
        ..q.clone()
    }
    .load()
    .unwrap()
    .view("", "", 0, true);
    let daily = Query {
        collect_hours: false,
        ..q.clone()
    }
    .load()
    .unwrap()
    .view("", "", 0, false);
    let live = Query {
        live_start: Some(0),
        ..q.clone()
    }
    .load()
    .unwrap();
    let mut baseline = Baseline::default();
    assert!(baseline.update(&live, "").is_empty());
    assert!(baseline.update(&live, "").is_empty());
    let old = Query {
        live_start: Some(1900000000000),
        ..q.clone()
    }
    .load()
    .unwrap();
    assert!(old.rows.iter().all(|r| r.key.starts_with("session:")));
    let mut started = Baseline::default();
    started.update(&old, "");
    let fresh = started.update(&live, "");
    assert_eq!(fresh.len(), 17);
    assert_eq!(fresh.values().map(|s| s.total).sum::<u64>(), 187);
    assert!(started.update(&live, "").is_empty());
    for id in &ids {
        let s = d.sources.get(*id).unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(s.total, 11, "{id}");
        assert_eq!(s, &daily.sources[*id], "{id}");
        assert_eq!(s.total, sessions.sources[*id].total, "{id}");
        assert_eq!(
            live.rows
                .iter()
                .filter(|r| r.source == *id)
                .map(|r| r.stats.total)
                .sum::<u64>(),
            11,
            "{id}"
        );
        if matches!(*id, "goose" | "hermes" | "droid") {
            assert!(!h.sources.contains_key(*id));
        } else {
            assert_eq!(h.sources[*id], *s, "{id}");
        }
    }
    assert_eq!(h.total.total, 187);
    assert_eq!(h.trend.len(), 1, "{:?}", h.trend);
    assert_eq!(h.trend["2026-01-02 07:00 +07:00"].total, 187);
    assert_eq!(h.sources["codex"].cached, 3);
    assert_eq!(h.sources["codex"].input, 7);
    for json in [true, false] {
        let path = f.path("report");
        export(&path, json, &q, &r, &h).unwrap();
        let data = std::fs::read_to_string(path).unwrap();
        assert!(data.contains("2026-01-02 07:00 +07:00"));
        if json {
            let j: serde_json::Value = serde_json::from_str(&data).unwrap();
            assert_eq!(j["records"].as_array().unwrap().len(), 17);
        } else {
            assert_eq!(data.lines().count(), 18);
        }
    }
    let ctx = eframe::egui::Context::default();
    let mut watcher = Live::start(ctx.clone(), &ids).unwrap();
    assert!(watcher.unavailable.is_empty(), "{:?}", watcher.unavailable);
    for (id, _, path, _) in DATA {
        let p = f.path(format!("{id}/{path}"));
        std::fs::File::options()
            .append(true)
            .open(&p)
            .unwrap()
            .set_modified(std::time::SystemTime::now())
            .unwrap();
    }
    wait(&mut watcher, &ctx);
    assert_eq!(watcher.dirty_sources().len(), 20);
    watcher.accept(&live, "");
    for path in ["hermes/state.db", "goose/data/sessions/sessions.db"] {
        let db = sqlite::open(f.path(path)).unwrap();
        db.execute("UPDATE sessions SET input_tokens=12").unwrap();
    }
    f.write_file("droid/s.settings.json",r#"{"model":"gpt-5","providerLockTimestamp":"2026-01-02T00:00:00Z","tokenUsage":{"inputTokens":12,"outputTokens":1}}"#);
    wait(&mut watcher, &ctx);
    let mut dirty = watcher.dirty_sources();
    dirty.sort_unstable();
    assert_eq!(dirty, ["droid", "goose", "hermes"]);
    let changed = Query {
        ids: dirty,
        live_start: Some(0),
        ..q.clone()
    }
    .load()
    .unwrap();
    watcher.accept(&changed, "");
    assert_eq!(watcher.total.total, 6);
    assert_eq!(watcher.history.len(), 3);
    assert_eq!(h.models["gpt-5"], r.view("gpt-5", "", 3, false).total);
    let mut priced = ccusage_core::PricingMap::default();
    priced.load_json(r#"{"gpt-5":{"input_cost_per_token":1,"output_cost_per_token":2},"claude-opus-5":{"input_cost_per_token":1,"output_cost_per_token":2}}"#);
    let rates = Query {
        ids: vec!["claude", "opencode", "pi"],
        pricing: Some(Arc::new(priced)),
        ..q.clone()
    }
    .load()
    .unwrap();
    assert_eq!(rates.rows.len(), 3);
    for row in rates.rows {
        assert_eq!(row.stats.usd, 12.0, "{}", row.source);
    }
    f.write_file(
        "claude/projects/p/bad.jsonl",
        r#"{"timestamp":"2026-01-02T00:00:00Z","message":{"usage":{"input_tokens":"bad"}}}"#,
    );
    let partial = Query {
        ids: vec!["claude", "pi"],
        ..q.clone()
    }
    .load()
    .unwrap();
    assert!(partial.coverage["claude"].starts_with("Partial"));
    assert_eq!(partial.view("", "", 3, false).sources["pi"].total, 11);
}
fn wait(l: &mut Live, ctx: &eframe::egui::Context) {
    let start = Instant::now();
    while !l.poll(ctx, false).unwrap() {
        assert!(start.elapsed() < Duration::from_secs(6), "no notification");
        std::thread::sleep(Duration::from_millis(30));
    }
}

#[test]
fn live_rotation_replay_import_and_selection() {
    crate::report::snapshots();
    let f = Fixture::new();
    let (_, key, path, line) = DATA.iter().find(|v| v.0 == "qwen").unwrap();
    let log = f.write_file(path, line);
    let other = f.write_file("ignored/threads/t.json", "{}");
    Environment::with_vars([
        (*key, Some(f.root().into())),
        ("AMP_DATA_DIR", Some(f.path("ignored").into())),
    ])
    .run(|| {
        let ctx = eframe::egui::Context::default();
        let mut watcher = Live::start(ctx.clone(), &["qwen"]).unwrap();
        let q = Query {
            ids: vec!["qwen"],
            live_start: Some(1767312000001),
            zone: "UTC".into(),
            ..Default::default()
        };
        watcher.accept(&q.load().unwrap(), "");
        std::fs::write(other, "[]").unwrap();
        std::thread::sleep(Duration::from_millis(100));
        assert!(watcher.changes.lock().unwrap().ids.is_empty());
        let new = line.replace("00:00:00", "01:00:00");
        std::fs::write(&log, format!("{line}\n{new}\n")).unwrap();
        wait(&mut watcher, &ctx);
        assert_eq!(watcher.dirty_sources(), ["qwen"]);
        watcher.accept(&q.load().unwrap(), "");
        assert_eq!(watcher.total.total, 11);
        assert!(watcher.history[0].model.contains("qwen"));
        std::fs::rename(&log, log.with_extension("old")).unwrap();
        watcher.accept(&q.load().unwrap(), "");
        std::fs::write(&log, &new).unwrap();
        watcher.accept(&q.load().unwrap(), "");
        std::fs::write(&log, "").unwrap();
        watcher.accept(&q.load().unwrap(), "");
        let old = line.replace("2026", "2025");
        std::fs::write(&log, format!("{old}\n{new}\n")).unwrap();
        watcher.accept(&q.load().unwrap(), "");
        assert_eq!(watcher.total.total, 11);
        std::fs::write(&log, new.replace("01:00:00", "02:00:00")).unwrap();
        watcher.accept(&q.load().unwrap(), "");
        assert_eq!(watcher.total.total, 22);
        let mut app = crate::App::new(&ctx);
        app.query.ids = vec!["qwen"];
        app.live = Some(watcher);
        app.selection.clear();
        app.apply_sources(&ctx);
        assert!(app.live.is_none() && app.live_rx.is_none());
    });
}

#[test]
fn counters_and_same_model_across_agents() {
    use crate::report::Row;
    let mut b = Baseline::default();
    let mut r = Report::default();
    for source in ["droid", "goose", "hermes"] {
        r.coverage.insert(source, "Read");
        r.rows.push(Row {
            source,
            key: "session:x".into(),
            models: BTreeMap::from([(
                "same".into(),
                Stats {
                    total: 10,
                    ..Default::default()
                },
            )]),
            ..Default::default()
        });
    }
    assert!(b.update(&r, "").is_empty());
    for row in &mut r.rows {
        row.models.get_mut("same").unwrap().total += 2;
    }
    let delta = b.update(&r, "");
    assert_eq!(delta.len(), 3);
    assert!(delta.values().all(|s| s.total == 2));
    assert!(b.update(&r, "").is_empty());
    let db = Target {
        id: "hermes",
        root: "root".into(),
        file: Some("root/state.db".into()),
    };
    assert!(db.matches(Path::new("root/state.db-wal")));
    assert!(!db.matches(Path::new("root/state.db-shm")));
    assert!(!db.matches(Path::new("root/other.db-wal")));
}

#[test]
fn repeated_hour_and_session_fallback() {
    crate::report::snapshots();
    let f = Fixture::new();
    f.write_file("session.json",r#"{"sessionId":"s","startTime":"2026-11-01T05:30:00Z","messages":[
        {"type":"gemini","timestamp":"2026-11-01T05:30:00Z","model":"gemini-3-flash-preview","tokens":{"input":10,"output":1}},
        {"type":"gemini","timestamp":"2026-11-01T06:30:00Z","model":"gemini-3-flash-preview","tokens":{"input":20,"output":1}},
        {"type":"gemini","model":"gemini-3-flash-preview","tokens":{"input":30,"output":1}}
    ]}"#);
    Environment::with_vars([
        ("GEMINI_DATA_DIR", Some(f.root().into())),
        ("CLAUDE_CONFIG_DIR", Some(f.path("missing").into())),
    ])
    .run(|| {
        let q = Query {
            ids: vec!["gemini", "claude"],
            zone: "America/New_York".into(),
            start: "2026-11-01".into(),
            end: "2026-11-01".into(),
            collect_hours: true,
            ..Default::default()
        };
        let r = q.load().unwrap();
        assert!(r.coverage["claude"].starts_with("Partial"));
        assert_eq!(r.untimed, ["gemini"]);
        let h = r.view("", "", 3, false);
        assert_eq!(h.trend["2026-11-01 01:00 -04:00"].total, 11);
        assert_eq!(h.trend["2026-11-01 01:00 -05:00"].total, 21);
        assert_eq!(r.view("", "", 0, false).total.total, 63);
    });
}
