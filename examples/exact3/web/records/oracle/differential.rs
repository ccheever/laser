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
    let mut counts = [0; 12];
    let mut failed = [false; 6];
    let dir = tempfile::tempdir().unwrap();
    let app = dir.path().join("app");
    std::fs::create_dir_all(app.join("sub")).unwrap();
    let entry = app.join("entry");
    std::fs::write(&entry, "a🐦b\nlast\r\nαβ\r\n").unwrap();
    std::fs::write(app.join("invalid"), [0xff]).unwrap();
    std::fs::write(app.join("sub/f"), "🐦").unwrap();
    std::fs::write(app.join("empty"), "").unwrap();
    std::fs::write(app.join("long"), "abcde\n".repeat(100_000)).unwrap();
    let files = [
        None,
        Some(entry.clone()),
        Some(app.join("sub/f")),
        Some(app.join("sub/")),
        Some(app.join("sub/f/")),
        Some(app.join("sub/.")),
        Some(app.clone()),
        Some(app.join("")),
        Some(dir.path().join("outside")),
        Some(dir.path().join("appx/f")),
        Some(app.join("invalid")),
        Some(app.join(std::ffi::OsStr::from_bytes(b"\xff\xfeq"))),
        Some("//".into()),
        Some("/./".into()),
        Some("".into()),
        Some(app.join("long")),
        Some(app.join("missing")),
        Some(app.join("sub/../entry")),
        Some(app.join("sub//")),
        Some("relative/sub/".into()),
    ];
    let apps = [
        app.clone(),
        app.join(""),
        app.join("."),
        PathBuf::new(),
        dir.path().to_owned(),
    ];
    let passes = ["app", "parse", "", "App"];
    let max = u32::MAX;
    let spans = [
        (2, 3, 7),
        (0, 0, 0),
        (max, max, max),
        (1, 3, 2),
        (1, 2, 3),
        (3, 2, 4),
        (99999, 6, 9),
    ];
    let mut grid = 0;
    for file in &files {
        for base in &apps {
            for pass in passes {
                for (line, col, stop) in spans {
                    for id in ["x", "contract-module-target-unsupportedx"] {
                        let error = || contract::CompileError {
                            pass,
                            id: id.into(),
                            message: "/a: b".into(),
                            span: contract_syntax::Span::at(line, col, stop, 0),
                            file: file.clone().map(PathBuf::into_boxed_path),
                            related: Box::new([]),
                        };
                        assert_eq!(
                            original::compiler_refusal(error(), &entry, base),
                            via_k::compiler_refusal(error(), &entry, base),
                            "{file:?} {base:?} {pass:?} {line} {col} {stop}"
                        );
                        grid += 1;
                    }
                }
            }
        }
    }
    println!("grid {grid}");
    let ids = [
        original::STATIC,
        original::REGION_FALLBACK,
        original::REPEATED,
        original::CREDENTIAL_ADDRESS,
        original::INPUT,
        original::URL_CONTINUITY,
        original::IO,
        original::USAGE,
    ];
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
        let base = &apps[(x as usize >> 12) % apps.len()];
        let file = match (x as usize >> 6) % files.len() {
            15 => Some(app.join("empty")), // keep the long input in the fixed grid
            i => files[i].clone(),
        };
        let fixture = format!("/{x}%{name}{}", String::from_utf8_lossy(bytes));
        let n = k::web_records_filename(fixture.as_bytes(), &mut out).unwrap();
        assert_eq!(
            &out[..usize::try_from(n).unwrap()],
            records_fixture::filename_for(&fixture).as_bytes(),
            "filename {index} {fixture:?}"
        );
        counts[6] += 1;
        let html = format!("<!--{name}--><script>{x}{name}</script><script>{name}</script>");
        let n = k::web_records_inline(html.as_bytes(), &mut out).unwrap();
        assert_eq!(
            &out[..usize::try_from(n).unwrap()],
            records_fixture::inline_scripts(&html).as_bytes(),
            "inline {index} {html:?}"
        );
        counts[7] += 1;
        let value = (u64::from(seed) << 32) | u64::from(x);
        let limit = match (x >> 8) % 3 {
            0 => value,
            1 => value.saturating_sub(1),
            _ => value.saturating_add(1),
        };
        let brotli = x & 32 != 0;
        let found = x % 5 != 0;
        let n = k::web_records_ceiling(fixture.as_bytes(), brotli, found, value, limit, &mut out)
            .unwrap();
        assert_eq!(
            &out[..usize::try_from(n).unwrap()],
            records_fixture::ceiling(&fixture, brotli, found, value, limit).as_bytes(),
            "ceiling {index} {fixture:?} {value} {limit} {found} {brotli}"
        );
        counts[8] += 1;
        let range = Range {
            file: fixture.clone(),
            start: value as usize,
            end: limit as usize,
            line: size,
            column: x as usize,
        };
        let mut elements = BTreeMap::new();
        if found {
            elements.insert(name.to_string(), range.clone());
        }
        if brotli {
            elements.insert(fixture.clone(), range);
        }
        let table = Provenance {
            version: x,
            inputs_sha256: fixture.clone(),
            elements,
        };
        assert_eq!(
            encode(&table),
            serde_json::to_vec(&table).unwrap(),
            "table {index}"
        );
        counts[9] += 1;
        let mut files = BTreeMap::new();
        if found {
            files.insert(fixture.clone(), bytes.to_vec());
        }
        files.insert(name.to_string(), x.to_string().into_bytes());
        let raw_files = records_files::flat(&files);
        let media = BTreeMap::from([(
            if brotli {
                fixture.clone()
            } else {
                "asset".into()
            },
            Asset {
                digest: format!("{value:064x}"),
            },
        )]);
        let mut assets = Vec::new();
        for (path, asset) in &media {
            field(&mut assets, path.as_bytes());
            field(&mut assets, asset.digest.as_bytes());
        }
        let mut changes = [0; 2];
        let mut length = [0];
        let n = k::web_records_inputs(
            &raw_files,
            &assets,
            b"",
            false,
            false,
            b"",
            false,
            b"",
            &mut changes,
            &mut length,
            &mut out,
        )
        .unwrap();
        assert_eq!(
            &out[..usize::try_from(n).unwrap()],
            rust_inputs(files, &media),
            "inputs {index}"
        );
        assert_eq!((changes, length), (*b"[]", [2]));
        counts[10] += 1;
        let error = || contract::CompileError {
            pass: passes[(x as usize >> 26) % passes.len()],
            id: match (x >> 9) % 4 {
                0 => "contract-module-target-unsupported".into(),
                1 => "contract-module-target-unsupportedx".into(),
                2 => "contract-module-target-unsupporte".into(),
                _ => format!("input-{x}"),
            },
            message: match (x >> 10) % 3 {
                0 => format!("/{name}: {x}: {}", String::from_utf8_lossy(bytes)),
                1 => format!("/{name}{x}"),
                _ => String::from_utf8_lossy(bytes).into_owned(),
            },
            span: if x % 13 == 0 {
                contract_syntax::Span::at(2, max - 1, max, 0)
            } else {
                contract_syntax::Span::at(x % 5, (x >> 8) % 15, (x >> 16) % 20, 0)
            },
            file: file.clone().map(PathBuf::into_boxed_path),
            related: Box::new([]),
        };
        // A byte boundary may cut a multibyte scalar or the separator
        // itself. Compare the spans and every output byte with Rust.
        let sample = error();
        let data = sample.message.as_bytes();
        let split = (x as usize >> 3) % (data.len() + 1);
        let mut state = [0; 4];
        for (start, end) in [(0, split), (split, data.len())] {
            let n = k::web_records_diag_part(
                sample.pass.as_bytes(),
                &data[start..end],
                &mut state,
                &mut out[start..end],
            )
            .unwrap();
            assert_eq!(n, (end - start) as i64, "part {index} {data:?}");
        }
        assert_eq!(&out[..data.len()], data, "part bytes {index}");
        assert_eq!(state[0], data.len() as u64);
        assert_eq!(state[1] != 0, sample.pass == "app");
        let cut = if sample.pass == "app" && data.starts_with(b"/") {
            sample
                .message
                .split_once(": ")
                .map(|(prefix, _)| prefix.len() as u64)
        } else {
            None
        };
        assert_eq!(
            (state[2], state[3]),
            cut.map(|i| (i, i + 2)).unwrap_or_default(),
            "part {index} {split} {data:?}"
        );
        counts[11] += 1;
        let expected = original::compiler_refusal(error(), &entry, base);
        let actual = via_k::compiler_refusal(error(), &entry, base);
        if actual == expected {
            counts[3] += 1;
        } else {
            if !failed[3] {
                eprintln!("diagnostic {index} {base:?} {file:?}: {actual:?} {expected:?}");
            }
            failed[3] = true;
        }
        let id = ids[(x as usize >> 20) % ids.len()];
        let msg = error().message;
        assert_eq!(
            original::refusal(id, &msg, name),
            via_k::refusal(id, &msg, name),
            "refusal {index}"
        );
        counts[4] += 1;
        assert_eq!(
            serde_json::to_vec(&original::usage(&msg)).unwrap(),
            serde_json::to_vec(&via_k::usage(&msg)).unwrap(),
            "usage {index}"
        );
        counts[5] += 1;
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
            4 => {
                let field = [
                    r#""open_reused":null"#,
                    r#""reinstalled":false"#,
                    r#""plan_replaced_in_place":null"#,
                    r#""live_plan_revision":7"#,
                ][(x as usize >> 15) % 4];
                src.truncate(src.len() - 2);
                src.extend_from_slice(br#","publication":{"selection":{},"cache_key":"k","executable_bytes":1,"bundle_bytes":2,"#);
                src.extend_from_slice(field.as_bytes());
                if x & 256 != 0 {
                    src.push(b',');
                    src.extend_from_slice(field.as_bytes());
                }
                src.extend_from_slice(b"}}}");
            }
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
                        && previous(&src).build == *row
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
