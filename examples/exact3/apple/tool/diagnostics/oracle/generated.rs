include!(env!("DIAG_BINDINGS"));
#[allow(dead_code)]
mod original {
    include!("../src/main.rs");
    pub fn app(s: &str) -> serde_json::Value {
        match parse_app_target(s) {
            Ok(AppTarget::Named(n)) => serde_json::json!([n, null]),
            Ok(AppTarget::Path(n, p)) => serde_json::json!([n, p]),
            Err(Failure::Usage(id, m)) => serde_json::json!([id.name, m]),
            _ => panic!(),
        }
    }
    pub fn refuse(a: &[String]) -> serde_json::Value {
        match operation(a).unwrap_err() {
            Failure::Usage(id, m) => serde_json::json!([id.name, m]),
            _ => panic!(),
        }
    }
}
#[allow(dead_code)]
mod recorded {
    include!("diagnostic_dispatch.inc");
}
fn compare(mode: u32, bytes: &[u8], expected: &[u8]) {
    let mut b = [0; 1024];
    let mut t = [0; 4100];
    let mut seen = [0; 1028];
    let mut dst = [0; 4096];
    let n = ffi::at_diagnostics(mode, bytes, &mut b, &mut t, &mut seen, &mut dst).unwrap();
    assert_eq!(
        dst.get(..n as usize),
        Some(expected),
        "mode {mode} input {:?} got {:?} expected {:?}",
        String::from_utf8_lossy(bytes),
        String::from_utf8_lossy(&dst[..(n as usize).min(dst.len())]),
        String::from_utf8_lossy(expected)
    );
}
#[allow(dead_code)]
mod typed {
    include!("diagnostic_fields.inc");
}
#[allow(dead_code)]
mod control {
    include!("diagnostic_control.inc");
}
include!("diagnostic_random.inc");
mod diag_k {
    pub use super::ffi::*;
}
mod pieces {
    use super::diag_k;
    include!("diagnostic_pieces.inc");
}
// lib.rs run's message, copied verbatim from the Rust source.
fn rust_run(program: &str, args: &[String], status: &str, out: &str, err: &str, ok: bool, mode: u32) -> (u64, String) {
    if ok {
        return (0, if mode == 42 { String::new() } else { out.trim().into() });
    }
    let message = format!("{program} {} refused ({}):\n{}\n{}", args.join(" "), status, out, err);
    if mode == 42 && message.contains("No such process") {
        return (0, String::new());
    }
    (if mode == 41 { 3 } else { 4 }, message)
}
fn k_run(program: &str, args: &[String], status: &str, out: &str, err: &str, ok: bool, mode: u32, piece: usize) -> (u64, String) {
    let input = serde_json::to_vec(&serde_json::json!([program, args, status, null, ok])).unwrap();
    let mut b = vec![0; input.len()];
    let mut t = vec![0; 4 * input.len() + 4];
    let mut seen = vec![0; input.len() + 4];
    let mut dst = vec![0; 3 * input.len() + 256];
    let n = ffi::at_diagnostics(mode, &input, &mut b, &mut t, &mut seen, &mut dst).unwrap();
    assert!(n != 0 && n != u32::MAX, "mode {mode} {}", String::from_utf8_lossy(&input));
    let reply: serde_json::Value = serde_json::from_slice(&dst[..n as usize]).unwrap();
    pieces::settle(&reply, out, err, piece)
}
fn stream_cases(next: &mut impl FnMut() -> u32) -> u64 {
    // Bytes near every UTF-8 boundary, whitespace scalars and the refusal text.
    let bytes = [0x00, 0x09, 0x0a, 0x20, 0x41, 0x7f, 0x80, 0x8f, 0x90, 0x9f, 0xa0, 0xbf, 0xc0, 0xc1, 0xc2, 0xc3,
                 0xdf, 0xe0, 0xe1, 0xe2, 0xed, 0xee, 0xef, 0xf0, 0xf1, 0xf3, 0xf4, 0xf5, 0xf8, 0xfe, 0xff, 0x85];
    let words = ["", " ", "\t", "\n", "\r", "\u{3000}", "\u{85}", "\u{a0}", "\u{200b}", "\u{2028}", "\u{feff}",
                 "a", "é", "🚆", "No such process", "No such proces", "N", "No ", "such", " process", "\u{fffd}"];
    let mut cases = 0;
    for i in 0..1_000_000u32 {
        let piece = 4 + (next() % 9) as usize;
        let mut raw = Vec::new();
        for _ in 0..(next() % 40) {
            if next() % 3 == 0 {
                raw.extend(words[next() as usize % words.len()].as_bytes());
            } else {
                raw.push(bytes[next() as usize % bytes.len()]);
            }
        }
        let text = String::from_utf8_lossy(&raw).into_owned();
        assert_eq!(pieces::lossy_in(&raw, piece), text, "lossy {raw:?} piece {piece}");
        let mut padded = String::new();
        for _ in 0..(next() % 6) {
            padded.push_str(words[next() as usize % 11]);
        }
        padded.push_str(&text);
        for _ in 0..(next() % 6) {
            padded.push_str(words[next() as usize % 11]);
        }
        assert_eq!(pieces::trim_in(&padded, piece), padded.trim(), "trim {padded:?} piece {piece}");
        let scan = 1 + (next() % 8) as usize;
        let expected = if padded.contains("No such process") { 0 } else { 4 };
        assert_eq!(pieces::gone_in(&padded, scan), expected, "scan {padded:?} piece {scan}");
        let args: Vec<String> = (0..(next() % 3)).map(|k| words[(k as usize + i as usize) % words.len()].to_owned()).collect();
        let status = if i % 4 == 0 { "exit status: 1".to_owned() } else { format!("signal: {}", i % 31) };
        let err = words[next() as usize % words.len()];
        let mode = 40 + i % 3;
        let ok = i % 5 == 0;
        assert_eq!(
            k_run("/bin/tool", &args, &status, &padded, err, ok, mode, piece),
            rust_run("/bin/tool", &args, &status, &padded, err, ok, mode),
            "run mode {mode} out {padded:?} err {err:?} piece {piece}"
        );
        // lib.rs artifact: the digest of a file read in windows of 64 to
        // 256 bytes against sha2 over the whole file.
        let data: Vec<u8> = (0..next() % 300).map(|_| bytes[next() as usize % bytes.len()]).collect();
        let window = 64 * (1 + (next() % 4) as usize);
        let (mut state, tail) = pieces::digest_in(&mut &data[..], window).unwrap();
        let (mut d, mut revision, mut size) = ([0u8; 8], [0u8; 71], [0u64]);
        let n = diag_k::at_artifact(b"/x", b"/x/a", &tail, &mut state, &mut d, &mut revision, &mut size).unwrap();
        assert_eq!(
            (n, std::str::from_utf8(&revision).unwrap().to_owned(), size[0]),
            (1, format!("sha256:{:x}", <sha2::Sha256 as sha2::Digest>::digest(&data)), data.len() as u64),
            "digest {data:?} window {window}"
        );
        cases += 1;
    }
    cases
}
include!("diagnostic_path.inc");
fn main() {
    let paths = path_generated();
    let decoder = decode_generated();
    use std::{ffi::OsString, os::unix::ffi::OsStringExt, path::PathBuf};
    let mut e = contract::compile("broken").unwrap_err();
    let mut compiled = 0u64;

    let mut state = 904189u32;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        state
    };
    let parts = [
        "",
        ".",
        "..",
        "/",
        "\\",
        "a",
        "/",
        ".contract",
        "\t",
        "\n",
        "\0",
        "\x0c",
        "\u{200b}",
        "\u{3000}",
        "é",
        "\u{301}",
        "🚆",
        "\"",
        "'",
        " /",
        "x/../",
        "λ",
        "foó",
        " ",
    ];
    let flags = [
        "development",
        "reference",
        "core",
        "core-seed",
        "tier2",
        "--ibex-carrier",
        "--app",
    ];
    let mut count = 0;
    for i in 0..1_000_000u32 {
        let mut s = String::new();
        for _ in 0..(next() >> 28) {
            s.push_str(parts[next() as usize % parts.len()]);
        }
        if i % 5 == 0 {
            s.push(char::from_u32(next() % 0x110000).unwrap_or('!'))
        }
        if i % 7 == 0 {
            s.push_str(".contract")
        }
        compare(
            31,
            &serde_json::to_vec(&[&s]).unwrap(),
            &serde_json::to_vec(&original::app(&s)).unwrap(),
        );
        // The sentinel flag always refuses. Even when consumed as an app
        // value, the following unknown flag prevents a real product job.
        let mut a = vec![
            "build".to_owned(),
            if i % 2 == 0 { "device" } else { "simulator" }.to_owned(),
        ];
        for _ in 0..(next() >> 29) {
            let flag = flags[next() as usize % flags.len()];
            a.push(flag.into());
            if flag == "--app" {
                a.push(s.clone())
            }
        }
        a.extend(["-invalid".into(), format!("bad{i}")]);
        compare(
            30,
            &serde_json::to_vec(&a).unwrap(),
            &serde_json::to_vec(&original::refuse(&a)).unwrap(),
        );
        let mut valid = vec!["build".to_owned(), a[1].clone()];
        let choice = i % 9;
        if choice == 1 || choice == 5 || choice == 8 {
            valid.push("core".into());
        }
        if choice == 2 || choice == 6 {
            valid.push("core-seed".into());
        }
        if choice == 3 {
            valid.push("tier2".into());
        }
        if choice >= 4 {
            valid.push("--app".into());
            valid.push(if choice >= 7 {
                format!("apps/x{i}/app.contract")
            } else {
                format!("app{i}")
            });
        } else if i % 2 == 0 {
            valid.push("reference".into());
        }
        if i % 5 == 0 {
            valid.push("development".into());
        }
        let mut joined = Vec::new();
        let mut ends = Vec::new();
        for arg in &valid {
            joined.extend(arg.as_bytes());
            ends.push(joined.len() as u32);
        }
        let mut wire = [0; 1024];
        let n = ffi::at_cli_args(&joined, &ends, false, &mut wire).unwrap() as usize;
        assert_eq!(
            wire.get(..n),
            Some(serde_json::to_vec(&valid).unwrap().as_slice()),
            "argv {valid:?}"
        );
        compare(
            30,
            &wire[..n],
            &serde_json::to_vec(&recorded::observe(&valid)).unwrap(),
        );
        let terminal = serde_json::json!({"exit_code":i%5,"result":{"lines":[false,{"lines":[1]},[&s],&s,null,""]}});
        let input = serde_json::to_vec(&terminal).unwrap();
        let mut buffer = vec![0; input.len()];
        let mut tape = vec![0; 4 * (input.len() + 1)];
        let mut dst = vec![0; input.len()];
        let mut rows = vec![0; 2 * input.len()];
        let cells = ffi::at_diagnostics_unpack(&input, &mut buffer, &mut tape, &mut dst, &mut rows)
            .unwrap() as usize;
        assert!(cells > 0, "{terminal:?}");
        let size = rows[..cells]
            .chunks_exact(2)
            .filter(|r| r[0] == 5)
            .last()
            .unwrap()[1] as usize;
        let written =
            ffi::at_diagnostics_encode(&dst[..size], &rows[..cells], &mut tape, &mut buffer)
                .unwrap();
        assert_eq!(written as usize, input.len(), "{terminal:?}");
        assert_eq!(buffer, input, "{terminal:?}");
        let mut spans = [0u64; 3];
        let n =
            ffi::at_cli_read(&input, true, &mut buffer, &mut tape, &mut spans, &mut dst).unwrap();
        assert_eq!(n, 3, "terminal {terminal:?}");
        assert_eq!(dst[0], (i % 5) as u8);
        assert_eq!(
            &dst[1..spans[1] as u32 as usize],
            s.as_bytes(),
            "{terminal:?}"
        );
        assert_eq!(spans[1], spans[2]);
        let mut raw = [0u8; 32];
        for byte in &mut raw {
            *byte = (next() >> 24) as u8
        }
        let raw = &raw[..(next() as usize % 33)];
        let mut out = [0; 96];
        let n = ffi::at_lossy(raw, &mut out).unwrap();
        assert_eq!(
            &out[..n as usize],
            String::from_utf8_lossy(raw).as_bytes(),
            "{raw:?}"
        );
        e.pass = if i % 3 == 0 { "warning" } else { "syntax" };
        e.span.line = i;
        e.span.col = next();
        e.message = s;
        e.file = match i % 4 {
            0 => None,
            1 => Some(PathBuf::from(&e.message).into_boxed_path()),
            _ => Some(PathBuf::from(OsString::from_vec(raw.to_vec())).into_boxed_path()),
        };
        let (bytes, words) = typed::compile_fields(&e);
        for debug in [false, true] {
            let expected = if debug {
                format!("{e:?}")
            } else {
                e.to_string()
            };
            let mut dst = vec![0; expected.len()];
            let n = ffi::at_compile_format(&bytes, &words, debug, &mut dst).unwrap();
            assert_eq!(
                dst.get(..n as usize),
                Some(expected.as_bytes()),
                "case {i} debug {debug} {bytes:?} {words:?} got {:?}, want {expected:?}",
                String::from_utf8_lossy(&dst)
            );
        }
        compiled += 1;
        count += 1;
    }
    let streams = stream_cases(&mut next);
    println!("{{\"pieces\":{streams},\"digest\":{streams},\"trim\":{streams},\"gone\":{streams},\"run\":{streams},\"artifact_path\":{paths},\"root\":{paths},\"cache\":{paths},\"decoder\":{decoder},\"wire\":{count},\"app\":{count},\"command\":{count},\"dispatch\":{count},\"terminal\":{count},\"lossy\":{count},\"compile_display\":{compiled},\"compile_debug\":{compiled}}}");
}
