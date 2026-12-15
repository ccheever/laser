// Test-only callers. Link the original implementations and record their
// answers before returning them to the fixture assertions.
use super::*;
use crate::select::{Numbers, Selection};
use crate::wire::Wire;
use exact_plan::collection::Paging;
use serde_json::json;
use std::io::Write;

fn pack(v: &Value, out: &mut Vec<u8>) {
    fn put(out: &mut Vec<u8>, n: usize) {
        out.extend((u32::try_from(n).expect("fixture too large")).to_le_bytes())
    }
    match v {
        Value::Number(x) => {
            out.push(1);
            out.extend(x.to_bits().to_le_bytes())
        }
        Value::Bool(x) => out.extend([2, *x as u8]),
        Value::Unit => out.push(4),
        Value::Option(x) => {
            out.extend([5, x.is_some() as u8]);
            if let Some(y) = x {
                pack(y, out)
            }
        }
        Value::List(items) | Value::Record(items) => {
            out.push(if matches!(v, Value::List(_)) { 6 } else { 7 });
            put(out, items.len());
            for x in items.iter() {
                pack(x, out)
            }
        }
        _ => {
            out.push(3);
            let s = v.as_str().unwrap();
            put(out, s.len());
            out.extend(s.as_bytes())
        }
    }
}
fn record(meta: Json, parts: &[&[u8]]) {
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(std::env::var("FETCH_VECTORS").unwrap())
        .unwrap();
    let case = std::thread::current();
    let data = serde_json::to_vec(&json!([case.name(), meta])).unwrap();
    for p in std::iter::once(&data[..]).chain(parts.iter().copied()) {
        f.write_all(&(u32::try_from(p.len()).expect("fixture too large")).to_le_bytes())
            .unwrap();
        f.write_all(p).unwrap();
    }
}
fn save(
    s: &[u8],
    shape: &Shape,
    plan: Option<(&Plan, TypesId)>,
    path: &str,
    held: Option<&Value>,
    flags: u32,
    paths: &[String],
    cursor: Option<&str>,
    value: Option<&Value>,
    c: Counts,
    why: Option<MappedFieldFailure>,
    extra: Json,
) {
    let mut a = Wire::new();
    a.w[2] = a.shape(shape, plan, paths);
    if let Some(h) = held {
        a.w[3] = a.loan(h)
    }
    a.range(4, path);
    a.w[6] = flags;
    if let Some(c) = cursor {
        a.range(7, c);
        a.w[6] |= 512
    }
    a.w[9] = u32::try_from(paths.len()).expect("fixture too large");
    a.w[0] = u32::try_from(a.w.len()).expect("fixture too large");
    a.w[1] = u32::try_from(a.b.len()).expect("fixture too large");
    let mut expected = Vec::new();
    if let Some(x) = value {
        pack(x, &mut expected)
    }
    let counts = [
        c.bytes,
        c.numbers,
        c.values,
        c.built,
        c.copied,
        c.converted,
        c.kind_inspections as u64,
    ];
    let why = why.map(|m| json!([m.row, m.slot, m.expected, m.actual]));
    let words: Vec<_> = a.w.iter().flat_map(|x| x.to_le_bytes()).collect();
    record(
        json!({"counts":counts,"failure":why,"extra":extra}),
        &[s, &words, &a.b, &expected],
    );
}
fn plan_case(
    p: &Plan,
    row: &FetchesRow,
    ty: TypesId,
    s: &[u8],
    held: Option<&Value>,
    flags: u32,
    paths: &[String],
    cursor: Option<&str>,
    v: Option<&Value>,
    c: Counts,
    why: Option<MappedFieldFailure>,
    extra: Json,
) {
    save(
        s,
        &Shape::from_plan(p, ty).unwrap(),
        Some((p, ty)),
        p.str(row.pointer),
        held,
        flags | if p.str(row.body) == "graphql" { 4 } else { 0 },
        paths,
        cursor,
        v,
        c,
        why,
        extra,
    )
}
pub fn decode(
    p: &Plan,
    row: &FetchesRow,
    ty: TypesId,
    s: &[u8],
    held: Option<&Value>,
) -> (Option<Value>, Counts) {
    let (v, c) = crate::decode(p, row, ty, s, held);
    plan_case(
        p,
        row,
        ty,
        s,
        held,
        0,
        &[],
        None,
        v.as_ref(),
        c,
        None,
        Json::Null,
    );
    (v, c)
}
pub fn decode_bound(p: &Plan, row: &FetchesRow, ty: TypesId, s: &[u8]) -> (Option<Value>, Counts) {
    let (v, why, c) = crate::decode_bound_flat(p, row, ty, s);
    plan_case(
        p,
        row,
        ty,
        s,
        None,
        1,
        &[],
        None,
        v.as_ref(),
        c,
        why,
        Json::Null,
    );
    (v, c)
}
pub fn decode_bound_mapped(
    p: &Plan,
    row: &FetchesRow,
    ty: TypesId,
    paths: &[String],
    s: &[u8],
) -> (Option<Result<Value, MappedFieldFailure>>, Counts) {
    let (v, c) = crate::decode_bound_mapped(p, row, ty, paths, s);
    plan_case(
        p,
        row,
        ty,
        s,
        None,
        3,
        paths,
        None,
        v.as_ref().and_then(|x| x.as_ref().ok()),
        c,
        v.as_ref().and_then(|x| x.as_ref().err()).copied(),
        Json::Null,
    );
    (v, c)
}
pub fn select<P: Numbers + Default>(s: &[u8], sel: &Selection) -> (Option<Value>, Counts) {
    let (v, c) = crate::select::select::<P>(s, sel);
    let policy = match std::any::type_name::<P>().rsplit("::").next().unwrap() {
        "Converted" => 0,
        "Spelled" => 1,
        "Lenient" => 65,
        "ConvertedAgain" => 129,
        "Reformatted" => 32,
        _ => unreachable!(),
    };
    let path = sel
        .pointer
        .iter()
        .map(|t| format!("/{}", t.replace('~', "~0").replace('/', "~1")))
        .collect::<String>();
    save(
        s,
        sel.shape,
        None,
        &path,
        sel.held,
        policy | 256 | if sel.repeat { 8 } else { 0 } | if sel.errors { 4 } else { 0 },
        &[],
        None,
        v.as_ref(),
        c,
        None,
        Json::Null,
    );
    (v, c)
}
pub fn listed(
    p: &Plan,
    row: &FetchesRow,
    ty: TypesId,
    s: &[u8],
    held: Option<&Value>,
    asks: fn(&Plan, u32) -> bool,
) -> Option<Value> {
    let result = crate::listed(p, row, ty, s, held, asks);
    let h = match held {
        Some(Value::Record(x)) => x.first(),
        x => x,
    };
    let (v, extra) = match &result {
        Some(Value::Record(x)) => {
            let indices = |item: &Value| {
                if let Value::List(items) = item {
                    Some(
                        items
                            .iter()
                            .map(|x| {
                                let place = x.as_number().unwrap();
                                assert!(
                                    place.fract() == 0.
                                        && (0.0..=f64::from(u32::MAX)).contains(&place)
                                );
                                place as u32
                            })
                            .collect::<Vec<_>>(),
                    )
                } else {
                    None
                }
            };
            let id = x[3].as_number().unwrap() as u32;
            (
                Some(&x[0]),
                json!({"listed":true,"asked":asks(p,id),"places":indices(&x[1]),"runs":x.get(4).and_then(indices)}),
            )
        }
        _ => (result.as_ref(), json!({"listed":true})),
    };
    plan_case(
        p,
        row,
        ty,
        s,
        h,
        0,
        &[],
        None,
        v,
        Counts::default(),
        None,
        extra,
    );
    result
}
pub fn decode_bound_paged(
    p: &Plan,
    row: &FetchesRow,
    ty: TypesId,
    paths: &[String],
    paging: &Paging,
    reply: PageReply,
) -> (Result<DecodedPage, PageFailure>, Counts) {
    let s = reply.body;
    let (first, current, headers) = (reply.first_url, reply.current_url, reply.headers);
    let (v, c) = crate::decode_bound_paged(p, row, ty, paths, paging, reply);
    let cursor = paging.body_cursor();
    let mut extra = json!({"first":first,"current":current,"headers":headers,"cursor":cursor,"link":[c.link_fields,c.link_bytes]});
    let mut why = None;
    let rows = match &v {
        Ok((rows, next)) => {
            extra["next"] = json!(next.as_ref().map(|x| (&x.token, &x.url)));
            Some(rows.clone())
        }
        Err(PageFailure::Rows(m)) => {
            why = *m;
            None
        }
        Err(e) => {
            extra["error"] = json!(format!("{e:?}"));
            if let Some((pointer, _)) = cursor {
                crate::with_selection(p, row, ty, None, |sel| {
                    let path = exact_plan::collection::parse_field_pointer(pointer).unwrap();
                    let value = crate::select::observe_rows(s, sel, &path);
                    (value, Counts::default())
                })
                .0
            } else if paths.is_empty() {
                crate::decode_bound(p, row, ty, s).0
            } else {
                crate::decode_bound_mapped(p, row, ty, paths, s)
                    .0
                    .and_then(Result::ok)
            }
        }
    };
    plan_case(
        p,
        row,
        ty,
        s,
        None,
        if paths.is_empty() { 1 } else { 3 },
        paths,
        cursor.map(|x| x.0),
        rows.as_ref(),
        c,
        why,
        extra,
    );
    (v, c)
}
pub fn page<const REPORT: bool>(
    p: &Plan,
    row: &FetchesRow,
    ty: TypesId,
    s: &[u8],
    budget: (u64, usize),
) -> Answer {
    let result = crate::page::<REPORT>(p, row, ty, s, budget);
    let left = std::cell::Cell::new(Ok(budget));
    let (v, c) = crate::with_selection(p, row, ty, None, |sel| {
        crate::select::select_with(
            s,
            sel,
            crate::select::Page {
                plan: p,
                ty,
                left: &left,
            },
        )
    });
    plan_case(
        p,
        row,
        ty,
        s,
        None,
        16,
        &[],
        None,
        v.as_ref(),
        c,
        None,
        json!({"budget":budget,"left":format!("{:?}",left.get()),"report":REPORT,"message":result.as_ref().err().map(|e|e.message())}),
    );
    result
}

#[test]
fn hostile_and_seeded() {
    let p = plan();
    let row = &p.fetches[0];
    let ty = p.resources[0].ty;
    let both = |s: &[u8]| {
        let _ = decode(&p, row, ty, s, None);
        let _ = decode_bound(&p, row, ty, s);
    };
    for (_, body, _) in bodies() {
        both(&body)
    }
    let mut seed = 41u32;
    for _ in 0..24 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        both(
            format!(
                r#"{{"item":{{"name":"x\u03c0","note":null}},"count":-{}.{}e{}}}"#,
                seed,
                seed % 100,
                seed % 340
            )
            .as_bytes(),
        )
    }
    for x in [
        "0",
        "-0",
        "false",
        "null",
        r#""a""#,
        "[]",
        "{}",
        "1e-999",
        "1.7976931348623157e308",
    ] {
        both(format!(r#"{{"item":{{"name":"a"}},"count":{x}}}"#).as_bytes());
    }
    for n in [126, 127] {
        both(
            format!(
                r#"{{"item":{{"name":"x"}},"count":1,"ignore":{}0{}}}"#,
                "[".repeat(n),
                "]".repeat(n)
            )
            .as_bytes(),
        )
    }
}

#[test]
fn requests() {
    let path = std::env::var("FETCH_REQUESTS").unwrap();
    let mut f = std::fs::File::create(path).unwrap();
    for settings in [
        "",
        "  header \"X-Id\" \"{id}\"\n",
        "  header \"Authorization\" \"Bearer {secret:shop.token}\"\n",
        "  method \"POST\"\n  body json\n",
        "  graphql \"query { r }\"\n",
        "  header \"ACCEPT\" \"text/plain\"\n  method \"POST\"\n  body json\n",
        "  origin serving\n",
    ] {
        let url = if settings.contains("serving") {
            "/api/{id}"
        } else {
            "https://example.com/api/{id}"
        };
        let source=format!("source load(id: string) -> string:\n  url \"{url}\"\n{settings}component App:\n  resource answer = load(\"a\") as shape string\n  view:\n    text answer\n");
        let p = contract::compile(&source).unwrap();
        let row = &p.fetches[0];
        for (arg, seal) in [
            (Value::str("a b?π\""), None),
            (Value::str("a\nb"), Some("seal")),
            (Value::Unit, None),
            (Value::Number(-0.0), Some("seal")),
            (Value::Bool(true), None),
        ] {
            let args = [arg];
            let (w, _) = Wire::request_input(&p, row, &args, seal);
            let result = match crate::request(&p, row, &args, seal) {
                Ok(x) => {
                    json!({"url":x.url,"headers":x.headers,"body":String::from_utf8(x.body).unwrap()})
                }
                Err(e) => json!({"error":e.message()}),
            };
            writeln!(
                f,
                "{}",
                json!({"words":w.w,"text":String::from_utf8(w.b).unwrap(),"result":result})
            )
            .unwrap();
        }
    }
}

// Additional compact cases after the file fixtures. Keep the fixture
// order stable so each seeded mutation keeps the same witness.
pub fn boundaries() {
    let source = "source load() -> string:\n  url \"https://example.com/api\"\ncomponent App:\n  resource answer = load() as shape string\n  view:\n    text answer\n";
    let p = contract::compile(source).unwrap();
    let row = &p.fetches[0];
    let ty = p.resources[0].ty;
    let mut f = std::fs::File::create(std::env::var("FETCH_FAILURES").unwrap()).unwrap();
    for body in ["false", "null", "1", "{}", "[]", "{", "{}}", "\"ok\""] {
        let why = crate::failure(&p, row, ty, body.as_bytes());
        let Value::Option(Some(report)) = Failure::option(Some(&why)) else {
            unreachable!()
        };
        let Value::Record(data) = report.as_ref() else {
            unreachable!()
        };
        writeln!(f,"{}",json!({"body":body,"name":p.str(p.type_(ty).name),"code":data[0].as_str(),"message":why.message(),"reason":data[2].as_str()})).unwrap();
    }
    for body in [
        b"\"\\uD83D\\uDE00\"".as_slice(),
        b"\"a\\n\\t\\b\"",
        b"\"\\uD83D\"",
        b"\"\\uDF00\"",
        b"\"\\uD83D\\u1234\"",
        b"\"a\\q\"",
        b"\"\\u00z0\"",
        b"\"\\",
        b"\"\xff\"",
        b"\"\xe0\x80\x80\"",
        b"\"\xf0\x9f\"",
        b"\"a\0b\"",
        b"\"unterminated",
        b"\t\"x\" []",
        b"falze",
        b"tru",
        b"[1,]",
        b"{\"a\":2,}",
    ] {
        let _ = decode(&p, row, ty, body, None);
        let _ = decode_bound(&p, row, ty, body);
    }
    for size in [0, 2, 3, 4, 5] {
        let _ = page::<true>(&p, row, ty, "\"abcπ\"".as_bytes(), (1, size));
    }
}
pub fn mapped_edges() {
    let source = "type Row = { a: string, b: string }\nsource load() -> Row[]:\n  url \"https://example.com/api\"\ncomponent App:\n  resource answer = load() as shape Row[] else empty()\n  view:\n    text \"ok\"\n";
    for ty in ["string", "number"] {
        let p = contract::compile(&source.replace("b: string", &format!("b: {ty}"))).unwrap();
        let row = &p.fetches[0];
        let id = p.resources[0].ty;
        for (a, b) in [
            ("/x", "/x"),
            ("/x", "/x/y"),
            ("/x/y", "/x"),
            ("/~", "/x"),
            ("/~2", "/x"),
            ("a", "b"),
            ("", ""),
            ("/0", "/1"),
        ] {
            for s in [
                br#"[{"x":"x","a":"a","b":"b"}]"#.as_slice(),
                b"[]",
                b"[false]",
                br#"[["a","b"]]"#,
            ] {
                let _ = decode_bound_mapped(&p, row, id, &[a.into(), b.into()], s);
            }
        }
    }
}

// Freeze two plans from the public compiler for generated comparisons.
pub fn generated_plans() {
    let dir = std::path::PathBuf::from(std::env::var_os("FETCH_VECTORS").unwrap());
    for (name, source) in [
        (
            "rows",
            r#"type Item = {
  id: number,
  title: string,
}
source feed() -> Item[]:
  url "https://example.com/items"
  pointer "/items"
component App:
  resource items = feed() as shape Item[] else empty()
  view:
    text "items"
"#,
        ),
        (
            "load",
            r#"source load(id: string) -> string:
  url "https://example.com/items/{id}"
  header "X-Id" "{id}"
  method "POST"
  body json
component App:
  resource item = load("a") as shape string
  view:
    text item
"#,
        ),
    ] {
        std::fs::write(
            dir.with_file_name(name),
            contract::compile(source).unwrap().encode(),
        )
        .unwrap();
    }
}
