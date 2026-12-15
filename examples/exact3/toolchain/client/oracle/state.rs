use super::{driver, hex, json, refuse, release, Result};
use crate::Refusal;
use exact_trust::TrustState;
include!("reference_state.rs");

fn fields(s: &TrustState) -> serde_json::Value {
    json!([
        s.domain,
        s.channel,
        s.root_bytes,
        [
            s.root_version,
            s.timestamp_seq_floor,
            s.targets_seq_floor,
            s.time_floor
        ],
        s.timestamp_sha256,
        s.targets_sha256,
        s.timestamp_floor_keys
    ])
}
fn error(e: crate::Refusal) -> (&'static str, String, Option<String>) {
    (e.code, e.reason, e.remedy)
}
fn write(s: &TrustState, emit: bool) -> Option<Vec<u8>> {
    let r = encode_state(s).map_err(error);
    assert_eq!(driver::encode(s).map_err(error), r);
    if emit {
        println!(
            "{}",
            json!(["encode", fields(s), r.as_ref().ok(), r.as_ref().err()])
        );
    }
    r.ok()
}
fn read(b: &[u8], emit: bool) -> bool {
    let r = decode_state(b).map_err(error);
    assert_eq!(
        driver::decode(b).map_err(error),
        r,
        "{}",
        String::from_utf8_lossy(b)
    );
    if emit {
        println!(
            "{}",
            json!(["decode", b, r.as_ref().ok().map(fields), r.as_ref().err()])
        );
    }
    r.is_ok()
}
fn sample(v: u64) -> TrustState {
    TrustState {
        domain: "domain/🪶".into(),
        channel: "stable\t1".into(),
        root_version: v,
        root_bytes: b"root\n\x00\r\"\\\x1f".to_vec(),
        timestamp_seq_floor: 0,
        timestamp_sha256: Some([0xaf; 32]),
        timestamp_floor_keys: None,
        targets_seq_floor: 23,
        targets_sha256: std::array::from_fn(|n| n as u8),
        time_floor: u64::MAX,
    }
}
pub fn fixed() {
    let mut s = sample(17);
    let key = "a9".repeat(32);
    for k in [
        None,
        Some(vec![]),
        Some(vec![key.clone()]),
        Some(vec!["a\"".into(), "\n".into()]),
        Some(vec![key.clone(); 32]),
        Some(vec![key.clone(); 33]),
    ] {
        s.timestamp_floor_keys = k;
        for n in [0, 1, u64::MAX] {
            s.timestamp_seq_floor = n;
            for h in [None, Some([0xaf; 32])] {
                s.timestamp_sha256 = h;
                let b = write(&s, true).unwrap();
                read(&b, true);
            }
        }
    }
    s.root_bytes = vec![255];
    assert!(write(&s, true).is_none());
    let mut s = sample(u64::MAX);
    s.timestamp_floor_keys = Some(vec![key.clone(), key.clone()]);
    let raw = encode_state(&s).unwrap();
    let original: serde_json::Value = serde_json::from_slice(&raw).unwrap();
    let names = [
        "domain",
        "channel",
        "root_version",
        "root_text",
        "timestamp_seq_floor",
        "timestamp_sha256",
        "timestamp_floor_keys",
        "targets_seq_floor",
        "targets_sha256",
        "time_floor",
    ];
    let array: Vec<_> = names.iter().map(|n| original[*n].clone()).collect();
    for n in 0..=array.len() {
        read(&serde_json::to_vec(&array[..n]).unwrap(), true);
    }
    let mut extra = array.clone();
    extra.push(json!(0));
    read(&serde_json::to_vec(&extra).unwrap(), true);
    for name in names {
        let mut obj = original.clone();
        obj.as_object_mut().unwrap().remove(name);
        read(&serde_json::to_vec(&obj).unwrap(), true);
        let mut dup = format!("{{\"{name}\":{},", original[name]).into_bytes();
        dup.extend_from_slice(&raw[1..]);
        read(&dup, true);
        for field in [
            json!(null),
            json!(false),
            json!(-1),
            json!(1.0),
            json!("X"),
            json!([null]),
            json!({}),
        ] {
            let mut obj = original.clone();
            obj[name] = field;
            read(&serde_json::to_vec(&obj).unwrap(), true);
        }
    }
    for hash in [
        key.clone(),
        "A0".repeat(32),
        "z".repeat(64),
        "0".repeat(63),
        "9".repeat(65),
    ] {
        for name in ["targets_sha256", "timestamp_sha256", "timestamp_floor_keys"] {
            let mut obj = original.clone();
            obj[name] = if name == "timestamp_floor_keys" {
                json!([key, hash])
            } else {
                json!(hash)
            };
            read(&serde_json::to_vec(&obj).unwrap(), true);
        }
    }
    let mut obj = original.clone();
    obj["targets_sha256"] = json!("t");
    obj["timestamp_floor_keys"] = json!(["k"]);
    read(&serde_json::to_vec(&obj).unwrap(), true);
    obj["timestamp_sha256"] = json!("s");
    read(&serde_json::to_vec(&obj).unwrap(), true);
    obj["extra"] = json!(1);
    read(&serde_json::to_vec(&obj).unwrap(), true);
    let txt = String::from_utf8(raw).unwrap();
    for data in [
        txt.replace("domain", "do\\u006dain"),
        txt.replace("domain", "domaiN"),
        txt.replace("domain", "really enormously long unknown field"),
        txt.replace("18446744073709551615", "18446744073709551616"),
        txt.replace("18446744073709551615", "-0"),
        txt.clone() + "{}",
        txt.replace("root\\n", "root\\uDFFF"),
    ] {
        read(data.as_bytes(), true);
    }
    for v in ["", "{", "[]", "0", "null", "{}", "true"] {
        read(v.as_bytes(), true);
    }
    let mut s = sample(0);
    s.domain.clear();
    s.channel.clear();
    s.root_bytes.clear();
    s.timestamp_sha256 = None;
    s.time_floor = 0;
    let b = write(&s, true).unwrap();
    read(&b, true);
}
pub fn random(n: u64, key: [u8; 32], i: u32) -> (usize, usize) {
    let mut s = sample(n);
    s.time_floor = n.rotate_left(23);
    s.targets_seq_floor = n.rotate_right(7);
    s.timestamp_seq_floor = if i % 7 == 0 { 0 } else { n };
    s.targets_sha256 = key;
    s.timestamp_sha256 = (i % 2 == 0).then_some(key);
    s.timestamp_floor_keys = match i % 4 {
        0 => None,
        1 => Some(vec![]),
        2 => Some(vec![release::signature_hex(&key)]),
        _ => Some(vec!["X".into()]),
    };
    if i % 23 == 0 {
        s.root_bytes.push(255)
    }
    let Some(mut b) = write(&s, false) else {
        return (0, read(b"{", false) as usize);
    };
    if i % 3 == 0 {
        let index = n as usize % b.len();
        b[index] ^= (n >> 32) as u8;
    }
    (1, read(&b, false) as usize)
}

mod loading {
    use super::*;
    use std::{cell::RefCell, path::Path};
    struct File<'a> {
        event: u32,
        bytes: &'a [u8],
        seen: RefCell<Option<(String, u64, &'static str)>>,
    }
    fn read_confined_optional(
        app: &File,
        path: &Path,
        limit: u64,
        code: &'static str,
    ) -> Result<Option<Vec<u8>>> {
        assert!(app
            .seen
            .replace(Some((path.to_str().unwrap().to_owned(), limit, code)))
            .is_none());
        match app.event {
            1 => Ok(None),
            2 => Err(refuse("toolchain.io", "controlled read error")),
            3 => Ok(Some(app.bytes.to_vec())),
            _ => unreachable!(),
        }
    }
    include!("reference_load.rs");
    pub(super) fn compare(event: u32, bytes: &[u8], emit: bool) -> bool {
        let app = File {
            event,
            bytes,
            seen: RefCell::new(None),
        };
        let want = load_state(&app).map_err(error);
        let input = app.seen.take().unwrap();
        let got = driver::load(|path, n, code| read_confined_optional(&app, path, n, code))
            .map_err(error);
        assert_eq!(input, app.seen.take().unwrap());
        assert_eq!(want, got);
        if emit {
            let op = match (event, &want) {
                (1, Ok(None)) => 0,
                (2, Err(("toolchain.io", _, None))) => 2,
                (3, _) => 3,
                _ => unreachable!(),
            };
            println!("{}", json!(["load", event, input, op]));
            if event == 3 {
                read(bytes, true);
            }
        }
        want.is_ok()
    }
}

pub fn load_vectors() {
    loading::compare(1, &[], true);
    loading::compare(2, &[], true);
    loading::compare(3, b"{", true);
    loading::compare(3, &encode_state(&sample(3)).unwrap(), true);
}

pub fn load_generated(x: u64) -> usize {
    let data = x.to_le_bytes();
    loading::compare((x % 3 + 1) as u32, &data[..(x >> 32) as usize % 9], false) as usize
}

#[cfg(unix)]
pub fn live() {
    use std::{
        fs::{self, File},
        os::unix::fs::symlink,
    };
    let dir = std::env::temp_dir().join(format!("load-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let root = File::open(&dir).unwrap();
    let folder = dir.join(".exact");
    let path = dir.join(exact_toolchain::trust_bridge::TRUST_STATE_REL);
    let mut calls = 0;
    let mut compare = || {
        let want = exact_toolchain::trust_bridge::load_state(&root).map_err(error);
        let got = driver::load(|rel, n, c| {
            exact_toolchain::local::read_confined_optional(&root, rel, n, c)
        })
        .map_err(error);
        assert_eq!(want, got);
        calls += 1;
    };
    compare();
    fs::create_dir(&folder).unwrap();
    compare();
    fs::create_dir(&path).unwrap();
    compare();
    fs::remove_dir(&path).unwrap();
    let data = encode_state(&sample(8)).unwrap();
    let target = dir.join("external");
    fs::write(&target, &data).unwrap();
    symlink(&target, &path).unwrap();
    compare();
    fs::remove_file(&path).unwrap();
    for raw in [&[][..], b"{", b"null", &[255], &data] {
        fs::write(&path, raw).unwrap();
        compare();
    }
    for n in [32767, 32768, 32769] {
        let mut b = data.clone();
        b.resize(n, 32);
        fs::write(&path, b).unwrap();
        compare();
    }
    fs::remove_file(&path).unwrap();
    fs::remove_dir(&folder).unwrap();
    symlink(&dir, &folder).unwrap();
    compare();
    fs::remove_file(&folder).unwrap();
    assert_eq!(fs::read(&target).unwrap(), data);
    fs::remove_file(&target).unwrap();
    fs::remove_dir(&dir).unwrap();
    println!("{calls} live state pairs");
}
