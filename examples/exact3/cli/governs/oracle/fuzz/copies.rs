// Copy records and the ownership map: generated TOML for `read_copies` and `owner`.
use super::*;

pub(crate) fn gen_toml_val(rng: &mut Rng, depth: usize) -> String {
    let choice = if depth >= 3 { rng.usize(10) } else { rng.usize(13) };
    match choice {
        0 => "\"hello\"".into(),
        1 => "\"a\\nb\\t\\\\\\\"\\u0041\"".into(),
        2 => "'literal\\nstring'".into(),
        3 => "\"\"\"multi\nline\"\"\"".into(),
        4 => concat!("'", "''multi\nlit''", "'").into(),
        5 => "true".into(),
        6 => "false".into(),
        7 => (*rng.pick(&[
            "0", "42", "-7", "+5", "1_000", "0x1f", "0o77", "0b1010",
            // Each side of i64, u64, i128 and u128, where toml's visitors differ.
            "9223372036854775807", "9223372036854775808", "-9223372036854775808", "-9223372036854775809",
            "18446744073709551615", "18446744073709551616", "0xffff_ffff_ffff_ffff", "+18446744073709551615",
            "170141183460469231731687303715884105727", "170141183460469231731687303715884105728",
            "-170141183460469231731687303715884105728", "-170141183460469231731687303715884105729",
            "340282366920938463463374607431768211455", "340282366920938463463374607431768211456",
        ])).into(),
        8 => (*rng.pick(&["3.14", "-0.5", "1e10", "1.5e-2", "inf", "nan", "-inf", "1e300", "1e400", "-1e400", "5e-324", "2e-400", "-0.0", "1.7976931348623157e308", "1.7976931348623159e308"])).into(),
        9 => (*rng.pick(&["\"src/\"", "\"src/lib.rs\"", "\"\"", "2026-12-15"])).into(),
        10 => {
            let n = rng.usize(4);
            let mut s = String::from("[");
            for i in 0..n {
                if i > 0 {
                    s.push_str(rng.pick(&[", ", ",\n", ","]));
                }
                s.push_str(&gen_toml_val(rng, depth + 1));
            }
            if rng.bool(1, 3) && n > 0 {
                s.push(',');
            }
            s.push(']');
            s
        }
        11 => {
            let n = rng.usize(3);
            let mut s = String::from("{ ");
            for i in 0..n {
                if i > 0 {
                    s.push_str(", ");
                }
                let k = *rng.pick(&["path", "owner", "a", "b", "k1"]);
                s.push_str(k);
                s.push_str(" = ");
                s.push_str(&gen_toml_val(rng, depth + 1));
            }
            s.push_str(" }");
            s
        }
        12 if rng.bool(1, 2) => {
            // The key toml reserves for datetimes (AUDIT.md finding 2): its
            // value as a string toml_datetime may or may not parse, or any
            // value, alone or before or after another key.
            let value = if rng.bool(3, 4) {
                (*rng.pick(&[
                    "'1979-05-27'", "'1979-05-27T07:32:00Z'", "'1979-05-27T07:32:00.1200+05:45'", "'07:32'", "'07:32:00.5'",
                    "'1979-05-27 07:32'", "'1979-02-29'", "'2000-02-29'", "'1979-02-30'", "'1979-13-01'", "'1979-05-27 07:32:61'",
                    "'x'", "''", "'z0'", "'1979-05-27T'", "'1979-05-27t07:32Z'", "'1979-05-27T07:32+24:00'", "'24:00'", "'7:32'",
                    "'1979-05-27T07:32:00.'", "'1979-05-27T07:32:00-00:00'", "'19790-05-27'", "'1979-05-27T07:32:00.1234567891Z'",
                    "'1979-05-27 junk'", "'1979-05-27T07:32:00Zjunk'", "'1979-05-27T07:32:00+05:45:00'", "' 1979-05-27'",
                    "'1979-05-27 '", "'0000-01-01'", "'9999-12-31T23:59:60Z'", "'1979-05-27T07:32:00z'", "'07:32:00Z'",
                    "'1979-05'", "'1979'", "'-1979-05-27'", "'+07:32'", "'1979-05-27T25:00'", "'07:60'", "'07:32:00.'",
                    "'1979-05-27T07:32:00.000'", "'1900-02-29'", "'2100-02-29'", "'2400-02-29'", "'1979-05-27_07:32'",
                ])).to_string()
            } else {
                gen_toml_val(rng, depth + 1)
            };
            let key = "'$__toml_private_datetime'";
            match rng.usize(4) {
                0 => format!("{{ {key} = {value} }}"),
                1 => format!("{{ {key} = {value}, a = 1 }}"),
                2 => format!("{{ '!' = 1, {key} = {value} }}"),
                _ => format!("{{ {key} = {value}, n = 99999999999999999999 }}"),
            }
        }
        _ => (*rng.pick(&["\"unclosed", "tru", "[1, 2", "{a = 1", "= 1", ""])).into(),
    }
}

pub(crate) fn gen_copied_toml(rng: &mut Rng) -> Vec<u8> {
    if rng.bool(1, 20) {
        return vec![b'[', b'[', b'c', b'o', b'p', b'y', b']', b']', b'\n', 0xff, 0xfe];
    }
    let mut s = String::new();
    if rng.bool(1, 6) {
        // A copy written as a sequence: serde's derive takes the fields in
        // declaration order (AUDIT.md finding 2, C0 to C2).
        let mut rows = Vec::new();
        for _ in 0..1 + rng.usize(2) {
            let mut items = Vec::new();
            for i in 0..rng.usize(8) {
                items.push(if rng.bool(1, 4) {
                    gen_toml_val(rng, 2)
                } else if i == 4 {
                    rng.pick(&["true", "false"]).to_string()
                } else {
                    rng.pick(&["'p'", "'src/'", "'f'", "'o'", "'c'"]).to_string()
                });
            }
            rows.push(if rng.bool(1, 4) { "{path='q',from='f',oracle='o',check='c',gate=false}".to_string() } else { format!("[{}]", items.join(", ")) });
        }
        s.push_str(&format!("copy = [{}]\n", rows.join(", ")));
        return s.into_bytes();
    }
    let blocks = rng.usize(3);
    for _ in 0..blocks {
        let hdr = *rng.pick(&["[[copy]]", "[copy]", "[[other]]", "copy = []", "copy = 1", ""]);
        if !hdr.is_empty() {
            s.push_str(hdr);
            s.push('\n');
        }
        let fields = ["path", "from", "oracle", "check", "gate", "extra"];
        for &f in &fields {
            if rng.bool(4, 5) {
                s.push_str(f);
                s.push_str(" = ");
                if rng.bool(4, 5) {
                    if f == "gate" {
                        s.push_str(rng.pick(&["true", "false"]));
                    } else {
                        s.push_str(rng.pick(&[
                            "\"src/\"",
                            "\"exact2/a\"",
                            "\"oracle\"",
                            "\"cargo test\"",
                            "'lit'",
                        ]));
                    }
                } else {
                    s.push_str(&gen_toml_val(rng, 1));
                }
                s.push('\n');
            }
        }
        if rng.bool(1, 6) {
            s.push_str(rng.pick(&["# comment\n", "path = \"dup\"\n", "bad line\n", "\r\n"]));
        }
    }
    s.into_bytes()
}

pub(crate) fn gen_owners_toml(rng: &mut Rng) -> Vec<u8> {
    if rng.bool(1, 20) {
        return vec![b'a', b'=', b'"', 0x80, b'"'];
    }
    let mut s = String::new();
    let sections = 1 + rng.usize(4);
    for i in 0..sections {
        let hdr = match rng.usize(6) {
            0 => String::new(),
            1 => format!("[team_{i}]\n"),
            2 => format!("[area.sub_{i}]\n"),
            3 => "[[entry]]\n".into(),
            4 => "[\"quoted.key\"]\n".into(),
            _ => "[bad header\n".into(),
        };
        s.push_str(&hdr);
        let nk = rng.usize(4);
        for _ in 0..nk {
            let key = *rng.pick(&["path", "paths", "owner", "note", "a.b", "'k'", "\"k2\"", "'$__toml_private_datetime'"]);
            s.push_str(key);
            s.push_str(" = ");
            if key == "path" && rng.bool(3, 4) {
                s.push_str(rng.pick(&["\"src/\"", "\"src/lib.rs\"", "\"cli/\"", "\"\""]));
            } else if key == "paths" && rng.bool(3, 4) {
                s.push_str(rng.pick(&["[\"src/\", \"cli/\"]", "[\"src/lib.rs\"]", "[]"]));
            } else {
                s.push_str(&gen_toml_val(rng, 1));
            }
            s.push('\n');
        }
    }
    s.into_bytes()
}

/// Byte edits over a generated document: insert, delete or replace with a
/// byte that matters to TOML, a control byte, a multi-byte scalar or an
/// invalid UTF-8 byte, so syntax errors of every kind are reached.
pub(crate) fn mutate_bytes(rng: &mut Rng, raw: &mut Vec<u8>) {
    const BYTES: &[u8] = b"[]{}=,.\"'#\\\n\r\t -_+:0123456789aeinftruzTZx\x00\x01\x7f\x08\x0c\x1b\xc3\xa9\xff\x80\xe2";
    let edits = 1 + rng.usize(3);
    for _ in 0..edits {
        let at = rng.usize(raw.len() + 1);
        match rng.usize(3) {
            0 => raw.insert(at, *rng.pick(BYTES)),
            1 if at < raw.len() => {
                raw.remove(at);
            }
            _ if at < raw.len() => raw[at] = *rng.pick(BYTES),
            _ => raw.push(*rng.pick(BYTES)),
        }
    }
}

pub(crate) fn copies_json(copies: &[GvCopy], malformed: &[exact_governs::copied::Malformed]) -> Value {
    json!([
        copies.iter().map(|c| json!({
            "path": c.path, "from": c.from, "oracle": c.oracle,
            "check": c.check, "gate": c.gate, "file": c.file,
        })).collect::<Vec<_>>(),
        malformed.iter().map(|m| json!({"file": m.file, "message": m.message})).collect::<Vec<_>>(),
    ])
}

pub(crate) fn owner_json(owner: exact_governs::copied::Owner) -> Value {
    use exact_governs::copied::Owner;
    match owner {
        Owner::Absent => json!(["absent", null]),
        Owner::Malformed(m) => json!(["malformed", {"file": m.file, "message": m.message}]),
        Owner::Entry(e) => json!(["entry", e]),
    }
}

pub(crate) fn k_owner_json(mut v: Value) -> Value {
    match v["map"].as_str().unwrap() {
        "absent" => json!(["absent", null]),
        "malformed" => json!(["malformed", v["error"].take()]),
        _ => json!(["entry", v["entry"].take()]),
    }
}

pub(crate) fn fuzz_copies(total: usize, threads: usize, work_dir: &Path) -> usize {
    run_parallel("copied::read_copies", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0x7777_0000_0000_0007u64 ^ (tid as u64).wrapping_mul(0x9e37));
        let mut kbuf = KBuf::new(65536, 262144, 65536);
        let root = thread_root(work_dir, "copies", tid);
        std::fs::create_dir_all(root.join("copied")).unwrap();
        let dir_json = serde_json::to_vec(&json!([[1, "a.toml"]])).unwrap();
        for idx in start..end {
            let mut raw = gen_copied_toml(&mut rng);
            if rng.bool(1, 2) {
                mutate_bytes(&mut rng, &mut raw);
            }
            std::fs::write(root.join("copied/a.toml"), &raw).unwrap();
            let (copies, malformed) = exact_governs::copied::read_copies(&root);
            let r = copies_json(&copies, &malformed);
            let k = kbuf.call_io(9, &json!(null), |req, _| match req {
                2 => (0, dir_json.clone()),
                1 => (0, raw.clone()),
                _ => panic!("unexpected req {req}"),
            });
            if r != k {
                return Err(format!(
                    "copies idx={idx} input={:?}\n  rust={r}\n  k   ={k}",
                    String::from_utf8_lossy(&raw)
                ));
            }
        }
        Ok(())
    })
}

pub(crate) fn fuzz_owners(total: usize, threads: usize, work_dir: &Path) -> usize {
    run_parallel("copied::owner", total, threads, |tid, start, end| {
        let mut rng = Rng::new(0x7777_0000_0000_0017u64 ^ (tid as u64).wrapping_mul(0x9e37));
        let mut kbuf = KBuf::new(65536, 262144, 65536);
        let root = thread_root(work_dir, "owners", tid);
        for idx in start..end {
            let mut raw = gen_owners_toml(&mut rng);
            if rng.bool(1, 2) {
                mutate_bytes(&mut rng, &mut raw);
            }
            let path = *rng.pick(&["src/lib.rs", "src/a/b.rs", "cli/main.rs", "src", "cli", "other.rs", ""]);
            std::fs::write(root.join("owners.toml"), &raw).unwrap();
            let r = owner_json(exact_governs::copied::owner(&root, path));
            let k = k_owner_json(kbuf.call_io(10, &json!(path), |req, _| match req {
                1 => (0, raw.clone()),
                _ => panic!("unexpected req {req}"),
            }));
            if r != k {
                return Err(format!(
                    "owner idx={idx} path={path:?} input={:?}\n  rust={r}\n  k   ={k}",
                    String::from_utf8_lossy(&raw)
                ));
            }
        }
        Ok(())
    })
}
