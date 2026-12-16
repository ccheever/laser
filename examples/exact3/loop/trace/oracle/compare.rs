use exact_loop::hourly::trace_oracle::{inspect, message};
use std::hint::black_box;
use std::time::Instant;
mod k {
    include!(env!("TRACE_BINDINGS"));
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("dispatch") {
        return exact_loop::hourly::trace_oracle::dispatch_trials(4096);
    }
    if std::env::args().nth(1).as_deref() == Some("parse") {
        check_parse();
        return check_events();
    }
    let cases = include_str!("../src/checks/tests/apple_trace.rs");
    let mut ids: Vec<_> = cases
        .split('"')
        .filter(|s| {
            s.starts_with("apple-") && !s.contains('{') || *s == "copied/trace-fixture.toml#copy[0]"
        })
        .map(String::from)
        .collect();
    ids.sort();
    ids.dedup();
    assert!(ids.iter().any(|s| s == "apple-first"));
    if std::env::args().nth(1).as_deref() == Some("bench") {
        for round in 0..10 {
            for index in 0..2 {
                let rust = (round + index) % 2 == 0;
                let start = Instant::now();
                let mut count = 0;
                for _ in 0..10000 {
                    for id in &ids {
                        let text = if rust {
                            message(black_box(id), 0)
                        } else {
                            let mut buf = vec![0; 80 + id.len() * 4];
                            let n =
                                k::lo_trace_message(0, black_box(id.as_bytes()), &mut buf).unwrap();
                            buf.truncate(n as usize);
                            String::from_utf8(buf).unwrap()
                        };
                        count += black_box(text).len();
                    }
                }
                println!(
                    "{round},{},{count},{}",
                    if rust { "rust" } else { "k" },
                    start.elapsed().as_nanos()
                );
            }
        }
        return;
    }
    ids.extend(["", "a b", "quotes'\"\\$!", "^^^", "a\nb", "☃"].map(String::from));
    ids.extend((1..=127u8).map(|c| (c as char).to_string()));
    let mut seed = 0x74726163u32;
    for _ in 0..24 {
        let mut id = String::new();
        for _ in 0..16 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            id.push((1 + (seed % 127) as u8) as char);
        }
        ids.push(id);
    }
    for id in ids {
        for (kind, answer) in [message(&id, 0), message(&id, 1), message(&id, 2)]
            .iter()
            .enumerate()
        {
            println!("{}", serde_json::json!([kind, id, answer]));
        }
    }
}

fn actual(s: &[u8]) -> Result<(String, Vec<String>), String> {
    let mut w = vec![0; s.len() + 32];
    let mut buf = vec![0; s.len()];
    let mut err = vec![0; s.len() + 300];
    let n = k::lo_trace_parse(s, &mut w, &mut buf, &mut err).unwrap();
    if n < 0 {
        assert_ne!(n, -1);
        err.truncate((-n - 2) as usize);
        return Err(String::from_utf8(err).unwrap());
    }
    let mut dst = vec![0; s.len() * 6 + 512];
    let mut hash = [0; 64];
    let mut at = 0;
    let mut digests = Vec::new();
    let mut pretty = String::from("[");
    for i in 0..n {
        let row = &w[at..at + w[at + 8] as usize];
        if i > 0 {
            pretty.push(',');
        }
        pretty.push('\n');
        let size = k::lo_trace_pretty(row, &buf, &mut dst).unwrap();
        pretty.push_str(std::str::from_utf8(&dst[..size as usize]).unwrap());
        assert_eq!(
            k::lo_trace_recording(row, &buf, &mut dst, &mut hash).unwrap(),
            64
        );
        digests.push(String::from_utf8(hash.to_vec()).unwrap());
        at += row.len();
    }
    if n != 0 {
        pretty.push('\n');
    }
    pretty.push(']');
    Ok((pretty, digests))
}

fn check_parse() {
    let mut fixed = vec![
        "",
        "malformed",
        "[",
        "[]",
        "[{}]",
        "[[]]",
        "[null]",
        "null",
        "{}",
        "[{\"command\":\"true # second\",\"writes\":[]}]",
        r#"[{"id":"","command":"x","writes":[]}]"#,
        r#"[{"id":"a","command":"x","writes":[]},{"id":"a","command":"z","writes":[]}]"#,
        r#"[{"id":"a","command":"x","writes":["α","\uD83D\uDC7D"],"simctl":["boot"],"slots":1}]"#,
        r#"[{"id":"a","id":"b"}]"#,
        r#"[["a","b",null,"",false,[]]]"#,
        r#"[{"id":"a","command":"","writes":[],"provisional":true,"unknown":[{"k":"v"}]}]"#,
        r#"[{"id":"a","command":"x","writes":[],"slots":18446744073709551615}]"#,
        r#"[{"id":"a","command":"x","writes":[],"slots":-1}]"#,
        r#"[{"id":"a","command":"x","writes":[],"simctl":[],"build_prepare":"hello"}]"#,
        r#"[{"id":"a","command":"x","writes":[],"provisional":false,"recording":"abc"}]"#,
    ];
    fixed.extend([
        "[1,]",
        "[] 1",
        "[{},",
        "[true]",
        "[\"row\"]",
        "[{\"writes\":true}]",
        "[{\"id\":7}]",
    ]);
    fixed.extend([
        r#"[{"id":"a" "command":"test"}]"#,
        "[01]",
        "[\"bad\u{1}\"]",
        r#"[{"id":"\uD800"}]"#,
        "[1.5]",
        r#"[{"provisional":"true"}]"#,
        r#"[{"id":"id","command":"true","writes":[""]}]"#,
        r#"[{"id":"a","command":"true","writes":[],"recording":"bogus"}]"#,
        r#"[{"id":"a","command":"true","writes":[],"build_prepare":""}]"#,
        r#"[{"id":"a","command":"true","writes":[],"simctl":null,"slots":0}]"#,
        r#"[{"id":"a","command":"true","writes":[],"build_prepare":"prep"}]"#,
    ]);
    fixed.extend([
        r#"[1e2]"#,
        r#"[-0]"#,
        r#"[1.0]"#,
        r#"[1.2300]"#,
        r#"[1e-9]"#,
        r#"[1e23]"#,
        r#"[18446744073709551616]"#,
        r#"[{"slots":1.0}]"#,
        r#"[{"provisional":"a\nb"}]"#,
        r#"[{"provisional":"\u0061"}]"#,
        r#"[{"provisional":"x\"y"}]"#,
        r#"[{"provisional":"\u0000\u007f\r\t\\\u0007\u0017"}]"#,
        r#"[{"slots":"\uD83D\uDC7D"}]"#,
    ]);
    fixed.extend([
        "[{",
        r#"[{"id":"\uDC00"}]"#,
        r#"[{"id":[]}]"#,
        r#"[{"x":}]"#,
        r#"[{"id":}]"#,
        r#"[["a","b",null,"",false,[],null,1,2]]"#,
    ]);
    fixed.extend([r#"[{"unknown" 1}]"#, r#"[{"unknown":]"#, r#"[{"unknown""#]);
    for s in fixed {
        let expected = inspect(s.as_bytes());
        println!("{}", serde_json::json!([s, expected]));
        assert_eq!(actual(s.as_bytes()), expected, "input {s:?}");
    }
    let mut seed = 0xa77e1234u32;
    let mut accepted = 0;
    let mut refused = 0;
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let b = (seed >> 24) as u8;
        let mut s=match i%12 {
            0=>format!(r#"[["{i}","\u0061",null,"",false,[],null,{seed}]]"#),
            1=>format!(r#"[{{"id":"{seed}","command":"test","writes":[],"slots":{seed},"extra":{{"nested":[false,[]]}}}}]"#),
            2=>format!(r#"[{{"id":"{i}","command":"\"\n","writes":["\u00{b:02x}","bravo"],"simctl":["list"],"slots":null}}]"#),
            3=>format!(r#"[{{"id":"{i}","provisional":true,"command":"","writes":[],"build_prepare":"{seed}"}}]"#),
            4=>format!(r#"[{{"id":"{i}","command":"x","writes":[],"id":"{seed}"}}]"#),
            5=>format!(r#"[{{"id":"{i}","command":"x","writes":[{seed}]}}]"#),
            6=>format!("[\r\n {{\"command\":\"{i}\", \"writes\": [] }}]"),
            7=>format!(r#"[{{"id":"{seed}","command":"x","writes":[],"slots":-{i}}}]"#),
            8=>format!(r#"[{{"id":"{i}","command":"test","writes":["?"]}}]"#),
            9=>format!(r#"[{{"id":"{seed}","command":"x","writes":[]}},{{"id":"{seed}","command":"","writes":[]}}]"#),
            10=>format!(r#"[{{"id":"{i}","command":"x","writes":[]}}]"#),
            _=>format!(r#"[{{"id":"{i}","command":"test","writes":[],"simctl":["list","boot"],"recording":"\uD83D\uDC7D"}}]"#),
        }.into_bytes();
        if i % 12 == 8 {
            let p = s.iter().position(|c| *c == b'?').unwrap();
            s[p] = b;
        }
        if i % 12 == 10 {
            s.truncate(seed as usize % s.len());
        }
        let expected = inspect(&s);
        assert_eq!(actual(&s), expected, "case {i}, input {s:?}");
        if expected.is_ok() {
            accepted += 1
        } else {
            refused += 1
        }
    }
    eprintln!("generated {accepted} accepted {refused} refused");
}
