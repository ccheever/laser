// Differential tests linked to the untouched crate and its checked K ABI.
use exact_core_regions::template::{delivered, occurrences};
use exact_js_value::{from_json, Shape};
use exact_plan::{Opcode, Value};
use serde_json::Value as Json;
use std::collections::BTreeMap;
include!(env!("REGIONS_BINDING"));
#[link(name = "regions", kind = "static")]
unsafe extern "C" {}

// Verbatim private functions harvested from the pinned source copy.
include!("harvest/predicates.rs");
include!("harvest/counts.rs");
include!("harvest/held.rs");
mod classifier {
    use exact_core_eval::instruction;
    use exact_plan::{bytes::Reader, Opcode, Stdlib};
    include!("harvest/own.rs");
    pub fn item(body: &[u8]) -> bool {
        own_with(body, false)
    }
}

const SEED: u64 = 0x34bde9089e3779b9;
fn draw(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

fn compare_code(p: &exact_plan::Plan, body: &[u8]) {
    assert_eq!(
        ffi::cr_held(body, &[]).unwrap(),
        held(p, body),
        "held {body:?}"
    );
    let reference = delivered::resource(body).map_or(0, |n| u64::from(n) + 1);
    assert_eq!(
        ffi::cr_resource(body).unwrap(),
        reference,
        "resource {body:?}"
    );
    assert_eq!(
        ffi::cr_own(body, true).unwrap(),
        delivered::own(body),
        "own {body:?}"
    );
    assert_eq!(
        ffi::cr_own(body, false).unwrap(),
        classifier::item(body),
        "own_item {body:?}"
    );
    assert_eq!(
        ffi::cr_external(body).unwrap(),
        code_reads_external(body),
        "external {body:?}"
    );
    assert_eq!(
        ffi::cr_literal_argument(body).unwrap(),
        is_literal_code(body),
        "literal {body:?}"
    );
}

fn compare_address(bytes: &[u8]) {
    let Ok(text) = std::str::from_utf8(bytes) else {
        assert_eq!(ffi::cr_next(bytes, 0).unwrap(), 0, "bad UTF-8 {bytes:?}");
        return;
    };
    let mut at = 0;
    for key in occurrences(text) {
        let start = key.as_ptr() as usize - text.as_ptr() as usize;
        let end = u32::try_from(start + key.len()).unwrap();
        assert_eq!(
            ffi::cr_next(bytes, at).unwrap(),
            ((start as u64) << 32) | u64::from(end),
            "address {text:?} at {at}"
        );
        at = end;
    }
    assert_eq!(
        ffi::cr_next(bytes, at).unwrap(),
        0,
        "address end {text:?} at {at}"
    );
}

fn compare_repeat(name: &str, key: &str) {
    let mut map = counted(std::iter::once(name));
    let want = numbered(key.to_owned(), &mut map);
    let mut table = [0; 4];
    let mut dst = [0; 128];
    let pool = format!("{name}{key}");
    assert_eq!(
        ffi::cr_numbered(name.as_bytes(), 0, true, false, &mut table, &mut dst).unwrap(),
        0,
        "kept {name:?}"
    );
    let n = ffi::cr_numbered(
        pool.as_bytes(),
        u32::try_from(name.len()).unwrap(),
        false,
        false,
        &mut table,
        &mut dst,
    )
    .unwrap();
    assert_eq!(
        n,
        i64::try_from(want.len()).unwrap(),
        "numbered {name:?} {key:?}"
    );
    assert_eq!(
        &dst[..want.len()],
        want.as_bytes(),
        "numbered {name:?} {key:?}"
    );
}

// Compare every constructor including child order, string bytes and signed zero.
type Op = (u32, u64, Vec<u8>);
fn class(bits: u64) -> u64 {
    if f64::from_bits(bits).is_nan() {
        f64::NAN.to_bits()
    } else {
        bits
    }
}
fn emit(value: &Value, ops: &mut Vec<Op>) {
    let mut bytes = Vec::new();
    let (tag, n) = match value {
        Value::Number(x) => (1, class(x.to_bits())),
        Value::Bool(b) => (2, u64::from(*b)),
        Value::Unit => (4, 0),
        Value::Option(None) => (5, 0),
        Value::Option(Some(v)) => {
            emit(v, ops);
            (6, 0)
        }
        Value::List(list) => {
            for v in list.iter() {
                emit(v, ops)
            }
            (7, list.len() as u64)
        }
        Value::Record(list) => {
            for v in list.iter() {
                emit(v, ops)
            }
            (8, list.len() as u64)
        }
        _ => {
            bytes = value.as_str().unwrap().as_bytes().to_vec();
            (3, bytes.len() as u64)
        }
    };
    ops.push((tag, n, bytes));
}
const TYPES: [u32; 28] = [
    1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0, 4, 0, 0, 0, 5, 0, 0, 0, 6, 4, 0, 0, 7, 0, 0, 2,
];
fn compare_json(raw: &[u8], root: u32, shape: &Shape) -> bool {
    let oracle = serde_json::from_slice::<Json>(raw);
    let mut tape = vec![0; raw.len()];
    let mut out = vec![0; raw.len() * 8 + 32];
    let mut stack = [0; 261];
    let n = ffi::cr_prepare(raw, root, &mut tape, &mut out, &mut stack).unwrap();
    let Ok(json) = oracle else {
        assert_eq!(n, -2, "invalid JSON {raw:?}");
        return false;
    };
    assert!(n > 0, "prepare {raw:?} returned {n}");
    out.truncate(usize::try_from(n).unwrap());
    assert_eq!(out, serde_json::to_vec(&json).unwrap(), "prepare {raw:?}");
    let expected = from_json(&json, shape).ok().map(|v| {
        let mut ops = vec![];
        emit(&v, &mut ops);
        ops
    });
    let mut actual = Vec::new();
    let mut text = vec![0; raw.len()];
    let mut data = [0];
    let got = loop {
        let tag = ffi::cr_argument(
            &out,
            &TYPES,
            &[2, 0, 1, 5, 1, 1],
            b"xy",
            &mut stack,
            &mut data,
            &mut text,
        )
        .unwrap();
        if tag == 0 {
            break None;
        }
        if tag == 9 {
            break Some(actual);
        }
        let n = match tag {
            1 => class(data[0]),
            4..=6 => 0,
            _ => data[0],
        };
        actual.push((
            tag,
            n,
            if tag == 3 {
                text[..n as usize].to_vec()
            } else {
                vec![]
            },
        ));
        assert!(actual.len() <= raw.len() * 3 + 1, "no progress {raw:?}");
    };
    assert_eq!(got, expected, "argument type {root} {raw:?}");
    true
}

fn compare_event(raw: &[u8]) {
    let json = serde_json::from_slice::<Json>(raw).ok();
    let event = json
        .as_ref()
        .and_then(|j| Some((j["exact:event"].as_str()?, j["args"].as_array()?)));
    let mut spans = [0; 4];
    let got = ffi::cr_named_event(raw, b"pingxy", &[0, 4, 1, 4, 2, 2], &mut spans).unwrap();
    let expected = match event {
        Some(("ping", args)) if args.len() == 1 => 0,
        Some(("xy", args)) if args.len() == 2 => 1,
        Some(("ping" | "xy", _)) | None => -1,
        _ => -2,
    };
    assert_eq!(got, expected, "event {raw:?}");
    if got >= 0 {
        for (i, arg) in event.unwrap().1.iter().enumerate() {
            let src = &raw[spans[2 * i] as usize..spans[2 * i + 1] as usize];
            assert_eq!(
                &serde_json::from_slice::<Json>(src).unwrap(),
                arg,
                "event span {raw:?}"
            );
        }
    }
}

mod scaling { include!("harvest/scaling.rs"); }
fn main() {
    println!("chains={}",scaling::run(false));
    println!("release_counts={}",release_counts::check());
    let shapes = [
        Shape::Number,
        Shape::Bool,
        Shape::String,
        Shape::Unit,
        Shape::Option(Shape::Number.into()),
        Shape::List(Shape::Option(Shape::Number.into()).into()),
        Shape::record(vec![
            ("x".to_string(), Shape::String),
            (
                "y".to_string(),
                Shape::List(Shape::Option(Shape::Number.into()).into()),
            ),
        ]),
    ];
    let mut rng = SEED;
    let mut total = 0u64;
    let mut args = 0u64;
    let p = exact_plan::Plan::default();
    for depth in [0, 1, 64, 65, 124, 125, 126, 127, 128, 256] {
        let nested = format!("{}0{}", "[".repeat(depth), "]".repeat(depth));
        compare_json(nested.as_bytes(), 0, &shapes[0]);
        compare_event(format!(r#"{{"exact:event":"ping","args":[{nested}]}}"#).as_bytes());
    }
    for byte in 0..=255u8 {
        compare_json(&[34, byte, 34], 2, &shapes[2]);
        compare_code(&p, &[byte]);
    }
    while total < 2_000_000 || args < 1_000_000 {
        let i = total;
        let x = draw(&mut rng);
        let b = x.to_le_bytes();
        let mut code = match i % 8 {
            0 => vec![8, b[0], b[1], b[2], b[3], 40],
            1 => vec![33, b[0], b[1], b[2], 40, 10, 0, 0, 40],
            2 => vec![0, b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7], 40],
            3 => vec![10, 0, 0, 47, 0, 0, b[1], b[2], 40],
            4 => vec![b[0], b[1], b[2], b[3], b[4], 40],
            5 => vec![40, b[0], b[1], b[2], b[3]],
            6 => vec![3, 12, 13, 40, b[0], b[1], b[2]],
            _ => b.to_vec(),
        };
        if i < 256 {
            code[0] = u8::try_from(i).unwrap()
        }
        if b[6] % 11 == 0 {
            code.truncate(usize::from(b[7]) % (code.len() + 1))
        }
        compare_code(&p, &code);

        let key = format!("s:海/{x}:{}", b[2]);
        let len = key.len();
        let mut address = match b[3] % 8 {
            0 => format!("/{i}/0:+{len}:{key}:0:"),
            1 => format!(":0:/{x}:000{len}:{key}"),
            2 => format!(":18446744073709551615:{key}"),
            3 => format!(":{len}:{key}:-1:x"),
            4 => format!(":3:{key}"),
            5 => format!("/{x}//:0:"),
            6 => format!(":{len}:{key}/3:2:é"),
            _ => format!("/{x}:{}:{key}", len + 1),
        }
        .into_bytes();
        if i % 113 == 0 {
            address.push(255)
        }
        compare_address(&address);
        let ordinal = match b[4] % 10 {
            0 => "4294967295".to_owned(),
            1 => "4294967296".to_owned(),
            2 => "18446744073709551616".to_owned(),
            3 => format!("+{i}"),
            4 => format!("-{i}"),
            5 => String::new(),
            6 => format!("000{x}"),
            7 => format!("{x}z"),
            _ => x.to_string(),
        };
        let name = if i % 17 == 0 {
            key.clone()
        } else {
            format!("d{ordinal}:{key}")
        };
        compare_repeat(&name, &key);

        let number = match i % 12 {
            0 => "-0".to_owned(),
            1 => "5e-324".to_owned(),
            2 => "18446744073709551616".to_owned(),
            3 => format!("-{i}.{}e-{}", b[1], b[0]),
            _ => x.to_string(),
        };
        let string = format!(r#""海{}\n\uD83D\uDE00""#, x);
        let list = format!("[null,{number}, {i},-0]");
        let record = format!(r#"{{"y":{list},"x":false,"\u0078":{string}}}"#);
        let (root, raw) = match i % 16 {
            0 | 1 => (0, number.clone()),
            2 => (1, (x % 2 == 0).to_string()),
            3 => (2, string.clone()),
            4 => (3, "null".to_owned()),
            5 => (4, number),
            6 => (5, list.clone()),
            7 | 8 => (6, record),
            9 => (6, format!(r#"{{"x":{string},"y":[],"z":{i}}}"#)),
            10 => (6, format!(r#"{{"x":{string}}}"#)),
            11 => (5, format!("[{i},false]")),
            12 => (6, format!(r#"{{"x":{string},"y":[]}}"#)),
            13 => (2, format!("\"{x}\u{1}\"")),
            14 => (0, format!("{x}e999")),
            _ => (0, format!("[{x},[true,null]]")),
        };
        let mut raw = raw.into_bytes();
        if i % 257 == 0 {
            raw.push(0xff)
        }
        if compare_json(&raw, root, &shapes[root as usize]) {
            args += 1
        }
        let mut event = match b[5] % 8 {
            0 => format!(r#"{{"exact:event":"xy","args":[{list},{string}]}}"#),
            1 => format!(r#"{{"args":[],"exact:event":"???","x":{x}}}"#),
            2 => format!(r#"{{"exact:event":"ping","args":[{x},null]}}"#),
            3 => format!(r#"{{"args":0,"args":[{string}],"exact:event":"p\u0069ng"}}"#),
            4 => format!(r#"{{"args":[{x}],"exact:event":"bad","exact:event":"ping"}}"#),
            5 => format!(r#"{{"exact:event":"ping","args":[{x}],"bad":1e500}}"#),
            6 => format!(r#"{{"exact:event":"ping","args":[{list}],"unused":{{"s":"\uDE00"}}}}"#),
            _ => format!(
                "{{\n\"exact:event\":\"ping\",\r\n\"args\": [ {} ] }}",
                String::from_utf8_lossy(&raw)
            ),
        }
        .into_bytes();
        if i % 89 == 0 {
            event.push(0xff)
        }
        compare_event(&event);
        total += 1;
    }
    println!("seed={SEED} cases={total} arguments={args}");
}

// Exercise the actual release adapter, including its profile switch.
mod release_counts {
    use super::{counted, numbered as reference};
    use crate as regions_k;
    use exact_core_eval::Trap;
    include!("harvest/adapter_counts.rs");

    pub fn check() -> usize {
        let cases: &[(&[&str], &[&str])] = &[
            (&["d99999999999999999999999:", "d1 s:a", "d0", "d18446744073709551616x",
               "d18446744073709551615:"], &["d","x"]),
            (&["d18446744073709551615:x"], &["x","x"]),
            (&["d2:x","d18446744073709551615:x"], &["x","x"]),
            (&["d18446744073709551614:x"], &["x","x","x"]),
            (&["d18446744073709551614:"], &["","",""]),
        ];
        for &(kept, fresh) in cases {
            let mut map=counted(kept.iter().copied());
            let mut k=Counts::new(kept.len()+fresh.len());
            for name in kept {k.add(name,true,&mut []);}
            for key in fresh {
                assert_eq!(numbered(key.to_string(),&mut k),reference(key.to_string(),&mut map),
                    "release {kept:?} {fresh:?}");
            }
        }
        cases.len()
    }
}
