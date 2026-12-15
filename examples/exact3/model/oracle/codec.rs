use exact_model::*;
include!(concat!(env!("S"), "/abi/model.rs"));
fn main() {
    let mut mem = vec![0; 65536];
    let mut dst = vec![0; 65536];
    let mut count = 0;
    let mut cases = String::new();
    let mut check = |mode: u32, s: &str, press: u32| {
        let expected = match mode {
            1 => Schedule::from_text(s).map(|x| x.to_text()),
            2 => parse_trace(s).map(|x| trace_text(&x)),
            3 => parse_requests(s).map(|x| request_text(&x)),
            4 => DurableState::from_text(s).map(|x| x.to_text()),
            5 => Command::from_text(s).map(|x| x.to_text()),
            _ => Ok(Verdict::ALL[press as usize].fix().to_string()),
        };
        let r = model_run(&mut mem, s.as_bytes(), &mut dst, mode, 100, press)
            .unwrap_or_else(|e| panic!("{s:?} {e:?}"));
        let output = String::from_utf8(dst[..r as u32 as usize].to_vec()).unwrap();
        assert_eq!(
            if r >> 32 == 0 {
                Ok(output)
            } else {
                Err(output)
            },
            expected,
            "{mode} {s:?}"
        );
        if count < 63 || mode == 6 {
            cases += &format!(
                "{mode} {press} {} {:?} {:?}\n",
                r >> 32,
                s,
                expected.unwrap_or_else(|e| e)
            );
        }
        count += 1;
    };
    let dir = std::env::var("R").unwrap() + "/golden";
    for header in ["100 0 1", "100 1 0", "100 1 1", "18446744073709551615 1 1"] {
        let raw = format!(
            "exact-durable 2 {header}\n\n\n{}\n",
            hex(b"exact-requests 2\n")
        );
        check(4, &hex(raw.as_bytes()), 0);
    }
    check(5, "life\u{1680}3\u{2001}Inactive", 0);
    check(5, "retire\u{2028}3", 0);
    for held in ["1 0 0", "1 0 1 0 recover 0 independent 0 1 0 1 extra"] {
        let raw = format!(
            "exact-durable 2 100 1 2\n\n\n{}\n{}",
            hex(b"exact-requests 2\n1 0 1 0 1 0  0 pending\n"),
            hex(held.as_bytes())
        );
        check(4, &hex(raw.as_bytes()), 0);
    }
    let mut samples = vec![];
    for f in ["mutation", "restored", "cancelled", "waited"] {
        for (i, suffix) in ["schedule", "trace", "requests"].iter().enumerate() {
            if f == "waited" && i == 2 {
                continue;
            }
            let s = std::fs::read_to_string(format!("{dir}/{f}.{suffix}")).unwrap();
            check(i as u32 + 1, &s, 0);
            if i == 0 && f == "restored" {
                let d = s.split_whitespace().nth(5).unwrap();
                check(4, d, 0);
                samples.push((4, d.to_string()));
                let bytes = (0..d.len())
                    .step_by(2)
                    .map(|i| u8::from_str_radix(&d[i..i + 2], 16).unwrap())
                    .collect::<Vec<_>>();
                let raw = String::from_utf8(bytes).unwrap();
                let mut rows = raw.split('\n').map(String::from).collect::<Vec<_>>();
                rows[3] = hex(request_text(&[]).as_bytes());
                check(4, &hex(rows.join("\n").as_bytes()), 0);
                check(
                    4,
                    &hex(raw
                        .replacen("100 2 2", "18446744073709551615 2 2", 1)
                        .as_bytes()),
                    0,
                );
                check(4, &hex(raw.replace("0 0 2 0", "0 0 0 0").as_bytes()), 0);
                check(4, "ff", 0);
                check(4, &d.to_uppercase(), 0);
            }
            samples.push((i as u32 + 1, s));
        }
    }
    for s in ["", "exact-trace 1\n", "exact-trace 3\n"] {
        check(2, s, 0);
    }
    for body in [
        "0\tx",
        "0\tdrain\t1\t0 0\tIdle\t0\t-\t0",
        "1\tdrain\t\t0 0\tIdle\t0\t-\t0",
        "0\tdrain extra\t\t0 0\tIdle\t0\t-\t0",
        "0\tdrain\t0 1 0 2\t0 0\tIdle\t0\t-\t0",
        "0\tdrain\t\t0 0\tIdle\t1\t-\t0",
        "0\tdrain\t\t0 0\tIdle\t\t-\t0",
        "0\tdrain\t\t0 0\tIdle\t0\t-\t1",
        "0\tdrain\t\t0 0\tIdle\t0\t-\t",
        "0\tdrain\t\t0 0\tOther\t0\t-\t0",
        "0\tdrain\t\t1 0 1 1 2 1 0\tIdle\t0\t-\t0",
        "0\tdrain\t\t0 1 3 one 0 independent 1 1 0 1\tIdle\t0\t-\t0",
        "0\tdrain\t\t0 0 extra\tIdle\t0\t-\t0",
        "0\tdrain\t\t0 0\tIdle\t0\tx\t0",
        "0\tdrain\t\t0 0\tIdle\t0\t-\t0",
    ] {
        check(2, &format!("exact-trace 2\n{body}\n"), 0);
    }
    for s in [
        "exact-schedule 1 0 0\n",
        "exact-schedule 2 0 0\ndrain extra\n",
        "exact-schedule 2 0 0 extra\n",
        "exact-schedule 2 65535 18446744073709551615\r\ncall\u{2002}Press 1 +2",
    ] {
        check(1, s, 0)
    }
    for s in [
        "exact-requests 1\n",
        "exact-requests 2\n1 0 1 0 1 0 0 other\n",
        "exact-requests 2\n1 0 1 0 1 0 0 pending extra\n",
    ] {
        check(3, s, 0)
    }
    for s in [
        "deliver 0 18446744073709551615 value -9223372036854775808",
        "deliver 0 0 value 9223372036854775808",
        "deliver 1 2 failed 65536",
        "life 1 Unknown",
        "call post 18446744073709551616 0",
    ] {
        check(5, s, 0)
    }
    for v in Verdict::ALL {
        check(6, "", *v as u32)
    }
    for (mode, s) in samples {
        for i in 0..s.len() {
            check(mode, &s[..i], 0);
            let mut text = s.clone().into_bytes();
            text[i] = b'x';
            check(mode, std::str::from_utf8(&text).unwrap(), 0);
        }
    }
    println!("matched {count} codec cases");
    std::fs::write(std::env::var("S").unwrap() + "/codec.cases", cases).unwrap();
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|v| format!("{v:02x}")).collect()
}
