// Compare raw value listings, call and answer envelopes and manifest names.
use exact_engine_api::{CallFailure, CallFailureKind, Reply};
use exact_engine_carrier::{args_json, Answered, Asked};
use serde_json::json;
mod linked {
    include!(concat!(env!("K_ABI"), "/carrier.rs"));
    include!(concat!(env!("K_ABI"), "/adapter.inc"));
}
use linked::ffi;

fn wire(line: &[u8], reply: bool) {
    // The same loans as the adapter's unpack.
    let n = line.len();
    let mut b = vec![0; n];
    let mut t = vec![0; 4 * n + 4];
    let mut text = vec![0; n];
    let mut bytes = vec![0; n];
    let mut meta = [0; 3];
    let tag = ffi::ec_unpack(line, reply, &mut b, &mut t, &mut text, &mut bytes, &mut meta).unwrap();
    let shown = String::from_utf8_lossy(line);
    let key = meta[0];
    let text = &text[..meta[1] as usize];
    let data = &bytes[..meta[2] as usize];
    if reply {
        let r = serde_json::from_slice::<Answered>(line);
        match (&r, tag) {
            (Err(_), 0) => (),
            (Ok(a), 2) if a.reply == Reply::Called(Ok(data.to_vec())) && a.key == key => (),
            (Ok(a), 3..=5) if a.key == key => {
                let kind = [
                    CallFailureKind::UnknownSource,
                    CallFailureKind::BadArguments,
                    CallFailureKind::Unavailable,
                ][(tag - 3) as usize];
                let message = String::from_utf8(text.to_vec()).expect("K message is UTF-8");
                assert_eq!(a.reply, Reply::Called(Err(CallFailure { kind, message })), "input {shown:?}");
            }
            // K leaves every other variant to the Reply decoder.
            (Ok(a), 6) if !matches!(a.reply, Reply::Called(_)) => (),
            (Err(_), 6) => (),
            _ => panic!("input {shown:?}: Rust {r:?}, K tag {tag}"),
        }
    } else {
        let r = serde_json::from_slice::<Asked>(line).ok();
        let k = (tag != 0).then(|| (key, text, data));
        assert_eq!(
            r.as_ref().map(|a| (a.key, a.source.as_bytes(), a.args.as_slice())),
            k,
            "input {shown:?}"
        );
        if r.is_some() {
            assert_eq!(tag, 1, "input {shown:?}")
        }
    }
}

// Compose an envelope from typed atoms and structural perturbations.
fn envelope(seed: u32, i: u32, reply: bool) -> Vec<u8> {
    let pick = |shift: u32, n: usize| (seed.rotate_right(shift) as usize ^ i as usize) % n;
    let keys = [
        seed.to_string(), "18446744073709551615".into(), "18446744073709551616".into(),
        "-1".into(), "1.0".into(), "1e2".into(), "0".into(), "\"1\"".into(), "null".into(), "01".into(),
    ];
    let args = [
        format!("[{}]", seed & 255), "[]".into(), "[256]".into(), "[-1]".into(), "[1,2,255]".into(),
        "\"x\"".into(), "null".into(), "[[1]]".into(), "[1.5]".into(), "[0,]".into(), "[ 7 , 8 ]".into(),
    ];
    let texts = [
        "\"\"", "\"x\\n雪\"", "\"\\u0000\"", "\"\\ud800\"", "\"\\ud83d\\ude00\"", "\"\u{1}\"",
        "\"\\\"\"", "1", "null", "\"\\/\"", "\"\\u+041\"",
    ];
    let a = &args[pick(3, args.len())];
    let m = texts[pick(7, texts.len())];
    let mut fields: Vec<(String, String)> = vec![("key".into(), keys[pick(11, keys.len())].clone())];
    if reply {
        let kind = ["\"UnknownSource\"", "\"BadArguments\"", "\"Unavailable\"", "\"Other\"", "0"][pick(13, 5)];
        let value = match pick(17, 12) {
            0..=2 => format!(r#"{{"Called":{{"Ok":{a}}}}}"#),
            3 | 4 => format!(r#"{{"Called":{{"Err":{{"kind":{kind},"message":{m}}}}}}}"#),
            5 => format!(r#"{{"Called":{{"Err":{{"message":{m},"kind":{kind}}}}}}}"#),
            6 => format!(r#"{{"Called":{{"Err":[{kind},{m}]}}}}"#),
            7 => format!(r#"{{"Failed":{{"kind":"Timeout","message":{m}}}}}"#),
            8 => format!(r#"{{"Response":{{"status":200,"headers":[],"body":{a}}}}}"#),
            9 => format!(r#"{{"Called":{{"Ok":{a},"Err":null}}}}"#),
            10 => r#"{"Called":{}}"#.into(),
            _ => "\"Called\"".into(),
        };
        fields.push(("reply".into(), value));
    } else {
        fields.push(("source".into(), m.into()));
        fields.push(("args".into(), a.clone()));
    }
    match pick(19, 9) {
        0 => fields.reverse(),
        1 => fields.push(("extra".into(), "[".repeat(126 + (seed % 5) as usize) + &"]".repeat(126 + (seed % 5) as usize))),
        2 => {
            let first = fields[0].clone();
            fields.push(first)
        }
        3 => {
            fields.pop();
        }
        4 => fields.insert(1, ("unknown".into(), r#"{"a":[1,{"b":null}]}"#.into())),
        _ => (),
    }
    let mut out = if pick(23, 7) == 0 {
        let values: Vec<_> = fields.iter().map(|(_, v)| v.as_str()).collect();
        format!("[{}]", values.join(","))
    } else {
        let pairs: Vec<_> = fields.iter().map(|(k, v)| format!("\"{k}\":{v}")).collect();
        format!("{{{}}}", pairs.join(","))
    }
    .into_bytes();
    match pick(29, 11) {
        0 => out.push(b'\n'),
        1 => out.insert(0, b' '),
        2 => out.push(b'x'),
        3 => out.push(0),
        4 => {
            if let Some(at) = out.iter().position(|&c| c == b'x') {
                out[at] = 0xff
            }
        }
        5 => {
            out.pop();
        }
        _ => (),
    }
    out
}

use std::path::{Path, PathBuf};
include!(concat!(env!("K_ABI"), "/paths.rs"));

// A TOML basic string, escaped so any generated text parses.
fn basic(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 32 || c as u32 == 127 => out.push_str(&format!("\\u{:04X}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

// Text built from atoms that steer toml_writer's string and key choice.
fn atoms(seed: u32, salt: u32) -> String {
    const ATOMS: [&str; 18] = [
        "a", "'", "\"", "\\", "\n", "\t", "\u{1}", "\u{7f}", "雪", " ", "-", "_", ".", "/", ":", "'''", "\"\"\"", "\r",
    ];
    let mut x = seed ^ salt.wrapping_mul(0x9e37_79b9);
    let mut out = String::new();
    for _ in 0..(x % 7) {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        out.push_str(ATOMS[(x >> 24) as usize % ATOMS.len()]);
    }
    out
}

const FLOATS: [&str; 14] = [
    "1e300", "5e-324", "0.1", "-1.5", "1e15", "123456789.0", "1e16", "2.5e-7", "inf", "-inf", "nan", "-nan", "+0.0", "-0.0",
];
const DATES: [&str; 8] = [
    "1979-05-27 07:32:00.999999-07:00",
    "1979-05-27t07:32:00z",
    "1979-05-27 07:32:00",
    "07:32:00.000",
    "1979-05-27T07:32:00.123456789123+00:00",
    "1979-05-27T00:00:00-00:00",
    "0001-01-01",
    "07:32:00.5",
];

fn step(x: &mut u32) -> u32 {
    *x = x.wrapping_mul(1664525).wrapping_add(1013904223);
    *x >> 8
}

// Keys stay distinct within a table: each form ends in its index.
fn toml_key(x: &mut u32, i: u32) -> String {
    let r = step(x);
    match r % 4 {
        0 => format!("k{i}"),
        1 => basic(&format!("{}{i}", atoms(r, i))),
        2 => format!("'{i} q'"),
        _ => format!("path{}", if i == 0 { String::new() } else { i.to_string() }),
    }
}

// A random TOML value: every scalar kind, nested arrays, inline tables
// and arrays of inline tables.
fn toml_value(x: &mut u32, depth: u32) -> String {
    let r = step(x);
    match r % if depth >= 3 { 7 } else { 10 } {
        0 => format!("{}", (r as i32) - (1 << 22)),
        1 => ["0x1f", "0o17", "0b101", "-0", "+1_000", "9223372036854775807", "-9223372036854775808"]
            [(r >> 4) as usize % 7]
            .to_string(),
        2 => FLOATS[(r >> 4) as usize % FLOATS.len()].to_string(),
        3 => {
            let f = f64::from_bits(((step(x) as u64) << 40) ^ ((step(x) as u64) << 20) ^ step(x) as u64);
            if f.is_finite() { format!("{f:?}") } else { "1.5".into() }
        }
        4 => DATES[(r >> 4) as usize % DATES.len()].to_string(),
        5 => if r & 16 == 0 { "true".into() } else { "false".into() },
        6 => basic(&atoms(r, depth)),
        7 => {
            let items: Vec<String> = (0..(r >> 4) % 4).map(|_| toml_value(x, depth + 1)).collect();
            format!("[{}]", items.join(", "))
        }
        8 => {
            let items: Vec<String> =
                (0..(r >> 4) % 4).map(|i| format!("{} = {}", toml_key(x, i), toml_value(x, depth + 1))).collect();
            format!("{{{}}}", items.join(", "))
        }
        _ => {
            let items: Vec<String> = (0..1 + (r >> 4) % 3)
                .map(|_| {
                    let inner: Vec<String> = (0..step(x) % 3)
                        .map(|i| format!("{} = {}", toml_key(x, i), toml_value(x, depth + 2)))
                        .collect();
                    format!("{{{}}}", inner.join(", "))
                })
                .collect();
            format!("[{}]", items.join(", "))
        }
    }
}

// A crates.io patch table with values, entry tables, sub-tables and
// arrays of tables.
fn document(seed: u32) -> String {
    let mut x = seed ^ 0x5bd1_e995;
    let mut doc = String::from("[patch.crates-io]\n");
    for i in 0..step(&mut x) % 4 {
        let k = toml_key(&mut x, i);
        let v = if k.starts_with("path") && step(&mut x) % 4 != 0 { basic(&atoms(x, i)) } else { toml_value(&mut x, 0) };
        doc += &format!("{k} = {v}\n");
    }
    for t in 0..step(&mut x) % 3 {
        match step(&mut x) % 3 {
            0 => {
                doc += &format!("[patch.crates-io.t{t}]\npath = {}\n", basic(&atoms(x, t)));
                for i in 0..step(&mut x) % 3 {
                    doc += &format!("v{i} = {}\n", toml_value(&mut x, 1));
                }
                if step(&mut x) % 2 == 0 {
                    doc += &format!("[patch.crates-io.t{t}.sub]\nq = {}\n", toml_value(&mut x, 1));
                }
            }
            1 => {
                for _ in 0..1 + step(&mut x) % 2 {
                    doc += &format!("[[patch.crates-io.t{t}]]\n");
                    for i in 0..step(&mut x) % 3 {
                        doc += &format!("v{i} = {}\n", toml_value(&mut x, 1));
                    }
                }
            }
            _ => doc += &format!("[patch.crates-io.t{t}.a.b]\n"),
        }
    }
    doc
}

// Rust's patches() against the adapter's manifest_part over linked K,
// refusal texts included. Some roots are not UTF-8.
fn compare_patches(doc: &str, seed: u32) -> bool {
    use std::os::unix::ffi::OsStrExt;
    let root: &[u8] = match seed % 7 {
        0 => b"/t\xffq",
        1 | 3 => b"/t/",
        _ => b"/t",
    };
    let root = Path::new(std::ffi::OsStr::from_bytes(root));
    let expected = exact_engine_carrier::patches(doc, root);
    let actual = linked::manifest_part(doc, root, 2);
    assert_eq!(expected, actual, "input {doc:?} root {root:?}");
    actual.is_ok()
}

fn documents(seed: u32) -> bool {
    compare_patches(&document(seed), seed)
}

// A generated document with one to three edits that often break it, so
// toml's refusal text is compared: patches() and manifest_path_deps().
fn broken(seed: u32) -> bool {
    const EDITS: [&str; 24] = [
        "\"", "'", "=", "[", "]", "{", "}", ",", "\n", ".", "#", "\\", " ", "x", "1",
        "\"\"\"", "\r", "\t", "\u{0}", "é", "]]", "==", "1979-13-01", "\\u12",
    ];
    let mut x = seed ^ 0x2f6b_1c35;
    let mut doc = document(seed);
    for _ in 0..1 + step(&mut x) % 3 {
        let mut at = step(&mut x) as usize % (doc.len() + 1);
        while !doc.is_char_boundary(at) {
            at -= 1;
        }
        match step(&mut x) % 3 {
            0 if at < doc.len() => {
                let c = doc[at..].chars().next().unwrap();
                doc.replace_range(at..at + c.len_utf8(), "");
            }
            1 => {
                let line = doc[..at].rfind('\n').map_or(0, |i| i + 1);
                let end = doc[at..].find('\n').map_or(doc.len(), |i| at + i + 1);
                let copy = doc[line..end].to_string();
                doc.insert_str(end, &copy);
            }
            _ => doc.insert_str(at, EDITS[step(&mut x) as usize % EDITS.len()]),
        }
    }
    let ok = compare_patches(&doc, seed);
    let expected = manifest_path_deps(&doc);
    let actual = linked::manifest_part(&doc, Path::new(""), 1)
        .map(|s| s.split_terminator('\0').map(PathBuf::from).collect::<Vec<_>>());
    assert_eq!(expected, actual, "input {doc:?}");
    ok
}

fn projections(seed: u32) {
    let p = seed.to_string();
    let manifest=match (seed>>16)%12 {
        10=>format!("[patch.crates-io]\n{} = {{ path = {}, version = {} }}\n{} = {{ git = {} }}\n{} = {}",
            basic(&atoms(seed,1)),basic(&atoms(seed,2)),basic(&atoms(seed,3)),basic(&format!("k{}",atoms(seed,4))),basic(&atoms(seed,5)),basic(&format!("s{}",atoms(seed,6))),basic(&atoms(seed,7))),
        11=>format!("[patch.crates-io.{}]\npath = {}\nbranch = {}",basic(&atoms(seed,8)),basic(&atoms(seed,9)),basic(&atoms(seed,10))),
        0=>format!("[patch.crates-io]\nz={{path='z{p}'}}\na={{path='a{p}'}}\n"),
        1=>format!("patch.crates-io.n{p}.path='/abs/{p}'"),
        2=>format!("[patch.crates-io.n{p}]\npath='local'\noptional=true\nversion='1'"),
        3=>format!("patch={{crates-io={{n{p}={{path='x'}}}}}}"),
        4=>format!("target = {{ 'cfg(unix)' = {{ dependencies = {{ a = {{ path = 'p{p}' }} }} }} }}"),
        5=>format!("[dependencies]\nz={{path='z{p}'}}\na={{path='a{p}'}}\n[build-dependencies]\nb={{path='b'}}"),
        6=>format!("[patch.crates-io]\na={{git='https://example.invalid/{p}',rev='x'}}"),
        7=>format!("patch.crates-io={p}"),
        8=>format!("patch.crates-io.z.path={p}"),
        _=>format!("patch.another.a.path='z{p}'\n[dependencies]\nabc='1'")
    };
    let mut events = [0; 512];
    let mut decoded = [0; 256];
    let mut dst = [0; 512];
    let mut scratch = [0; 512];
    let expected = manifest_path_deps(&manifest).unwrap();
    let n = ffi::ec_cargo(
        manifest.as_bytes(),
        b"",
        1,
        &mut events,
        &mut decoded,
        &mut dst,
        &mut scratch,
    )
    .unwrap();
    let paths = std::str::from_utf8(&dst[..n as usize])
        .unwrap()
        .split_terminator('\0')
        .map(PathBuf::from)
        .collect::<Vec<_>>();
    assert_eq!(expected, paths, "input {manifest:?}");
    let root = if seed & 1 == 0 { "/t" } else { "/t/" };
    let expected = exact_engine_carrier::patches(&manifest, Path::new(root));
    let n = ffi::ec_cargo(
        manifest.as_bytes(),
        root.as_bytes(),
        2,
        &mut events,
        &mut decoded,
        &mut dst,
        &mut scratch,
    )
    .unwrap();
    let actual = match n {
        4294967293 => Err("Cargo requires a table for crates.io patches".to_string()),
        4294967294 => Err("Cargo patch paths must be strings".to_string()),
        0..=512 => Ok(std::str::from_utf8(&dst[..n as usize]).unwrap().to_string()),
        _ => panic!("input {manifest:?} gave status {n}"),
    };
    assert_eq!(expected, actual, "input {manifest:?}");
}

fn main() {
    let mut seed = 0x649bce11u32;
    let mut counts = [0usize; 6];
    let mut written = 0usize;
    for i in 0..1_000_000u32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut s = vec![5; (seed >> 24) as usize % 7];
        let word = seed.to_le_bytes();
        match i % 16 {
            0 => s.push((i >> 4) as u8),
            1 => s.extend_from_slice(&[1, word[0]]),
            2 => {
                s.push(2);
                s.extend_from_slice(&4u32.to_le_bytes());
                s.extend_from_slice(&word)
            }
            3 => {
                s.push(0);
                s.extend_from_slice(&((u64::from(seed) << 32) | u64::from(i)).to_le_bytes())
            }
            4 => s.extend_from_slice(&[6, 2, 0, 0, 0, 3, 4]),
            5 => s.extend_from_slice(&[7, 1, 0, 0, 0, 6, 0, 0, 0, 0]),
            6 => {
                s.push(6);
                s.extend_from_slice(&word)
            }
            7 => s.extend_from_slice(&[2, 1, 0, 0, 0, word[0]]),
            8 => s.extend_from_slice(&[3, word[2]]),
            9 => {
                s.resize(64 + (seed >> 31) as usize, 5);
                s.push(3)
            }
            10 => s.extend_from_slice(&[0, word[1], word[0]]),
            11 => s.extend_from_slice(&[6, 2, 0, 0, 0, 5, 3, word[1]]),
            12 => s.extend_from_slice(&[2, 0, 0, 0, 0]),
            13 => s.extend_from_slice(&[2, 2, 0, 0, 0, word[1] & 127, word[2] & 127]),
            14 => s.extend_from_slice(&[1]),
            _ => s.extend_from_slice(&word),
        }
        assert_eq!(args_json(&s), linked::args_json(&s), "input {s:?}");
        counts[0] += 1;
        wire(&envelope(seed, i, false), false);
        counts[1] += 1;
        wire(&envelope(seed, i, true), true);
        counts[2] += 1;
        let toml = match i % 8 {
            7 => "[package]\nname = \"\"\n".into(),
            0 => format!("[package]\nname='n{seed}'"),
            1 => format!("package = {{name=\"{seed}\"}}"),
            2 => format!("package.name='{seed}'\npackage.name='duplicate'"),
            3 => format!("package.name={seed}"),
            4 => format!("[other]\nname='{seed}'"),
            5 => format!("package.name=\"{seed}"),
            _ => format!("package.name='p{seed}'\r\n[dependencies]\nx={{path='z'}}"),
        };
        let r = toml.parse::<toml::Table>();
        let expected = r
            .as_ref()
            .ok()
            .and_then(|v| v.get("package")?.get("name")?.as_str());
        let mut dst = [0; 128];
        let n = ffi::ec_cargo(
            toml.as_bytes(),
            &[],
            0,
            &mut [0; 256],
            &mut [0; 128],
            &mut dst,
            &mut [0; 128],
        )
        .unwrap();
        assert_eq!(r.is_err(), n == u32::MAX, "input {toml:?}");
        if n != u32::MAX {
            let actual = match n {
                0 => None,
                4294967291 => Some(""),
                _ => Some(std::str::from_utf8(&dst[..n as usize]).unwrap()),
            };
            assert_eq!(expected, actual, "input {toml:?}")
        }
        counts[3] += 1;
        projections(seed);
        counts[4] += 1;
        written += usize::from(documents(seed));
        counts[5] += 1;
    }
    // A million edited documents, most of them refused with toml's text.
    let mut broken_count = 0usize;
    let mut broken_written = 0usize;
    let mut edit = 0x1b87_3593u32;
    while broken_count < 1_000_000 {
        edit = edit.wrapping_mul(1664525).wrapping_add(1013904223);
        broken_written += usize::from(broken(edit));
        broken_count += 1;
    }
    // Keep generating documents until a million of them were written,
    // not refused, so the writer itself is compared a million times.
    let mut more = 0x2545_f491u32;
    while written < 1_000_000 {
        more = more.wrapping_mul(1664525).wrapping_add(1013904223);
        written += usize::from(documents(more));
        counts[5] += 1;
    }
    println!(
        "{}",
        json!({"listing":counts[0],"call":counts[1],"answer":counts[2],"manifest_name":counts[3],"paths":counts[4],"patches":counts[4],"patch_documents":counts[5],"patch_documents_written":written,"edited_documents":broken_count,"edited_documents_written":broken_written})
    );
}
