// Link the pinned library. The message compiler is private, so import that
// source unchanged with only the world delivery table projected out of Facts.
use exact_plan::{FieldsRange, FieldsRow, StrId, TypeKind, TypesId, TypesRow};
use exact_static_web::{sanitize, witness};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use url::Url;

struct Delivery {
    messages: BTreeMap<String, Value>,
}
struct Worlds {
    bundles: BTreeMap<String, Delivery>,
}
struct Facts {
    worlds: Worlds,
    list_maximum: std::cell::Cell<bool>,
}
struct Plan {
    facts: Facts,
    plan: exact_plan::Plan,
}
impl std::ops::Deref for Plan {
    type Target = exact_plan::Plan;
    fn deref(&self) -> &Self::Target {
        &self.plan
    }
}
mod resource {
    use super::sanitize;
    include!("quote.rs");
}
mod message;
mod runtime;
mod census {
    pub struct Census {
        pub embed: Option<()>,
        pub fragment: Option<()>,
    }
}
include!("origin.rs");
include!("frames.rs");
use resource::quote;
include!("shape.rs");
include!("zero.rs");
include!("decode.rs");
mod list_maximum {
    use super::{Plan, TypesId};
    include!("limit.rs");
}
include!("select.rs");
include!("grant_lines.rs");
// The unchanged bundle_app_web_dir body, recording the order of insertions.
mod walk_dir {
    use std::path::Path;
    pub struct Ordered(pub Vec<String>);
    impl Ordered {
        fn insert(&mut self, key: String, _: Vec<u8>) {
            self.0.push(key);
        }
    }
    include!("walk_dir.rs");
    pub fn run(app: &Path) -> Result<Vec<String>, String> {
        let mut assets = Ordered(Vec::new());
        bundle_app_web_dir(app, &mut assets).map(|_| assets.0)
    }
}

// A tree as the host sees it: listing order, kind after resolving, the
// canonical path under a fixed /app prefix and the file size.
fn walk_tree(n: usize, entries: &[(&str, &str)], descending: bool) {
    use std::os::unix::fs::symlink;
    let top = std::env::temp_dir().join(format!("web-modules-walk-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&top);
    let web = top.join("app/modules/web");
    std::fs::create_dir_all(&web).unwrap();
    std::fs::write(top.join("app/outside.js"), "o").unwrap();
    for (path, what) in entries {
        let p = web.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        match what.split_once(':') {
            Some(("link", target)) => symlink(target, &p).unwrap(),
            _ if *what == "dir" => std::fs::create_dir_all(&p).unwrap(),
            _ => std::fs::write(&p, what).unwrap(),
        }
    }
    let real = top.canonicalize().unwrap().to_string_lossy().into_owned();
    let rewrite = |s: &str| s.replacen(&real, "", 1);
    let answer = match walk_dir::run(&top.join("app")) {
        Ok(names) => json!(names),
        Err(e) if e.contains("escapes modules/web") => json!(-5),
        Err(e) if e.starts_with("Cannot resolve") => json!(-7),
        Err(e) => panic!("{e}"),
    };
    // Nodes in breadth-first order; node 0 is the root.
    let mut nodes = vec![json!({"name":"","kind":1,"canon":rewrite(&web.canonicalize().unwrap().to_string_lossy()),"size":0,"kids":[]})];
    let mut dirs = vec![(0usize, web.clone())];
    while let Some((index, dir)) = dirs.pop() {
        let mut names: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name()).collect();
        names.sort();
        if descending {
            names.reverse();
        }
        let mut kids = Vec::new();
        for name in names {
            let path = dir.join(&name);
            let (kind, canon, size) = match path.canonicalize() {
                Err(_) => (3, String::new(), 0),
                Ok(c) if c.is_dir() => (1, rewrite(&c.to_string_lossy()), 0),
                Ok(c) if c.is_file() => (2, rewrite(&c.to_string_lossy()), std::fs::metadata(&c).unwrap().len()),
                Ok(c) => (0, rewrite(&c.to_string_lossy()), 0),
            };
            kids.push(nodes.len());
            if kind == 1 {
                dirs.push((nodes.len(), path.canonicalize().unwrap()));
            }
            nodes.push(json!({"name":name.to_string_lossy(),"kind":kind,"canon":canon,"size":size,"kids":[]}));
        }
        nodes[index]["kids"] = json!(kids);
    }
    std::fs::remove_dir_all(&top).unwrap();
    println!("{}", json!({"op":"walk","nodes":nodes,"answer":answer}));
}

// The unchanged managed body over the node facts it reads.
mod managed {
    pub struct Plan<'a> {
        pub src: Option<&'a str>,
        pub sandbox: Option<&'a str>,
    }
    pub struct Handlers {
        pub len: u32,
    }
    pub struct NodesRow {
        pub node_type: u8,
        pub handlers: Handlers,
    }
    #[allow(dead_code)]
    enum NodeType {
        Other = 0,
        WebView = 1,
    }
    enum PropId {
        Src,
        Sandbox,
    }
    fn value<'a>(plan: &'a Plan, _: &NodesRow, prop: PropId) -> Option<&'a str> {
        match prop {
            PropId::Src => plan.src,
            PropId::Sandbox => plan.sandbox,
        }
    }
    include!("original_managed.rs");
}

// The unchanged frame_origin body over a node that carries only the
// literal, binding and handler facts it reads.
mod admit {
    use super::url_origin;
    use std::collections::BTreeSet;
    pub struct Plan<'a> {
        pub partition: bool,
        pub kind: u8,
        pub src: &'a str,
        pub sandbox: Option<&'a str>,
    }
    pub struct NodesRow {
        pub handlers: Vec<u8>,
    }
    enum PropId {
        Partition,
        Src,
        Sandbox,
    }
    enum EventKind {
        Load,
        Message,
        Other,
    }
    struct Handler {
        event: EventKind,
    }
    impl Plan<'_> {
        fn handler(&self, id: &u8) -> Handler {
            Handler {
                event: match id {
                    0 => EventKind::Load,
                    1 => EventKind::Message,
                    _ => EventKind::Other,
                },
            }
        }
    }
    mod props {
        use super::{Plan, PropId};
        pub fn binding(plan: &Plan, _: usize, prop: PropId) -> Option<()> {
            match prop {
                PropId::Partition => plan.partition,
                PropId::Src => plan.kind != 0,
                _ => false,
            }
            .then_some(())
        }
    }
    fn value<'a>(plan: &'a Plan, _: &NodesRow, prop: PropId) -> Option<&'a str> {
        match prop {
            PropId::Src => (plan.kind == 2).then_some(plan.src),
            PropId::Sandbox => plan.sandbox,
            _ => None,
        }
    }
    include!("original_frame.rs");
    pub fn answer(p: &Plan, n: &NodesRow, declared: Option<&BTreeSet<String>>, standalone: bool) -> Result<Option<String>, &'static str> {
        frame_origin(p, 0, n, declared, standalone)
    }
}

fn program(doc: &Value) -> Plan {
    let bundles = doc
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, v)| {
            (
                k.clone(),
                Delivery {
                    messages: serde_json::from_value(v.clone()).unwrap(),
                },
            )
        })
        .collect();
    let mut plan = exact_plan::Plan::default();
    for (index, (name, ty)) in [
        ("x", 0),
        ("label", 2),
        ("nested", 4),
        ("payload", 6),
        ("<k", 1),
    ]
    .iter()
    .enumerate()
    {
        plan.strings.push(*name);
        plan.fields.push(FieldsRow {
            name: StrId(index as u32),
            ty: TypesId(*ty),
        });
    }
    use TypeKind::*;
    for (kind, elem, start, len) in [
        (Number, None, 0, 0),
        (Bool, None, 0, 0),
        (String, None, 0, 0),
        (Unit, None, 0, 0),
        (Option, Some(0), 0, 0),
        (List, Some(0), 0, 0),
        (Record, None, 0, 3),
        (List, Some(6), 0, 0),
        (Record, None, 3, 2),
        (Option, Some(4), 0, 0),
        (Option, None, 0, 0),
        (List, None, 0, 0),
        (Record, None, 0, 0),
        (List, Some(5), 0, 0),
        (Record, None, 0, 1),
        (Record, None, 1, 1),
    ] {
        plan.types.push(TypesRow {
            kind,
            elem: elem.map(TypesId),
            fields: FieldsRange { start, len },
            name: StrId(0),
        });
    }
    plan.types.push(TypesRow {
        kind: Record,
        elem: None,
        fields: FieldsRange { start: 5, len: 2 },
        name: StrId(0),
    });
    plan.types.push(TypesRow {
        kind: String,
        elem: None,
        fields: FieldsRange { start: 0, len: 2 },
        name: StrId(0),
    });
    for (name, ty) in [("items", 7), ("unit", 3)] {
        let index = plan.strings.len();
        plan.strings.push(name);
        plan.fields.push(FieldsRow {
            name: StrId(index as u32),
            ty: TypesId(ty),
        });
    }
    plan.types.push(TypesRow {
        kind: List,
        elem: Some(TypesId(18)),
        fields: FieldsRange { start: 0, len: 0 },
        name: StrId(0),
    });
    plan.list_maxima = (0..plan.types.len())
        .map(|i| exact_plan::ListMaximaRow {
            maximum: if i == 7 { 3 } else { 0 },
        })
        .collect();
    Plan {
        facts: Facts {
            worlds: Worlds { bundles },
            list_maximum: std::cell::Cell::new(false),
        },
        plan,
    }
}

fn send(args: Vec<String>, doc: Value) {
    let plan = program(&doc);
    let result = message::send(&plan, &args);
    println!(
        "{}",
        json!({"op":"send","args":args,"doc":doc.to_string(),"ok":result.is_ok(),"answer":result.unwrap_or_else(|e| e)})
    );
}

fn main() {
    let plan = program(&json!({}));
    let types: Vec<u32> = plan
        .types
        .iter()
        .enumerate()
        .flat_map(|(i, r)| {
            [
                r.kind as u32,
                r.elem.map_or(u32::MAX, |e| e.0),
                r.fields.start,
                r.fields.len,
                plan.list_maxima[i].maximum,
            ]
        })
        .collect();
    let fields: Vec<_> = plan
        .fields
        .iter()
        .map(|f| (plan.str(f.name), f.ty.0))
        .collect();
    println!("{}", json!({"op":"types","types":types,"fields":fields}));
    for params in [
        vec![],
        vec![0, 1, 2, 3, 4, 5],
        vec![6, 7, 8, 9, 12, 13, 16, 17],
        vec![10],
        vec![11],
    ] {
        let schema = params
            .iter()
            .map(|&ty| shape(&plan, TypesId(ty), 0))
            .collect::<Result<Vec<_>, _>>();
        println!(
            "{}",
            json!({"op":"schema","params":params,"answer":schema.ok().map(|v|json!(v).to_string())})
        );
    }
    for id in [6, 8, 12, 14, 15, 16] {
        plan.facts.list_maximum.set(false);
        let zero = zero_value(&plan, TypesId(id), 0).unwrap();
        let decode = surface_decode(&plan, TypesId(id), "v", "hud", 0).unwrap();
        let answer=format!("{{world:{},value:{zero},zero:()=>{zero},decode:v=>{decode},pending:false,failed:false,failure:null,active:null,gate:()=>false}}",quote("world"));
        println!(
            "{}",
            json!({"op":"surface","id":id,"answer":answer,"bounded":plan.facts.list_maximum.get()})
        );
    }
    let row = json!({"record":[["nested",{"option":"U64"}],["label",{"str":3}],["x","I16"]]});
    let data = |id: &str| {
        vec![
            "\"w\"".into(),
            "\"go\"".into(),
            "make(x)".into(),
            id.to_string(),
        ]
    };
    for (ty, shape) in [
        (0, json!("F16")),
        (1, json!("Bool")),
        (1, json!("U32")),
        (2, json!("Str")),
        (2, json!({"str":0})),
        (2, json!({"str":-1})),
        (3, json!(null)),
        (4, json!({"option":"I64"})),
        (4, json!("U64")),
        (5, json!({"seq":"F32"})),
        (5, json!({"array":[3,"U64"]})),
        (5, json!({"array":[3]})),
        (6, row.clone()),
        (6, json!({"record":[]})),
        (6, json!(false)),
        (7, json!({"seq":row})),
        (8, json!({"record":[["<k","Bool"],["payload",row]]})),
        (
            8,
            json!({"record":[["<k","Bool"],["payload",{"record":[["nested",{"option":"Str"}],["label","Str"],["x","U8"]]}]]}),
        ),
        (9, json!(null)),
        (10, json!(0)),
        (11, json!({"seq":"U8"})),
        (11, json!("Str")),
        (12, json!({"record":[]})),
        (13, json!({"seq":{"seq":"U16"}})),
        (14, json!({"record":[["y","U8"]]})),
        (14, json!({"record":[["x"]]})),
        (15, json!({"record":[["label","Bool"]]})),
        (99, json!("U8")),
    ] {
        send(data(&ty.to_string()), json!({"w":{"go":shape}}));
    }
    for tag in [
        "U8", "I8", "U16", "I16", "U32", "I32", "F32", "F64", "I64", "U64", "U128", "Bool",
    ] {
        let mut args = data("+0");
        args.push("req".into());
        send(args, json!({"w":{"go":tag}}));
    }
    let mut deep = json!("U8");
    for i in 1..=65 {
        deep = json!({"seq":deep});
        if i >= 64 {
            send(data("18"), json!({"w":{"go":deep}}));
        }
    }
    let doc = json!({"w":{"go":"U8"}});
    send(vec![], doc.clone());
    send(data("0"), json!({}));
    send(data("0"), json!({"w":{}}));
    for id in ["", "-1", "++0", "0 ", "4294967295", "4294967296", "01"] {
        send(data(id), doc.clone());
    }
    for (i, s) in [
        (0, "w"),
        (1, "false"),
        (1, "\"go\" "),
        (0, " \"\\u0077\""),
        (1, "\"go\"x"),
    ] {
        let mut args = data("0");
        args[i] = s.into();
        send(args, doc.clone());
    }
    let mut args = data("0");
    args.extend(["a".into(), "b".into()]);
    send(args, doc);

    // Boundaries an exhaustive kmutate sweep reached without a vector.
    // Type ids around the table size (20 rows) and around the digits.
    for id in ["18", "19", "20", "21", "/", ":", "0/", "0:", "+", "9", "10"] {
        send(data(id), json!({"w":{"go":{"seq":"U8"}}}));
    }
    // Three arguments, and five with every tag of a Number.
    let mut args = data("0");
    args.truncate(3);
    send(args, json!({"w":{"go":"U8"}}));
    for tag in [
        "U8x", "U3", "I3", "Uu8", "u8", "U80", "F8", "F16", "B8", "I", "U", "F", "F64x", "I64 ",
        "Usize", "I128", "U16", "F32 ", "X32", "I16x",
    ] {
        send(data("+0"), json!({"w":{"go":tag}}));
    }
    for shape in [json!(8), json!([8]), json!({"U8":1}), json!(true), json!(null), json!(["U8"])] {
        send(data("0"), json!({"w":{"go":shape}}));
    }
    // A String against every Str spelling, and a Bool against a Str shape.
    for shape in [
        json!({"str":18446744073709551615u64}),
        json!({"str":1.5}),
        json!({"str":"x"}),
        json!({"str":1,"x":2}),
        json!({"x":1,"str":2}),
        json!({"x":{"str":1}}),
        json!("Strx"),
        json!("str"),
        json!({"str":[1]}),
    ] {
        send(data("2"), json!({"w":{"go":shape}}));
        send(data("1"), json!({"w":{"go":shape}}));
    }
    // Names with quotes, escapes and JSON punctuation, after decoy keys
    // whose values hold the same punctuation.
    for (surface, topic) in [
        ("a\"b", "go"),
        ("a\\b", "go"),
        ("w", "g\"o"),
        ("w", "g\\o"),
        ("a]b", "go"),
        ("a}b", "g,o"),
        ("a:b", "g{o"),
        ("[", "]"),
    ] {
        let mut args = data("0");
        args[0] = serde_json::to_string(surface).unwrap();
        args[1] = serde_json::to_string(topic).unwrap();
        let mut inner = serde_json::Map::new();
        inner.insert("\"}".into(), json!({"\\":"U8"}));
        inner.insert(",:".into(), json!(["]", "}"]));
        inner.insert(topic.into(), json!("U8"));
        let mut outer = serde_json::Map::new();
        let mut decoy = serde_json::Map::new();
        decoy.insert(topic.into(), json!("Bool"));
        outer.insert("\"],".into(), Value::Object(decoy));
        outer.insert(surface.into(), Value::Object(inner));
        send(args, Value::Object(outer));
    }
    // Shapes of the wrong JSON type, siblings after the end of the looked-up
    // object or array, and lists of lists that do not collapse.
    for (id, shape) in [
        ("2", json!(["str", 3])),
        ("4", json!(["option", "U8"])),
        ("5", json!({"array":["U8"],"x":"U8"})),
        ("13", json!({"seq":{"seq":"U64"}})),
        ("13", json!({"seq":{"seq":"U8"}})),
        ("14", json!({"record":[["a","U8"]],"z":["x","U8"]})),
        ("16", json!({"record":[{"items":1},["items","Unit"]]})),
        ("16", json!({"record":[{"items":1},["items",{"seq":"U8"}],["unit",null]]})),
    ] {
        send(data(id), json!({"w":{"go":shape}}));
    }
    for (topic, doc) in [
        ("z", json!({"w":{},"z":{"go":"U8"}})),
        ("z", json!({"w":{"go":"U8"},"z":{"go":"U8"}})),
        ("go", json!({"v":{"x":"U8"},"w":{},"z":{"go":"U8"}})),
    ] {
        let mut args = data("0");
        args[1] = serde_json::to_string(topic).unwrap();
        send(args, doc);
    }
    for surface in [" \"w\"", "\"w\" ", "\"\"", "\t\"w\""] {
        let mut args = data("0");
        args[0] = surface.into();
        send(args, json!({"w":{"go":"U8"},"":{"go":"Bool"}}));
    }
    // Lookups must stop at the end of their own object or array.
    for doc in [
        // Each bundle's messages are a map, as Delivery declares them.
        json!({"a":{"go":"U8"},"w":{"z":"U8"}}),
        json!({"w":{"z":"U8"},"x":{"go":"U8"}}),
        json!({"v":{"w":{"go":"U8"}},"w":{"z":{"go":"U8"}}}),
        json!({"w":{"go":{"seq":"U8","x":1}}}),
        json!({"w":{"go":{"x":{"seq":"U8"}}}}),
        json!({"w":{"go":{"array":{"1":"U8"}}}}),
        json!({"w":{"go":{"array":[3]}}}),
        json!({"w":{"go":{"array":[]}}}),
        json!({"w":{"go":{"option":"U8","x":[1,{"option":2}]}}}),
    ] {
        send(data("5"), doc.clone());
        send(data("4"), doc);
    }
    // Record fields after decoy entries, in a different order, with
    // missing or extra fields and entries that are not pairs.
    for record in [
        json!([["x\"]","U8"],["items",{"seq":"Bool"}],["unit",null]]),
        json!([["unit",null],["items",{"seq":"Bool"}]]),
        json!([["items",{"seq":"Bool"}],["unit",null],["more","U8"]]),
        json!([["items"],["unit",null]]),
        json!([["unit",null],"items"]),
        json!([[],["unit",null]]),
        json!([["items",{"seq":"Bool"}]]),
        json!([["unit",null],["unit",null]]),
        json!([["it\\ems",{"seq":"Bool"}],["unit",null]]),
    ] {
        send(data("17"), json!({"w":{"go":{"record":record}}}));
    }
    for source in [
        "",
        "http://localhost:80",
        "http://LOCALHOST:09/x",
        "http://127.1",
        "http://127.0.0.1:8000/a",
        "http://0177.1",
        "https://0x7f000001",
        "http://127.0.0.255:65535",
        "http://128.0.0.1",
        "http://[::1]",
        "https://domain.test:443/path",
        "HTTPS://EXAMPLE.ORG:0444?x",
        "https://127.0.0.256",
        "https://foo.13",
        "https://a.b.",
        "https://a..b",
        "http://localhost:65536",
        "https://foo_bar",
        "ftp://localhost",
        "https://u:p@host",
        "https://@host",
        "https://a-1.com",
        "https://exa%6dple.com/a",
        "http://127.1.",
        "https://exa%mple.test",
        "https://%2fhost.test",
        "https://%40host",
        "https://a%2eb",
        "https://:@a.com",
        "h\nttps:\r//a\tb.com",
        "https://12345",
        "https://bücher.example",
        "https://b%C3%BCcher.example",
        "https://東京.example",
        "https://a。example",
        "https://xn--bcher-kva.example",
        "https://xn--",
        "https://xn--a.example",
        "https://a..example",
        "https://¾localhost/foo?x#y",
        "https://é.x",
        "https://😀.test",
        "https://0",
        "https://4294967296",
        "https://0xffffffff",
        "https://0.0.0.0.0",
    ] {
        println!(
            "{}",
            json!({"op":"origin","source":source,"answer":url_origin(source)})
        );
    }
    for doc in [
        json!({}),
        json!({"origin":null}),
        json!({"origins":[]}),
        json!({"origins":false}),
        json!({"origins":["https://x","https://x","http://localhost"]}),
        json!({"origin":"https://x","origins":["https://x"]}),
        json!({"origin":"https://x"}),
        json!({"origin":"https://X"}),
        json!({"origin":"https://x/a"}),
        json!({"origins":[false]}),
        json!({"origin":"http://127.0.0.1:8080"}),
        json!({"origin":"http://example.org"}),
    ] {
        let (form, entries): (u8, &[Value]) = match (doc.get("origin"), doc.get("origins")) {
            (Some(v), None) => (1, std::slice::from_ref(v)),
            (None, Some(Value::Array(v))) => (2, v),
            _ => (3, &[]),
        };
        let entries: Vec<_> = entries.iter().map(|v| v.as_str().unwrap_or("")).collect();
        let answer = match declared_origins(&doc) {
            Ok(_) => 0,
            Err(s) if s.starts_with("Set exactly") => -5,
            Err(_) => -6,
        };
        println!(
            "{}",
            json!({"op":"policy","form":form,"entries":entries,"answer":answer})
        );
    }
    for live in [false, true] {
        for bound in [false, true] {
            for count in [0, 1, 3] {
                let mut entries = vec!["https://z", "http://localhost", "https://z"];
                entries.truncate(count);
                entries.extend(["https://a", "https://z"]);
                let mut origins: BTreeSet<_> =
                    entries[..count].iter().map(|s| s.to_string()).collect();
                if bound {
                    origins.extend(entries[count..].iter().map(|s| s.to_string()));
                }
                let mut assets = BTreeMap::new();
                let answer = Previews { origins, live }.document_head(&mut assets);
                assert_eq!(
                    assets.contains_key("exact-preview.mjs"),
                    live && !answer.is_empty()
                );
                println!(
                    "{}",
                    json!({"op":"head","live":live,"bound":bound,"literals":count,"entries":entries,"answer":answer})
                );
            }
        }
    }
    // Insertions that shift two earlier origins, and every order of three.
    for entries in [
        ["https://c", "https://b", "https://a"],
        ["https://b", "https://c", "https://a"],
        ["https://a", "https://c", "https://b"],
        ["https://c", "https://a", "https://b"],
    ] {
        let origins: BTreeSet<_> = entries.iter().map(|s| s.to_string()).collect();
        let answer = Previews { origins, live: false }.document_head(&mut BTreeMap::new());
        println!(
            "{}",
            json!({"op":"head","live":false,"bound":false,"literals":3,"entries":entries,"answer":answer})
        );
    }
    // modules.rs:72, :224 and :243-255 over grant lines, loader ids and the
    // grants local providers declare.
    let lines = vec!["clipboard.write", "media.microphone x", "  camera  ", "", "clipboard.writex",
                     "\u{3000}clipboard.write\u{3000}arg", "\u{85}media.microphone", "camera", "a\u{a0}b"];
    for (lines, ids, local) in [
        (lines.clone(), vec!["app"], vec![]),
        (lines.clone(), vec!["local/one"], vec!["media.microphone", "camera"]),
        (lines.clone(), vec!["keyboard", "local/one"], vec!["camera"]),
        (lines.clone(), vec!["local/one", "local/two"], vec!["clipboard.write", "a"]),
        (lines.clone(), vec![], vec![]),
        (vec![], vec!["local/one"], vec!["camera"]),
        (vec!["camera", "camera"], vec!["local/x"], vec!["camera"]),
        (vec!["x"], vec!["loca/x", "local"], vec![]),
    ] {
        let manifest = json!({"grants": lines});
        let clipboard = grant_lines(&manifest)
            .any(|line| line.split_whitespace().next() == Some("clipboard.write"));
        let local_runtime = ids.iter().any(|id| id.starts_with("local/"));
        let local_grants: BTreeSet<&str> = local.iter().copied().collect();
        let app_grants = ids.iter().any(|id| !id.starts_with("local/"));
        let grants = grant_lines(&manifest)
            .filter(|line| {
                app_grants
                    || line
                        .split_whitespace()
                        .next()
                        .is_some_and(|name| local_grants.contains(name))
            })
            .collect::<Vec<_>>()
            .join("\n");
        println!(
            "{}",
            json!({"op":"grants","lines":lines,"ids":ids,"local":local,"clipboard":clipboard,"local_runtime":local_runtime,"answer":grants})
        );
    }
    // local.rs:68-114, the provider metadata checks in the reference's order.
    // Codes are the adapter's (adapter/exports.rs): -5 outputs, -9-i missing
    // required export i, -6 roster, -7 imports, -8 reserved __exact.
    let export_sets: [&[&str]; 8] = [&[], &["implementation"], &["a", "b"], &["a"], &["b"],
        &["roster", "a", "b"], &["__exact", "implementation"], &["implementation", "roster"]];
    let mut cases = vec![(0u32, &["implementation"][..], &["a"][..], false, 0u32), (2, &["implementation"][..], &[][..], false, 0)];
    for exports in export_sets {
        for required in [&[][..], &["a", "b"][..]] {
            for views in [false, true] {
                for imports in [0, 1] {
                    cases.push((1, exports, required, views, imports));
                }
            }
        }
    }
    for (outputs, exports, required, views, imports) in cases {
        let has = |name: &str| exports.iter().any(|v| *v == name);
        let answer = (|| {
            if outputs != 1 {
                return -5i64;
            }
            if !has("implementation") {
                for (i, name) in required.iter().enumerate() {
                    if !has(name) {
                        return -9 - i as i64;
                    }
                }
            }
            if views && !has("roster") {
                return -6;
            }
            if imports != 0 {
                return -7;
            }
            if has("__exact") {
                return -8;
            }
            0
        })();
        println!(
            "{}",
            json!({"op":"exports","outputs":outputs,"exports":exports,"required":required,"views":views,"imports":imports,"answer":answer})
        );
    }
    // local.rs:145-147, the published provider and its digest address.
    for (slug, code, api) in [("one", "export default 1", "{}"), ("x-y", "", "{\"ops\":{}}"),
                              ("z", "const s='\u{2028}</script>';", "{\"grants\":[\"a\"]}")] {
        use sha2::{Digest, Sha256};
        let bytes = format!("{code}\nexport const __exact = {api};\n");
        let digest = Sha256::digest(bytes.as_bytes());
        let name = format!("exact-pkg/local/{slug}/{digest:x}.mjs");
        println!(
            "{}",
            json!({"op":"bundle","slug":slug,"code":code,"api":api,"bytes":bytes,"answer":name})
        );
    }
    // local.rs:174-177, a module resource row.
    for (initial, gate, call, decode, name) in [
        ("null", "()=>true", "\"m\",\"op\",[]", "v", "local/one.read"),
        ("{a:1}", "g", "c", "(v=>v)(v)", "a</script>\u{2028}\"b"),
        ("", "", "x", "", ""),
    ] {
        let answer = format!(
            "{{value:{initial},pending:false,failed:false,failure:null,active:null,gate:{gate},request:()=>moduleRequest({call}),decode:v=>{decode},source:{},origin:'module'}}",
            quote(name)
        );
        println!(
            "{}",
            json!({"op":"row","initial":initial,"gate":gate,"call":call,"decode":decode,"name":name,"answer":answer})
        );
    }
    // local.rs:225-238, a handler with or without a view event.
    for (present, press, name, schema) in [
        (false, "f", "", "[]"),
        (true, "f", "changed", "[\"string\"]"),
        (true, "g(1)", "a</script>\"", "[[\"record\",[[\"x\",\"</script>\"]]],null]"),
        (true, "", "", "[]"),
    ] {
        let answer = if present {
            let escaped = sanitize::escape_inline_script(schema);
            format!("Object.assign({press},{{moduleEvent:{},moduleArgs:{escaped}}})", quote(name))
        } else {
            press.to_string()
        };
        println!(
            "{}",
            json!({"op":"handler","present":present,"press":press,"name":name,"schema":schema,"answer":answer})
        );
    }
    // preview.rs managed over node type, handler count, literal src and sandbox.
    for webview in [0u8, 1] {
        for handlers in [0u32, 2] {
            for src in [None, Some("https://a")] {
                for sandbox in [None, Some(""), Some("allow-same-origin"), Some("allow-scripts"),
                                Some("allow-scripts\tallow-same-origin"), Some("allow-same-originx"),
                                Some("\u{c}allow-same-origin")] {
                    let plan = managed::Plan { src, sandbox };
                    let node = managed::NodesRow { node_type: webview, handlers: managed::Handlers { len: handlers } };
                    println!(
                        "{}",
                        json!({"op":"managed","webview":webview,"handlers":handlers,"literal":src.is_some(),
                               "sandbox":sandbox.unwrap_or(""),"answer":managed::managed(&plan, &node)})
                    );
                }
            }
        }
    }
    for local in [false, true] {
        let mut answer = select_template(include_str!("modules.js"), "local", local);
        if local {
            answer.insert_str(0, &format!("{}\n", sanitize::href_runtime_js(&[])));
        }
        println!("{}", json!({"op":"host","local":local,"answer":answer}));
    }
    for (routed, views) in [(false, true), (true, true), (false, false)] {
        let mut loaders = BTreeMap::new();
        loaders.insert("app".into(), "exact-app-modules/index.js".into());
        loaders.insert("keyboard".into(), "exact-pkg/keyboard/keyboard.mjs".into());
        loaders.insert(
            "local/one".into(),
            format!("exact-pkg/local/one/{}.mjs", "0123456789abcdef".repeat(4)),
        );
        let modules = runtime::Modules {
            loaders,
            configs: BTreeMap::from([("app".into(), json!({"x":"</script>"}))]),
            views: if views {
                BTreeMap::from([("map-view".into(), ("app".into(), "map-view".into()))])
            } else {
                BTreeMap::new()
            },
            grants: "clipboard.write\nmedia.microphone".into(),
        };
        let plan = runtime::Plan {
            facts: runtime::Facts { modules },
            routes: vec![(); routed as usize],
        };
        let answer = runtime::runtime(
            &plan,
            &census::Census {
                embed: None,
                fragment: None,
            },
        );
        let m = &plan.facts.modules;
        println!(
            "{}",
            json!({"op":"runtime","routed":routed,"loaders":m.loaders,"configs":json!(m.configs).to_string(),
                               "views":json!(m.views).to_string(),"grants":m.grants,"answer":answer})
        );
    }
    for mask in [0, 1, 2, 4, 8, 16, 32, 63] {
        let mut js = include_str!("world-mount.js").to_string();
        for (bit, flag) in ["metrics", "scale", "shortcuts", "late", "frames", "send"]
            .iter()
            .enumerate()
        {
            js = select_template(&js, flag, mask & (1 << bit) != 0);
        }
        if mask & 32 != 0 {
            js.push_str(include_str!("world-send.js"));
        }
        let answer: String = js.lines().map(str::trim).collect();
        println!("{}", json!({"op":"mount","mask":mask,"answer":answer}));
    }
    for cursor in [false, true] {
        let src = select_template(include_str!("world.js"), "bundle", false);
        let answer: String = select_template(&src, "cursor", cursor)
            .lines()
            .map(str::trim)
            .collect();
        println!("{}", json!({"op":"world","cursor":cursor,"answer":answer}));
    }
    // world.rs runtime with a bundle table: the same template steps.
    for (bundles, mask, cursor) in [
        (vec![("a", "/worlds/a/embed.mjs")], 0u32, false),
        (vec![("a", "/worlds/a/embed.mjs"), ("b\"</script>", "/worlds/b/bridge.json")], 63, true),
        (vec![("b", "x.json"), ("c", "/y.jso")], 5, false),
        (vec![("z", "json")], 2, true),
        (vec![("z", ".json")], 8, false),
        (vec![("y", "a.JSON"), ("z", "")], 16, false),
        (vec![("x", "a\u{2028}"), ("y", "b.json"), ("z", "c")], 32, true),
    ] {
        let bundles: BTreeMap<&str, &str> = bundles.into_iter().collect();
        let names: Vec<_> = bundles
            .iter()
            .map(|(name, url)| format!("[{},{}]", quote(name), quote(url)))
            .collect();
        let mut js = format!("const gameBundles=new Map([{}]);", names.join(","));
        let flag = |bit: u32| mask & (1 << bit) != 0;
        let mount = select_template(include_str!("world-mount.js"), "metrics", flag(0));
        let mount = select_template(&mount, "scale", flag(1));
        let mount = select_template(&mount, "shortcuts", flag(2));
        let mount = select_template(&mount, "late", bundles.values().any(|u| u.ends_with(".json")));
        let mount = select_template(&mount, "frames", flag(4));
        js.push_str(&select_template(&mount, "send", flag(5)));
        if flag(5) {
            js.push_str(include_str!("world-send.js"));
        }
        let world = select_template(include_str!("world.js"), "bundle", true);
        js.push_str(&select_template(&world, "cursor", cursor));
        let answer: String = js.lines().map(str::trim).collect();
        println!(
            "{}",
            json!({"op":"worlds","bundles":bundles,"mask":mask,"cursor":cursor,"answer":answer})
        );
    }
    println!(
        "{}",
        json!({"op":"asset","answer":include_str!("preview.js")})
    );
    let files = BTreeMap::from([
        (
            "embed.mjs".to_string(),
            b"export { mount } from './chunks/game.mjs'".to_vec(),
        ),
        ("chunks/game.mjs".to_string(), b"first".to_vec()),
        (
            "bridge.json".to_string(),
            br#"{"files":["embed.mjs","chunks/game.mjs","bridge.json"]}"#.to_vec(),
        ),
    ]);
    println!(
        "{}",
        json!({"op":"digest","files":files,"answer":witness::canonical_artifact_digest(&files)})
    );

    // Audit controls. Use an empty Record so a dropped array check can change
    // the diagnostic even when there are no fields to project.
    for shape in [
        json!({}),
        json!([]),
        json!(null),
        json!(0),
        json!("x"),
        json!([["x", "U8"]]),
    ] {
        send(data("12"), json!({"w":{"go":{"record":shape}}}));
    }
    for pad in [" ", "\t", "\n", "\r", "\t\n\r ", "\u{b}", "\u{0}"] {
        for which in 0..2 {
            let mut args = data("0");
            args[which] = format!("{pad}{}{pad}", args[which]);
            send(args, json!({"w":{"go":"U8"}}));
        }
    }
    for id in ["0", "1", "12", "invalid", "4294967296"] {
        for n in 4..=6 {
            let mut args = data(id);
            args.extend(["req".into(), "extra".into()]);
            args.truncate(n);
            send(args, json!({"w":{"go":"U8"}}));
        }
    }
    for source in [
        "https://مثال.example",
        "https://हिन्दी.example",
        "https://عربي.example",
        "https://नमस्ते.example",
        "https://مثال1.example",
        "https://اa.example",
        "https://aا.example",
        "https://िह.example",
        "https://1.مثال.example",
        "https://क.example",
        "https://हिन्दी.भारत",
        "https://مثال.عربي",
        "https://xn--z.example",
        "https://ا-.example",
        "https://ءa.example",
        "https://¤.example",
        "https://08",
        "https://07",
        "https://127.0.08.1",
        "https://127.0.07.1",
        // Credentials: only an empty username and no password pass.
        "https://@a.test",
        "https://:@a.test",
        "https://u@a.test",
        "https://:p@a.test",
        "https://u:@a.test",
        "https://::@a.test",
        "https://@@a.test",
        "https://a.test/x@y",
        "https://a.test\\x@y",
        "https://a.test?x@y",
        "https://a.test#x@y",
        "https:@a.test",
        "https:///:@a.test",
        // Loopback: HTTP needs localhost or an address in 127/8.
        "http://localhost",
        "http://LOCALHOST:80",
        "http://localhost:81",
        "http://localhost.test",
        "http://xlocalhost",
        "http://127.0.0.1",
        "http://127.255.255.255:8080",
        "http://126.255.255.255",
        "http://128.0.0.1",
        "http://2130706433",
        "http://0x7f.1",
        "http://1.127.0.0",
        "http://a.test",
        "https://1.2.3.4:443",
        "https://1.2.3.4:444",
        // DNS labels after the URL parser.
        "https://a_b.test",
        "https://a-b.test",
        "https://a.test.",
        "https://a..test",
        "https://[::1]",
        "https://xn--mgbh0fb.example",
        "https://XN--MGBH0FB.EXAMPLE",
        "https://a\u{200d}b.test",
        "https://\u{915}\u{94d}\u{200d}.test",
        "https://\u{627}\u{200c}\u{628}.test",
        "https://\u{301}a.test",
        "https://\u{fdfa}.test",
        "https://\u{ff21}\u{ff0e}\u{ff42}",
        "https://a\u{ad}b.test",
        "https://\u{5d0}1.test",
        "https://1\u{5d0}.test",
        "https://\u{5d0}\u{661}\u{6f1}.test",
        // Boundaries an exhaustive kmutate sweep of preview.lsrk reached.
        " https://a",
        "https://a ",
        "\u{1}https://a\u{1f}",
        "\u{0}http://localhost\u{0}",
        "!https://a",
        "https://a!",
        "https://_9",
        "https://a._9",
        "http://127.0.0.10",
        "http://127.0.0.9",
        "https://10.0.0.0",
        "https:u@a",
        "https:\\u@a",
        "https:/\\u@a",
        "https:///u@a",
        "https:////u@a",
        "https:",
        "https://a/x@b",
        "https://.a",
        "https://a{",
        "https://a`b",
        "https://a\u{7f}",
        "https://lo\tcal\u{8}host",
        "https://lo\ncal\u{8}host",
        "http://local\rhost",
        "http://local\thost",
        "http://local\nhost",
        "http://local\u{b}host",
        "http://local\u{c}host",
        "http://local\u{e}host",
        "http://localhost\t",
        " \thttp://localhost\n ",
        "https://a\u{8}\n",
        "https://u\t@a",
        "https://\t@a",
        "https://:\n@a",
    ] {
        println!(
            "{}",
            json!({"op":"origin","source":source,"answer":url_origin(source)})
        );
    }
    // modules/web walks: sorting, dot names, nesting, links and refusals.
    walk_tree(0, &[], false);
    walk_tree(1, &[("b.js", "b"), ("a.js", "a"), (".hidden", "h"), ("sub/c.js", "c"), ("sub/.x/y.js", "y"),
                   ("a-b.js", "ab"), ("a/z.js", "z"), ("a/y/x.js", "x")], true);
    let many: Vec<(String, &str)> = ["f07", "f00", "f11", "F", "_", "0", "~", "f03", "f10", "f01", "f05", "\u{e9}.js",
        "f02", "f09", "f04", "f06", "f08", "a.b", "a", "ab", "aa", "b"]
        .iter().map(|n| (n.to_string(), "x")).collect();
    let many: Vec<(&str, &str)> = many.iter().map(|(n, w)| (n.as_str(), *w)).collect();
    walk_tree(2, &many, true);
    walk_tree(3, &many, false);
    walk_tree(4, &[("a/b/c/d/e.js", "e"), ("a/b/c/d/.f", "f"), ("a/b/z", "z"), ("a/a", "a")], false);
    walk_tree(5, &[("a.js", "a"), ("sub/link.js", "link:../a.js"), ("sub/z.js", "z")], true);
    walk_tree(6, &[("a.js", "a"), ("z/link.js", "link:../../../outside.js")], false);
    walk_tree(7, &[("a.js", "a"), ("broken.js", "link:missing.js"), ("c.js", "c")], false);
    walk_tree(8, &[("d", "dir"), ("e/f", "dir"), ("g.js", "")], true);
    walk_tree(9, &[("lib", "link:sub"), ("sub/x.js", "x")], false);
    // frame_origin over every sandbox token class, handler list, source tag
    // and declaration, with the three refusals that precede them.
    let sandboxes = [
        None,
        Some(""),
        Some("allow-scripts"),
        Some("allow-forms"),
        Some("allow-same-origin"),
        Some("allow-scripts allow-same-origin"),
        Some("allow-forms allow-same-origin"),
        Some("allow-scripts\u{c}allow-forms\rallow-same-origin"),
        Some(" allow-scripts\tallow-same-origin\n"),
        Some("allow-popups"),
        Some("allow-scripts\u{b}allow-same-origin"),
    ];
    let handlers: [&[u8]; 6] = [&[], &[0], &[1], &[2], &[0, 1], &[1, 2]];
    let sources = ["https://a", "https://b", "http://localhost", "http://x", "https://u@a"];
    let declared = BTreeSet::from(["https://a".to_owned(), "http://localhost".to_owned()]);
    let mut cases = vec![(false, false, 2u8, 0usize, Some("allow-scripts"), 0usize, true)];
    cases.push((true, true, 2, 0, Some(""), 0, true));
    cases.push((true, true, 0, 0, None, 3, false));
    for kind in 0..3u8 {
        for (s, sandbox) in sandboxes.iter().enumerate() {
            for h in 0..handlers.len() {
                for d in [false, true] {
                    let src = if kind == 2 { (s + h + d as usize) % sources.len() } else { 0 };
                    cases.push((true, false, kind, src, *sandbox, h, d));
                }
            }
        }
    }
    for (standalone, partition, kind, src, sandbox, h, d) in cases {
        let p = admit::Plan { partition, kind, src: sources[src], sandbox };
        let n = admit::NodesRow { handlers: handlers[h].to_vec() };
        let answer = match admit::answer(&p, &n, d.then_some(&declared), standalone) {
            Ok(None) => json!(0),
            Ok(Some(origin)) => json!(origin),
            Err(e) => json!(e),
        };
        println!(
            "{}",
            json!({"op":"admit","standalone":standalone,"partition":partition,"kind":kind,"src":sources[src],
                   "sandbox":sandbox,"handlers":handlers[h],"declared":d,"answer":answer})
        );
    }
}
