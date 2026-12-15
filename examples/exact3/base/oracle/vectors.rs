// Standalone Rust oracle. Print K tests with literal answers, without linking K.
use std::fmt::Write;
fn lit(s: &[u8]) -> String {
    let mut b = String::from("b\"");
    for x in s {
        write!(b, "\\x{x:02x}").unwrap();
    }
    b.push('"');
    b
}
fn seed(mut x: u64) -> u64 {
    x ^= x << 13;
    x ^= x >> 7;
    x ^ (x << 17)
}
fn start(i: usize) {
    println!("\n@export_abi\npub fn test_base_replay_{i}() -> bool:\n\tfacets no_gc, fuel");
}
fn end() {
    println!("\treturn true");
}
fn bytes(var: &str, bytes: &[u8]) {
    println!(
        "\tif not base_expected(a: {var}.as_slice(), b: {}): return false",
        lit(bytes)
    );
}
fn text() {
    let random = seed(9874563).to_le_bytes();
    for (i, &s) in [
        b"" as &[u8],
        b"ab",
        b"::",
        b"z",
        b"\xed\xa0\x80",
        b"\xf0\x9f",
        "😀:Straße:Σ".as_bytes(),
        "AΣ".as_bytes(),
        "AΣ'B".as_bytes(),
        "AΣ' ".as_bytes(),
        &random,
    ]
    .iter()
    .enumerate()
    {
        start(i);
        let input = lit(s);
        let cmp = s.cmp(b"abc") as i32;
        let pos = s.iter().position(|&b| b == 58).map_or(-1, |j| j as i64);
        println!("\tif base_compare(a: {input}, b: b\"abc\")!={cmp}: return false");
        println!("\tif base_find(s: {input}, needle: b\":\", start: 0)!={pos}: return false");
        let fields: Vec<_> = s.split(|&b| b == 58).collect();
        println!(
            "\tvar ends: FixedArray[u32, 8]=fixed_new()\n\tif base_split(s: {input}, sep: 58, edit ends: ends.as_mut_slice())!={}: return false",
            fields.len()
        );
        let mut p = 0;
        for (j, field) in fields.iter().enumerate() {
            p += field.len();
            println!("\tif ends[{j}]!={p}: return false");
            p += 1;
        }
        let valid = std::str::from_utf8(s);
        let code = valid.map_or_else(
            |e| e.valid_up_to() as u64 | ((e.error_len().unwrap_or(0) as u64) << 32),
            |v| v.len() as u64,
        );
        println!("\tif base_validate({input})!={code}: return false");
        if let Ok(st) = valid {
            println!("\tvar buf: FixedArray[u8, 64]=fixed_new()");
            for (j, c) in st.char_indices() {
                let expected = ((j + c.len_utf8()) as u64) << 32 | c as u64;
                println!("\tif base_scalar(s: {input}, at: {j})!={expected}: return false");
            }
            for (upper, want) in [(true, st.to_uppercase()), (false, st.to_lowercase())] {
                println!(
                    "\tif base_case(s: {input}, upper: {upper}, edit dst: buf.as_mut_slice())!={}: return false",
                    want.len()
                );
                bytes("buf", want.as_bytes());
                println!(
                    "\tif base_ascii(edit s: buf.as_mut_slice(), upper: {})!=64: return false",
                    !upper
                );
                bytes(
                    "buf",
                    if upper {
                        want.to_ascii_lowercase()
                    } else {
                        want.to_ascii_uppercase()
                    }
                    .as_bytes(),
                );
            }
        }
        end();
    }
}

fn vector() {
    for i in 0..3 {
        start(i);
        let mut v = Vec::new();
        let mut records = Vec::new();
        let src = seed(1234 + i as u64).to_le_bytes();
        let ops = [
            (0, 2),
            (2, 1),
            (0, u32::MAX),
            (3, 1),
            (0, 0),
            (0, u32::MAX),
            (8, 2),
            (4, 2),
        ];
        println!(
            "\tvar ops: FixedArray[u64, 8]=fixed_new()\n\tvar trace: FixedArray[u64, 8]=fixed_new()\n\tvar dst: FixedArray[u8, 2]=fixed_new()\n\tvar src: FixedArray[u64, 16]=fixed_new()\n\tvar pairs: FixedArray[u64, 4]=fixed_new()"
        );
        for (j, &x) in src.iter().enumerate() {
            println!("\tsrc[{}]={x}\n\tsrc[{}]={}", 2 * j, 2 * j + 1, 255 - x);
        }
        let mut trace = Vec::new();
        for (j, (at, n)) in ops.into_iter().enumerate() {
            println!("\tops[{j}]={}", at as u64 | ((n as u64) << 32));
            let status = match n {
                0 => {
                    v.truncate(at);
                    records.truncate(at);
                    0
                }
                u32::MAX => {
                    records.pop();
                    u64::from(v.pop().is_none())
                }
                _ if at + n as usize > src.len() => 2,
                _ if v.len() + n as usize > 2 => 3,
                _ => {
                    let part = &src[at..at + n as usize];
                    v.extend_from_slice(part);
                    records.extend(part.iter().map(|&b| [b, 255 - b]));
                    0
                }
            };
            trace.push((status << 32) | v.len() as u64);
        }
        for call in [format!("base_bytes(src: {}, ops: ops.as_slice(), edit dst: dst.as_mut_slice(), edit trace: trace.as_mut_slice())",lit(&src)),
                     "base_records(src: src.as_slice(), ops: ops.as_slice(), edit dst: pairs.as_mut_slice(), edit trace: trace.as_mut_slice())".into()]{
            println!("\tif {call}!={}: return false",v.len());
            for (j,t) in trace.iter().enumerate(){println!("\tif trace[{j}]!={t}: return false\n\ttrace[{j}]=99");}
        }
        bytes("dst", &v);
        for (j, x) in records.iter().flatten().enumerate() {
            println!("\tif pairs[{j}]!={x}: return false");
        }
        end();
    }
}
include!("allchars.rs");
include!("utf8.rs");
include!("merge_vectors.rs");
include!("ascii_vectors.rs");
include!("narrow_vectors.rs");
include!("number_edges.rs");
include!("shared_vectors.rs");
include!("seed.rs");
include!("pull_vectors.rs");
fn main() {
    if std::env::args().nth(1).as_deref() == Some("literal_count") {
        println!("{}", upstream().len());
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("powers") {
        println!("{}", lit(&power_bytes()));
        return;
    }
    println!(
        "fn base_expected(a,b: Slice[u8]) -> bool:\n\tif b.len>a.len: return false\n\tfor i in 0..<b.len:\n\t\tif a[i]!=b[i]: return false\n\treturn true"
    );
    match std::env::args().nth(1).unwrap().as_str() {
        "text" => {
            text();
            scalars();
            for (idx,group) in utf8_edges().chunks(16).enumerate() {
                start(200+idx);
                for v in group {
                    let s=[&[0xc3,0xa9][..],v].concat();
                    let (code,first)=utf8_result(&s);
                    println!("\tif base_validate({})!={code} or base_scalar(s: {}, at: 2)!={first}: return false",lit(&s),lit(&s));
                }
                end();
            }
        }
        "radix" => radix(),
        "cursor" => cursor(),
        "pull" => {
            number_vectors();
            event_vectors();
        }
        "checksum" => checksum(),
        "ignore" => { ignored_vectors(); typed_vectors(); },
        "bulk" => bulk_vectors(),
        "allchars" => allchars(),
        "vector" => vector(),
        "number" => {number(); number_edges(); audit_numbers();},
        "order" => order(),
        "merge" => merge_vectors(),
        "ascii" => ascii_vectors(),
        "narrow" => narrow_vectors(),
        "sizes" => sizes_vectors(),
        "table" => {
            table();
            bits();
        }
        "codec" => codec(),
        "json" => {
            json();
            tokens();
        }
        "digest" => { digest(); length_words(); },
        _ => panic!("unknown module"),
    }
}

fn number() {
    use std::num::IntErrorKind::*;
    for (i, s) in [
        "",
        "-0",
        "-9223372036854775808",
        "-9223372036854775809",
        "18446744073709551616",
        "1.25",
        "5e-324",
        "NaN",
        "1e-",
        "1e400",
        "-2.6e-10",
        &seed(894859403).to_string(),
    ]
    .iter()
    .enumerate()
    {
        start(i);
        println!(
            "\tvar val: FixedArray[u64, 1]=fixed_new()\n\tvar buf: FixedArray[u8, 350]=fixed_new()"
        );
        for flag in [false, true] {
            let want = if flag {
                s.parse::<i64>().map(|v| v as u64)
            } else {
                s.parse::<u64>()
            };
            let code = want.as_ref().map_or_else(
                |e| match e.kind() {
                    Empty => 1,
                    InvalidDigit => 2,
                    PosOverflow => 3,
                    NegOverflow => 4,
                    _ => panic!(),
                },
                |_| 0,
            );
            let x = want.unwrap_or(42);
            let input = lit(s.as_bytes());
            println!(
                "\tval[0]=42\n\tif base_integer(s: {input}, is_signed: {flag}, edit dst: val.as_mut_slice())!={code} or val[0]!={x}: return false"
            );
            if code == 0 {
                let text = if flag {
                    (x as i64).to_string()
                } else {
                    x.to_string()
                };
                println!(
                    "\tif base_digits(bits: {x}, is_signed: {flag}, edit dst: buf.as_mut_slice())!={}: return false",
                    text.len()
                );
                bytes("buf", text.as_bytes());
            }
            let want = if flag {
                s.parse::<f32>()
                    .map(|x| (x.to_bits() as u64, x.to_string()))
            } else {
                s.parse::<f64>().map(|x| (x.to_bits(), x.to_string()))
            };
            let code = if want.is_ok() {
                0
            } else if s.is_empty() {
                1
            } else {
                2
            };
            let (bits, text) = want.unwrap_or((42, String::new()));
            let check=if text=="NaN" {
                if flag {"(val[0]&0x7fffffff)<=0x7f800000".to_string()}
                else {"(val[0]&0x7fffffffffffffff)<=0x7ff0000000000000".to_string()}
            } else {format!("val[0]!={bits}")};
            println!("\tval[0]=42\n\tif base_float(s: {input}, single: {flag}, edit dst: val.as_mut_slice())!={code} or {check}: return false");
            if code == 0 {
                println!(
                    "\tif base_display(bits: {bits}, single: {flag}, json: false, edit dst: buf.as_mut_slice())!={}: return false",
                    text.len()
                );
                bytes("buf", text.as_bytes());
            }
        }
        end();
    }
}
fn order() {
    for (i, suffix) in ["32", "64", "_signed"].iter().enumerate() {
        start(i);
        let ty = if i == 0 { "u32" } else { "u64" };
        let mut keys = [0, 3, u64::MAX, 1 << 63, seed(823748), 3, 0, seed(717857)];
        if i == 0 {
            for k in &mut keys {
                *k = *k as u32 as u64;
            }
        }
        println!(
            "\tvar keys: FixedArray[{ty}, 8]=fixed_new()\n\tvar p: FixedArray[u32, 8]=fixed_new()"
        );
        for (j, k) in keys.iter().enumerate() {
            println!("\tkeys[{j}]={k}");
        }
        let key = |j: &usize| {
            if i == 2 {
                keys[*j] as i64 as i128
            } else {
                keys[*j] as i128
            }
        };
        let mut p: Vec<_> = (0..keys.len()).collect();
        p.sort_by_key(key);
        println!(
            "\tif not base_sort{suffix}(keys: keys.as_slice(), edit p: p.as_mut_slice()): return false"
        );
        for (j, k) in p.iter().enumerate() {
            println!("\tif p[{j}]!={k}: return false");
        }
        for x in [0, 1, 3, 4] {
            println!(
                "\tif base_lower{suffix}(keys: keys.as_slice(), p: p.as_slice(), key: {x})!={}: return false",
                p.partition_point(|j| key(j) < x)
            );
        }
        end();
    }
}

fn table() {
    for i in 0..2 {
        start(i);
        let mut map = std::collections::HashMap::new();
        println!("\tvar slots: FixedArray[u64, 4]=fixed_new()");
        let data = b"xyxz";
        for (j, (at, op)) in [
            (0, 1),
            (1, 1),
            (3, 1),
            (2, 0),
            (2, 1),
            (1, 2),
            (3, 1),
            (1, 0),
            (2, 2),
            (0, 0),
            (3, 0),
        ]
        .into_iter()
        .enumerate()
        {
            let key = data[at];
            let value = seed(j as u64) as u32;
            let prev = map.get(&key).copied();
            let mut result = prev.map_or(0, |x: u32| 0x100000000 | x as u64);
            if op == 1 {
                if map.len() == 2 && prev.is_none() {
                    result = 0x300000000;
                } else {
                    if prev.is_none() {
                        result = 0x200000000;
                    }
                    map.insert(key, value);
                }
            }
            if op == 2 {
                map.remove(&key);
            }
            let call = if i == 0 {
                format!("64(edit slots: slots.as_mut_slice(), key: {key}")
            } else {
                format!(
                    "_bytes(edit slots: slots.as_mut_slice(), data: {}, at: {at}, n: 1",
                    lit(data)
                )
            };
            println!("\tif base_map{call}, op: {op}, value: {value})!={result}: return false");
        }
        end();
    }
}
fn codec() {
    use base64::{Engine, engine::general_purpose::STANDARD};
    for (i, &s) in [b"" as &[u8], b"f", b"fo", b"foo", &seed(785).to_be_bytes()]
        .iter()
        .enumerate()
    {
        start(i);
        println!("\tvar buf: FixedArray[u8, 64]=fixed_new()");
        let h: String = s.iter().map(|b| format!("{b:02x}")).collect();
        for (a, b, value) in [
            ("hex", "unhex", h),
            ("encode64", "decode64", STANDARD.encode(s)),
        ] {
            println!(
                "\tif base_{a}(s: {}, edit dst: buf.as_mut_slice())!={}: return false",
                lit(s),
                value.len()
            );
            bytes("buf", value.as_bytes());
            println!(
                "\tif base_{b}(s: {}, edit dst: buf.as_mut_slice())!={}: return false",
                lit(value.as_bytes()),
                s.len()
            );
            bytes("buf", s);
        }
        for invalid in [b"Zh==" as &[u8], b"Zg", b"=abc"] {
            assert!(STANDARD.decode(invalid).is_err());
            println!(
                "\tif base_decode64(s: {}, edit dst: buf.as_mut_slice())!=-2: return false",
                lit(invalid)
            );
        }
        end();
    }
}
fn json() {
    let random = format!("[null,{},-0.0,1.25]", seed(723648));
    for (i, s) in [
        r#"{"z":1,"a":null,"\u0061":[{},2]}"#,
        r#"{"b":[],"x":[1.0,{},true],"a":{"c":3}}"#,
        "[1,]",
        "1e400",
        "-0",
        "true",
        "9e308",
        r#"{"\ud800\udfff":1,"\udbff\udfff":2}"#,
        r#""\ud800\ue000""#,
        r#""\ud800""#,
        r#""\ud83d\ude00""#,
        "1.2e-40",
        &random,
    ]
    .iter()
    .enumerate()
    {
        let input = lit(s.as_bytes());
        let value = serde_json::from_str::<serde_json::Value>(s);
        start(i);
        println!(
            "\tvar tape: FixedArray[u32, 128]=fixed_new()\n\tvar buf: FixedArray[u8, 256]=fixed_new()"
        );
        println!("\tif base_accept({input})!={}: return false", value.is_ok());
        let pretty = value
            .as_ref()
            .map(serde_json::to_vec_pretty)
            .ok()
            .map(Result::unwrap);
        let want = value.map(|v| serde_json::to_vec(&v).unwrap());
        println!(
            "\tif base_json(s: {input}, edit tape: tape.as_mut_slice(), edit dst: buf.as_mut_slice())!={}: return false",
            want.as_ref().map_or(-2, |v| v.len() as i64)
        );
        if let Ok(v) = want {
            bytes("buf", &v);
        }
        println!(
            "\tif base_json_pretty(s: {input}, edit tape: tape.as_mut_slice(), edit dst: buf.as_mut_slice())!={}: return false",
            pretty.as_ref().map_or(-2, |v| v.len() as i64)
        );
        if let Some(v) = pretty {
            bytes("buf", &v);
        }
        let quoted = serde_json::to_vec(s).unwrap();
        println!(
            "\tif base_quote(s: {input}, edit dst: buf.as_mut_slice())!={}: return false",
            quoted.len()
        );
        bytes("buf", &quoted);
        end();
    }
}

fn digest() {
    use sha2::{Digest, Sha256, Sha384, Sha512};
    let random = seed(1498314).to_le_bytes().repeat(16);
    for (i, s) in [
        b"" as &[u8],
        b"abc",
        &random[..55],
        &random[..56],
        &random[..64],
        &random[..111],
        &random[..112],
        &random[..128],
    ]
    .iter()
    .enumerate()
    {
        start(i);
        println!("\tvar buf: FixedArray[u8, 64]=fixed_new()");
        for (width, v) in [
            (256, Sha256::digest(s).to_vec()),
            (384, Sha384::digest(s).to_vec()),
            (512, Sha512::digest(s).to_vec()),
        ] {
            println!(
                "\tif base_sha{width}(s: {}, edit dst: buf.as_mut_slice())!={}: return false",
                lit(s),
                v.len()
            );
            bytes("buf", &v);
        }
        end();
    }
}

fn length_words() {
    for (i, n) in [(1u64<<29)-1,1<<29,(1<<29)+1,u32::MAX as u64,2*u32::MAX as u64].into_iter().enumerate() {
        start(600+i);
        println!("\tvar block: FixedArray[u8, 64]=fixed_new()\n\tvar w: FixedArray[u64, 80]=fixed_new()");
        println!("\tlet size: u64={n}\n\tlet _=base_pad256(edit block:, size:)\n\tlet _=base_pad512(edit w:, total: size)");
        for (j,b) in (n*8).to_be_bytes().iter().enumerate() {
            println!("\tif block[{}]!={b}: return false",56+j);
        }
        println!("\tif w[15]!={}: return false", n*8);
        end();
    }
}
