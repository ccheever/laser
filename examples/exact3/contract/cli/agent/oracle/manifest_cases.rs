#![allow(dead_code)]
use contract::agent_manifest::{
    self as reference, AgentManifest, RouteEntry, ShapeEntry, ToolAnnotations, ToolEntry,
};
use exact_plan::*;
use serde_json::Value;
mod agent_transport;
mod manifest_inputs;
mod original;
extern crate self as cli_k;
mod witness;
include!("manifest_link.rs");
mod adapted {
    use super::{AgentManifest, RouteEntry, ShapeEntry, ToolAnnotations, ToolEntry, Value};
    include!("project.rs");
    include!("build_adapter.rs");
}
fn record(_: &Plan, _: usize, _: &Value) {}
fn hex(s: &[u8]) -> String {
    if s.is_empty() {
        return "-".into();
    }
    s.iter().map(|b| format!("{b:02x}")).collect()
}
fn words(v: &[u32]) -> String {
    hex(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>())
}
fn compare(p: &Plan) -> Result<AgentManifest, String> {
    let want = reference::agent_manifest(p);
    let got = witness::call(p);
    if want != got {
        eprintln!(
            "input {:?} {:?}",
            p.app_id,
            p.tools.iter().map(|t| p.str(t.face)).collect::<Vec<_>>()
        );
        let a = format!("{want:?}");
        let b = format!("{got:?}");
        let at = a
            .as_bytes()
            .iter()
            .zip(b.as_bytes())
            .position(|(a, b)| a != b)
            .unwrap_or(0);
        eprintln!("first different byte {at}");
        for v in [a, b] {
            eprintln!(
                "{}",
                String::from_utf8_lossy(
                    &v.as_bytes()[at.saturating_sub(100)..v.len().min(at + 240)]
                )
            );
        }
        panic!("different manifest");
    }
    want
}

fn inspect(p: &Plan) -> Result<AgentManifest, String> {
    let want = compare(p);
    let (plan, text) = agent_transport::plan(p);
    let (routes, queries, maxima) = adapted::tables(p);
    let columns = agent_transport::scan_columns(p);
    let (ok, answer) = match &want {
        Ok(m) => {
            let mut fields = adapted::manifest(m);
            fields[2] = Value::from("");
            (1, original::canonical(&fields))
        }
        Err(why) => (0, why.clone()),
    };
    println!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{ok}\t{}",
        words(&plan),
        hex(&text),
        hex(p.app_id.as_bytes()),
        words(&routes),
        words(&queries),
        words(&maxima),
        hex(&columns),
        hex(answer.as_bytes())
    );
    want
}

fn add(q: &mut Plan, s: &str) -> StrId {
    let id = StrId(q.strings.len() as u32);
    q.strings.push(s);
    id
}

fn main() {
    if let Some(mode) = std::env::args().nth(1) {
        let plan = contract::compile(manifest_inputs::APP_SOURCE).unwrap();
        if mode == "sweep" {
            sweep(&plan);
            witness::report();
            return;
        }
        let want = reference::agent_manifest(&plan).unwrap();
        let got = adapted::agent_manifest(&plan);
        if matches!(mode.as_str(), "agent_manifest" | "skip_commit" | "replace_commit" | "replace_tool") && got != Ok(want.clone()) {
            println!("mismatch {mode}");
            std::process::exit(7);
        }
        assert_eq!(got.unwrap(), want);
        return;
    }
    manifest_inputs::run();
    let mut p = contract::compile(manifest_inputs::APP_SOURCE).unwrap();
    let orig = p.clone();
    // The second tool must reject both container tags, even after one
    // successful append. Keep the Rust text in the replay transcript.
    assert_eq!(p.str(p.tools[1].name), "addNote");
    for raw in [r#"{"digest":{}}"#, r#"{"digest":[]}"#] {
        let mut q = orig.clone();
        q.set_tool_face(1, raw);
        assert_eq!(
            inspect(&q).unwrap_err(),
            "tool `addNote` face `digest` must be a string"
        );
    }
    p.tools.clear();
    inspect(&p).unwrap();
    p = orig.clone();
    p.tools.truncate(1);
    for raw in [
        "{",
        "[]",
        "false",
        "null",
        "[1,",
        r#"{"digest":4}"#,
        r#"{"digest":"X😀"}"#,
        r#"{"digest":""}"#,
        r#"{"title":"first","title":"last","doors":[true,"android",1,"apple"]}"#,
        r#"{"doors":false,"title":""}"#,
        r#"{"meta":{"a":[-1,2.25,true,false,null]},"title":"\ud83c\udf31"}"#,
    ] {
        let mut q = p.clone();
        q.set_tool_face(0, raw);
        let _ = inspect(&q);
    }
    for (word, additive, closed) in [
        ("other", false, false),
        ("readss", true, true),
        ("copies", false, true),
        ("destroys!", false, false),
        ("writes", true, false),
        ("writes", false, true),
        ("destroys", true, true),
    ] {
        let mut q = p.clone();
        q.query_params.clear();
        let empty = add(&mut q, "");
        q.routes[0].pattern = empty;
        q.routes[0].tab = true;
        q.tools[0].consequence = add(&mut q, word);
        q.tools[0].additive = additive;
        q.tools[0].closed = closed;
        q.tools[0].fails = Some(DerivesId(0));
        q.set_tool_face(0, r#"{"title":"extra","doors":false}"#);
        inspect(&q).unwrap();
    }
    let mut repeated = p.clone();
    let mut record = repeated
        .types
        .iter()
        .find(|r| r.kind == TypeKind::Record)
        .unwrap()
        .clone();
    record.fields.len = 0;
    repeated.types.push(record.clone());
    record.name = add(&mut repeated, "");
    repeated.types.push(record);
    inspect(&repeated).unwrap();
    for i in 0..4 {
        let mut q = p.clone();
        q.routes[0].render = RenderPolicy::ALL[i];
        q.routes[0].activate = ActivatePolicy::ALL[i];
        let pattern = add(&mut q, ":x//:β/x/:");
        q.routes[0].pattern = pattern;
        for key in ["q", "a", "q", "é", "a"] {
            let name = add(&mut q, key);
            q.query_params.push(QueryParamsRow { name });
        }
        inspect(&q).unwrap();
    }
    let mut q = orig.clone();
    let t = q.types.len() as u32;
    let field = q.fields.len() as u32;
    for s in ["a", "b"] {
        let name = add(&mut q, s);
        q.fields.push(FieldsRow {
            name,
            ty: TypesId(t),
        });
    }
    let name = add(&mut q, "Book");
    for (kind, elem, len) in [
        (TypeKind::Number, None, 0),
        (TypeKind::String, None, 2),
        (TypeKind::Record, None, 2),
        (TypeKind::Option, Some(TypesId(t + 2)), 0),
        (TypeKind::List, Some(TypesId(t + 3)), 0),
        (TypeKind::Unit, None, 0),
        (TypeKind::Bool, None, 0),
        (TypeKind::Option, None, 0),
        (TypeKind::List, None, 0),
    ] {
        q.types.push(TypesRow {
            kind,
            name,
            elem,
            fields: FieldsRange { start: field, len },
        });
    }
    q.list_maxima
        .resize_with(q.types.len(), || ListMaximaRow { maximum: 0 });
    q.list_maxima[(t + 4) as usize].maximum = 16;
    q.tools.truncate(1);
    let action = q.tools[0].action.0 as usize;
    q.actions[action].params = ParamsRange {
        start: q.params.len() as u32,
        len: 9,
    };
    for i in 0..9 {
        let name = add(&mut q, &format!("p{i}"));
        q.params.push(ParamsRow {
            name,
            ty: TypesId(t + i),
        });
    }
    q.set_tool_face(0,r#"{"parameters":{"p0":{"type":"integer","description":"hi","entity":"A"},"p2":{"title":"replacement"},"p4":{"entity":""}}}"#);
    q.tools[0].returns = Some(DerivesId(0));
    q.derives[0].ty = TypesId(t + 4);
    inspect(&q).unwrap();
    witness::report();
}

// Exercise the entire public entry. Generate valid Plan layout, with
// intentionally malformed JSON in some tool rows. Route patterns and
// query names come from Rust strings, so no invalid UTF-8 is possible.
fn sweep(sample: &Plan) {
    let mut seed = 0xda7a17c9u64;
    let mut next = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as usize % n
    };
    let parts = [
        "", ":", "q", ":name", "/a", "::", "a:b", "?", "{", "🌿", "é", "a", "β", "\n", "\0", "#",
    ];
    let mut total = 0;
    let mut errors = 0;
    let mut shifted = 0;
    for i in 0..1_000_000 {
        let mut p = Plan::default();
        let k = next(10);
        let mut pattern = (0..k)
            .map(|_| parts[next(parts.len())])
            .collect::<Vec<_>>()
            .join("/");
        if i % 100_000 == 0 {
            pattern.push_str(&":leaf/".repeat(4096));
        }
        let mut r = sample.routes[0].clone();
        r.notfound = next(10) == 0;
        r.parent = None;
        r.tab = next(2) != 0;
        r.pattern = add(&mut p, &pattern);
        r.name = add(&mut p, "a");
        r.render = RenderPolicy::ALL[next(4)];
        r.activate = ActivatePolicy::ALL[next(4)];
        p.routes.push(r.clone());
        if next(2) == 0 {
            r.parent = Some(RoutesId(0));
            r.notfound = false;
            r.name = add(&mut p, "child");
            p.routes.push(r);
        }
        for _ in 0..next(10) {
            let name = add(&mut p, parts[next(parts.len())]);
            p.query_params.push(QueryParamsRow { name });
        }
        let name = add(&mut p, "book");
        let a = add(&mut p, "a");
        let b = add(&mut p, "b");
        p.fields.push(FieldsRow {
            name: a,
            ty: TypesId(0),
        });
        p.fields.push(FieldsRow {
            name: b,
            ty: TypesId(1),
        });
        let mut len = next(3) as u32;
        let kind = [
            TypeKind::Number,
            TypeKind::String,
            TypeKind::Bool,
            TypeKind::Unit,
        ][next(4)];
        if kind != TypeKind::String {
            len = 0;
        }
        for (kind, elem, len) in [
            (kind, None, len),
            (TypeKind::Option, Some(TypesId(0)), 0),
            (TypeKind::Record, None, 2),
            (TypeKind::List, Some(TypesId(2)), 0),
        ] {
            p.types.push(TypesRow {
                kind,
                name,
                elem,
                fields: FieldsRange { start: 0, len },
            });
            p.list_maxima.push(ListMaximaRow {
                maximum: [0, 1, 16, u32::MAX][next(4)],
            });
        }
        let ty = TypesId(next(4) as u32);
        p.params.push(ParamsRow { name: a, ty });
        let send = next(2) == 0;
        let mut bytes = vec![40];
        if send {
            bytes = vec![41, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 40];
        }
        let body = Code {
            offset: 0,
            len: bytes.len() as u32,
        };
        p.code.to_mut().extend(bytes);
        p.actions.push(ActionsRow {
            name,
            params: ParamsRange { start: 0, len: 1 },
            writes: Default::default(),
            body,
        });
        p.derives.push(DerivesRow {
            name,
            ty,
            owner: None,
            unsettled: false,
            body,
        });
        let consequence = add(&mut p, ["reads", "writes", "destroys", "unknown"][next(4)]);
        let raw=match next(12) {
            0 => "".into(),
            1 => "[".into(),
            2 => "null".into(),
            3 => r#"{"doors":[],"title":"α"}"#.into(),
            4 => r#"{"parameters":{"a":{"type":"integer","description":"value","entity":"A","title":"key"}}}"#.into(),
            5 => [r#"{"digest":"wrong"}"#, r#"{"digest":{}}"#, r#"{"digest":[]}"#][i % 3].into(),
            6 => r#"{"title":"t","doors":["a","a",0,false],"parameters":false}"#.into(),
            7 => r#"{"title":"two","title":"","doors":null}"#.into(),
            _ => serde_json::json!({"title":pattern,"parameters":{"a":{"title":parts[next(parts.len())],"entity":""}}}).to_string(),
        };
        let face = add(&mut p, &raw);
        let mut guard = || {
            if next(2) == 0 {
                None
            } else {
                Some(DerivesId(0))
            }
        };
        let returns = guard();
        let fails = guard();
        let available = guard();
        p.tools.push(ToolsRow {
            name,
            consequence,
            additive: next(2) != 0,
            idempotent: next(2) != 0,
            closed: next(2) != 0,
            description: b,
            action: ActionsId(0),
            returns,
            fails,
            available,
            face,
        });
        if i % 10_000 == 0 {
            eprintln!("case {i}");
        }
        let result = compare(&p);
        errors += usize::from(result.is_err());
        shifted += usize::from(send);
        total += 1;
    }
    println!("seed da7a17c9 manifests {total} errors {errors} sends {shifted}");
}
