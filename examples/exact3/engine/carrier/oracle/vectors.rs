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
