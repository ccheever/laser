// Compare raw value listings, call and answer envelopes and manifest names.
use exact_engine_api::Reply;
use exact_engine_carrier::{args_json, Answered, Asked};
use serde_json::json;
mod linked {
    include!(concat!(env!("K_ABI"), "/carrier.rs"));
    include!(concat!(env!("K_ABI"), "/adapter.inc"));
}
use linked::ffi;

fn wire(line: &str, reply: bool) {
    let mut b = [0; 512];
    let mut t = [0; 1024];
    let mut text = [0; 256];
    let mut bytes = [0; 256];
    let mut meta = [0; 3];
    let tag = ffi::ec_unpack(
        line.as_bytes(),
        reply,
        &mut b,
        &mut t,
        &mut text,
        &mut bytes,
        &mut meta,
    )
    .unwrap();
    let k = (tag != 0).then(|| {
        (
            meta[0],
            &text[..meta[1] as usize],
            &bytes[..meta[2] as usize],
        )
    });
    if reply {
        let r = serde_json::from_str::<Answered>(line).ok();
        let expected = r.as_ref().map(|a| {
            let Reply::Called(Ok(data)) = &a.reply else {
                panic!("{line:?}")
            };
            (a.key, b"".as_slice(), data.as_slice())
        });
        assert_eq!(expected, k, "input {line:?}");
        if r.is_some() {
            assert_eq!(tag, 2, "input {line:?}")
        }
    } else {
        let r = serde_json::from_str::<Asked>(line).ok();
        assert_eq!(
            r.as_ref()
                .map(|a| (a.key, a.source.as_bytes(), a.args.as_slice())),
            k,
            "input {line:?}"
        );
        if r.is_some() {
            assert_eq!(tag, 1, "input {line:?}")
        }
    }
}

use std::path::{Path, PathBuf};
include!(concat!(env!("K_ABI"), "/paths.rs"));

fn projections(seed: u32) {
    let p = seed.to_string();
    let manifest=match (seed>>16)%10 {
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
        let key = if i % 47 == 0 {
            u64::MAX
        } else {
            u64::from(seed)
        };
        let a = if i % 19 == 0 { 256 } else { u32::from(word[1]) };
        let name = if i % 3 == 0 { "x\\n雪" } else { "" };
        let mut call = format!(r#"{{"key":{key},"args":[{a}],"source":"{name}"}}"#);
        let mut answer = format!(r#"{{"key":{key},"reply":{{"Called":{{"Ok":[{a}]}}}}}}"#);
        match i % 13 {
            6 => {
                let depth = 126 + (seed % 4) as usize;
                let extra = format!(",\"extra\":{}0{}}}", "[".repeat(depth), "]".repeat(depth));
                call.pop();
                answer.pop();
                call += &extra;
                answer += &extra;
            }
            0 => call = format!(r#"[{key},"{name}",[{a}]]"#),
            1 => answer = format!(r#"[{key},{{"Called":{{"Ok":[{a}]}}}}]"#),
            2 => {
                call.pop();
                answer.pop();
            }
            3 => {
                call.push('\n');
                answer.push('\r');
            }
            4 => {
                call.push('\x01');
                answer.push('\x00');
            }
            5 => {
                call.insert(1, '\n');
                answer.insert(1, '\n');
            }
            _ => (),
        }
        wire(&call, false);
        counts[1] += 1;
        wire(&answer, true);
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
