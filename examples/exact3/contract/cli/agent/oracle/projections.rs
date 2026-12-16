#![allow(dead_code)]
use contract::agent_manifest::{
    self as reference, AgentManifest, RouteEntry, ShapeEntry, ToolAnnotations, ToolEntry,
};
use serde_json::{Value, json};
mod agent_transport;
mod original;
extern crate self as cli_k;
#[path = "abi/manifest_value.rs"]
mod manifest_value;
#[path = "abi/mcp.rs"]
mod mcp;
#[path = "abi/projection.rs"]
mod projection;
#[path = "abi/web.rs"]
mod web;
use manifest_value::{cli_manifest_hash, cli_to_json};
use mcp::cli_mcp_progressive;
use projection::cli_project;
use web::cli_web_manifest;
include!("project.rs");
fn fixture(case: u32) -> AgentManifest {
    let mut m = AgentManifest {
        schema_version: 1,
        app_id: "a.b".into(),
        manifest_digest: "abc".into(),
        routes: vec![],
        query_params: vec![],
        shapes: vec![],
        tools: vec![],
    };
    if case == 0 {
        return m;
    }
    let mut t = ToolEntry {
        name: "op".into(),
        title: "test".into(),
        description: "a\n😀".into(),
        consequence: "writes".into(),
        additive: true,
        idempotent: false,
        closed: false,
        has_available_guard: true,
        has_fails_guard: false,
        input_schema: json!({"anyOf":[{"type":"object","title":"A"}]}),
        parameter_entities: [("a".into(), "name".into())].into_iter().collect(),
        output_schema: json!({"value":1.25}),
        annotations: ToolAnnotations {
            read_only_hint: false,
            consequential_hint: true,
            untrusted_content_hint: true,
        },
        doors: vec!["web".into(), "android".into(), "apple".into()],
        face_digest: Some("face".into()),
    };
    match case {
        1 => {
            m.routes.push(RouteEntry {
                name: "n".into(),
                pattern: "/:id".into(),
                url_template: "/{id}{?q}".into(),
                path_params: vec!["id".into()],
                parent: None,
                tab: true,
                render: "client".into(),
                activate: "inferred".into(),
            });
            m.query_params.push("q".into());
            for (name, target) in [("A", "B"), ("hidden", "A"), ("B", "A")] {
                m.shapes.push(ShapeEntry {
                    name: name.into(),
                    schema: json!({"type":"object","title":target}),
                });
            }
        }
        2 => {
            t.consequence = "destroys".into();
            m.app_id.clear()
        }
        3 => {
            t.description = "\t\u{3000}\u{85}".into();
            t.face_digest = None
        }
        4 => {
            t.name = "🙂".repeat(128);
            m.app_id.clear();
        }
        5 => {
            t.name = "🙂".repeat(129);
        }
        6 => {
            t.doors.clear();
            t.face_digest = Some("apple".into());
        }
        7 => {
            t.doors = vec!["web".into()];
            t.annotations.read_only_hint = true;
            t.annotations.consequential_hint = false;
        }
        8 => {
            t.doors = vec!["android".into()];
            m.app_id.clear();
        }
        9 => {
            t.doors = vec!["apple".into()];
            t.annotations.consequential_hint = false;
        }
        10 => {
            for (name, target) in [("A", "B"), ("A", "C"), ("B", "A"), ("C", "D"), ("D", "D")] {
                m.shapes.push(ShapeEntry {
                    name: name.into(),
                    schema: json!({"type":"object","title":target}),
                });
            }
        }
        11 => {
            m.tools.push(t.clone());
            t.name = "unlisted".into();
            t.consequence = "destroys".into();
        }
        12 => {
            t.input_schema = json!({"type":"array","title":"A"});
            t.output_schema = json!({"properties":{"p":{"type":"object","title":"Z"}}});
            m.shapes.push(ShapeEntry {
                name: "Z".into(),
                schema: Value::Null,
            });
        }
        13 => {
            m.app_id.clear();
            t.name.clear();
        }
        21 | 22 => {
            t.name = "é".repeat(if case == 21 { 128 } else { 129 });
            t.description = if case == 21 { "\u{200b}" } else { "\u{205f}" }.into();
            t.input_schema = json!({"digest":{},"nested":{"digest":[]}});
            t.doors.push("web".into());
        }
        14..=20 => {
            t.input_schema = match case {
                14 => json!({"title":"A","tide":"object"}),
                15 => json!({"type":"object","child":{"title":"A"}}),
                16 => json!({"type":"object","title":""}),
                17 => json!({"type":"object","title":false}),
                18 => json!({"type":"object"}),
                19 => json!({"type":"object","title":"A"}),
                _ => json!({"type":"string","title":"A"}),
            };
            t.parameter_entities = [("title".into(),"hidden".into()),("type".into(),"object".into())].into_iter().collect();
            for name in ["A", "hidden", ""] {
                m.shapes.push(ShapeEntry {name:name.into(),schema:Value::Null});
            }
        }
        _ => {}
    }
    m.tools.push(t);
    m
}
fn hex(s: &[u8]) -> String {
    if s.is_empty() {
        return "-".into();
    }
    s.iter().map(|b| format!("{b:02x}")).collect()
}
fn row(mode: u32, input: Value, answer: &Value) {
    let (rows, data) = pack(&input);
    let bytes: Vec<u8> = rows.iter().flat_map(|x| x.to_le_bytes()).collect();
    println!(
        "{mode}\t{}\t{}\t{}",
        hex(&bytes),
        hex(&data),
        hex(original::canonical(answer).as_bytes())
    );
    assert_eq!(json_result(mode, input), *answer);
}
// Check capacity arithmetic without allocating multi-gigabyte fixtures.
// JSON admits finite numbers only. Compare the returned bit pattern
// through K and test nonfinite conversion at the Rust Value boundary.
fn boundaries() {
    use agent_transport::{digest_capacity, grow};
    let limit = u32::MAX as usize;
    let hints = [
        (1, 2, 256, 259),
        (limit - 257, 0, 256, limit - 1),
        (limit - 257, 1, 256, limit),
        (limit - 257, 2, 256, limit),
        (limit - 44, 12, 32, limit),
        (limit - 43, 12, 32, limit),
        (usize::MAX, usize::MAX, 32, limit),
    ];
    for (bytes, extra, pad, expected) in hints {
        assert_eq!(digest_capacity(bytes, extra, pad), expected);
    }
    let growth = [(limit / 2, limit - 1), (limit / 2 + 1, limit), (limit - 1, limit)];
    for (from, expected) in growth {
        assert_eq!(grow(from), expected);
    }
    let mut m = fixture(1);
    m.tools[0].input_schema = json!({"💎clé": ["", "α😺α", {"": "📔"}], "title": "ü".repeat(11)});
    let mut paged = 0;
    for (mode, input, want) in [
        (5, manifest(&m), m.to_json()),
        (6, route(&m.routes[0]), m.routes[0].to_json()),
        (7, shape(&m.shapes[0]), m.shapes[0].to_json()),
        (8, annotations(&m.tools[0].annotations), m.tools[0].annotations.to_json()),
        (9, tool(&m.tools[0]), m.tools[0].to_json()),
    ] {
        for limit in [4, 5, 7, 16, 65] {
            let got = agent_transport::record_pages(&input, limit, |page| {
                assert!(page.1.len() <= limit);
                convert_table(mode, page)
            });
            assert_eq!(got, want);
            paged += 1;
        }
    }
    let large = ShapeEntry {
        name: "wide".into(),
        schema: json!({"key": "💎".repeat((2 << 20) + 1)}),
    };
    let large_bytes = large.schema["key"].as_str().unwrap().len();
    assert_eq!(json_result(7, shape(&large)), large.to_json());
    let values = [
        -0.0, 0.0, f64::from_bits(1), -f64::from_bits(1), f64::MAX,
        f64::INFINITY, f64::NEG_INFINITY, f64::from_bits(0x7ff8_0000_0000_0042),
    ];
    let mut finite = 0;
    for raw in values {
        let entry = ShapeEntry { name: "number".into(), schema: Value::from(raw) };
        let want = entry.to_json();
        let got = json_result(7, shape(&entry));
        assert_eq!(got, want);
        if raw.is_finite() {
            finite += 1;
            let bits = got["schema"].as_f64().unwrap().to_bits();
            assert_eq!(bits, want["schema"].as_f64().unwrap().to_bits());
            assert_eq!(bits, raw.to_bits());
        } else {
            assert!(got["schema"].is_null());
        }
    }
    println!("capacity {} finite_bits {finite} nonfinite_null {} paged {paged} large_bytes {large_bytes}", hints.len() + growth.len(), values.len() - finite);
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("boundaries") {
        boundaries();
        return;
    }
    if std::env::args().nth(1).is_some() {
        probe();
        return;
    }
    row(
        3,
        Value::Null,
        &Value::Array(reference::mcp_progressive_tools()),
    );
    for case in 0..23 {
        let m = fixture(case);
        let v = manifest(&m);
        row(0, v.clone(), &Value::Array(reference::project_webmcp(&m)));
        row(
            1,
            v.clone(),
            &Value::Array(reference::project_apple_intents(&m)),
        );
        row(
            2,
            v.clone(),
            &Value::Array(reference::project_android_appfunctions(&m)),
        );
        if case < 2 || case >= 21 {
            row(4, v.clone(), &reference::project_mcp_progressive(&m));
        }
        row(5, v.clone(), &m.to_json());
        if case == 1 {
            row(6, route(&m.routes[0]), &m.routes[0].to_json());
            row(7, shape(&m.shapes[0]), &m.shapes[0].to_json());
            row(
                8,
                annotations(&m.tools[0].annotations),
                &m.tools[0].annotations.to_json(),
            );
            row(9, tool(&m.tools[0]), &m.tools[0].to_json());
        }
        let public = reference::public_web_manifest(&m);
        assert_eq!(public_web_manifest(&m), public, "fixture {case}");
        let mut body = public.to_json();
        body.as_object_mut().unwrap().remove("manifest_digest");
        row(10, manifest(&public), &body);
        let (words, data) = pack(&v);
        let encoded: Vec<u8> = words.iter().flat_map(|x| x.to_le_bytes()).collect();
        let mut tuple = manifest(&public);
        tuple[2] = Value::String(String::new());
        println!(
            "selected\t{}\t{}\t{}",
            hex(&encoded),
            hex(&data),
            hex(original::canonical(&tuple).as_bytes())
        );
        let tools: Vec<u8> = m
            .tools
            .iter()
            .enumerate()
            .filter(|(_, t)| public.tools.contains(t))
            .map(|(i, _)| i as u8)
            .collect();
        let shapes: Vec<u8> = m
            .shapes
            .iter()
            .enumerate()
            .filter(|(_, t)| public.shapes.contains(t))
            .map(|(i, _)| i as u8)
            .collect();
        println!(
            "web\t{}\t{}\t{}\t{}",
            hex(&encoded),
            hex(&data),
            hex(&tools),
            hex(&shapes)
        );
        let (words, data) = pack(&body);
        let encoded: Vec<u8> = words.iter().flat_map(|x| x.to_le_bytes()).collect();
        println!(
            "hash\t{}\t{}\t{}",
            hex(&encoded),
            hex(&data),
            public.manifest_digest
        );
    }
}

fn skip(name: &str) -> bool {
    std::env::args().nth(1).as_deref() == Some(name)
}
mod bypass {
    use super::{AgentManifest, RouteEntry, ShapeEntry, ToolAnnotations, ToolEntry, Value};
    include!("project_fault.rs");
}
fn probe() {
    let m = fixture(1);
    let public = reference::public_web_manifest(&m);
    for (name, ok) in [
        (
            "json_AgentManifest",
            bypass::json_AgentManifest(&m) == m.to_json(),
        ),
        (
            "json_RouteEntry",
            bypass::json_RouteEntry(&m.routes[0]) == m.routes[0].to_json(),
        ),
        (
            "json_ShapeEntry",
            bypass::json_ShapeEntry(&m.shapes[0]) == m.shapes[0].to_json(),
        ),
        (
            "json_ToolAnnotations",
            bypass::json_ToolAnnotations(&m.tools[0].annotations)
                == m.tools[0].annotations.to_json(),
        ),
        (
            "json_ToolEntry",
            bypass::json_ToolEntry(&m.tools[0]) == m.tools[0].to_json(),
        ),
        (
            "compute_manifest_digest",
            bypass::compute_manifest_digest(&public) == public.manifest_digest,
        ),
        (
            "json_result",
            bypass::json_result(5, manifest(&m)) == m.to_json(),
        ),
        (
            "project_webmcp",
            bypass::project_webmcp(&m) == reference::project_webmcp(&m),
        ),
        (
            "project_android_appfunctions",
            bypass::project_android_appfunctions(&m) == reference::project_android_appfunctions(&m),
        ),
        (
            "project_apple_intents",
            bypass::project_apple_intents(&m) == reference::project_apple_intents(&m),
        ),
        (
            "skip_web_call",
            bypass::public_web_manifest(&m) == public,
        ),
        (
            "replace_web_result",
            bypass::public_web_manifest(&m) == public,
        ),
        (
            "public_web_manifest",
            bypass::public_web_manifest(&m) == public,
        ),
        (
            "mcp_progressive_tools",
            bypass::mcp_progressive_tools() == reference::mcp_progressive_tools(),
        ),
        (
            "project_mcp_progressive",
            bypass::project_mcp_progressive(&m) == reference::project_mcp_progressive(&m),
        ),
    ] {
        if skip(name) && !ok {
            println!("mismatch {name}");
            std::process::exit(7)
        }
        if skip("control") {
            assert!(ok, "{name}")
        }
    }
}
