#![allow(unused_imports)]
use exact_js_value::json::{self as lean, Json, Number};
use exact_js_value::slab::{
    self as wire, ColumnKind, RowMeta, SlabLayout, SlabView, StringOffsetUnit as Unit,
};
use exact_js_value::{self as js, Reply, Rows, Shape};
use exact_plan::{Plan, TypeKind, TypesId, Value};
use std::cell::RefCell;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::sync::Mutex;
use std::sync::OnceLock;

include!(concat!(env!("JV_OUT"), "/fixtures.rs"));

static VECTORS: OnceLock<Mutex<BufWriter<File>>> = OnceLock::new();

fn put(dst: &mut Vec<u8>, x: usize) {
    dst.extend(u32::try_from(x).unwrap().to_le_bytes());
}
fn blob(dst: &mut Vec<u8>, v: &[u8]) {
    put(dst, v.len());
    dst.extend(v);
}
fn save(op: u8, a: &[u8], b: &[u8], want: &[u8]) {
    let mut w = VECTORS.get().unwrap().lock().unwrap();
    w.write_all(&[op]).unwrap();
    for s in [a, b, want] {
        w.write_all(&u32::try_from(s.len()).unwrap().to_le_bytes())
            .unwrap();
        w.write_all(s).unwrap();
    }
}
fn case(s: &str) {
    save(0, s.as_bytes(), &[], &[])
}

fn result<T, E: ToString>(r: &Result<T, E>, f: impl FnOnce(&T) -> Vec<u8>) -> Vec<u8> {
    let mut v = vec![r.is_err() as u8];
    v.extend(match r {
        Ok(x) => f(x),
        Err(e) => e.to_string().into_bytes(),
    });
    v
}
fn parse(s: &[u8]) -> Result<Json, lean::Error> {
    let r = lean::parse(s);
    save(2, s, &[], &result(&r, |j| j.text().into_bytes()));
    r
}
fn number(n: &Number) {
    let (tag, x) = match *n {
        Number::PosInt(v) => (6, v),
        Number::NegInt(v) => (7, v as u64),
        Number::Float(v) => (2, v.to_bits()),
    };
    save(
        3,
        &[tag],
        &x.to_le_bytes(),
        Json::Number(*n).text().as_bytes(),
    );
}
fn access(j: &Json, built: &Json) {
    let mut w = vec![];
    for k in ["tag", "float", "neg", "big", "s", "t", "n", "a", "missing"] {
        let x = &j[k];
        for v in [
            x.as_u64(),
            x.as_i64().map(|v| v as u64),
            x.as_f64().map(f64::to_bits),
        ] {
            w.push(v.is_some() as u8);
            w.extend(v.unwrap_or(0).to_le_bytes());
        }
        blob(&mut w, x.as_str().unwrap_or_default().as_bytes());
        w.extend([
            x.as_bool().unwrap_or(false) as u8,
            x.is_null() as u8,
            (*x == 2) as u8,
            (*x == true) as u8,
            (*x == "x") as u8,
        ]);
    }
    w.extend(j["a"][1].text().as_bytes());
    w.push(j["a"][9].is_null() as u8);
    w.extend(built.text().as_bytes());
    save(11, j.text().as_bytes(), &[], &w)
}

// Postorder type table. A record row retains declaration order and duplicate names.
fn shape(s: &Shape) -> Vec<u8> {
    fn emit(s: &Shape, b: &mut Vec<u8>, count: &mut usize) -> usize {
        match s {
            Shape::Unit => b.push(0),
            Shape::Bool => b.push(1),
            Shape::Number => b.push(2),
            Shape::String => b.push(3),
            Shape::Option(v) | Shape::List(v) => {
                let i = emit(v, b, count);
                b.push(if matches!(s, Shape::Option(_)) { 8 } else { 4 });
                put(b, i);
            }
            Shape::Record(fields) => {
                let kids: Vec<_> = fields.iter().map(|(_, v)| emit(v, b, count)).collect();
                b.push(5);
                put(b, fields.len());
                for ((k, _), i) in fields.iter().zip(kids) {
                    put(b, i);
                    blob(b, k.as_bytes());
                }
            }
        }
        *count += 1;
        *count - 1
    }
    let mut b = vec![];
    emit(s, &mut b, &mut 0);
    b
}
fn dag(p: &Plan, root: TypesId) {
    let b = plan::table(p);
    let mut memo = js::PlanShapes::new(p);
    let r = memo.shape(root);
    for i in 0..p.types.len() {
        if let (Ok(a), Ok(b)) = (&r, Shape::from_plan(p, TypesId(u32::try_from(i).unwrap()))) {
            let mut q = root.0.to_le_bytes().to_vec();
            put(&mut q, i);
            save(18, &plan::table(p), &q, &[u8::from(a == &b)]);
        }
    }
    save(
        10,
        &b,
        &root.0.to_le_bytes(),
        &result(&r, |_| {
            u32::try_from(memo.constructions())
                .unwrap()
                .to_le_bytes()
                .to_vec()
        }),
    );
}
fn decode(s: &str, ty: &Shape) -> Result<Value, String> {
    let r = js::from_json_text(s, ty);
    save(4, &shape(ty), s.as_bytes(), &result(&r, Value::to_bytes));
    r
}
fn encode(x: &Value, ty: &Shape) -> Result<Json, String> {
    let r = lean::encode(x, ty);
    save(
        6,
        &shape(ty),
        &x.to_bytes(),
        &result(&r, |j| j.text().into_bytes()),
    );
    r
}
fn answer(r: &Result<Reply, lean::Error>) -> Vec<u8> {
    result(r, |a| {
        let mut w = vec![];
        blob(&mut w, Json::from(&a.fields).text().as_bytes());
        w.extend(result(&a.value, Value::to_bytes));
        w
    })
}
fn reply(s: &[u8], ty: &Shape) -> Result<Reply, lean::Error> {
    let r = js::reply_from_json_slice(s, ty);
    save(5, &shape(ty), s, &answer(&r));
    r
}
fn fresh() -> RefCell<Rows> {
    save(12, &[], &[], &[]);
    RefCell::default()
}
fn reuse(s: &str, ty: &Shape, rows: &RefCell<Rows>) -> Result<Reply, lean::Error> {
    let r = js::reply_reusing(s, ty, rows);
    let mut w = answer(&r);
    put(&mut w, rows.borrow().len());
    save(7, &shape(ty), s.as_bytes(), &w);
    r
}
type Fields = Vec<(String, ColumnKind, bool)>;
fn desc(schema: Option<u64>, fields: &Fields) -> Vec<u8> {
    let mut v = vec![schema.is_some() as u8];
    v.extend(schema.unwrap_or_default().to_le_bytes());
    for (name, kind, nullable) in fields {
        v.extend([*kind as u8, *nullable as u8]);
        blob(&mut v, name.as_bytes());
    }
    v
}
fn descriptor(l: &SlabLayout) -> Vec<u8> {
    desc(
        Some(l.schema_id()),
        &l.columns()
            .iter()
            .map(|c| (c.name.clone(), c.kind, c.nullable))
            .collect(),
    )
}
fn info(l: &SlabLayout) -> Vec<u8> {
    let mut w = l.schema_id().to_le_bytes().to_vec();
    put(&mut w, l.row_stride());
    put(&mut w, l.opt_count());
    for c in l.columns() {
        put(&mut w, c.byte_offset);
    }
    w
}
fn compile(ty: &Shape) -> Result<SlabLayout, String> {
    let r = SlabLayout::compile(ty);
    save(13, &shape(ty), &[], &result(&r, info));
    r
}
fn layout(id: Option<u64>, f: Fields) -> Result<SlabLayout, String> {
    let a = desc(id, &f);
    let r = SlabLayout::from_fields(id, f);
    save(14, &a, &[], &result(&r, info));
    r
}
fn schema(id: u64, f: Fields) -> Result<SlabLayout, String> {
    layout(Some(id), f)
}
fn encode_rows_with_meta(
    rows: &[Value],
    dir: Option<&[RowMeta]>,
    id: u64,
    l: &SlabLayout,
    u: Unit,
) -> Result<Vec<u8>, String> {
    let mut b = vec![(u == Unit::Utf16CodeUnits) as u8];
    b.extend(id.to_le_bytes());
    put(&mut b, rows.len());
    put(&mut b, dir.map_or(u32::MAX as usize, <[RowMeta]>::len));
    for m in dir.unwrap_or_default() {
        b.extend(m.key_hash.to_le_bytes());
        b.extend(m.row_rev.to_le_bytes());
        b.extend(m.flags.to_le_bytes());
    }
    for v in rows {
        b.extend(v.to_bytes());
    }
    let r = wire::encode_rows_with_meta(rows, dir, id, l, u);
    save(8, &descriptor(l), &b, &result(&r, Clone::clone));
    r
}
fn encode_rows(rows: &[Value], l: &SlabLayout, u: Unit) -> Result<Vec<u8>, String> {
    encode_rows_with_meta(rows, None, 0, l, u)
}
fn encode_rows_into_with_meta(
    rows: &[Value],
    dir: Option<&[RowMeta]>,
    id: u64,
    l: &SlabLayout,
    u: Unit,
    out: &mut Vec<u8>,
) -> Result<(), String> {
    let _ = encode_rows_with_meta(rows, dir, id, l, u);
    wire::encode_rows_into_with_meta(rows, dir, id, l, u, out)
}
fn encode_rows_into(
    rows: &[Value],
    l: &SlabLayout,
    u: Unit,
    out: &mut Vec<u8>,
) -> Result<(), String> {
    encode_rows_into_with_meta(rows, None, 0, l, u, out)
}
fn decode_rows(bytes: &[u8], l: &SlabLayout) -> Result<Vec<Value>, String> {
    let r = wire::decode_rows(bytes, l);
    save(
        9,
        &descriptor(l),
        bytes,
        &result(&r, |items| items.iter().flat_map(Value::to_bytes).collect()),
    );
    r
}
fn open<'a>(bytes: &'a [u8], l: &'a SlabLayout) -> Result<SlabView<'a>, String> {
    let _ = decode_rows(bytes, l);
    let v = SlabView::open(bytes, l)?;
    let mut w = v.slab_id().to_le_bytes().to_vec();
    put(&mut w, v.len());
    w.extend(v.flags().to_le_bytes());
    w.extend(v.pool_utf16_len().to_le_bytes());
    for i in 0..=v.len().min(2) {
        let m = v.row_meta(i);
        w.extend(result(&m, |m| {
            [
                m.key_hash.to_le_bytes().to_vec(),
                m.row_rev.to_le_bytes().to_vec(),
                m.flags.to_le_bytes().to_vec(),
            ]
            .concat()
        }));
        for j in 0..=l.columns().len() {
            w.extend(result(&v.is_null(i, j), |b| vec![*b as u8]));
            w.extend(result(&v.f64_at(i, j), |x| {
                x.map_or(vec![0], |x| {
                    [vec![1], x.to_bits().to_le_bytes().to_vec()].concat()
                })
            }));
            w.extend(result(&v.bool_at(i, j), |x| {
                x.map_or(vec![0], |x| vec![1, x as u8])
            }));
            w.extend(result(&v.str_at(i, j), |x| {
                x.map_or(vec![0], |x| [vec![1], x.as_bytes().to_vec()].concat())
            }));
        }
    }
    save(15, &descriptor(l), bytes, &w);
    Ok(v)
}

mod plan;
fn projects() {
    use exact_plan::builder::PlanBuilder;
    use js::declared::Error;
    case("declared-projection");
    for mode in ["graphql", "json"] {
        let mut builder = PlanBuilder::new(0, 0);
        let num = builder.primitive(TypeKind::Number);
        let flag = builder.primitive(TypeKind::Bool);
        let opt = builder.option(flag);
        let tags = builder.string_enum(&["ok".to_string(), "new".to_string()]);
        let list = builder.list_with_maximum(tags, std::num::NonZeroU32::new(2));
        let ty = builder.record("Sample", &[("n", num), ("tags", list), ("flag", opt)]);
        let source = builder.source("demo", &[], ty);
        builder.fetch(
            source,
            "GET",
            "https://example.org",
            "https://example.org",
            &[],
            &[],
            mode,
            "",
            "/result/0",
        );
        let p = builder.plan();
        let row = &p.fetches[0];
        dag(p, TypesId(u32::try_from(p.types.len()).unwrap()));
        let mut bad = p.clone();
        bad.types[list.0 as usize].elem = Some(list);
        dag(&bad, list);
        bad.types[list.0 as usize].elem = None;
        dag(&bad, list);
        bad.types[list.0 as usize].elem = Some(TypesId(u32::MAX));
        dag(&bad, list);
        let mut invalid_enum = p.clone();
        invalid_enum.types[tags.0 as usize].fields.start = u32::MAX;
        dag(&invalid_enum, tags);
        let mut missing = p.clone();
        missing.types[ty.0 as usize].fields.start = u32::MAX;
        dag(&missing, ty);
        let mut name = p.clone();
        name.fields[p.type_(ty).fields.start as usize].name.0 = u32::MAX;
        dag(&name, ty);
        name.fields[p.type_(ty).fields.start as usize].ty = TypesId(u32::MAX);
        dag(&name, ty);
        let missing_ty = TypesId(123456);
        let body = br#"{"result":[{}]}"#;
        let Err(Error::Unavailable(message)) = js::declared::project(p, row, missing_ty, body)
        else {
            panic!("expected missing row diagnostic")
        };
        let mut want = vec![3];
        want.extend(message.bytes());
        save(17, &plan::source(p, row, missing_ty), body, &want);
        let numbers = [
            "-0",
            "-0.0",
            "0.1",
            "-0.00001",
            "1.2345678912345678923456",
            "1e+22",
            "1e23",
            "1e-308",
            "1e-309",
            "1e-650",
            "-1e-651",
            "5e-324",
            "1e308",
            "1e309",
            "1e-4294967296",
            "18446744073709551615",
            "18446744073709551616",
            "184467440737095516151111e-22",
        ];
        let docs = numbers.map(|n| format!(r#"{{"result":[{{"n":{n},"tags":[]}}]}}"#));
        // Probe each Unicode interval group on both sides through Rust Debug.
        let boundaries = [
            1969, 1984, 2524, 2527, 2821, 2831, 3090, 3114, 3458, 3461, 3967, 3973, 4808, 6435,
            7220, 8336, 8448, 12593, 12645, 43471, 43486, 63744, 64112, 65616, 65664, 67072, 67392,
            68440, 68472, 69762, 69819, 70415, 70442, 70843, 70849, 71945, 71957, 72768, 72816,
            77712, 78913, 101760, 110581, 119379, 119808, 121600, 123536, 125264, 126505, 126592,
            127153, 129632, 129792, 1114112,
        ];
        let chars = boundaries
            .into_iter()
            .flat_map(|n| [n - 1, n])
            .filter_map(char::from_u32)
            .map(|c| format!(r#"{{"result":[{{"n":1,"tags":["{c}"]}}]}}"#))
            .collect::<Vec<_>>();
        for s in [
            r#"{"result":[{"n":2,"tags":["unknown"],"flag":"bad"}]}"#,
            r#"{"result":[{"n":2,"tags":["ok","ok"]}]}"#,
            r#"{"result":[{"n":2,"tags":["abcdefghijklmnopqrstuvwxyz0123456789abcd"]}]}"#,
            r#"{"result":[{"n":2,"tags":["✶✶✶✶✶✶✶✶✶✶✶✶✶✶"]}]}"#,
            r#"{"result":[{"n":1.25,"tags":["ok"],"extra":false}]}"#,
            r#"{"result":[{"n":53502.14512882624,"tags":[]}]}"#,
            r#"{"result":[{"n":1.7976931348623158e308,"tags":[]}]}"#,
            r#"{"result":[{"n":2,"tags":["unknown"]}]}"#,
            r#"{"result":[{"n":2,"tags":["\u0000\b\f\u001b\u007f\u00a0\u2028\u0301🚀"]}]}"#,
            r#"{"result":[{"n":2,"tags":["012345678901234567890123456789012345678🚀cut"]}]}"#,
            r#"{"result":[{"n":2,"tags":["ok","new","ok"]}]}"#,
            r#"{"result":[{"n":"no"}]}"#,
            r#"{"errors":[{"message":"denied","extensions":{"code":"bad"}}]}"#,
            r#"{"errors":[{}]}"#,
            r#"{"result":[]}"#,
            "[1,]",
        ]
        .into_iter()
        .chain(docs.iter().chain(chars.iter()).map(String::as_str))
        {
            let mut w = vec![];
            match js::declared::project(p, row, ty, s.as_bytes()) {
                Ok(v) => {
                    w.push(0);
                    w.extend(v.to_bytes());
                }
                Err(Error::Shape(m)) => {
                    w.push(1);
                    w.extend(m.as_bytes());
                }
                Err(Error::Data(m, c)) => {
                    w.push(2);
                    blob(&mut w, c.as_bytes());
                    w.extend(m.as_bytes());
                }
                Err(Error::Unavailable(m)) => {
                    w.push(3);
                    w.extend(m.as_bytes());
                }
            }
            save(17, &plan::source(p, row, ty), s.as_bytes(), &w);
        }
    }
}

fn limits() {
    use ColumnKind::*;
    case("limits");
    for n in [0, 12, -1, i64::MIN, i64::MAX] {
        number(&Number::NegInt(n));
    }
    for n in [
        0.0,
        -0.0,
        f64::MIN_POSITIVE,
        f64::from_bits(1),
        f64::MAX,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NAN,
    ] {
        number(&Number::Float(n));
    }
    for s in [
        "18446744073709551615",
        "18446744073709551616",
        "-9223372036854775808",
        "-9223372036854775809",
        "1e2147483647",
        "1e2147483648",
        "0e2147483648",
        "1e-2147483649",
        "0.1e2147483648",
        "1e+",
        "0E-",
        "0.!",
        "4e0!",
        "[true,]",
        "{",
        "[",
        "[[",
        "null\n1",
        "-a",
        "0.00",
        "0.0e99999999999",
    ] {
        let _ = parse(s.as_bytes());
    }
    for depth in [126, 127, 128, 129] {
        let _ = parse(format!("{}0{}", "[".repeat(depth), "]".repeat(depth)).as_bytes());
    }
    for byte in 0..=255 {
        let _ = parse(&[34, byte, 34]);
    }
    let _ = encode(&Value::Unit, &Shape::Bool);
    let _ = encode(
        &Value::record(vec![]),
        &Shape::record(vec![("a".into(), Shape::String)]),
    );
    let _ = encode(&Value::Option(None), &Shape::option(Shape::Bool));
    let _ = encode(
        &Value::Option(Some(std::rc::Rc::new(Value::Bool(false)))),
        &Shape::option(Shape::Bool),
    );
    let _ = compile(&Shape::Bool);
    let _ = layout(None, vec![("same".into(), Bool, false); 2]);
    let _ = layout(None, vec![("same".into(), Bool, false); 65]);
    let _ = compile(&Shape::record(vec![
        ("bad".into(), Shape::list(Shape::Unit));
        65
    ]));
    let _ = compile(&Shape::record(vec![(
        "nested".into(),
        Shape::option(Shape::option(Shape::Bool)),
    )]));
    for n in [0, 1, 63, 64, 65] {
        let _ = layout(
            None,
            (0..n).map(|i| (format!("k{i}"), Bool, i == 63)).collect(),
        );
    }
    for kind in [F64, I64, U32, Bool, String, Unit] {
        let l = layout(None, vec![("x".into(), kind, false)]).unwrap();
        for v in [
            Value::Bool(true),
            Value::str("a"),
            Value::Number(f64::INFINITY),
            Value::Number(-1.),
            Value::Number(0.5),
            Value::Number(4294967295.),
            Value::Number(4294967296.),
            Value::Number(-9007199254740991.),
            Value::Number(-9007199254740992.),
            Value::Number(9007199254740991.),
            Value::Number(9007199254740992.),
        ] {
            let _ = encode_rows(&[Value::record(vec![v])], &l, crate::Unit::Utf8Bytes);
        }
        let l = layout(None, vec![("x".into(), kind, true)]).unwrap();
        let _ = encode_rows(
            &[Value::record(vec![Value::Unit])],
            &l,
            crate::Unit::Utf8Bytes,
        );
    }
    let l = layout(None, vec![("text".into(), String, false)]).unwrap();
    let rows = vec![Value::record(vec![Value::str("a🍂")])];
    let _ = encode_rows_with_meta(&rows, Some(&[]), 0, &l, crate::Unit::Utf8Bytes);
    let _ = encode_rows(&[Value::Unit], &l, crate::Unit::Utf8Bytes);
    let _ = encode_rows_with_meta(&[Value::Unit], Some(&[]), 0, &l, crate::Unit::Utf8Bytes);
    for u in [crate::Unit::Utf8Bytes, crate::Unit::Utf16CodeUnits] {
        let bytes = encode_rows(&rows, &l, u).unwrap();
        let view = open(&bytes, &l).unwrap();
        assert_eq!(view.str_at(usize::MAX, usize::MAX), view.str_at(1, 1));
        for end in [0, 1, 63, 64, 65, 87, 88, 95] {
            let _ = open(&bytes[..end], &l);
        }
        let mut damaged = bytes.clone();
        for i in [96, 56, 48, 44, 40, 36, 32, 8, 4, 0] {
            damaged[i] = 255;
            let _ = open(&damaged, &l);
        }
        for (at, x) in [
            (4, 0u32),
            (32, 1),
            (32, 8),
            (36, 63),
            (36, 65),
            (40, 87),
            (44, 89),
            (48, u32::MAX),
            (52, 1),
            (56, 64),
            (88, 2),
            (88, u32::MAX),
            (92, 2),
            (92, 4),
            (92, u32::MAX),
        ] {
            let mut b = bytes.clone();
            b[at..at + 4].copy_from_slice(&x.to_le_bytes());
            let _ = open(&b, &l);
        }
    }
    let mut builder = exact_plan::builder::PlanBuilder::new(0, 0);
    let mut root = builder.primitive(TypeKind::Bool);
    for _ in 0..64 {
        root = builder.option(root);
    }
    dag(builder.plan(), root);
    let outer = builder.option(root);
    dag(builder.plan(), outer);
    let mut beyond = builder.plan().clone();
    let first = beyond
        .types
        .iter_mut()
        .find(|t| t.kind == TypeKind::Option)
        .unwrap();
    first.elem = Some(TypesId(u32::MAX));
    dag(&beyond, root);
    dag(&beyond, outer);
    let mut memo = js::PlanShapes::new(builder.plan());
    assert!(memo.shape(root).is_ok());
    assert!(memo.shape(outer).is_err());
    assert_eq!(memo.constructions(), 65);
}

// Preserve each byte-distinct generated row for a bounded replay.
static ROWS: Mutex<std::collections::BTreeSet<String>> =
    Mutex::new(std::collections::BTreeSet::new());
fn remember(body: &[String]) -> String {
    ROWS.lock().unwrap().extend(body.iter().cloned());
    body.join(",")
}

mod refusals;
fn main() {
    if let Some(case) = std::env::args().nth(2) {
        return refusals::probe(&case);
    }
    VECTORS
        .set(Mutex::new(BufWriter::new(
            File::create(std::env::args().nth(1).unwrap()).unwrap(),
        )))
        .unwrap();
    case("declared::an_array_index_is_unsigned_ascii_digits_without_a_leading_zero");
    let check = |s: &str| {
        let mut w = vec![];
        let x = js::declared::array_index(s);
        w.push(x.is_some() as u8);
        w.extend((x.unwrap_or_default() as u64).to_le_bytes());
        save(1, s.as_bytes(), &[], &w);
    };
    for s in [
        "+1",
        "-1",
        "01",
        "１",
        "",
        " 1",
        "0",
        "1",
        "18446744073709551615",
        "18446744073709551616",
        "4294967296",
    ] {
        check(s);
        for j in [r#"["zero","one"]"#, r#"{"+1":"one","01":"two"}"#] {
            let p = format!("/{s}");
            let tree = serde_json::from_str(j).unwrap();
            let want = js::declared::pointer(&tree, &p)
                .map(|j| Json::from(j).text())
                .unwrap_or_default();
            save(16, j.as_bytes(), p.as_bytes(), want.as_bytes());
        }
    }
    case("seeded");
    let mut x = 905u64;
    for _ in 0..10000 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        check(&x.to_string());
        check(&format!("0{x}"));
        check(&format!("{x}0"));
    }
    for s in [
        "1.25",
        "0.1",
        "1e309",
        "1e-300",
        "-0",
        "[0,true,null]",
        "{\"z\":1,\"a\":2,\"z\":3}",
        "[1,]",
        "\"\\ud83d\\ude00\"",
        "\"\\u0001\"",
    ] {
        let _ = parse(s.as_bytes());
    }
    for s in ["", "null", "[1,]", "[true]", "[1,-0]"] {
        let _ = decode(s, &Shape::list(Shape::Number));
    }
    for s in ["{}", "{\"value\":2}", "{\"value\":false}"] {
        let _ = reply(s.as_bytes(), &Shape::Number);
    }
    for s in ["short", "a string longer than fourteen bytes"] {
        let _ = encode(&Value::str(s), &Shape::String);
    }
    let _ = encode(&Value::Number(f64::INFINITY), &Shape::Number);
    case("json::encoding_descending_records_avoids_quadratic_sorted_inserts");
    for n in [128usize, 1024] {
        for rev in [false, true] {
            let keys: Vec<_> = (0..n).map(|i| if rev { n - 1 - i } else { i }).collect();
            let ty = Shape::record(
                keys.iter()
                    .map(|i| (format!("k{i:06}"), Shape::Number))
                    .collect::<Vec<_>>(),
            );
            let _ = encode(
                &Value::record(keys.iter().map(|i| Value::Number(*i as f64)).collect()),
                &ty,
            )
            .unwrap();
        }
    }
    case("decode::a_hash_collision_is_caught_by_comparing_the_bytes");
    let sh = Shape::list(Shape::record(vec![
        ("id".into(), Shape::String),
        ("n".into(), Shape::Number),
    ]));
    let cache = fresh();
    for n in [0, 0, 100, 0] {
        let body=(0..20).map(|i|format!(r#"{{"id":"r{i} a row long enough to be kept, well past the 64 bytes","n":{}}}"#, i+n)).collect::<Vec<_>>().join(",");
        let _ = reuse(&format!(r#"{{"tag":0,"value":[{body}]}}"#), &sh, &cache).unwrap();
    }
    // The prefix shared by these distinct records fills the 64-byte hash
    // input. The second reply must retain the eighth hit for the third.
    let payload = Shape::list(Shape::record(vec![("payload".into(), Shape::String)]));
    for n in [7, 8, 9] {
        case(&format!("bucket-{n}"));
        let cache = fresh();
        let body = (0..n)
            .map(|i| format!(r#"{{"payload":"{}row-{i:04}"}}"#, "x".repeat(64)))
            .collect::<Vec<_>>()
            .join(",");
        let reply = format!(r#"{{"value":[{body}]}}"#);
        for _ in 0..3 {
            reuse(&reply, &payload, &cache).unwrap().value.unwrap();
            assert_eq!(cache.borrow().len(), n.min(8));
        }
    }
    // A new record fills a slot before the old eighth hit is consumed.
    // The ninth value may be returned, but cannot enter the next image.
    case("bucket-replacement");
    let cache = fresh();
    for first in [1, 0, 0] {
        let body = (first..9).map(|i|
            format!(r#"{{"payload":"{}row-{i:04}"}}"#, "x".repeat(64)))
            .collect::<Vec<_>>().join(",");
        let reply = format!(r#"{{"value":[{body}]}}"#);
        reuse(&reply, &payload, &cache).unwrap().value.unwrap();
    }
    case("cache-eligibility");
    for (ty, body) in [
        (Shape::record(vec![("a".into(),Shape::String),("aa".into(),Shape::String)]),
            format!(r#"{{"a":"{}","aa":"ok"}}"#,"x".repeat(64))),
        (Shape::record(vec![("a".into(),Shape::String),("a".into(),Shape::String)]),
            format!(r#"{{"a":"{}"}}"#,"x".repeat(64))),
        (Shape::record(vec![("a".into(),Shape::String)]),
            format!(r#"{{"a":"{}","unexpected":0}}"#,"x".repeat(64))),
        (Shape::record(vec![("a".into(),Shape::String)]),
            format!(r#"{{"a":"{}"}}"#,"x".repeat(64))),
    ] {
        let ty = Shape::list(ty);
        let cache = fresh();
        let reply = format!(r#"{{"ignored":[{body}],"value":[{body}]}}"#);
        let _ = reuse(&reply,&ty,&cache).unwrap();
    }
    case("cache-boundaries");
    let cache = fresh();
    let row = format!(r#"{{"id":"{}","n":-0}}"#, "x".repeat(64));
    let a = format!(r#"{{"value":[{row}]}}"#);
    let dup = format!(r#"{{"value":[{row}],"value":[]}}"#);
    for x in [&a[..], &a, &dup, "{}", &a, "{", &a, &a] {
        let _ = reuse(x, &sh, &cache);
    }
    limits();
    projects();
    json::run();
    decode::run();
    rows::run();
    case("window-elements");
    let Shape::Record(fields) = rows::window() else {
        unreachable!()
    };
    let Shape::List(ty) = &fields[0].1 else {
        unreachable!()
    };
    for s in ROWS.lock().unwrap().iter() {
        decode(s, ty).unwrap();
    }
    slab::run();
    VECTORS.get().unwrap().lock().unwrap().flush().unwrap();
}
