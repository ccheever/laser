// Seeded comparisons against the pinned digest module and build functions.
// Reference declarations and the literal Rust row module come from the pin.
extern crate alloc;
#[path = "adapter/digest.rs"]
mod bridge;
mod digest;
include!("reference.rs");
include!("projection.rs");
use schema_rows::schema as k;
use serde_json::Value;
use std::panic::catch_unwind;

fn random(seed: &mut u64) -> u64 {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *seed >> 16
}

fn document(i: usize, r: usize) -> Vec<u8> {
    let values = [
        "null",
        "true",
        "false",
        "1",
        "-0.0",
        "0.0",
        r#""a""#,
        r#""a\n\u0000""#,
        "[]",
        r#"{"_p":1,"a":[null,false]}"#,
        "{}",
        r#""\ud800\udfff""#,
        r#""ɷ""#,
        "5e-324",
        "1.7976931348623157e308",
        "-123.4e-8",
    ];
    let mut name = values[r % values.len()].to_owned();
    if i == 0 {
        name = format!("\"{}\"", "x".repeat(70000));
    }
    let ext = if r & 32 == 0 {
        &name
    } else {
        values[(r >> 6) % values.len()]
    };
    let depth = if i < 140 { i } else { (r >> 10) % 6 };
    let table = match (r >> 13) % 16 {
        0 => "null".into(),
        1 => "42".into(),
        2 => r#"{"A":1,"_p":2}"#.into(),
        3 => r#"{"opcodes":[1],"name":null,"z":0}"#.into(),
        _ => format!(r#"{{"a":0,"_note":1,"name":{name}}}"#),
    };
    let ops = match (r >> 17) % 16 {
        0 => "null".into(),
        1 => "{}".into(),
        2 => "[]".into(),
        _ => format!(r#"[{{}},{{"format_extension":{ext},"Z":0,"_q":1}},null]"#),
    };
    let mut data = format!(
        "{{\n\"tables\":[{table}],\"opcodes\":{ops},\"k\":{}{}{},\"_i\":{i}}}",
        "[".repeat(depth),
        r,
        "]".repeat(depth)
    )
    .into_bytes();
    if i >= 140 {
        match i % 16 {
            1 => data.insert(r % data.len(), (i / 16) as u8),
            2 => data.truncate(r % data.len()),
            3 => data.push(0xff),
            4 => data = format!(r#"{{"a":0,"\u0061":{r},"_p":1}}"#).into_bytes(),
            5 => data = format!("{r}e{}", (r % 750) as isize - 400).into_bytes(),
            6 => data = format!(r#"["\u{:04x}",{i}]"#, r & 65535).into_bytes(),
            _ => (),
        }
    }
    data
}

fn compare_json(data: &[u8], counts: &mut [usize; 20]) {
    let n = data.len() * 3 + 128;
    let mut ends = vec![0; n];
    let mut clean = vec![0; n];
    let mut tmp = vec![0; n * 2];
    let v = serde_json::from_slice::<Value>(data).ok();
    let got = k::plan_schema_read(data, &mut ends, &mut clean).unwrap();
    if let Some(x) = &v {
        let mut clean_value = x.clone();
        strip_prose(&mut clean_value);
        let expected = serde_json::to_vec(&clean_value).unwrap();
        assert!(
            got == expected.len() as i64 && clean[..expected.len()] == expected,
            "read {data:?}, size {got}"
        );
        counts[0] += 1;
    } else {
        assert_eq!(got, -2, "read {data:?}");
        counts[1] += 1;
    }
    let fallback = serde_json::json!({"tables":[{"name":data.len()}],"opcodes":[{}]});
    let value = v.as_ref().unwrap_or(&fallback);
    let encoded = serde_json::to_vec(value).unwrap();
    for mode in 0..3 {
        // The raw ordinal ABI requires an existing table. A missing
        // ordinal is distinct from a present table with value null.
        let value_want = match mode {
            0 => Some(digest::digest(value.clone())),
            1 => catch_unwind(|| digest::core_abi_digest(value.clone())).ok(),
            _ => value
                .get("tables")
                .and_then(|tables| tables.get(0))
                .and_then(|t| catch_unwind(|| digest::table_digest(t, &value["opcodes"])).ok()),
        };
        let want = if v.is_some() { value_want } else { None };
        let mut typed = encoded.clone();
        let mut output = [123];
        let code = k::plan_schema_value_digest(&mut typed, mode, &mut ends, &mut tmp, &mut output)
            .unwrap();
        assert_eq!(
            (code, output[0]),
            value_want.map_or((2, 123), |h| (0, h)),
            "Value {mode} {encoded:?}"
        );
        counts[8 + mode as usize * 2 + usize::from(value_want.is_none())] += 1;
        // The table API accepts any Value, including an explicit null.
        let table = &value["tables"][0];
        let ops = &value["opcodes"];
        let expected = if mode == 2 {
            catch_unwind(|| digest::table_digest(table, ops)).ok()
        } else {
            value_want
        };
        let observed = catch_unwind(|| match mode {
            0 => bridge::digest(value.clone()),
            1 => bridge::core_abi_digest(value.clone()),
            _ => bridge::table_digest(table, ops),
        })
        .ok();
        assert_eq!(observed, expected, "cells {mode} {encoded:?}");
        counts[14 + mode as usize * 2 + usize::from(expected.is_none())] += 1;
        let mut answer = [123];
        let status =
            k::plan_schema_digest(data, mode, 0, &mut ends, &mut clean, &mut tmp, &mut answer)
                .unwrap();
        assert_eq!(
            (status, answer[0]),
            want.map_or((2, 123), |h| (0, h)),
            "mode {mode} input {data:?}"
        );
        counts[2 + mode as usize * 2 + usize::from(want.is_none())] += 1;
    }
}

fn codec_tag(c: Codec) -> u32 {
    match c {
        Codec::U8 => 1,
        Codec::U16 => 2,
        Codec::U32 => 3,
        Codec::F64 => 4,
        Codec::Str => 5,
        Codec::Enum(_) => 6,
        Codec::Idx(_) => 7,
        Codec::Opt(_) => 8,
        Codec::Range(_) => 9,
        Codec::Code => 10,
        Codec::Bytes => 11,
        Codec::Bool => 12,
        Codec::I32 => 13,
    }
}
// Check the companion ABI and the remainder of the declaration stream
// against the stock deserializer and the table hash for every accepted input.
fn project(raw: &[u8], expected: Option<Schema>, cap: usize) {
    let mut words = vec![0; raw.len() + 64];
    let mut pool = vec![0; raw.len() * 2 + 64];
    let mut work = vec![0; raw.len() + 64];
    let mut source = vec![0; cap];
    let result = k::plan_schema_build(
        raw,
        &mut vec![0; work.len()],
        &mut vec![0; work.len()],
        &mut work,
        &mut source,
        &mut words,
        &mut pool,
    )
    .unwrap();
    assert!(
        result != -1 && (result > 0) == expected.is_some(),
        "build {result} {raw:?}"
    );
    let Some(expected) = expected else { return };
    let mut loan = Loan::new(&words, &pool);
    let a = loan.arguments();
    let value: Value = serde_json::from_slice(raw).unwrap();
    let digests: Vec<_> = value["tables"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| digest::table_digest(t, &value["opcodes"]))
        .collect();
    assert_eq!(a.digests, digests);
    assert_eq!(a.tables, expected.tables);
    assert_eq!(a.header, expected.header);
    assert_eq!(
        a.table_names,
        expected
            .tables
            .iter()
            .map(|t| t.name.as_str())
            .collect::<Vec<_>>()
    );
    let mut names: Vec<_> = expected.enums.into_iter().collect();
    names.push((
        "Stdlib".into(),
        expected.stdlib.iter().map(|f| f.name.clone()).collect(),
    ));
    assert_eq!(a.enums, names);
    assert_eq!(loan.word(), u64::from(expected.format_version));
    let ops: Vec<_> = (0..loan.word())
        .map(|_| Opcode {
            name: loan.string(),
            operands: loan.strings(),
            format_extension: {
                let n = loan.word();
                (n != u64::MAX).then(|| loan.bytes(n))
            },
        })
        .collect();
    assert_eq!(ops, expected.opcodes);
    let functions: Vec<_> = (0..loan.word())
        .map(|_| StdlibEntry {
            name: loan.string(),
            params: loan.strings(),
            optional: loan.strings(),
            locale: loan.word() != 0,
            returns: loan.string(),
        })
        .collect();
    assert_eq!(functions, expected.stdlib);
}

fn compare_build(i: usize, r: usize, counts: &mut [usize; 12]) {
    let word = format!("a{i}_ɷ");
    let names = format!("a\0{word}\0b\0");
    let query = if r & 1 == 0 { &word } else { "missing" };
    let expected = names.split_terminator('\0').position(|name| name == query);
    let got = k::plan_schema_vocabulary(names.as_bytes(), query.as_bytes(), 0, true).unwrap();
    assert_eq!(
        got,
        expected.map_or(u64::MAX, |x| x as u64),
        "lookup {word:?}"
    );
    counts[4 + usize::from(expected.is_none())] += 1;
    let tags = [
        "u8",
        "u16",
        "u32",
        "i32",
        "f64",
        "str",
        "bool",
        "code",
        "bytes",
        "enum:_a",
        "idx:nodes",
        "range:nodes",
        "opt:bindings",
        "idx:absent",
        "bad",
        "string",
    ];
    let mut tag = tags[r % tags.len()].to_owned();
    if i % 17 == 0 {
        tag = format!("enum:_x{i}");
    }
    let expected = if tag == "string" {
        14
    } else {
        catch_unwind(|| codec_tag(parse_codec(&tag))).unwrap_or(0)
    };
    assert_eq!(
        k::plan_schema_codec(tag.as_bytes()).unwrap(),
        expected,
        "codec {tag}"
    );
    let arg = k::plan_schema_codec_arg(tag.as_bytes()).unwrap();
    assert_eq!(arg as u32, expected);
    assert_eq!((arg >> 32) as usize, tag.find(':').map_or(0, |i| i + 1));
    counts[6 + usize::from(arg as u32 == 0)] += 1;
    counts[usize::from(expected == 0)] += 1;
    let variants = match (r >> 8) % 16 {
        0 => "[]",
        1 => "123",
        2 => r#"["x","x"]"#,
        _ => r#"["x","y"]"#,
    };
    let mut raw=format!(r#"{{"formatVersion":7,"enums":{{"_a":{variants}}},"stdlib":[],"opcodes":[],"tables":[{{"name":"nodes","fields":[{{"name":"n{i}","codec":"{tag}"}}]}},{{"name":"bindings","fields":[{{"name":"b","codec":"u16"}}]}},{{"name":"list_maxima","fields":[],"format_extension":true}}]}}"#).into_bytes();
    if i % 19 == 3 {
        raw.insert(r % raw.len(), (i / 19) as u8);
    }
    // Retain build.rs's cause, including dynamically interpolated text.
    // Rust's assertion macros also attach left/right debug dumps.
    let reference = std::str::from_utf8(&raw)
        .map_err(|_| "read tables/format.json".to_owned())
        .and_then(|t| serde_json::from_str::<Value>(t).map_err(|_| "format.json parses".to_owned()))
        .and_then(|v| {
            serde_json::from_value::<Schema>(v).map_err(|_| "format.json shape".to_owned())
        })
        .and_then(|schema| {
            catch_unwind(|| validate(&schema))
                .map(|_| schema)
                .map_err(|e| {
                    let text = e
                        .downcast_ref::<String>()
                        .map(String::as_str)
                        .or_else(|| e.downcast_ref::<&str>().copied())
                        .unwrap();
                    let first = text.split("\n  left: ").next().unwrap();
                    first
                        .strip_prefix("assertion `left == right` failed: ")
                        .unwrap_or(first)
                        .to_owned()
                })
        });
    let mut cause = [0; 1024];
    let size =
        k::plan_schema_reason(&raw, &mut [0], &mut [0; 1024], &mut [0; 1024], &mut cause).unwrap();
    assert!(size >= 0, "short reason {raw:?}");
    let reason = std::str::from_utf8(&cause[..size as usize]).unwrap();
    assert_eq!(
        reason,
        reference.as_ref().err().map(String::as_str).unwrap_or(""),
        "cause {}",
        String::from_utf8_lossy(&raw)
    );
    counts[10 + usize::from(size != 0)] += 1;
    let expected = reference.ok();
    let ok = expected.is_some();
    let mut ends = [0; 1024];
    let mut text = [0; 1024];
    let result = k::plan_schema_generate(
        &raw,
        0,
        &mut ends,
        &mut text,
        &mut [0; 1024],
        &mut [0; 8192],
    )
    .unwrap();
    assert!(
        result != -1 && (result > 0) == ok,
        "schema {raw:?}, Rust {ok}, K {result}"
    );
    project(&raw, expected, 32768);
    counts[8 + usize::from(!ok)] += 1;
    counts[2 + usize::from(!ok)] += 1;
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Sample([u64; 4]);
impl rows::Row for Sample {
    const WIDTH: usize = 15;
    fn read(b: &[u8]) -> Self {
        Self([
            b[0] as u64,
            u16::from_le_bytes(b[1..3].try_into().unwrap()) as u64,
            u32::from_le_bytes(b[3..7].try_into().unwrap()) as u64,
            u64::from_le_bytes(b[7..15].try_into().unwrap()),
        ])
    }
}
impl schema_rows::Row for Sample {
    const LAYOUT: &'static [u8] = b"1248";
    fn project(cells: &[u64]) -> Self {
        Self(cells.try_into().unwrap())
    }
}
fn compare_rows(bytes: &'static [u8], r: usize, counts: &mut [usize; 4]) {
    let layout = b"1248";
    let mut rows = rows::Rows::<Sample>::lent(bytes);
    assert_eq!(
        k::plan_schema_rows_length(layout, bytes.len() as u32).unwrap() as usize,
        rows.len()
    );
    let i = (r >> 6) % 5;
    let expected = rows.get(i);
    let mut cells = [0; 4];
    let ok = k::plan_schema_wire_row(bytes, layout, i as u32, &mut cells).unwrap();
    assert_eq!(ok.then_some(Sample(cells)), expected, "row {i} {bytes:?}");
    counts[usize::from(!ok)] += 1;
    // Ignore any incomplete final row as Rust does. Test insufficient
    // destination credit as well as reading back every published cell.
    let mut bridge = schema_rows::Rows::<Sample>::lent(bytes);
    assert_eq!(bridge.to_mut(), rows.to_mut(), "loan {bytes:?}");
    let mut dst = [0; 16];
    let credit = if r % 7 == 0 { 3 } else { 16 };
    let n = k::plan_schema_rows_unpack(bytes, layout, &mut dst[..credit]).unwrap();
    if rows.len() * 4 > credit {
        assert_eq!(n, u32::MAX, "credit {bytes:?}");
        counts[3] += 1;
    } else {
        assert_eq!(n as usize, rows.len(), "count {bytes:?}");
        for (got, row) in dst.chunks_exact(4).zip(rows.to_mut()) {
            assert_eq!(got, row.0, "cells {bytes:?}");
        }
        counts[2] += 1;
    }
}

fn projection_cases() -> usize {
    let cases = std::fs::read("validate.bin").unwrap();
    let mut input = &cases[..];
    let mut projected = 0;
    while !input.is_empty() {
        let n = u32::from_le_bytes(input[..4].try_into().unwrap()) as usize;
        let raw = &input[5..5 + n];
        let expected = (input[4] != 0)
            .then(|| serde_json::from_value(serde_json::from_slice(raw).unwrap()).unwrap());
        projected += usize::from(expected.is_some());
        project(raw, expected, 2_000_000);
        input = &input[5 + n..];
    }
    projected
}

fn main() {
    // Expected Rust panic paths are counted as refusals. Restore the
    // normal hook on failure to print the very first differing input.
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut seed = 0x5c48_2026_1215_u64;
    let mut json_counts = [0; 20];
    let mut build_counts = [0; 12];
    let mut row_counts = [0; 4];
    static POOL: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    let pool = POOL.get_or_init(|| (0..1_000_060).map(|_| random(&mut seed) as u8).collect());
    for i in 0..1_000_000 {
        let r = random(&mut seed) as usize;
        if let Err(e) = catch_unwind(std::panic::AssertUnwindSafe(|| {
            compare_json(&document(i, r), &mut json_counts);
            compare_build(i, r, &mut build_counts);
            compare_rows(&pool[i..i + r % 61], r, &mut row_counts);
        })) {
            std::panic::set_hook(old);
            eprintln!(
                "iteration {i} seed {seed} first difference {:?}",
                e.downcast_ref::<String>()
            );
            std::panic::resume_unwind(e);
        }
    }
    std::panic::set_hook(old);
    println!(
        "{}",
        serde_json::json!({"json":json_counts,"build":build_counts,"rows":row_counts,"projected":projection_cases()})
    );
}
