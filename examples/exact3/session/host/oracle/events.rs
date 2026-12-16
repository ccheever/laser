use crate::{b, case};
use exact_engine_api::Mounted;
use exact_session_host::*;
use selection::*;
fn output(name: &str, call: &str, want: &str) {
    case(
        name,
        &format!(
            "var buf: FixedArray[u8, 512]=fixed_new()\nlet n={call}, edit dst: buf.as_mut_slice())\nlet view=buf.as_slice()\nreturn n=={} and base_compare(a: view.take({}), b: {})==0",
            want.len(),
            want.len(),
            b(want)
        ),
    );
}
mod packed {
    include!(concat!(env!("EXACT_ORACLE"), "/adapter/identity.rs"));
}
pub fn events() {
    for (i, v) in Verdict::ALL.iter().enumerate() {
        let a = Answered::Replied(*v);
        case(
            &format!("reply_{i}"),
            &format!(
                "return host_verdict(tag: 1, verdict: {i})=={} and host_admits(tag: 1, verdict: {i}, opened: false)=={}",
                a.reply_verdict().unwrap() as u32,
                a.admits_event()
            ),
        );
    }
    for (i, (prev, chunk)) in [
        (0, "a\nb"),
        (88, "ab"),
        (16777216, "x"),
        (16777215, "\nq"),
        (16777216, ""),
        (16777215, "ab\n"),
    ]
    .iter()
    .enumerate()
    {
        let mut line = vec![0; *prev];
        let mut rest = chunk.as_bytes();
        let value = read_reply(&mut rest, &mut line);
        let status = if value.is_err() {
            2u64
        } else if chunk.is_empty() || chunk.contains('\n') {
            1
        } else {
            0
        };
        let want = (status << 32) | (line.len() - prev) as u64;
        case(
            &format!("chunk_{i}"),
            &format!(
                "return host_reply(previous: {prev}, chunk: {})=={want}",
                b(chunk)
            ),
        );
    }
    let source = "  a\n\r\n\t\u{2003}é\n  \r\n";
    for line in 0..7 {
        let mut p = SourcePosition {
            file: "a".into(),
            line,
            col: None,
        };
        case(
            &format!("col_{line}"),
            &format!(
                "return host_column(s: {}, line: {line})=={}",
                b(source),
                p.resolve_column(|_| Some(source)).unwrap_or(0)
            ),
        );
    }
    for (i, initial) in [Some(0), Some(u32::MAX), None].into_iter().enumerate() {
        for available in [false, true] {
            let mut p = SourcePosition {
                file: "z".into(),
                line: 1,
                col: initial,
            };
            let mut requested = false;
            let got = p.resolve_column(|_| {
                requested = true;
                available.then_some(source)
            });
            let tag = got.map_or(0, |n| 4294967296 + n as u64);
            case(
                &format!("resolve_{i}_{available}"),
                &format!(
                    "let first=host_resolve(explicit: {}, column: {}, line: 1, returned: false, found: false, s: b\"\")\nif ((first>>32)==2)!={requested}: return false\nif (first>>32)!=2: return first=={tag}\nreturn host_resolve(explicit: false, column: 0, line: 1, returned: true, found: {available}, s: {})=={tag}",
                    initial.is_some(),
                    initial.unwrap_or(0),
                    b(source)
                ),
            );
        }
    }
    for (i, a) in ["x", "é"].iter().enumerate() {
        let read = StateRead {
            paths: vec![],
            schema: a.to_string(),
        };
        case(
            &format!("schema_{i}"),
            &format!(
                "return host_schema(asked: {}, held: b\"x\")=={}",
                b(a),
                read.check_schema("x").is_ok()
            ),
        );
    }
    let s = String::new();
    for (tag, r) in [
        (0, Record::Build),
        (
            1,
            Record::State(StateRead {
                paths: vec![],
                schema: s.clone(),
            }),
        ),
        (
            2,
            Record::StyleTrace {
                test_id: s.clone(),
                property: s.clone(),
            },
        ),
        (3, Record::Open(s.clone())),
        (4, Record::Press(s.clone())),
        (
            5,
            Record::Type {
                test_id: s.clone(),
                text: s.clone(),
            },
        ),
        (6, Record::Back),
        (8, Record::Clock { by_ms: None }),
        (9, Record::Texts(s.clone())),
        (10, Record::Url),
        (11, Record::Requests),
        (12, Record::Cancelled),
        (14, Record::Inspect(s.clone())),
        (15, Record::PublishedSite(s.clone())),
        (16, Record::SelectNode(Candidate::Target(Target::Node(1)))),
        (18, Record::Mounted(vec![])),
        (20, Record::set_token(s.clone(), s.clone())),
        (
            21,
            Record::SetStyle {
                test_id: s.clone(),
                property: s.clone(),
                value: StyleChange::Remove,
            },
        ),
        (
            22,
            Record::Style {
                test_id: s.clone(),
                property: s.clone(),
            },
        ),
        (23, Record::Revisions),
        (24, Record::ReplayDrafts),
        (25, Record::Relaunch),
        (26, Record::Close),
    ] {
        output(
            &format!("verb_{tag}"),
            &format!("host_verb(tag: {tag}, property: false"),
            r.verb().unwrap_or_default(),
        );
    }
    let work = Work {
        capability: 1,
        method: "GET".into(),
        target: "t".into(),
        url: "u".into(),
        headers: vec![],
        body: vec![1],
        forced: false,
        cacheable: false,
    };
    for i in 0..3 {
        let mut other = work.clone();
        other.capability = 2;
        other.cacheable = true;
        if i == 1 {
            other.body.clear()
        }
        if i == 2 {
            other.forced = true
        }
        case(
            &format!("request_{i}"),
            &format!(
                "return host_same_request(a_target: b\"t\", a_method: b\"GET\", a_url: b\"u\", a_headers: b\"\", a_body: {}, a_forced: false, b_target: b\"t\", b_method: b\"GET\", b_url: b\"u\", b_headers: b\"\", b_body: {}, b_forced: {})=={}",
                b(&work.body),
                b(&other.body),
                other.forced,
                same_request(&work, &other)
            ),
        );
    }
    let place = Place {
        file: "a".into(),
        start: 0,
        end: 1,
    };
    let identity = Identity {
        place: place.clone(),
        use_id: None,
        call: None,
        enclosing: None,
        revision: "old".into(),
        keys: vec![],
        anchor: None,
    };
    let mut item = identity.clone();
    for i in 0..9 {
        let prev = item.clone();
        match i {
            1 => item.enclosing = Some(vec![]),
            2 => {
                item.call = Some(SourceIdentity {
                    place: place.clone(),
                    revision: "current".into(),
                    slice: None,
                })
            }
            3 => item.enclosing = Some(vec![item.call.clone().unwrap()]),
            4 => item.call.as_mut().unwrap().slice = Some("🧰\n\"\\\u{301}".into()),
            5 => item.use_id = Some(0),
            6 => item.keys = vec!["".into(), "a, b".into()],
            7 => item.anchor = Some(("é".into(), "".into())),
            8 => item.keys = vec![", a".into(), "b".into()],
            _ => (),
        }
        let pretty = format!("{item:#?}");
        case(
            &format!("identity_pretty_{i}"),
            &format!(
                "var dst: FixedArray[u8, 2048]=fixed_new()\nlet n=host_pretty(src: {}, edit dst: dst.as_mut_slice())\nreturn n=={} and host_equal(a: dst.as_slice().take({}), b: {})",
                b(format!("{item:?}")),
                pretty.len(),
                pretty.len(),
                b(pretty)
            ),
        );
        let now = b(packed::pack(Some(&item)));
        let before = b(packed::pack(Some(&prev)));
        let changed = Query::Select(Target::Node(0)).change(Some(item.clone()), Some(&prev));
        case(
            &format!("identity_change_{i}"),
            &format!(
                "return host_change(query: 0, found: true, held: true, identity: {now}, current: {before})=={}",
                if changed.is_some() { 2 } else { 0 }
            ),
        );
        output(
            &format!("identity_{i}"),
            &format!("host_identity(src: {now}"),
            &format!("{item:?}"),
        );
    }
    for (i, q) in [
        Query::Select(Target::Node(1)),
        Query::Deselect,
        Query::Current,
    ]
    .iter()
    .enumerate()
    {
        for j in 0..4 {
            let held = (j & 1 != 0).then_some(&identity);
            let incoming = (j & 2 != 0).then_some(identity.clone());
            let candidate = match q.candidate(held) {
                None => 0,
                Some(Candidate::Target(_)) => 1,
                _ => 2,
            };
            let change = match q.change(incoming.clone(), held) {
                None => 0,
                Some(None) => 1,
                _ => 2,
            };
            case(
                &format!("query_{i}_{j}"),
                &format!(
                    "return host_candidate(query: {i}, held: {})=={candidate} and host_change(query: {i}, found: {}, held: {}, identity: b\"a\", current: b\"a\")=={change}",
                    held.is_some(),
                    incoming.is_some(),
                    held.is_some()
                ),
            );
        }
    }
    for reason in [
        Absence::Unselected,
        Absence::NotMounted,
        Absence::Ambiguous,
        Absence::ForeignPublication,
    ] {
        let tag = |s| {
            if let Selection::Absent { reason } = s {
                reason as u32
            } else {
                unreachable!()
            }
        };
        let want = tag(Selection::from_read(Err(reason), 0).unwrap());
        let clear = tag(Selection::unselected());
        case(
            &format!("absent_{}", reason as u32),
            &format!(
                "return host_select(clear: false, found: false, absence: {}, node: false, keys: false)=={want} and host_select(clear: true, found: false, absence: {}, node: false, keys: false)=={clear}",
                reason as u32, reason as u32
            ),
        );
    }
    for component in [false, true] {
        let stale = if component {
            StaleSelection::use_changed(&place, "old", "new")
        } else {
            StaleSelection::new(&identity, "new")
        };
        output(
            &format!("stale_{component}"),
            &format!(
                "host_stale(component: {component}, file: b\"a\", before: b\"old\", after: b\"new\""
            ),
            &stale.message(),
        );
    }
    for i in 0..4 {
        let node = Mounted {
            site: 12,
            use_id: None,
            keys: (i & 1 != 0).then_some(vec![]),
            node: (i & 2 != 0).then_some(1),
            test_id: Some("id".into()),
        };
        let presented = PresentedNode {
            node: 1,
            site: 12,
            keys: vec![],
            presented: 0,
            source_revision: s.clone(),
        };
        let selected = Selected {
            node: node.clone(),
            place: place.clone(),
            presented_revision: 0,
            source_revision: s.clone(),
        };
        if let Err(msg) = selected.presented_node() {
            let reason = if node.node.is_none() { 1 } else { 2 };
            output(
                &format!("no_id_{i}"),
                &format!("host_no_identity(reason: {reason}, reading: false"),
                &msg,
            );
        }
        case(
            &format!("mounted_{i}"),
            &format!(
                "let a={}\nlet k={}\nif host_matches(expected: 12, site: 12, number: 1, node: 1, has_node: a, has_keys: k, keys: b\"\", mounted: b\"\")!={}: return false\nif host_target(tag: 1, number: 1, node: 1, has_node: a, has_id: true, id: b\"\", mounted: b\"id\")!={}: return false\nreturn (host_presented(has_node: a, has_keys: k)==0)=={}",
                node.node.is_some(),
                node.keys.is_some(),
                presented.matches(&node),
                Target::Node(1).matches(&node),
                selected.presented_node().is_ok()
            ),
        );
    }
    files();
}

fn files() {
    let dir = std::env::temp_dir().join(format!("oracle-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let app = dir.join("app");
    stage::advance(&app, "first").unwrap();
    assert!(stage::read(&app).is_err());
    stage::write(&app, "pré\n\"").unwrap();
    let latest = stage::read(&app).unwrap();
    let path = dir.join("app.open-stage.json");
    let raw = std::fs::read_to_string(&path).unwrap();
    assert_eq!(raw, serde_json::to_string(&latest).unwrap());
    let stable = stage::Stage {
        name: latest.name,
        started_at_ms: 42,
    };
    output(
        "stage",
        &format!("host_stage_json(name: {}, started: 42", b(&stable.name)),
        &serde_json::to_string(&stable).unwrap(),
    );
    output(
        "stage_path",
        "host_stage_path(name: b\"app\", temp: false",
        path.file_name().unwrap().to_str().unwrap(),
    );
    stage::advance(&app, "published").unwrap();
    assert_eq!(stage::read(&app).unwrap().name, "published");
    let own = path.with_extension("next");
    std::fs::create_dir(&own).unwrap();
    assert!(stage::write(&app, "refused").is_err());
    assert_eq!(stage::read(&app).unwrap().name, "published");
    std::fs::remove_dir(&own).unwrap();
    output(
        "temp_path",
        "host_stage_path(name: b\"app\", temp: true",
        own.file_name().unwrap().to_str().unwrap(),
    );
    stage::remove(&app);
    assert!(!path.exists());
    case(
        "stage_advance",
        "return host_stage(op: 3, previous: 0, ok: true)==1 and host_stage(op: 3, previous: 1, ok: false)==0 and host_stage(op: 0, previous: 3, ok: false)==7 and host_stage(op: 0, previous: 3, ok: true)==4",
    );
    let holder = lease::Holder::current("abc", &app).unwrap();
    let reg = lease::Registry::at(dir.clone());
    let mut first = reg.claim("resource", holder.clone(), Some(0)).unwrap();
    let listed = reg.list().unwrap().pop().unwrap();
    assert_eq!(listed.taken_at_ms, listed.expires_at_ms.unwrap());
    let key = std::fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .find(|p| p.extension().is_some_and(|e| e == "json"))
        .unwrap();
    let stored = std::fs::read(&key).unwrap();
    let parsed = serde_json::from_slice::<serde_json::Value>(&stored).unwrap();
    let token = parsed["token"].as_str().unwrap();
    let mut compact = serde_json::to_string(&listed).unwrap();
    compact.pop();
    compact.push_str(&format!(
        ",\"token\":{}}}",
        serde_json::to_string(token).unwrap()
    ));
    assert_eq!(compact.as_bytes(), stored);
    let k = u64::from_str_radix(key.file_stem().unwrap().to_str().unwrap(), 16).unwrap();
    let mut second = reg.claim("resource", holder.clone(), None).unwrap();
    let blocked = reg.claim("resource", holder.clone(), None).is_err();
    first.release().unwrap();
    let still = reg.list().unwrap().len();
    second.release().unwrap();
    second.release().unwrap();
    assert!(reg.list().unwrap().is_empty());
    let next = key.with_extension("next");
    std::fs::create_dir(&next).unwrap();
    assert!(reg.claim("resource", holder.clone(), None).is_err());
    assert!(!key.exists());
    std::fs::remove_dir(&next).unwrap();
    let mut active = reg.claim("resource", holder.clone(), None).unwrap();
    let saved = std::fs::read(&key).unwrap();
    std::fs::write(&key, b"{").unwrap();
    assert!(active.release().unwrap_err().contains("repair this lease"));
    assert!(!active.is_released());
    std::fs::write(&key, saved).unwrap();
    active.release().unwrap();
    let claims = ["z", "a", "é"].map(|name| reg.claim(name, holder.clone(), None).unwrap());
    let entries = reg.list().unwrap();
    let resources: Vec<_> = entries.iter().map(|l| l.resource.as_str()).collect();
    assert_eq!(resources, ["a", "z", "é"]);
    drop(claims);
    assert!(reg.list().unwrap().is_empty());
    case(
        "leases",
        &format!(
            "if host_lease_key(b\"resource\")!={k}: return false\nif (host_claim(exists: true, old: b\"resource\", resource: b\"resource\", alive: true, timed: true, expires: 10, now: 10)==1)!={}: return false\nif (host_claim(exists: true, old: b\"resource\", resource: b\"resource\", alive: true, timed: false, expires: 0, now: 10)==3)!={blocked}: return false\nreturn host_release(released: false, exists: true, token: b\"a\", stored: b\"b\", attempted: false, removed: false)==0 and host_release(released: false, exists: true, token: b\"b\", stored: b\"b\", attempted: false, removed: false)=={still}",
            second.reclaimed
        ),
    );
    let lease = lease::Lease {
        resource: "r".into(),
        holder: lease::Holder {
            session: "s".into(),
            app: "x".into(),
            pid: 12,
            process: "p".into(),
        },
        taken_at_ms: 0,
        expires_at_ms: None,
        alive: true,
    };
    output(
        "contention",
        "host_contention(resource: b\"r\", session: b\"s\", app: b\"x\", pid: 12, timed: false, expires: 0, now: 0",
        &lease.contention(),
    );
    #[derive(serde::Serialize)]
    struct Row<'a> {
        #[serde(flatten)]
        lease: &'a lease::Lease,
        token: &'a str,
    }
    #[derive(serde::Deserialize)]
    struct Stored {
        #[serde(flatten)]
        lease: lease::Lease,
        token: String,
    }
    for (i, text) in [
        r#"{"other":[true],"resource":"r","holder":["s","a",4294967295,"p"],"taken_at_ms":1,"alive":true,"token":"t"}"#,
        r#"{"resource":"r","holder":["s","a",4294967296,"p"],"taken_at_ms":1,"alive":true,"token":"t"}"#,
        r#"{"resource":"r","holder":["s","a",1,"p"],"taken_at_ms":"x","alive":true,"token":"t"}"#,
        r#"{"resource":1,"holder":["s","a",1,"p"],"taken_at_ms":1,"alive":true,"token":"t"}"#,
        r#"{"resource":"r","holder":["s","a",1,"p""#,
        r#"{"resource":"r","holder":["s","a",1,"p"],"taken_at_ms":1,"alive":true,"token":"t","nested":{"extra":[]}}"#,
    ].iter().enumerate() {
        let check = match serde_json::from_str::<Stored>(text) {
            Ok(v) => {
                let h = &v.lease.holder;
                let bytes = format!("{}{}{}{}{}", v.lease.resource, h.session, h.app, h.process, v.token);
                format!("n=={} and fields[5]=={} and fields[6]=={} and text.as_slice().eq_at(0,{})",
                        bytes.len(), h.pid, v.lease.taken_at_ms, b(bytes))
            }
            Err(_) => "n==-2".to_owned(),
        };
        case(&format!("lease_tuple_{i}"), &format!(
            "var text: FixedArray[u8, 256]=fixed_new()\nvar fields: FixedArray[u64, 10]=fixed_new()\nlet n=host_load(s: {}, edit text: text.as_mut_slice(), edit slots: fields.as_mut_slice())\nreturn {check}", b(text)));
    }
    let mut item = lease.clone();
    let token = "é\n\\\"";
    for i in 0..3 {
        if i == 1 {
            item.expires_at_ms = Some(u64::MAX)
        }
        if i == 2 {
            item.alive = false
        }
        let raw = serde_json::to_vec(&Row {
            lease: &item,
            token,
        })
        .unwrap();
        case(
            &format!("lease_load_{i}"),
            &format!(
                "var text: FixedArray[u8, 256]=fixed_new()\nvar fields: FixedArray[u64, 10]=fixed_new()\nlet n=host_load(s: {}, edit text: text.as_mut_slice(), edit slots: fields.as_mut_slice())\nreturn n>0 and fields[5]==12 and fields[6]==0 and fields[7]=={} and fields[8]=={} and fields[9]=={} and as_u32(fields[1])=={} and text.as_slice().eq_at(as_u32(fields[1]>>32),{})",
                b(&raw),
                item.expires_at_ms.unwrap_or(0),
                item.alive as u8,
                item.expires_at_ms.is_some() as u8,
                token.len(),
                b(token)
            ),
        );
        output(
            &format!("lease_wire_{i}"),
            &format!(
                "host_store(resource: b\"r\", session: b\"s\", app: b\"x\", pid: 12, process: b\"p\", taken: 0, timed: {}, expires: {}, alive: {}, token: {}",
                item.expires_at_ms.is_some(),
                item.expires_at_ms.unwrap_or_default(),
                item.alive,
                b(token)
            ),
            &serde_json::to_string(&Row {
                lease: &item,
                token,
            })
            .unwrap(),
        );
    }
    enabled(&dir);
    std::fs::remove_dir_all(dir).unwrap();
    assert!(edit_timing::start().is_none());
    case(
        "disabled",
        "return host_timing(enabled: false, previous: 0, ok: true)==0 and host_timing(enabled: true, previous: 5, ok: false)==7",
    );
    for (i, (elapsed, epoch)) in [
        (1.8e305_f64, 2.0),
        (0.5, -1.8e305),
        (f64::NAN, f64::INFINITY),
        (f64::MAX / 1024., -0.0),
        (f64::NEG_INFINITY, f64::MAX),
    ]
    .into_iter()
    .enumerate()
    {
        let row =
            serde_json::json!({"stage":"compile","ms":elapsed*1000.,"work":null,"end":epoch*1000.});
        output(
            &format!("clock_{i}"),
            &format!(
                "host_timing_json(stage: b\"compile\", work: b\"null\", elapsed: f64_from_bits({}), epoch: f64_from_bits({})",
                elapsed.to_bits(),
                epoch.to_bits()
            ),
            &format!("{row}\n"),
        );
    }
    for (i, f) in [
        f64::MAX,
        f64::MIN,
        f64::MIN_POSITIVE,
        f64::from_bits(1),
        -0.0,
    ]
    .into_iter()
    .enumerate()
    {
        let work = serde_json::json!(f);
        let mut binary = vec![];
        value::pack(&mut binary, &work);
        output(
            &format!("extreme_work_{i}"),
            &format!("host_work(src: {}", b(binary)),
            &work.to_string(),
        );
    }
    let row = serde_json::json!({"stage":"compile","ms":0.5*1000.,"work":{"n":1},"end":2.0*1000.0});
    output(
        "timing_json",
        &format!(
            "host_timing_json(stage: b\"compile\", work: {}, elapsed: 0.5, epoch: 2.0",
            b("{\"n\":1}")
        ),
        &format!("{row}\n"),
    );
}

mod wire {
    include!(concat!(env!("EXACT_ORACLE"), "/adapter/record.rs"));
}
pub fn builds(mut record: BuildRecord) {
    let dir = std::env::temp_dir().join(format!("stage-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let app = dir.join("app");
    for (i, text) in [
        r#"{"name":"a\n\uD83E\uDDF0","started_at_ms":18446744073709551615}"#,
        r#"{"ignored":{"tags":[1,","]},"started_at_ms": 42 , "name" : "é"}"#,
        r#"{"name":"ok","started_at_ms":0}"#,
        r#"{"name":"x","name":"y","started_at_ms":1}"#,
        r#"{"started_at_ms":1.5,"name":"x"}"#,
        r#"{"name":"x"}"#,
        "[]",
        "bad",
        r#"["tuple",123]"#,
        r#"["t"]"#,
        r#"{"name":"x","started_at_ms":1,"started_at_ms":2}"#,
        r#"{"started_at_ms":42}"#,
        "",
        "{}",
        r#"{"name":"x","started_at_ms":-1}"#,
        r#"{"name":1,"started_at_ms":2}"#,
        r#"{"name":"x","started_at_ms":null}"#,
        r#"["",0]"#,
        "{",
        "{\n \"name\": \"x\"\n}",
        r#"{"name":"x","started_at_ms":"1"}"#,
        r#"{"name":"x","started_at_ms":"a\n\"é\u0007\u002A"}"#,
        r#"{"name":"x","started_at_ms":[]}"#,
        r#"{"name":"x","started_at_ms":{}}"#,
        r#"{"name":"x","started_at_ms":18446744073709551616}"#,
        r#"{"name":"x","started_at_ms":1e2}"#,
        r#"{"name":"x","started_at_ms":-0}"#,
        r#"{"name":"x","started_at_ms":bad}"#,
        r#"{"name":"x","started_at_ms":true}"#,
        r#"["x",2,true]"#,
        r#"["x",2x]"#,
        r#"{"name":"\ud800","started_at_ms":1}"#,
        r#"{"name":"x","unused":"\ud800","started_at_ms":1}"#,
        r#"{"name":"x","started_at_ms":3,}"#,
        r#"{"name":"x","bad":1e400,"started_at_ms":1}"#,
        r#"["x" 1]"#,
        "{\"name\":\"a\u{1f}\",\"started_at_ms\":0}",
        r#"{"unused":[1 2]}"#,
        r#"{"unused":[1"#,
        r#"{"unused":{"a":true"#,
        r#"{"name":"x","started_at_ms":0,"unused":[{}]}"#,
    ]
    .iter()
    .enumerate()
    {
        let mut body = format!(
            "var dst: FixedArray[u8, 256]=fixed_new()\nvar clock: FixedArray[u64, 1]=fixed_new()\nlet n=host_stage_read(s: {}, edit name: dst.as_mut_slice(), edit started: clock.as_mut_slice())\n",
            b(text)
        );
        std::fs::write(dir.join("app.open-stage.json"), text).unwrap();
        let actual = stage::read(&app).map(|s| (s.name, s.started_at_ms));
        let expected = serde_json::from_str::<stage::Stage>(text);
        assert_eq!(
            actual,
            expected
                .as_ref()
                .map(|s| (s.name.clone(), s.started_at_ms))
                .map_err(ToString::to_string)
        );
        match expected {
            Ok(v) => {
                body += &format!(
                    "let s=dst.as_slice()\nreturn n=={} and clock[0]=={} and base_compare(a: s.take({}), b: {})==0",
                    v.name.len(),
                    v.started_at_ms,
                    v.name.len(),
                    b(v.name)
                )
            }
            Err(e) => {
                body += "return n==-2";
                output(
                    &format!("stage_error_{i}"),
                    &format!("host_stage_issue(s: {}", b(text)),
                    &e.to_string(),
                );
            }
        }
        case(&format!("stage_read_{i}"), &body);
    }
    std::fs::remove_dir_all(dir).unwrap();
    let changed = BuildInput::changed("app.contract", "a\nb", "a\nc").unwrap();
    let original = record.clone();
    for i in 0..6 {
        match i {
            1 => {
                record.previous_key = Some("prev".into());
                record.publication = Some(BuildPublication {
                    selection: [("a".into(), "A".into())].into(),
                    cache_key: "abc".into(),
                    executable_bytes: 9,
                    bundle_bytes: 123,
                    open_reused: Some(true),
                    reinstalled: true,
                    plan_replaced_in_place: Some(changed.clone()),
                    live_plan_revision: Some(55),
                });
                record.steps[0].inputs.push(changed.clone());
            }
            2 => {
                record.steps[0].reason = None;
                record.steps[0].inputs.clear();
                record.publication = None;
            }
            3 => {
                record.steps[0].status = BuildStatus::Reused;
                record.steps[0].inputs.push(BuildInput {
                    file: "z".into(),
                    range: None,
                })
            }
            4 => record.steps.clear(),
            5 => {
                record = original.clone();
                let step = record.steps[0].clone();
                for t in [None, Some(0), Some(u64::MAX)] {
                    record.steps.push(BuildStep {
                        elapsed_ms: t,
                        name: "x\n\"".into(),
                        ..step.clone()
                    });
                }
            }
            _ => (),
        }
        for clear in [false, true] {
            let want = if clear {
                record.without_timings()
            } else {
                record.clone()
            };
            let mut body = String::from(
                "var tags: FixedArray[u8, 16]=fixed_new()\nvar times: FixedArray[u64, 16]=fixed_new()\n",
            );
            for (j, step) in record.steps.iter().enumerate() {
                body += &format!(
                    "tags[{j}]={}\ntimes[{j}]={}\n",
                    step.elapsed_ms.is_some() as u8,
                    step.elapsed_ms.unwrap_or(0)
                );
            }
            body += &format!(
                "if not host_build_times(ios: false, clear: {clear}, edit present: tags.as_mut_slice(), edit values: times.as_mut_slice()): return false\n"
            );
            for (j, step) in want.steps.iter().enumerate() {
                body += &format!(
                    "if tags[{j}]!={} or times[{j}]!={}: return false\n",
                    step.elapsed_ms.is_some() as u8,
                    step.elapsed_ms.unwrap_or(0)
                );
            }
            case(&format!("times_{i}_{clear}"), &(body + "return true"));
            let json = serde_json::to_string(&want).unwrap();
            case(
                &format!("build_wire_{i}_{clear}"),
                &format!(
                    "var dst: FixedArray[u8, 2048]=fixed_new()\nlet n=host_build_json(src: {}, clear: {clear}, edit dst: dst.as_mut_slice())\nreturn n=={} and host_equal(a: dst.as_slice().take({}), b: {})",
                    b(wire::pack(&record)),
                    json.len(),
                    json.len(),
                    b(&json)
                ),
            );
            output(
                &format!("build_{i}_{clear}"),
                &format!(
                    "host_build_text(src: {}, single: false, clear: {clear}",
                    b(wire::pack(&record))
                ),
                &want.to_string(),
            );
        }
    }
}

mod value {
    include!(concat!(env!("EXACT_ORACLE"), "/adapter/value.rs"));
}
fn nested() -> serde_json::Value {
    serde_json::json!({"array":[null,false,true,{"é":"\n\""},[],{}],
        "signed":i64::MIN,"unsigned":u64::MAX,"ratio":-0.125})
}
pub fn child() {
    for stage in ["prep", "finish\né"] {
        let start = edit_timing::start();
        assert!(start.is_some());
        edit_timing::finish(start, stage, nested());
    }
}
fn enabled(dir: &std::path::Path) {
    for (enabled, want) in [
        (false, "edit timing path"),
        (true, "open edit timing output"),
    ] {
        let mut cmd = std::process::Command::new(std::env::current_exe().unwrap());
        cmd.arg("fail-time").env_remove("EXACT_WEB_EDIT_TIMING");
        if enabled {
            cmd.env("EXACT_WEB_EDIT_TIMING", dir);
        }
        let output = cmd.output().unwrap();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains(want));
    }
    let file = dir.join("times");
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .arg("timing")
        .env("EXACT_WEB_EDIT_TIMING", &file)
        .status()
        .unwrap();
    assert!(status.success());
    let data = std::fs::read_to_string(file).unwrap();
    assert!(data.ends_with('\n'));
    let rows: Vec<serde_json::Value> = data
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["stage"], "prep");
    assert_eq!(rows[1]["stage"], "finish\né");
    for (i, row) in rows.iter().enumerate() {
        assert!(row["ms"].as_f64().unwrap() >= 0.);
        assert!(row["end"].as_f64().unwrap() > 0.);
        assert_eq!(row["work"], nested());
        let mut binary = vec![];
        value::pack(&mut binary, &row["work"]);
        output(
            &format!("work_{i}"),
            &format!("host_work(src: {}", b(binary)),
            &row["work"].to_string(),
        );
        let stage = row["stage"].as_str().unwrap();
        let expected =
            serde_json::json!({"end":2000.0,"ms":500.0,"stage":stage,"work":row["work"]});
        output(
            &format!("enabled_{i}"),
            &format!(
                "host_timing_json(stage: {}, work: {}, elapsed: 0.5, epoch: 2.0",
                b(stage),
                b(row["work"].to_string())
            ),
            &format!("{expected}\n"),
        );
    }
}

struct Stub(About);
impl Host for Stub {
    fn about(&self) -> &About {
        &self.0
    }
    fn send(&mut self, _: Record) -> Answer {
        unreachable!()
    }
}
fn carrier(name: &'static str) -> Launch {
    std::sync::Arc::new(move |_, _| {
        Ok(Box::new(Stub(About {
            host: name.into(),
            design: String::new(),
            platform: None,
            refuses: vec![],
        })))
    })
}
pub fn launches() {
    let dir = std::env::temp_dir().join(format!("launch-oracle-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let old = Hosts::default().carrier("é", carrier("wrong"));
    let bank = old
        .clone()
        .carrier("abc", carrier("abc"))
        .carrier("é", carrier("é"));
    let mismatch = old.launch("é", &dir, &dir).err().unwrap();
    let unknown = bank.launch("abc#1", &dir, &dir).err().unwrap();
    let reported = bank.launch("é", &dir, &dir).unwrap().about().host.clone();
    for (i, (key, actual, msg)) in [
        ("é", Some("wrong"), mismatch),
        ("abc#1", None, unknown),
        ("é", Some(&reported), String::new()),
    ]
    .into_iter()
    .enumerate()
    {
        output(
            &format!("launch_{i}"),
            &format!(
                "host_launch_error(key: {}, reported: {}, exists: {}",
                b(key),
                b(actual.unwrap_or("")),
                actual.is_some()
            ),
            &msg,
        );
    }
    for (i, key) in ["é", "abc", "abc#1", ""].into_iter().enumerate() {
        case(
            &format!("carries_{i}"),
            &format!(
                "var table: FixedArray[u32, 8]=fixed_new()\nvar names: FixedArray[u8, 5]=fixed_new()\nif host_register(edit table: table.as_mut_slice(), edit names: names.as_mut_slice(), key: {}, tag: 0)!=0: return false\nif host_register(edit table: table.as_mut_slice(), edit names: names.as_mut_slice(), key: b\"abc\", tag: 0)!=1: return false\nif host_register(edit table: table.as_mut_slice(), edit names: names.as_mut_slice(), key: {}, tag: 0)!=0: return false\nreturn host_carries(table: table.as_slice(), names: names.as_slice(), key: {}, in_place: false)=={} and host_carries(table: table.as_slice(), names: names.as_slice(), key: {}, in_place: true)=={}",
                b("é"),
                b("é"),
                b(key),
                bank.carries(key),
                b(key),
                bank.carries_in_place_style(key)
            ),
        );
    }
    std::fs::write(dir.join("app.contract"), "src").unwrap();
    for (i, (manifest, beside)) in [
        ("{}", false),
        ("invalid", true),
        (r#"{"forma":"d"}"#, true),
        (r#"{"forma":"d","forma":null}"#, false),
        (r#"{"nested":[{"forma":"a"}],"f\u006frma":"\u00e9"}"#, true),
        (r#"{"forma":"f","forma":"second"}"#, false),
        (r#"{"forma":["d"]}"#, true),
    ]
    .into_iter()
    .enumerate()
    {
        let base = dir.join("app.forma");
        if !beside && base.exists() {
            std::fs::remove_file(&base).unwrap();
        }
        let candidates = ["app.forma", "d", "é", "second", "f", "a", ""];
        for name in &candidates[usize::from(!beside)..6] {
            std::fs::write(dir.join(name), name).unwrap();
        }
        std::fs::write(dir.join("app.json"), manifest).unwrap();
        let actual = revision(&dir).unwrap();
        let selected = candidates
            .into_iter()
            .find(|v| revision_of(v.as_bytes(), b"src") == actual)
            .unwrap();
        let call = format!("host_design(s: {}, beside: {beside}", b(manifest));
        if selected.is_empty() {
            case(
                &format!("manifest_{i}"),
                &format!(
                    "var buf: FixedArray[u8, 128]=fixed_new()\nreturn {call}, edit dst: buf.as_mut_slice()) == -2"
                ),
            )
        } else {
            output(&format!("manifest_{i}"), &call, selected)
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}

pub fn displays() {
    for (i, (keys, use_id)) in [(vec![], None), (vec!["a, b", "", "é"], Some(42))]
        .into_iter()
        .enumerate()
    {
        let mount = Mount {
            keys: keys.into_iter().map(String::from).collect(),
            site: u64::MAX,
            use_id,
        };
        let mut bytes = vec![];
        for key in &mount.keys {
            bytes.extend((u32::try_from(key.len()).expect("K length exceeds u32")).to_le_bytes());
            bytes.extend(key.as_bytes());
        }
        output(
            &format!("mount_{i}"),
            &format!(
                "host_mount(site: {}, keys: {}, has_use: {}, id: {}",
                mount.site,
                b(bytes),
                use_id.is_some(),
                use_id.unwrap_or(0)
            ),
            &mount.to_string(),
        );
    }
    let about = About {
        host: "web#é".into(),
        design: String::new(),
        platform: None,
        refuses: vec![],
    };
    let verb = "read";
    let d = about.refusal(verb);
    let e = superseded_edit(
        Revisions {
            applied: 1,
            presented: 2,
        },
        verb,
    )
    .result
    .err()
    .unwrap();
    for (superseded, d) in [(false, &d), (true, e.as_ref())] {
        for (field, s) in [
            d.message.as_str(),
            d.fixes[0].title.as_str(),
            d.host_fact.as_ref().map_or("", |f| &f.fact),
            d.lost.as_deref().unwrap(),
        ]
        .into_iter()
        .enumerate()
        {
            output(
                &format!("refusal_{superseded}_{field}"),
                &format!(
                    "host_refusal(host: {}, verb: {}, superseded: {superseded}, field: {field}",
                    b(&about.host),
                    b(verb)
                ),
                s,
            );
        }
    }
}
