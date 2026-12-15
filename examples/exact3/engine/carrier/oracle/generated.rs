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
        "\"\\\"\"", "1", "null", "\"\\/\"",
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
    let mut counts = [0usize; 5];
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
    }
    println!(
        "{}",
        json!({"listing":counts[0],"call":counts[1],"answer":counts[2],"manifest_name":counts[3],"paths":counts[4],"patches":counts[4]})
    );
}
