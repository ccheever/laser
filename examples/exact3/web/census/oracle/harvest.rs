use crate::census::Census;
use std::io::Write;

#[test]
fn harvest_web_census() {
    let mut vectors = std::fs::File::create(std::env::var_os("WEB_VECTORS").unwrap()).unwrap();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let feed = contract::compile_path(&root.join("apps/web-fixture/feed/app.contract")).unwrap();
    accounting(&mut vectors, &feed);
    admission_vectors(&mut vectors, &feed);
    refusal_vectors(&mut vectors);
    entries(&mut vectors);
    diagnostic_controls();
    generated_diagnostics();
    generated_quoted();
    generated_names();
    let mut counts: Vec<u32> = feed.nodes.iter().map(|n| n.handlers.len).collect();
    counts.extend([0, 1, 2, u32::MAX]);
    let mut seed = 0x43af2291u32;
    for _ in 0..12 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        counts.push(seed);
    }
    for count in counts {
        let answer = Census::one_handler(count).err().unwrap_or_default();
        writeln!(vectors, "one\t{count}\t{answer}").unwrap();
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|x| format!("{x:02x}")).collect()
}

fn event(bytes: &mut Vec<u8>, tag: u8, key: &str, class: &str) {
    bytes.push(tag);
    bytes.extend_from_slice(&u32::try_from(key.len()).unwrap().to_le_bytes());
    bytes.extend_from_slice(&u32::try_from(class.len()).unwrap().to_le_bytes());
    bytes.extend_from_slice(key.as_bytes());
    bytes.extend_from_slice(class.as_bytes());
}

fn settlement(
    file: &mut std::fs::File,
    plan: &crate::plan::Plan,
    wanted: &[&str],
    events: &[(&str, &'static str)],
    live: bool,
    mixed: bool,
) {
    let mut c = Census::default();
    let mut bytes = Vec::new();
    c.mixed = mixed;
    for &key in wanted {
        c.want(key.into());
        event(&mut bytes, 0, key, "");
    }
    for &(key, label) in events {
        c.record(key.into(), label);
        event(&mut bytes, 1, key, label);
    }
    let mut bindings = Vec::new();
    for n in plan.nodes.iter() {
        for id in n.bindings.iter() {
            let key = format!("binding {}", id.0);
            let depends = crate::active::depends(plan, plan.binding(id).expr);
            event(&mut bytes, if depends { 3 } else { 2 }, &key, "");
            bindings.push(key);
        }
    }
    let before = c.emitted.clone();
    let message = c
        .finish(plan, live)
        .err()
        .map(|d| d.message)
        .unwrap_or_default();
    let mut seen = std::collections::BTreeSet::new();
    let settled: Vec<u8> = bindings
        .iter()
        .map(|s| {
            u8::from(
                !before.contains_key(s)
                    && c.emitted.get(s).is_some_and(|v| v.contains("build"))
                    && seen.insert(s),
            )
        })
        .collect();
    writeln!(
        file,
        "finish\t{}\t{live}\t{mixed}\t{}\t{}",
        hex(&bytes),
        hex(&settled),
        hex(message.as_bytes())
    )
    .unwrap();
}

fn accounting(file: &mut std::fs::File, feed: &exact_plan::Plan) {
    let plan = crate::plan::Plan::new(feed);
    let mut handlers = Census::default();
    let mut bytes = Vec::new();
    for key in [
        "handler 0",
        "handler 0",
        "handler 1",
        "handlerX",
        "another",
        "handler 99",
    ] {
        let label = if key == "handler 99" {
            "build"
        } else {
            "script"
        };
        handlers.record(key.into(), label);
        event(&mut bytes, 1, key, label);
        let mask = u8::from(handlers.emitted.contains_key(key))
            + 2 * u8::from(handlers.document_handlers.contains_key(key));
        writeln!(file, "record\t{}\t{mask}", hex(key.as_bytes())).unwrap();
        for count in [1, 2] {
            let msg = handlers
                .handler_count(&plan, count)
                .err()
                .unwrap_or_default();
            writeln!(
                file,
                "handlers\t{}\t{count}\t{}\t{}",
                hex(&bytes),
                plan.handlers.len(),
                hex(msg.as_bytes())
            )
            .unwrap();
        }
    }
    let empty = exact_plan::Plan::default();
    let empty = crate::plan::Plan::new(&empty);
    for mixed in [false, true] {
        for labels in [
            vec![],
            vec!["build"],
            vec!["script", "script"],
            vec!["markup", "script"],
            vec!["script", "markup", "script"],
            vec!["markup", "script", "build", "script"],
            vec!["build", "other"],
            vec!["markup", "script", "third"],
            vec!["", ""],
        ] {
            let events: Vec<_> = labels.into_iter().map(|label| ("α", label)).collect();
            settlement(file, &empty, &["α", "α"], &events, true, mixed);
        }
        for live in [false, true] {
            settlement(
                file,
                &plan,
                &[
                    "binding 0",
                    "binding 16",
                    "binding 3",
                    "handler 0",
                    "resource 0",
                ],
                &[("binding 0", "script")],
                live,
                mixed,
            );
        }
    }
    settlement(
        file,
        &empty,
        &[
            "resource 0",
            "binding 16",
            "property 2:href",
            "handler 0",
            "binding 2",
            "binding 16",
            "",
        ],
        &[("other", "build"), ("other", "script")],
        false,
        false,
    );
    settlement(file, &empty, &[], &[], false, false);
}

fn admission_vectors(file: &mut std::fs::File, feed: &exact_plan::Plan) {
    use crate::admission;
    let plan = crate::plan::Plan::new(feed);
    let mut edges = Vec::new();
    let parent = |v: Option<exact_plan::NodesId>| v.map_or(0, |x| 1 + x.0);
    let arm = |v: Option<exact_plan::ArmsId>| v.map_or(0, |x| 1 + x.0 + plan.nodes.len() as u32);
    for node in plan.nodes.iter() {
        edges.extend_from_slice(&parent(node.parent).to_le_bytes());
        edges.extend_from_slice(&arm(node.arm).to_le_bytes());
        edges.push(0);
    }
    for row in plan.arms.iter() {
        let r = &plan.regions[row.region.0 as usize];
        edges.extend_from_slice(&parent(r.parent).to_le_bytes());
        edges.extend_from_slice(&arm(r.arm).to_le_bytes());
        edges.push(u8::from(r.kind == exact_plan::RegionKind::Each));
    }
    for n in plan.nodes.iter() {
        writeln!(
            file,
            "region\t{}\t{}\t{}\t{}",
            hex(&edges),
            parent(n.parent),
            arm(n.arm),
            u8::from(admission::repeated(&plan, n.parent, n.arm))
        )
        .unwrap();
    }
    let temp = tempfile::tempdir().unwrap();
    let entry = temp.path().join("app.contract");
    let text = "é\nnext\n";
    std::fs::write(&entry, text).unwrap();
    for (id, msg) in [
        ("target-account-unsupported", "unsupported".to_owned()),
        (
            "target-account-unsupported",
            format!("bad. {}", contract::WEB_FIX),
        ),
        (
            "target-account-unsupported",
            format!(". {}", contract::WEB_PATHS),
        ),
        (
            "target-account-unsupported",
            format!("a. {}.", contract::WEB_PATHS),
        ),
        ("app-auth-required", "missing for name for α".into()),
        ("app-auth-required", "abc".into()),
        ("app-auth-required", " for ".into()),
    ] {
        let err = contract::CompileError {
            pass: "target",
            id: id.into(),
            message: msg.clone(),
            span: Default::default(),
            file: None,
            related: Default::default(),
        };
        let d = admission::compile_refusal(err, &entry, temp.path());
        let fix = if d.fixes[0].title == contract::WEB_FIX {
            1
        } else {
            assert_eq!(d.fixes[0].title, contract::WEB_PATHS);
            2
        };
        writeln!(
            file,
            "compile\t{id}\t{}\t{}\t{}\t{fix}\t{}",
            hex(msg.as_bytes()),
            hex(contract::WEB_FIX.as_bytes()),
            hex(contract::WEB_PATHS.as_bytes()),
            hex(d.message.as_bytes())
        )
        .unwrap();
    }
    for name in ["", "auth", "`service`", "Ω"] {
        let answer = admission::account_refusal(name, None);
        writeln!(
            file,
            "account\t{}\t{}",
            hex(name.as_bytes()),
            hex(answer.message.as_bytes())
        )
        .unwrap();
    }
    let mut words = vec![
        "",
        "a",
        "z",
        "0",
        "a0",
        "a9",
        "a:",
        "a/",
        "0a",
        "a-0",
        "a-a",
        "a--b",
        "a-",
        "A",
        "α",
        "x",
        "hidden",
        "head",
        "head-title",
        "head-status",
        "head-description",
        "head-extra",
        "control-blank",
        "window-item",
        "accept",
        "wrap-flow",
        "exact",
        "exact-foo",
        "exactly",
        "bitmap",
        "bitmap-a",
        "bitmapz",
        "symbol",
        "symbol-fill",
        "symbolic",
        "x-scrub",
        "world-pressed",
        "route-frame",
        "tone",
        "something-long",
    ];
    words.extend(contract_lower::part_colors::COLORS.iter().map(|x| x.1));
    words.extend(contract_lower::dataset::PAINT_PARTS.iter().map(|x| x.1));
    // Read only the input vocabulary. The original projector determines
    // the answer, including paint exceptions and namespace prefixes.
    for (source, marker) in [
        (include_str!("../../contract/lower/src/dataset.rs"), "const HOST_WORDS:"),
        (include_str!("props.rs"), "const DATA_MARKERS:"),
    ] {
        let table = source.split_once(marker).unwrap().1.split_once("];").unwrap().0;
        for word in table.split('"').skip(1).step_by(2) {
            if !words.contains(&word) { words.push(word); }
        }
    }
    for word in words {
        let manifest = serde_json::json!({"data":[1,null,"tone",word,"a"]});
        let msg = admission::authored_data(&manifest)
            .err()
            .map(|d| d.message)
            .unwrap_or_default();
        writeln!(
            file,
            "data\t{}\t{}",
            hex(word.as_bytes()),
            hex(msg.as_bytes())
        )
        .unwrap();
    }
    for sites in [vec![], vec![0], vec![1], vec![0, 0, 1]] {
        for keep in [true, false] {
            let mut c = Census::default();
            c.keep_omitted_style_reader = keep;
            for &s in &sites {
                c.sites.push(if s == 0 {
                    serde_json::json!({})
                } else {
                    serde_json::json!({"origins":{"omitted":null}})
                });
            }
            writeln!(
                file,
                "omitted\t{keep}\t{}\t{}",
                hex(&sites),
                c.uses_omitted_style_reader()
            )
            .unwrap();
        }
    }
}

fn refusal_vectors(file: &mut std::fs::File) {
    let mut c = Census::default();
    let rows = [
        ("node:9", "q"),
        ("node:10", "z"),
        ("node:10", "a"),
        ("node:10", "a"),
        ("α", "α"),
        ("", ""),
        ("node:9", "q"),
    ];
    let mut bytes = Vec::new();
    for (site, message) in rows {
        c.refuse(site, message);
        let mut row = Vec::new();
        event(&mut row, 0, site, message);
        row.splice(9..9, [0; 8]);
        bytes.extend_from_slice(&row);
    }
    let order: Vec<String> = c
        .refusals
        .keys()
        .map(|(s, m, _)| {
            rows.iter()
                .position(|(site, message)| s == site && m == message)
                .unwrap()
                .to_string()
        })
        .collect();
    writeln!(file, "refuse\t{}\t{}", hex(&bytes), order.join(",")).unwrap();
}

// Compare generated words against the actual private projector and check
// that the K classifier also validates hostile bytes before publication.
// Count only completed comparisons, separately for each operation.
#[derive(Default)]
struct Comparisons {
    data:u32, record:u32, site:u32, line:u32, source_index:u32, compile_refusal:u32,
    warning:u32, delta:u32, entries:u32, events:u32, issue:u32, change:u32, apply:u32,
    unmapped:u32, active_message:u32, hatch_message:u32, compiler:u32, account_location:u32, quoted:u32, heads:u32,
}

macro_rules! checked_eq {
    ($counts:ident.$entry:ident, $($args:tt)*) => {{
        assert_eq!($($args)*);
        $counts.$entry += 1;
    }};
}

macro_rules! report_checks {
    ($counts:ident, $($entry:ident),+) => {
        $(println!("census_generated {} {}",stringify!($entry),$counts.$entry);)+
    };
}

fn generated_names() {
    use crate::census_native as native;
    let mut state = 0x2dc3f4a1u32;
    let prefixes = [
        "", "exact", "head", "route", "symbol", "bitmap", "x", "a", "world", "control",
    ];
    let suffixes = [
        "",
        "-",
        "-title",
        "-status",
        "-window",
        "-shortcut",
        "-a",
        "-background",
        "-0",
        "-session",
    ];
    let mut dst = [0u8; 256];
    let chars = b"abcdefghijklmnopqrstuvwxyz-0123456789A_\n\0";
    let mut checks=Comparisons::default();
    for i in 0..1_000_000u32 {
        let mut word = String::from(prefixes[i as usize % 10]);
        if i % 3 != 0 {
            for _ in 0..(state % 17) {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                word.push(chars[(state >> 16) as usize % chars.len()] as char);
            }
        }
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        word.push_str(suffixes[(state >> 20) as usize % 10]);
        let answer = crate::projection::props::data_name(&word)
            .err()
            .unwrap_or_default();
        let n = native::web_census_data(word.as_bytes(), &mut dst).unwrap();
        assert_eq!(n, answer.len() as i64, "{i}: {word:?}");
        checked_eq!(checks.data,&dst[..n as usize], answer.as_bytes(), "{i}: {word:?}");
        let mut c = Census::default();
        if i % 7 == 0 {
            word.insert_str(0, "handler ");
        }
        c.record(word.clone(), "script");
        let mask = u32::from(c.emitted.contains_key(&word))
            + 2 * u32::from(c.document_handlers.contains_key(&word));
        checked_eq!(checks.record,
            native::web_census_record(word.as_bytes()).unwrap(),
            mask,
            "{i}: {word:?}"
        );
        generated_input(i,state,&word,&mut checks);
        generated_live(i,&word,mask,&mut c,&mut checks);
        if i % 256 == 0 {
            let mut bytes = word.into_bytes();
            bytes.push(255);
            assert_eq!(native::web_census_record(&bytes).unwrap(), 0);
            assert_eq!(native::web_census_data(&bytes, &mut dst).unwrap(), -2);
        }
    }
    report_checks!(checks,data,record,site,line,source_index,compile_refusal,warning,delta,entries,events,heads);
}

// A child test module can observe even the private expected set.
// The maps decide retention and order. Indices point into the original log.
fn entries(file: &mut std::fs::File) {
    let trace = [
        (0, "z", ""),
        (0, "a", ""),
        (0, "z", ""),
        (0, "α", ""),
        (1, "handler 2", "script"),
        (1, "handler 2", "script"),
        (1, "handler 2", "markup"),
        (1, "handler 10", "script"),
        (1, "handler 2", "build"),
        (1, "handler 2", "third"),
        (1, "handler 2", ""),
        (1, "aa", "paint"),
        (1, "a", "paint"),
        (1, "", "fallback"),
        (4, "", ""),
        (1, "handler 10", "script"),
        (5, "handler 1", "build"),
        (6, "handler 3", "script"),
        (6, "handler 3", "markup"),
        (6, "handler 3", "markup"),
        (1, "handler 2", "build"),
        (1, "handler 3", "script"),
        (1, "handler 2", "script"),
    ];
    let mut bytes = Vec::new();
    let mut c = Census::default();
    let mut doc = 0;
    for (i, &(tag, key, class)) in trace.iter().enumerate() {
        event(&mut bytes, tag, key, class);
        match tag {
            0 => c.want(key.into()),
            1 => c.record(key.into(), class),
            4 => {
                c.document_handlers.clear();
                doc = i + 1;
            }
            5 => {
                c.emitted.entry(key.into()).or_default().insert(class);
            }
            6 => {
                c.document_handlers
                    .entry(key.into())
                    .or_default()
                    .insert(class);
            }
            _ => unreachable!(),
        }
        for dest in 0..3 {
            let from = if dest == 2 { doc } else { 0 };
            let find = |a: &str, b: &str| {
                let offset = trace[from..=i]
                    .iter()
                    .position(|&(event, k, s)| {
                        let visible = match dest {
                            0 => event == 0,
                            1 => event == 1 || event == 5,
                            _ => event == 1 || event == 6,
                        };
                        visible && a == k && b == s
                    })
                    .unwrap();
                (from + offset).to_string()
            };
            let mut ids = Vec::new();
            if dest == 0 {
                ids.extend(c.expected.iter().map(|k| find(k, "")));
            } else {
                let map = if dest == 1 {
                    &c.emitted
                } else {
                    &c.document_handlers
                };
                for (key, classes) in map {
                    ids.extend(classes.iter().map(|class| find(key, class)));
                }
            }
            writeln!(file, "entries\t{}\t{dest}\t{}", hex(&bytes), ids.join(",")).unwrap();
        }
    }
}

fn generated_input(i:u32, state:u32, word:&str, checks:&mut Comparisons) {
    use crate::census_native as k;
    let kind = ["node","binding","handler","mutation","slot","other"][i as usize%6];
    let text = match (state >> 12)%9 {
        0 => format!("{kind}:+{state}:suffix"),
        1 => format!("{kind}:18446744073709551616"),
        2 => format!("{kind}:18446744073709551615"),
        3 => format!("{kind}:000{state}"),
        4 => format!("{kind}:{word}"),
        5 => format!("{kind}:-{state}"),
        6 => format!("{kind}:"),
        7 => format!("{kind}:{state}:{word}"),
        _ => word.into(),
    };
    let mut index = [0u64];
    let code = k::web_census_site(text.as_bytes(),&mut index).unwrap();
    let mut parts = text.split(':');
    let tag = match parts.next().unwrap() {
        "node"=>1,"binding"=>2,"handler"=>3,"mutation"=>4,"slot"=>5,_=>0
    };
    let want = parts.next().and_then(|s| s.parse::<usize>().ok()).filter(|_|tag!=0);
    checked_eq!(checks.site,code,want.map_or(0, |_|tag),"{i} {text:?}");
    if let Some(id) = want { assert_eq!(index[0],id as u64,"{i} {text:?}"); }
    let line = state%8;
    let start:usize = word.split_inclusive('\n').take(line.saturating_sub(1) as usize).map(str::len).sum();
    checked_eq!(checks.line,k::web_census_line(word.as_bytes(),line).unwrap(),start as i64,"{i} {word:?}");
    let warning = if i%5==0 { crate::app_data::types::SKIPPED.name } else { word };
    checked_eq!(checks.warning,k::web_census_warning(warning.as_bytes()).unwrap(),warning==crate::app_data::types::SKIPPED.name,"{i} {warning:?}");
    let key = format!("app/./{word}");
    let name = if i%2==0 { format!("app//{word}/") } else { format!("a/{word}") };
    let same = std::path::Path::new(&name)==std::path::Path::new(&key);
    checked_eq!(checks.source_index,k::web_census_source_index(name.as_bytes(),key.as_bytes(),&[key.len() as u32]).unwrap(),
        if same {0} else {-1},"{i} {name:?} {key:?}");
    let message = match state%4 {
        0 => format!("{word}. {}",contract::WEB_FIX),
        1 => format!("{word}. {}",contract::WEB_PATHS),
        2 => format!("{word}. {}!",contract::WEB_PATHS),
        _ => word.to_owned(),
    };
    let err = contract::CompileError { pass:"target", id:"target-account-unsupported".into(),message:message.clone(),
        span:Default::default(),file:None,related:Default::default() };
    let root = std::path::Path::new(".");
    let d = crate::admission::compile_refusal(err,root,root);
    let actual = k::web_census_compile_refusal(b"target-account-unsupported",message.as_bytes(),
        contract::WEB_FIX.as_bytes(),contract::WEB_PATHS.as_bytes()).unwrap();
    assert_eq!(actual>>32,if d.fixes[0].title==contract::WEB_PATHS {2} else {1},"{i} {message:?}");
    checked_eq!(checks.compile_refusal,message.get(..actual as u32 as usize),Some(d.message.as_str()),"{i} {message:?}");
}

// Exercise the actual publication and document sets with a duplicate,
// a reset and a stale cache replay, retaining the source ordinal as well.
fn generated_live(i:u32, word:&str, mask:u32, original:&mut Census, checks:&mut Comparisons) {
    use crate::census_native as k;
    let n=word.len() as u32;
    let mut store=word.as_bytes().to_vec();
    store.extend_from_slice(b"script");
    let mut wire=vec![0;store.len()+9];
    let row=k::WebCensusEmission { key:0,class_name:1,document:1,destinations:mask as u8 };
    let current=if i%5==0 {2} else {1};
    let len=k::web_census_delta(row,current,&[0,n,n,6],&store,&mut wire).unwrap();
    let mut expected=Vec::new();
    event(&mut expected,if mask==3 && current==1 {1} else {5},word,"script");
    assert_eq!(len,expected.len() as i64,"{i}: {word:?}");
    checked_eq!(checks.delta,wire,expected,"{i}: {word:?}");
    wire.extend_from_slice(&expected);
    original.record(word.to_owned(),"script");
    if current!=1 || i%3==0 {
        original.document_handlers.clear();
        if i%3==0 { event(&mut wire,4,"",""); }
    }
    let dest=1+i%2;
    let map=if dest==1 { &original.emitted } else { &original.document_handlers };
    expected.clear();
    for (key,classes) in map {
        for class in classes { event(&mut expected,1,key,class); }
    }
    let mut ids=[u32::MAX];
    let retained=k::web_census_entries(&wire,dest,&mut ids).unwrap();
    checked_eq!(checks.entries,retained,map.len() as i64,"{i}: {word:?}");
    if retained!=0 { assert_eq!(ids[0],0,"{i}: {word:?}"); }
    let mut out=vec![0;expected.len()];
    let len=k::web_census_events(&wire,dest,&mut out).unwrap();
    assert_eq!(len,expected.len() as i64,"{i}: {word:?}");
    checked_eq!(checks.events,out,expected,"{i}: {word:?}");
    // Reuse the actual record method and compare the group boundaries
    // against the map, including a class duplicate and a key prefix.
    original.record(word.to_owned(),"markup");
    original.record(word.to_owned(),if i%2==0 {"markup"} else {"build"});
    let mut larger=word.to_owned();
    larger.push('\0');
    original.record(larger.clone(),"build");
    let keys=larger.as_bytes();
    let mut spans=Vec::new();
    let mut want=Vec::new();
    for (key,classes) in &original.emitted {
        for (ordinal,_) in classes.iter().enumerate() {
            spans.extend([0,key.len() as u32]);
            want.push(u8::from(ordinal==0));
        }
    }
    let mut heads=vec![7;want.len()];
    let count=k::web_census_heads(keys,&spans,&mut heads).unwrap();
    checked_eq!(checks.heads,(count,heads),(original.emitted.len() as i64,want),"{i}: {word:?}");
}
