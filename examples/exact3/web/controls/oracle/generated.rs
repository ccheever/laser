// Run against the same private Rust functions as probes.rs. Invalid UTF-8
// never reaches a Rust &str. The ABI must reject it even on a skipped row.
mod k {
    include!(env!("BINDINGS"));
}
use k::ffi::*;

fn main() {
    let mut seed = 1172u64;
    let mut next = || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        seed
    };
    let mut out = [0; 16384];
    let mut rows = Vec::new();
    let tags = [
        "button", "checkbox", "range", "select", "switch", "date", "time", "false", "", "a\n\0",
        "漢🙂",
    ];
    let mut invalid = 0;
    for i in 0..1_000_000 {
        let n = next();
        let mut raw = tags[(n >> 32) as usize % tags.len()].as_bytes().to_vec();
        match n % 8 {
            0 => raw.push(i as u8),
            1 => raw.extend_from_slice(&next().to_le_bytes()),
            2 => raw.truncate((n as usize >> 10) % 9),
            3 => raw.extend_from_slice(
                char::from_u32((n >> 24) as u32 % 0x110000)
                    .unwrap_or('☃')
                    .encode_utf8(&mut [0; 4])
                    .as_bytes(),
            ),
            4 if i < 2000 => raw.resize(1024, b'x'),
            _ => {}
        }
        let line = if i % 33 == 0 { u32::MAX } else { next() as u32 };
        let field = (n >> 8) as u8 % 3;
        let status = (n >> 21) as u8 % 3;
        let len = raw.len() as u32;
        let keep = n >> 62 != 0;
        let only = (n >> 34) as u8 & 1;
        let rule = (n >> 10) as usize % 34;
        let mut srows = [keep as u32, len, 1, 0];
        let mut row = [rule as u32, 0, len, 1, 0, len, line, 0];
        let kind = web_control_kind(2, &raw).unwrap();
        let editable = web_control_editable(status, &raw).unwrap();
        let Ok(s) = std::str::from_utf8(&raw) else {
            invalid += 1;
            assert_eq!([kind, editable], [-2; 2], "{i} {raw:?}");
            assert_eq!(
                [
                    web_control_mark(&raw, field, &mut out).unwrap(),
                    web_control_location(&raw, line, &mut out).unwrap(),
                    web_control_repair(n, only, &raw, &mut out).unwrap(),
                    web_control_tested(&srows, &raw, b"||", b"ok", &mut out).unwrap(),
                    web_control_notes(&row, &raw, &mut out).unwrap()
                ],
                [-2; 5],
                "{i} {raw:?}"
            );
            continue;
        };
        assert_eq!(kind, kind_code(2, s) as i32, "{i} {s:?}");
        assert_eq!(
            editable,
            i32::from(status == 2 || status == 1 && s != "false"),
            "{i} {s:?}"
        );
        let mut check = |name: &str, want: String, call: &mut dyn FnMut(&mut [u8]) -> i64| {
            let short = i % 7 == 0 && !want.is_empty();
            let cap = want.len() - short as usize;
            out[cap] = 172;
            let got = call(&mut out[..cap]);
            assert_eq!(got, if short { -1 } else { cap as i64 }, "{name} {i} {s:?}");
            assert_eq!(out[cap], 172);
            if !short {
                assert_eq!(&out[..cap], want.as_bytes(), "{name} {i} {s:?}");
            }
        };
        let mark = match field {
            0 => format!("{s}\n"),
            1 => format!("absent: {s}"),
            _ => String::new(),
        };
        check("mark", mark, &mut |d| {
            web_control_mark(&raw, field, d).unwrap()
        });
        check("location", format!("{s}:{line}"), &mut |d| {
            web_control_location(&raw, line, d).unwrap()
        });
        check("repair", state(n).present_repair(only != 0, s), &mut |d| {
            web_control_repair(n, only, &raw, d).unwrap()
        });
        srows[2] = (i % 2) as u32;
        check(
            "tested",
            facts::tested(&[(keep, s), (i % 2 == 1, "")], "||", "ok"),
            &mut |d| web_control_tested(&srows, &raw, b"||", b"ok", d).unwrap(),
        );
        let loc = exact_diag::Range {
            file: s.into(),
            line: line as usize,
            column: 0,
        };
        let decision = |r: usize| decide(&RULES[r % 17], (r >= 17).then_some(WRITER_ABSENT));
        let (a, b) = (decision(rule), decision((rule + 5) % 34));
        let count = if len > 100 { 1 } else { 1 + (n >> 27) % 7 };
        rows.clear();
        let data = (0..count).map(|j| {
            row[0] = if j == 1 {
                ((rule + 5) % 34) as u32
            } else {
                rule as u32
            };
            row[3] = (j % 2) as u32;
            rows.extend(row);
            (
                s,
                if j == 1 { &b } else { &a },
                (j % 2 == 1).then_some(&loc),
            )
        });
        let want = notes(data);
        check("notes", want, &mut |d| {
            web_control_notes(&rows, &raw, d).unwrap()
        });
    }
    println!("{{\"inputs_each\":1000000,\"entries\":7,\"invalid_utf8_each\":{invalid}}}");
}
