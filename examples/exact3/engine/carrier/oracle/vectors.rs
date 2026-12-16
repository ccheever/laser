use exact_data_seam::{DataError, DataSource, Value};
use exact_engine_api::{CallFailureKind, Reply};
use exact_engine_carrier::Adapter;

struct Probe;
impl DataSource for Probe {
    fn query(&mut self, name: &str, args: &[Value]) -> Result<Value, DataError> {
        match name {
            "echo" | "print" => Ok(Value::list(args.to_vec())),
            "error" => Err(DataError::Unavailable("no line today".into())),
            "panic" => panic!("the probe panics"),
            "bad" => Err(DataError::BadArguments("bad".into())),
            _ => Err(DataError::UnknownSource(name.into())),
        }
    }
}
fn main() {
    let empty = tempfile::tempdir().unwrap();
    assert!(exact_engine_carrier::built_drawing(empty.path()).is_err());
    wire();
    // The build-failure tail, artifact filter and generated main, each
    // computed with the expression in src/build.rs.
    for (i, said) in ["", "abc", "a\r", "a\r\nb\r\n", "\n", "x\n\n", "a\rb\r\nc"].into_iter().enumerate() {
        let tail: Vec<&str> = said.lines().rev().take(20).collect();
        let tail: Vec<&str> = tail.into_iter().rev().collect();
        let text = format!("the data crate did not build:\n{}", tail.join("\n"));
        println!(
            "pub fn test_ec_stderr_tail_{i}() -> bool:\n\treturn ec_stderr_test(s: {}, expected: {})",
            lit(said.as_bytes()),
            lit(text.as_bytes())
        );
    }
    for (i, line) in [
        r#"{"reason":"build-script-executed","target":{"name":"exact-carrier"},"executable":"/x"}"#,
        r#"{"reason":"compiler-artifact","target":{"name":"other"},"executable":"/x"}"#,
        r#"{"reason":"compiler-artifact","target":{"name":"exact-carrier"},"executable":null}"#,
        r#"{"reason":"compiler-artifact","target":{"name":"exact-carrier"},"executable":"/a\u00e9\n"}"#,
    ]
    .into_iter()
    .enumerate()
    {
        let found = serde_json::from_str::<serde_json::Value>(line)
            .ok()
            .filter(|artifact| {
                artifact["reason"] == "compiler-artifact"
                    && artifact["target"]["name"] == "exact-carrier"
            })
            .and_then(|artifact| artifact["executable"].as_str().map(String::from));
        println!(
            "pub fn test_ec_artifact_filter_{i}() -> bool:\n\treturn ec_artifact_test(s: {}, found: {}, expected: {})",
            lit(line.as_bytes()),
            found.is_some(),
            lit(found.unwrap_or_default().as_bytes())
        );
    }
    for (i, (drawing, source)) in [(false, "Data"), (true, "Data::new()")].into_iter().enumerate() {
        let serve = if drawing { "serve_drawing" } else { "serve" };
        let text = format!("fn main() {{\n    exact_engine_carrier::{serve}(app_data::{source});\n}}\n");
        println!(
            "pub fn test_ec_main_source_{i}() -> bool:\n\treturn ec_main_test(drawing: {drawing}, source: {}, expected: {})",
            lit(source.as_bytes()),
            lit(text.as_bytes())
        );
    }
    // Reply classification recorded from serde: 0 refused, 2 success,
    // 3..5 failure kinds, 6 a foreign Reply variant.
    for (i, line) in [
        r#"{"key":1}"#,
        r#"{"key":1,"reply":{"Called":{"Err":{"kind":"Nope","message":"m"}}}}"#,
        r#"{"key":1,"reply":{"Called":{"Err":{"kind":"BadArguments","message":"m"}}}}"#,
        r#"{"key":1,"reply":{"Called":{"Err":{"kind":"UnknownSource","message":"m"}}}}"#,
        r#"{"key":1,"reply":{"Called":{"Err":["Nope","m"]}}}"#,
        r#"[1,{"Called":{"Err":["Unavailable","m"]}}]"#,
        r#"{"key":1,"reply":"Called"}"#,
        r#"{"key":1,"reply":0}"#,
        // serde_json requires four hex digits after \u; a leading + is not one.
        r#"{"key":1,"reply":{"Called":{"Err":{"kind":"BadArguments","message":"\u+041"}}}}"#,
        r#"{"key":1,"reply":{"Called":{"Err":{"kind":"BadArguments","message":"\u0041"}}}}"#,
        r#"{"k\u+065y":1,"reply":{"Called":{"Err":{"kind":"BadArguments","message":"m"}}}}"#,
        r#"{"key":1,"x":"\u+041","reply":{"Called":{"Err":{"kind":"BadArguments","message":"m"}}}}"#,
    ]
    .into_iter()
    .enumerate()
    {
        let (tag, text, data) = match serde_json::from_str::<exact_engine_carrier::Answered>(line) {
            Err(_) => (0, String::new(), vec![]),
            Ok(a) => match a.reply {
                Reply::Called(Ok(d)) => (2, String::new(), d),
                Reply::Called(Err(e)) => (
                    match e.kind {
                        CallFailureKind::UnknownSource => 3,
                        CallFailureKind::BadArguments => 4,
                        CallFailureKind::Unavailable => 5,
                    },
                    e.message,
                    vec![],
                ),
                _ => (6, String::new(), vec![]),
            },
        };
        let key = if tag == 0 { 0 } else { 1 };
        println!(
            "pub fn test_ec_reply_kind_{i}() -> bool:\n\treturn ec_check(line: {}, reply: true, key: {key}, tag: {tag}, text: {}, data: {})",
            lit(line.as_bytes()),
            lit(text.as_bytes()),
            lit(&data)
        );
    }
    for depth in [126, 127, 128, 256] {
        let extra = format!("{}0{}", "[".repeat(depth), "]".repeat(depth));
        let call = format!(r#"{{"key":1,"source":"s","args":[],"extra":{extra}}}"#);
        let reply = format!(r#"{{"key":1,"reply":{{"Called":{{"Ok":[]}}}},"extra":{extra}}}"#);
        let _: Asked = serde_json::from_str(&call).unwrap();
        let _: exact_engine_carrier::Answered = serde_json::from_str(&reply).unwrap();
        println!("pub fn test_ec_asked_{depth}() -> bool:\n\treturn ec_check(line: {}, reply: false, key: 1, tag: 1, text: b\"s\", data: b\"\")",lit(call.as_bytes()));
        println!("pub fn test_ec_answered_{depth}() -> bool:\n\treturn ec_check(line: {}, reply: true, key: 1, tag: 2, text: b\"\", data: b\"\")",lit(reply.as_bytes()));
    }
    let root = format!("/{}", "a".repeat(200));
    let mut manifest = String::from("[patch.crates-io]\n");
    for i in 0..120 {
        manifest += &format!("p{i} = {{ path = \"x\" }}\n");
    }
    let expanded = exact_engine_carrier::patches(&manifest, std::path::Path::new(&root)).unwrap();
    assert_eq!(expanded.matches(&root).count(), 120);
    println!(
        "// 120 expanded patches SHA256 {:x}",
        Sha256::digest(expanded.as_bytes())
    );
    // Patch text as toml 1.2.3 writes it: key and string encodings,
    // path joining and the refusals the adapter names.
    for (i, manifest) in [
        r#"[patch.crates-io]
"x" = { path = "p" }
"a b" = { path = "/abs" }
'a"b' = { path = "" }
"a'b\"" = { version = "1" }
"t\tb" = { path = "q" }
"\u0001" = { path = "q" }
"" = { path = "q" }
"雪" = { path = "q" }"#,
        r#"[patch.crates-io]
s1 = "plain"
s2 = "with space: /x.y-z_0"
s3 = 'a\b'
s4 = '''a\b'c'''
s5 = "line\nbreak"
s6 = 'q"'
s7 = "q\"'"
s8 = "\u0001\u007f\u001f"
s9 = "t\tb"
t1 = '''a\b
c'''
t2 = "''' \\"
t3 = "\"\"\"x"
t4 = "x\"\"\"\n\b\f\r"
n = 1
b = true
f = 1.5"#,
        r#"[patch.crates-io.p]
path = 'a\b'
[patch.crates-io.q]
path = "line\nx"
[patch.crates-io.r]
path = "雪/x y"
[patch.crates-io.s]
path = "q'\""
git = 'u'"#,
        "[patch.crates-io]\nx={path=1}",
        "patch.crates-io=1",
        "[patch.crates-io]\n[patch.crates-io]",
        "[patch.crates-io]\nx={version='1',path='lib'}\ny={git='repo'}\n[profile]\n",
        r#"[patch.crates-io]
a0 = "\u001A\u000B"
"a\\b" = "a\"\"b'"
"q\"\u0001" = "x"
z9 = { path = "a\"\"b'" }"#,
        "[[patch.crates-io.x]]\npath='p'\n[[patch.crates-io.x]]\nv='1'",
        "[patch.crates-io]\nx={path='p',features=['a', \"b\"],e=[]}",
        "[patch.crates-io]\nx={path='p',n=1_000,f=1.50,g=-0.0,h=1e3,d=1979-05-27,t=07:32:00,o=1979-05-27T07:32:00Z,b=false}",
        "[patch.crates-io.x]\npath='p'\n[patch.crates-io.x.sub]\na=1\n[patch.crates-io.x.sub.deep]\nb='c'",
        "[patch.crates-io]\nx=[1,2]\ny=0x1f\nz=+5\nw=inf\nv=nan",
        "[patch.crates-io]\nx={path='p',sub={a=1,b={c='d'}},arr=[{a=1},{b=2}]}",
        "[patch.crates-io]\nf=[1e300,5e-324,0.1,-1.5,1e15,123456789.0,1e16,2.5e-7,inf,-inf,nan,-nan,+nan,+0.0,1_0.0_1,4503599627370497.0]",
        "[patch.crates-io]\ni=[-9223372036854775808,9223372036854775807,0x7fffffffffffffff,0o17,0b101,-0,+1_000]",
        "[patch.crates-io]\nd=[1979-05-27 07:32:00.999999-07:00,1979-05-27t07:32:00z,1979-05-27 07:32:00,07:32:00.000,1979-05-27T07:32:00.123456789123+00:00,1979-05-27T00:00:00-00:00,0001-01-01,07:32:00.5,1979-05-27T07:32Z,07:32,9999-12-31T23:59:59.000000001+14:00]",
        "[patch.crates-io]\nd=23:59:60",
        "[patch.crates-io]\nd=07:32:00.5+05:30",
        "[patch.crates-io]\na={}\nb=[{c=1},2]\nd=[[{e=1}]]\ne={f=[{g=1}]}",
        r#"[patch.crates-io]
q = "\"\"\"a\"'"
r = "a\"'\"\"\"""#,
        "[patch.crates-io]\nAZ = 1\n\"a\\nb\" = 2\n\"q\\\"\\u001F\" = 3\n\"A\\u001F\" = 4",
        "[patch.crates-io]\na=[[1,2],[],[[]],[{a=1},2],[{}],{},[{x=[{y=1}]}]]\nb={}\nc={a={}}",
        "[patch.crates-io]\nx=[{path='a'},{path='b',t={u=1}}]\n[patch.crates-io.y]\n[patch.crates-io.z.q]\n[patch.crates-io.w]\nv=1\n[patch.crates-io.w.e]",
        "[[patch.crates-io.x]]\n[[patch.crates-io.x]]\na.b.c=1\n[[patch.crates-io.x.n]]\nm=[{k=1}]\n[patch.crates-io.x.n.o]\np=2",
        "patch.crates-io.x = { path = 'a', 'q r' = { \"s\\t\" = [1] } }\npatch.crates-io.'雪'.path = '/z'",
        // A lone U+001F beside a double quote: toml_writer needs a basic string.
        "[patch.crates-io]\ns = \"\\\"\\u001F\"\nt = \"\\u001F\"",
        // Refusals: toml's Display, with line, column, excerpt and caret.
        "[patch.crates-io]\nx = \"unterminated",
        "[patch.crates-io]\nx = 1\nx = 2",
        "[patch.crates-io]\n雪雪 = { path = 'p' } junk",
        "[patch.crates-io]\nx = \"\\q\"",
        "[patch.crates-io]\nx = 1.5\nx.y = 2",
        "[patch.crates-io]\r\nx = [1,\r\n2,,]",
        "a = 1\n[a]\n",
        "[patch.crates-io]\nx = 1979-02-29",
        "[patch.crates-io]\nx = 99999999999999999999",
        "[[patch]]\n[patch.crates-io]",
        "[patch.crates-io]\nx = { a = 1, }",
        "",
        "\n\n\n\n\n\n\n\n\n[patch.crates-io\n",
    ]
    .iter()
    .enumerate()
    {
        let (text, error) = match exact_engine_carrier::patches(manifest, std::path::Path::new("/t")) {
            Ok(text) => (text, "0"),
            Err(e) if e == "Cargo patch paths must be strings" => (String::new(), "STYLE_BAD-1"),
            Err(e) if e == "Cargo requires a table for crates.io patches" => (String::new(), "STYLE_BAD-2"),
            // Any other refusal carries Rust's text, which K must write.
            Err(e) if e.ends_with(": path contains invalid UTF-8 characters") => (e, "STYLE_BAD-7"),
            Err(e) => (e, "STYLE_BAD"),
        };
        println!("pub fn test_ec_patch_text_{i}() -> bool:\n\treturn ec_cargo_test(s: {}, mode: 2, expected: {}, error: {error})",lit(manifest.as_bytes()),lit(text.as_bytes()));
    }
    // Path::join under roots with and without a trailing separator, an
    // empty and a relative root, and a root that is not UTF-8.
    for (i, (root, manifest)) in [
        (&b"/t/"[..], "[patch.crates-io]\nx={path='p'}\ny={path='/abs'}\nz={path=''}\ns=\"a''b\\\\\""),
        (b"", "[patch.crates-io]\nx={path='p'}\ny={path='/abs'}\nz={path=''}\ns=\"a''b\\\\\""),
        (b"r", "[patch.crates-io]\nx={path='p'}\ny={path='/abs'}\nz={path=''}\ns=\"a''b\\\\\""),
        (b"r/", "[patch.crates-io]\nx={path='p'}\ny={path='/abs'}\nz={path=''}\ns=\"a''b\\\\\""),
        (b"/\xff", "[patch.crates-io]\nx={path='p'}\ny={path='/abs'}\nz={path=''}\ns=\"a''b\\\\\""),
        (b"/\xff", "[patch.crates-io]\na={path='p'}\nb={path=1}"),
        (b"/\xff", "[patch.crates-io]\na={path='/p'}\nb={path=1}"),
    ]
    .into_iter()
    .enumerate()
    {
        use std::os::unix::ffi::OsStrExt;
        let tree = std::path::Path::new(std::ffi::OsStr::from_bytes(root));
        let (text, error) = match exact_engine_carrier::patches(manifest, tree) {
            Ok(text) => (text, "0"),
            Err(e) if e == "Cargo patch paths must be strings" => (String::new(), "STYLE_BAD-1"),
            Err(e) if e.ends_with(": path contains invalid UTF-8 characters") => (e, "STYLE_BAD-7"),
            Err(e) => (e, "STYLE_BAD"),
        };
        println!("pub fn test_ec_patch_root_{i}() -> bool:\n\treturn ec_cargo_root_test(s: {}, root: {}, expected: {}, error: {error})",lit(manifest.as_bytes()),lit(root),lit(text.as_bytes()));
    }
    // Path::display shows bytes that are not UTF-8 as from_utf8_lossy does.
    for (i, bytes) in [
        &b"a\xf0\x9f"[..], b"\xf0\x9f\x98", b"\xed\xa0\x80", b"\xc0\xaf", b"\xe0\x80x",
        b"\xf4\x90\x80\x80", b"\xe9\x9b\xaa\xff", b"", b"ok", b"\x80\x80\x80", b"\xf0\x9f\x98\x80\xf0",
        b"\xe1\x80", b"\xf5x", b"\xef\xbf\xbd",
    ]
    .into_iter()
    .enumerate()
    {
        println!("pub fn test_ec_lossy_{i}() -> bool:\n\treturn ec_lossy_test(s: {}, expected: {})", lit(bytes), lit(String::from_utf8_lossy(bytes).as_bytes()));
    }
    for (i, (name, result)) in [
        ("echo", 1),
        ("error", 4),
        ("panic", 5),
        ("bad", 3),
        ("other", 2),
        ("echo", 0),
    ]
    .into_iter()
    .enumerate()
    {
        let args = if result == 0 {
            vec![]
        } else {
            Value::list(vec![Value::Number(3.)]).to_bytes()
        };
        let code = match Adapter(Probe).answer(name, &args) {
            Reply::Called(Ok(_)) => 0,
            Reply::Called(Err(e)) => match e.kind {
                CallFailureKind::UnknownSource => 1,
                CallFailureKind::BadArguments => 2,
                CallFailureKind::Unavailable => 3,
            },
            _ => unreachable!(),
        };
        println!("pub fn test_ec_answer_{i}() -> bool:\n\treturn ec_answer(list: {}, completion: {result})=={code}", result!=0);
    }
}

use exact_engine_carrier::{args_json, drawing_module, serve_on, Asked};
use sha2::{Digest, Sha256};
fn lit(s: &[u8]) -> String {
    let mut t = String::from("b\"");
    for &b in s {
        if (32..127).contains(&b) && b != 34 && b != 92 {
            t.push(b as char)
        } else {
            t.push_str(&format!("\\x{b:02x}"))
        }
    }
    t.push('"');
    t
}
fn wire() {
    for (i, bytes) in [
        vec![],
        vec![0, 1],
        vec![6, 1, 0, 0, 0],
        vec![2, 1, 0, 0, 0, 255],
        vec![3, 0],
        vec![8],
        vec![0, 0, 0, 0, 0, 0, 0, 240, 127],
        vec![5; 66],
        [vec![5; 64], vec![3]].concat(),
        [vec![5; 65], vec![3]].concat(),
        vec![0, 1, 0, 0, 0, 0, 0, 248, 127],
        vec![0, 1, 0, 0, 0, 0, 0, 240, 255],
        vec![0, 0, 0, 0, 0, 0, 0, 0, 128],
        vec![0, 0, 0, 0, 0, 0, 0, 0, 0],
        vec![6, 1, 0, 0, 4, 255],
        vec![7, 1, 0, 0, 0, 3],
        vec![2, 1, 0, 0, 0, 255, 0],
        vec![2, 0, 0, 0, 0],
        vec![6, 0, 0, 0, 0, 3],
        vec![1],
        vec![6, 1, 0, 0, 0, 1],
    ]
    .into_iter()
    .enumerate()
    {
        println!(
            "pub fn test_ec_decode_error_{i}() -> bool:\n\treturn ec_render(s: {}, expected: {})",
            lit(&bytes),
            lit(args_json(&bytes).as_bytes())
        );
    }
    let mut seed = 0x8b21u32;
    let mut args = vec![
        Value::list(vec![Value::Number(3.)]),
        Value::list(vec![]),
        Value::list(vec![Value::str("after")]),
        Value::record(vec![Value::Number(37.3947), Value::Number(-122.0763)]),
        Value::list(vec![
            Value::Bool(true),
            Value::Bool(false),
            Value::Unit,
            Value::Option(None),
            Value::str("雪\u{8}\n\""),
        ]),
    ];
    for _ in 0..8 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        args.push(Value::list(vec![
            Value::Number(seed as f64 / 1024.),
            Value::str(&format!("{seed}")),
        ]))
    }
    let tiny = f64::from_bits(1);
    args.push(Value::list(vec![Value::Number(tiny), Value::Number(-tiny)]));
    args.push(Value::list(vec![
        Value::Number(1e15 - 1.0),
        Value::Number(1e15),
        Value::Number(-1e15),
        Value::Number(-1e15 + 1.0),
    ]));
    for (i, x) in args.iter().enumerate() {
        let bytes = x.to_bytes();
        println!(
            "pub fn test_ec_args_{i}() -> bool:\n\treturn ec_render(s: {}, expected: {})",
            lit(&bytes),
            lit(args_json(&bytes).as_bytes())
        );
    }
    for (i, (key, name, idx)) in [
        (1, "echo", 0),
        (2, "error", 1),
        (3, "panic", 1),
        (4, "print", 1),
        (5, "echo", 2),
        (6, "bad", 1),
        (7, "defaultLocation", 1),
        (u64::MAX, "\\\"雪\n", 1),
        (0, "echo", 3),
    ]
    .into_iter()
    .enumerate()
    {
        let a = Asked {
            key,
            source: name.into(),
            args: args[idx].to_bytes(),
        };
        let mut input = serde_json::to_vec(&a).unwrap();
        input.push(10);
        let mut output = Vec::new();
        serve_on(Probe, input.as_slice(), &mut output);
        let (kind, data) = match Adapter(Probe).answer(name, &a.args) {
            Reply::Called(Ok(v)) => (0, v),
            Reply::Called(Err(e)) => (e.kind as u32 + 1, e.message.into_bytes()),
            _ => unreachable!(),
        };
        println!("pub fn test_ec_wire_{i}() -> bool:\n\treturn ec_wire(key: {key}, source: {}, args: {}, ask: {}, kind: {kind}, data: {}, answer: {})",lit(name.as_bytes()),lit(&a.args),lit(&input),lit(&data),lit(&output))
    }
    for (i, lib) in [
        "pub struct A;\nimpl DataSource for A {\n}",
        "impl DataSource for A {}\nimpl DataSource for B {}",
        "",
        "\u{2003}impl DataSource for Wide{}\r\n",
        "impl DataSource for First {}",
        "impl DataSource for Second {}",
    ]
    .into_iter()
    .enumerate()
    {
        let root = tempfile::tempdir().unwrap();
        let data = root.path().join("data");
        std::fs::create_dir_all(data.join("src")).unwrap();
        std::fs::write(data.join("Cargo.toml"), "[package]\nname='caltrain-data'").unwrap();
        std::fs::write(data.join("src/lib.rs"), lib).unwrap();
        let (n, expected) = match drawing_module(root.path()) {
            Ok((_, _, x)) => (1, x),
            Err(e) => (
                e.split(" for ")
                    .next()
                    .unwrap()
                    .split("DataSource ")
                    .nth(1)
                    .unwrap()
                    .split(' ')
                    .next()
                    .unwrap()
                    .parse::<u32>()
                    .unwrap(),
                String::new(),
            ),
        };
        println!(
            "pub fn test_ec_source_{i}() -> bool:\n\treturn ec_impl(lib: {}, n: {n}, expected: {})",
            lit(lib.as_bytes()),
            lit(expected.as_bytes())
        )
    }
    let mut h = Sha256::new();
    let mut lines = String::new();
    for bytes in [
        b"exact-carrier-v2".as_slice(),
        &[],
        &[1; 55],
        &[2; 64],
        &[3; 65],
    ] {
        h.update((bytes.len() as u64).to_le_bytes());
        h.update(bytes);
        lines+=&format!("\tif not ec_hash(op: 1, s: {}, edit state: st.as_mut_slice(), edit tail: buf.as_mut_slice(), edit digest: dst.as_mut_slice()): return false\n",lit(bytes))
    }
    println!("pub fn test_ec_digest() -> bool:\n\tvar st: FixedArray[u64, 9]=fixed_new()\n\tvar buf: FixedArray[u8, 64]=fixed_new()\n\tvar dst: FixedArray[u8, 32]=fixed_new()\n\tif not ec_hash(op: 0, s: b\"\", edit state: st.as_mut_slice(), edit tail: buf.as_mut_slice(), edit digest: dst.as_mut_slice()): return false\n{lines}\tif not ec_hash(op: 2, s: b\"\", edit state: st.as_mut_slice(), edit tail: buf.as_mut_slice(), edit digest: dst.as_mut_slice()): return false\n\treturn base_compare(a: dst.as_slice(), b: {})==0",lit(&h.finalize()));
}
