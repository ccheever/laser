// The checker appends the original typed declarations and post-read code
// from the pin to this test-only example. Neither is in the adapter.
use exact_diag::Range;
use exact_session_host::{BuildRecord, BuildStatus};
use serde::{Deserialize, Serialize};
use std::{
    borrow::Cow,
    collections::BTreeMap,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    time::Instant,
};
use web_records_k::ffi as k;

fn main() {
    let mut seed = 0x5eed_u32;
    let mut out = [0; 4096];
    let mut st = [0];
    let mut raw = [0; 80];
    let mut counts = [0; 4];
    let mut failed = [false; 4];
    let dir = tempfile::tempdir().unwrap();
    let entry = dir.path().join("entry");
    let invalid = dir.path().join("invalid");
    std::fs::write(&entry, "a🐦b\nlast\r\n").unwrap();
    std::fs::write(&invalid, [0xff]).unwrap();
    for index in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = seed;
        let size = (x % 81) as usize;
        for b in &mut raw[..size] {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            *b = (seed >> 24) as u8;
        }
        let bytes = &raw[..size];
        let path = Path::new(std::ffi::OsStr::from_bytes(bytes));
        let n = k::web_records_key(bytes, false, &mut out).unwrap();
        if n < 0 || &out[..n as usize] != key(path).as_bytes() {
            if !failed[0] {
                eprintln!("key {index}: {bytes:?}");
            }
            failed[0] = true;
        } else {
            counts[0] += 1;
        }
        let name = match (x >> 12) % 5 {
            0 => "é",
            1 => "🐦",
            2 => "",
            3 => "\\n",
            _ => "\\u0061",
        };
        let error = || contract::CompileError {
            pass: if x & 256 == 0 { "app" } else { "parse" },
            id: if x & 512 == 0 {
                "contract-module-target-unsupported".into()
            } else {
                format!("input-{x}")
            },
            message: match (x >> 10) % 3 {
                0 => format!("/{name}: {x}: {}", String::from_utf8_lossy(bytes)),
                1 => format!("/{name}{x}"),
                _ => String::from_utf8_lossy(bytes).into_owned(),
            },
            span: contract_syntax::Span::at(x % 5, (x >> 8) % 15, (x >> 16) % 20, 0),
            file: match x % 4 {
                0 => Some(dir.path().join("missing").into_boxed_path()),
                1 => Some(invalid.clone().into_boxed_path()),
                _ => None,
            },
            related: Box::new([]),
        };
        let expected = original::compiler_refusal(error(), &entry, dir.path());
        let actual = via_k::compiler_refusal(error(), &entry, dir.path());
        if actual == expected {
            counts[3] += 1;
        } else {
            if !failed[3] {
                eprintln!("diagnostic {index}: {actual:?} {expected:?}");
            }
            failed[3] = true;
        }
        let version = if x % 11 == 0 { x } else { 1 };
        let query = if x % 7 == 0 { "missing" } else { "k" };
        let mut src=format!(r#"{{"version":{version},
"inputs_sha256":"{name}","elements":{{"k":{{"file":"{name}","start":{x},"end":{size},"line":1,"column":2}}}}}}"#).into_bytes();
        match (x >> 8) % 16 {
            0 => src.truncate(1),
            1 => src.push(b'!'),
            2 => src.splice(1..1, [b',']).for_each(drop),
            4 => src = format!(r#"[{version},"{name}",{{"k":["{name}",{x},{size},1,2]}}]"#).into_bytes(),
            5 => src = format!(r#"{{"elements":{{"k":{{"line":1,"column":2,"end":{size},"start":{x},"file":"{name}"}}}},"version":{version},"inputs_sha256":""}}"#).into_bytes(),
            3 => {
                let i = src.iter().position(|&b| b == b'k').unwrap();
                src[i] = 1;
            }
            _ => {}
        }
        let expected = rust_why(&src, query);
        let n = k::web_why(&src, query.as_bytes(), true, &mut st, &mut out).unwrap();
        let same = n >= 0
            && match &expected {
                Ok(row) => {
                    st[0] == 0
                        && serde_json::from_slice::<Range>(&out[..n as usize])
                            .as_ref()
                            .ok()
                            == Some(row)
                }
                Err(msg) => st[0] == 5 && msg.as_bytes() == &out[..n as usize],
            };
        if !same {
            if !failed[1] {
                eprintln!(
                    "why {index}: {src:?} {expected:?} {n} {:?}",
                    String::from_utf8_lossy(&out[..n.max(0) as usize])
                );
            }
            failed[1] = true;
        } else {
            counts[1] += 1;
        }
        let tag = match (x >> 20) % 4 {
            0 => "bad",
            1 => "text",
            _ => "binary",
        };
        let tool = if x % 13 == 0 { "other" } else { "tool" };
        let mut src=format!(r#"{{"toolchain":"{tool}","app":"app","directory":[0,1,-1,2],"inputs":{{"k":{{"{tag}":"{name}"}}}},
"build":{{"target":"dest","key":"{x}","previous_key":null,"steps":[{{"name":"publication","status":"rebuilt","inputs":[{{"file":"{name}","range":[0,{x},2,3]}}]}}]}}}}"#).into_bytes();
        match x % 8 {
            0 => src.truncate((x as usize >> 8) % src.len()),
            1 => {
                let i = (x as usize >> 8) % src.len();
                src[i] = (x >> 24) as u8;
            }
            2 => src.push(0xff),
            _ => {}
        }
        let expected = rust_record(&src);
        let n = k::web_build_record_why(
            &src, b"tool", b"app", b"dest", 0, 0, 1, -1, 2, &mut st, &mut out,
        )
        .unwrap();
        let same = n >= 0
            && match &expected {
                Ok(row) => {
                    st[0] == 0
                        && previous(&src).build==*row
                        && serde_json::from_slice::<BuildRecord>(&out[..n as usize])
                            .as_ref()
                            .ok()
                            == Some(row)
                }
                Err(msg) => st[0] == 5 && msg.as_bytes() == &out[..n as usize],
            };
        if !same {
            if !failed[2] {
                eprintln!(
                    "record {index}: {src:?} {expected:?} {n} {:?}",
                    String::from_utf8_lossy(&out[..n.max(0) as usize])
                );
            }
            failed[2] = true;
        } else {
            counts[2] += 1;
        }
    }
    println!("compared {counts:?}");
    assert!(!failed.contains(&true));
}
