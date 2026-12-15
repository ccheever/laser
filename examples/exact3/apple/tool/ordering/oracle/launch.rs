// Compiled as a sibling of the original tests in the disposable tree.
// The inputs go to the original private functions. Only observations
// and raw fixture arguments cross from this oracle to the K replays.
use super::*;
use serde_json::{json, Value};
use std::fmt::Write;

fn lit(data: &[u8]) -> String {
    let mut s = String::from("b\"");
    for &b in data {
        match b {
            b'"' => s.push_str("\\\""),
            b'\\' => s.push_str("\\\\"),
            b'\n' => s.push_str("\\n"),
            32..=126 => s.push(b as char),
            _ => write!(s, "\\x{b:02x}").unwrap(),
        }
    }
    s.push('"');
    s
}

fn case(out: &mut String, name: &str, call: String) {
    writeln!(out, "pub fn test_{name}() -> bool:\n\treturn {call}").unwrap();
}

fn manifest_cases(out: &mut String) {
    let invalid =
        json!({"app":{"id":"org.exact.invalid","name":"Invalid"},"apple":{"launchLink":"false"}});
    let mut values = vec![
        json!({}),
        json!({"apple":{}}),
        json!({"apple":{"launchLink":true}}),
        json!({"apple":{"launchLink":false}}),
    ];
    for v in [json!(null), json!("false"), json!(0), json!([]), json!({})] {
        values.push(json!({"apple":{"launchLink":v}}));
    }
    for v in [json!(null), json!(false), json!("off"), json!([])] {
        values.push(json!({"apple":v}));
    }
    values.push(invalid.clone());
    values.push(json!({"apple":{},"extra":{"launchLink":false}}));
    values.push(json!({"extra":{"apple":{"launchLink":false}}}));
    for (i, v) in values.into_iter().enumerate() {
        let (value, text) = match launch_link(&v) {
            Ok(b) => (u32::from(b), String::new()),
            Err(e) => (
                if e.to_string().contains("must be an object") {
                    2
                } else {
                    3
                },
                e.to_string(),
            ),
        };
        case(
            out,
            &format!("launch_{i}"),
            format!(
                "at_ordering_manifest(s: {}, expected: {value}, message: {})",
                lit(v.to_string().as_bytes()),
                lit(text.as_bytes())
            ),
        );
    }
    let schema = include_bytes!("../../app.schema.json");
    let parsed: Value = serde_json::from_slice(schema).unwrap();
    let props = &parsed["properties"];
    let link = &props["apple"]["properties"]["launchLink"];
    assert_eq!(link["type"], "boolean");
    assert_eq!(link["default"], true);
    assert_eq!(props["worlds"]["type"], "object");
    writeln!(
        out,
        "const at_ordering_app_schema: Slice[u8]={}",
        lit(schema)
    )
    .unwrap();
    case(
        out,
        "launch_schema",
        "at_ordering_schema_contract(at_ordering_app_schema)".into(),
    );
    for (i, (from, to)) in [
        ("\"boolean\"", "\"string\""),
        ("\"default\": true", "\"default\": false"),
        (
            "\"worlds\": {\n      \"type\": \"object\"",
            "\"worlds\": {\n      \"type\": \"array\"",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let changed = std::str::from_utf8(schema).unwrap().replacen(from, to, 1);
        assert_ne!(changed.as_bytes(), schema);
        case(
            out,
            &format!("schema_drift_{i}"),
            format!(
                "not at_ordering_schema_contract({})",
                lit(changed.as_bytes())
            ),
        );
    }
    let dir = root().join(format!("target/launch-link/order-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    for (i, value) in [
        invalid,
        json!({"app":{"id":"org.exact.invalid","name":"Invalid"},"apple":false}),
        json!({"app":{"id":"org.exact.invalid","name":"Invalid"},"apple":{"launchLink":true}}),
    ]
    .into_iter()
    .enumerate()
    {
        let text = value.to_string();
        fs::write(dir.join("app.json"), &text).unwrap();
        let err = build_app_from(
            Options {
                simulator: true,
                development: false,
                reference: false,
            },
            "hello",
            &dir.join("missing.contract"),
        )
        .unwrap_err()
        .to_string();
        let observation = if i < 2 {
            let fields = if i == 0 {
                ["/apple/launchLink", "Write a value of type \"boolean\"."]
            } else {
                ["/apple", "Write a value of type \"object\"."]
            };
            for f in fields {
                assert!(err.contains(f), "{err}");
            }
            fields.join("\n")
        } else {
            assert!(
                err.contains("missing.contract") && !err.contains("/apple/launchLink"),
                "{err}"
            );
            String::new()
        };
        case(out,&format!("preflight_{i}"),format!("at_ordering_before_compile(schema: at_ordering_app_schema, manifest: {}, observed: {}, compile_request: {})",
            lit(text.as_bytes()),lit(observation.as_bytes()),i==2));
    }
    fs::remove_dir_all(dir).unwrap();
}

fn world_cases(out: &mut String) {
    let mut values = vec![
        json!({}),
        json!({"worlds":{}}),
        json!({"worlds":{"world":"exact-game-plant-life"}}),
        json!({"worlds":[]}),
        json!({"worlds":{"world":""}}),
        json!({"worlds":{"world":42}}),
        json!({"worlds":{"":"exact-game-plant-life"}}),
        json!({"worlds":{"\u{2003}":"x"}}),
        json!({"worlds":{"a":"x","b":"\t"}}),
        json!({"other":{"world":"wrong"},"worlds":{"n":" a "}}),
    ];
    values.push(json!({"worlds":{"a":"first","z":"last"}}));
    let mut seed = 1237001u32;
    for i in 0..16 {
        let mut map = serde_json::Map::new();
        for _ in 0..=i % 5 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            map.insert(
                format!("a\"λ{}", seed % 99),
                json!(format!("world-{}\n", seed >> 8)),
            );
        }
        values.push(json!({"worlds":map}));
    }
    for (i, v) in values.into_iter().enumerate() {
        let mut data = Vec::new();
        let n = match worlds(&v) {
            Ok(map) => {
                for (k, s) in &map {
                    for (tag, word) in [(1, k), (2, s)] {
                        data.push(tag);
                        data.extend((word.len() as u32).to_le_bytes());
                        data.extend(word.as_bytes());
                    }
                }
                map.len() as i32
            }
            Err(e) => {
                data = e.to_string().into_bytes();
                -1
            }
        };
        let input = if i == 10 {
            r#"{"worlds":{"z":"last","a":"first"}}"#.to_owned()
        } else {
            v.to_string()
        };
        if i == 10 {
            assert_eq!(serde_json::from_str::<Value>(&input).unwrap(), v);
        }
        case(
            out,
            &format!("worlds_{i}"),
            format!(
                "at_ordering_worlds(s: {}, expected: {n}, data: {})",
                lit(input.as_bytes()),
                lit(&data)
            ),
        );
    }
}

fn plist_cases(out: &mut String) {
    let mut inputs = vec![
        ("org.exact.hello", false, false, false, json!({})),
        ("org.exact.plant-life", false, true, false, json!({})),
        ("org.exact.notes", false, false, true, json!({})),
        (
            "org.exact.hello",
            false,
            false,
            false,
            json!({"open_url":{"schemes":["vscode"]}}),
        ),
        (
            "org.exact.hello",
            false,
            false,
            false,
            json!({"host":{"ios":{"urlSchemes":["pocketlab-exact","EXACT3","exact3-hello","Pocketlab-Exact","lab.v2"]}}}),
        ),
        (
            "org.exact3.A.b-",
            true,
            true,
            true,
            json!({"host":{"ios":{"urlSchemes":["&","<&","X","x",null]}},"open_url":{"schemes":["x","x",false]}}),
        ),
        (
            "---",
            false,
            false,
            false,
            json!({"host":{"ios":{"urlSchemes":[]}}}),
        ),
    ];
    for i in 0..8 {
        inputs.push(("org.exact.skeleton.Foo..BOO",i&1!=0,i&2!=0,i&4!=0,
            json!({"host":{"ios":{"urlSchemes":[format!("x{i}"),"X1","x1","EXACT3-foo-boo"]}},"open_url":{"schemes":["vscode","lab.v2"]}})));
    }
    for (i, (id, images, refresh, multiple, json)) in inputs.into_iter().enumerate() {
        let input = json.to_string();
        let manifest = contract::Manifest {
            json,
            ..Default::default()
        };
        let opts =
            publication::plist_options(id, "Hello", images, refresh, multiple, vec![], &manifest);
        let expected = exact_apple_stamp::plist::render_info_plist(&opts);
        if i == 0 {
            assert_eq!(expected, plist(id, false));
        }
        if i < 2 {
            assert_eq!(expected, plist_for_world(id, false, refresh));
        }
        if i == 2 {
            assert_eq!(
                expected,
                publication::plist_with_network(id, "Hello", false, false, true)
            );
        }
        case(out,&format!("plist_{i}"),format!("at_ordering_plist(id: {}, manifest: {}, images: {images}, refresh: {refresh}, multiple: {multiple}, expected: {})",
            lit(id.as_bytes()),lit(input.as_bytes()),lit(expected.as_bytes())));
    }
    let mut seed = 1212003u32;
    let mut ids: Vec<String> = [
        "org.exact.skeleton.tier2-text-tier2.release",
        "org.exact3.a1",
        "org.exact.B",
        "org.exact.",
        "",
        "---",
        "z9.A-",
        "A..b_!λ",
    ]
    .map(str::to_owned)
    .to_vec();
    for n in 0..32 {
        let alphabet = b"AZaz09@[]^_:/.-";
        let mut id = String::new();
        for _ in 0..n {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            id.push(alphabet[seed as usize % alphabet.len()] as char);
        }
        ids.push(id);
    }
    for (i, id) in ids.iter().enumerate() {
        case(
            out,
            &format!("scheme_{i}"),
            format!(
                "at_ordering_scheme_is(id: {}, expected: {})",
                lit(id.as_bytes()),
                lit(publication::app_url_scheme(id).as_bytes())
            ),
        );
    }
}

// Preserve complete declarations at the observation points. Read the
// negative assertions against the full Swift output before projecting.
fn declarations(text: &str) -> String {
    let mut bytes = String::new();
    let mut session = false;
    for line in text.lines() {
        if line.starts_with("  func createSessionInApp(") {
            session = true;
        }
        if session
            || [
                "func canvasViewType(",
                "private func ensureWindowHost(",
                "private func ensureSplitHost(",
                "func createSessionInApp(",
            ]
            .iter()
            .any(|p| line.contains(p))
        {
            writeln!(bytes, "{line}").unwrap();
        }
        if session && line == "  }" {
            session = false;
        }
    }
    if let Some(start) = text.find("final class WeakSessionBox {") {
        let end =
            start + text[start..].find("  slot = nil\n}\n").unwrap() + "  slot = nil\n}\n".len();
        bytes.push_str(&text[start..end]);
    }
    assert!(!session);
    for token in [
        "exact_session_create_in_app",
        "WeakSessionBox",
        "exactDropSessionBox",
        "exact_app_create",
        "ensureSplitHost",
        "ensureWindowHost",
    ] {
        assert_eq!(bytes.contains(token), text.contains(token), "{token}");
    }
    bytes
}

fn scene(out: &mut String, i: usize, plan: &exact_plan::Plan) {
    let mut strings = vec![];
    for s in plan.strings.iter() {
        strings.extend((s.len() as u32).to_le_bytes());
        strings.extend(s.as_bytes());
    }
    let mut bindings = vec![];
    for row in plan.bindings.iter() {
        bindings.push(row.kind as u8);
        bindings.extend(row.id.to_le_bytes());
    }
    case(out,&format!("scenes_{i}"),format!("at_ordering_scenes(windows: {}, router: {}, strings: {}, bindings: {}, target: {})=={}",
        plan.route_windows.len(),plan.router.is_some(),lit(&strings),lit(&bindings),exact_schema::PropId::Target as u16,
        publication::supports_multiple_scenes(plan)));
}

fn hook_cases(out: &mut String) {
    let hello = contract::compile(HELLO_INPUT).unwrap();
    let multi = contract::compile(MULTI_INPUT).unwrap();
    scene(out, 0, &hello);
    scene(out, 1, &multi);
    let mut route = multi.clone();
    route.route_windows.clear();
    route.strings.push("openWindow!");
    scene(out, 2, &route);
    route.strings.push("openWindow");
    scene(out, 3, &route);
    route.router = None;
    scene(out, 4, &route);
    for (i, (kind, id)) in [
        (
            exact_plan::BindingKind::Style,
            exact_schema::PropId::Target as u16,
        ),
        (
            exact_plan::BindingKind::Prop,
            exact_schema::PropId::Target as u16 + 1,
        ),
        (
            exact_plan::BindingKind::Prop,
            exact_schema::PropId::Target as u16,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        route.bindings.to_mut().push(exact_plan::BindingsRow {
            kind,
            id,
            expr: exact_plan::Code { offset: 0, len: 0 },
            written: true,
        });
        scene(out, 5 + i, &route);
    }
    for (i, flags) in [0u32, 1, 3, 24, 4, 2, 8, 16, 56, 25, 27, 64, 72]
        .into_iter()
        .enumerate()
    {
        let mut hooks = swift_hooks::SwiftHooks::default();
        hooks.canvas = flags & 1 != 0;
        hooks.worlds = flags & 2 != 0;
        if flags & 4 != 0 {
            hooks.contact_surfaces.push("world".into());
        }
        if flags & 56 != 0 {
            hooks.configure_window_hosts(
                &multi,
                flags & 8 != 0,
                flags & 16 != 0,
                flags & 32 != 0,
                false,
                false,
            );
        }
        let mut splits = multi.route_splits.len();
        if flags & 64 != 0 {
            hooks.route_split = true;
            splits = 1;
        }
        let mut text = String::new();
        hooks.emit(&mut text);
        let expected = declarations(&text);
        case(
            out,
            &format!("hooks_{i}"),
            format!(
                "at_ordering_hooks(flags: {flags}, splits: {splits}, expected: {})",
                lit(expected.as_bytes())
            ),
        );
    }
}

#[test]
fn harvest() {
    let mut out = String::new();
    manifest_cases(&mut out);
    world_cases(&mut out);
    plist_cases(&mut out);
    hook_cases(&mut out);
    fs::write(std::env::var_os("ORDERING_VECTORS").unwrap(), out).unwrap();
}
