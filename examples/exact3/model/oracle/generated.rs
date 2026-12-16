//! Seeded grammar comparisons against unmodified exact-model and serde_json.
//! Reuse the loan without clearing it. An overread can see a prior input.
use exact_model::*;
use serde::Deserialize;
use std::fmt::Write;
include!(concat!(env!("S"), "/abi/model.rs"));

const COUNT: usize = 1_000_000;
const SEED: u64 = 0xf46e_17a3_25c0_918d;

fn hex(s: &str) -> String {
    let mut out = String::with_capacity(2 * s.len());
    for x in s.bytes() {
        write!(out, "{x:02x}").unwrap();
    }
    out
}

fn cmd(x: u64, i: usize) -> String {
    match i % 16 {
        0 => format!("call post {x} {}", x as u16),
        1 => format!("create {x} Component {}", !x),
        2 => format!("deliver {x} {} value {}", !x, x as i64),
        3 => format!("foreign 7 {x} 0 failed {}", x as u16),
        4 => format!("life {x} HiddenPaused"),
        5 => format!("drop {x}"),
        6 => format!("retire {x}"),
        7 => format!("call Boot {x} 65535"),
        8 => format!("call Press {x} 65536"),
        9 => format!("call Agent\u{2002}{x} +0"),
        10 => format!("call PlanSwap {x} 3"),
        11 => format!("call Resize {x} 0"),
        12 => format!("life {x} Retired"),
        13 => format!("restore-from {}", checkpoint(x, 0)),
        14 => format!("life {x} Inactive"),
        _ => [
            "drain", "delay", "resume", "suspend", "reload", "refuse", "end", "restore",
        ][i / 16 % 8]
            .into(),
    }
}
fn checkpoint(x: u64, i: usize) -> String {
    let cap = format!("1 1 0 1 pending 0 1 0 1 0 recover 0 independent 0 1 0 1");
    let (caps, requests, held) = match i % 5 {
        0 => ("", "", ""),
        1 => (cap.as_str(), "1 0 1 0 1 1 1 0 pending\n", ""),
        2 => (
            "",
            "1 0 1 0 1 0  0 pending\n",
            "1 0 1 0 recover 0 read 2 1 0 1",
        ),
        3 => (cap.as_str(), "", ""),
        _ => ("", "", "1 0 0"),
    };
    let req = hex(&format!("exact-requests 2\n{requests}"));
    hex(&format!(
        "exact-durable 2 {x} 2 2\n1 {}\n{}\n{req}\n{}",
        x as i64,
        hex(caps),
        hex(held)
    ))
}
fn make(mode: u32, x: u64, i: usize) -> String {
    let k = x as u16;
    let n = x as u32;
    let signed = x as i64;
    let verdict = Verdict::ALL[i % Verdict::ALL.len()];
    let nl = if x & 2 == 0 { "\n" } else { "\r\n" };
    match mode {
        1 => format!("exact-schedule 2 {k} {x}{nl}{}{nl}drain{nl}", cmd(!x, i)),
        2 => {
            let waited = if i % 13 == 0 {
                hex("exact-trace 2\n0\tdrain\t\t0 0\tIdle\t0\t-\t0\n")
            } else {
                "-".into()
            };
            let proposal = if x & 4 == 0 {
                "0 1 3 one 0 independent 0 1 0 1"
            } else {
                "1 0 -1 1 0 1 0"
            };
            format!(
                "exact-trace 2{nl}0\t{}\t{k} {signed}\t{proposal}\t{verdict:?}\t1 {x}\t{waited}\t0{nl}",
                cmd(x, i)
            )
        }
        3 => {
            let outcome = match i % 4 {
                0 => "pending".into(),
                1 => "unknown".into(),
                2 => format!("landed 0 failed {k}"),
                _ => format!("refused {verdict:?}"),
            };
            format!("exact-requests 2{nl}{x} 0 {n} 0 1 1 {x} 1 0 value {signed} {outcome}{nl}")
        }
        4 => checkpoint(x, i),
        5 => cmd(x, i),
        12..=16 => {
            let segment = match i % 7 {
                0 => r#""\u0000" "#,
                1 => r#""\uD83D\uDE82""#,
                2 => r#""\ud800""#,
                3 => r#""é\t\n\\\"""#,
                4 => r#""""#,
                5 => "\"a\nb\"",
                _ => "\"|\"",
            };
            let a = format!(r#"[{x},{n},[{segment}],{}]"#, !x);
            if mode == 14 {
                let b = if i % 3 == 0 {
                    a.clone()
                } else {
                    format!(r#"[{x},1,[],0]"#)
                };
                return format!("{a} {b} [\"a\"] [{segment}]");
            }
            if mode == 15 {
                return format!(r#"{a} [1,2,[{segment}],{x}]"#);
            }
            if i % 3 == 0 {
                return a;
            }
            let extra = match i % 5 {
                0 => "true",
                1 => "null",
                2 => "1e+400",
                3 => r#"{"\ud800":[false]}"#,
                _ => "[[1,2],{}]",
            };
            format!(
                r#"{{"parent_instance":{x},"x":{extra},"keyed_row_path":[{segment}],"mount_incarnation":0,"use_or_slot_site":{n}}}"#
            )
        }
        17 => format!(r#"[{x},2,3,4,{}]"#, make(19, x, i)),
        18 => {
            if i % 2 == 0 {
                format!("[{n},0,{n}]")
            } else {
                format!(r#"{{"x":[1,{{"a":{x}}}],"file":{n},"start":0,"end":1}}"#)
            }
        }
        19..=21 => {
            let name = match mode {
                19 if i % 3 == 0 => return format!(r#"{{"Durable":{}}}"#, make(20, x, i)),
                19 => {
                    if x & 1 == 0 {
                        "OneShot".into()
                    } else {
                        "Subscription".into()
                    }
                }
                20 => {
                    if x & 1 == 0 {
                        "Idempotent".into()
                    } else {
                        "Unknown".into()
                    }
                }
                _ => format!("{verdict:?}"),
            };
            match (x >> 8) % 5 {
                0 => format!(r#""{name}""#),
                1 => format!("{{\"{name}\":\r\nnull}}"),
                2 => format!(r#"{{"{name}":{x}}}"#),
                3 => format!("\"\\u{:04x}{}\"", name.as_bytes()[0], &name[1..]),
                _ => format!("\"{name}{x}\""),
            }
        }
        _ => unreachable!(),
    }
}
fn expected_json(mode: u32, s: &str) -> serde_json::Result<String> {
    let mut d = serde_json::Deserializer::from_str(s);
    macro_rules! round {
        ($t:ty) => {
            serde_json::to_string(&<$t>::deserialize(&mut d)?)?
        };
    }
    let out = match mode {
        12..=15 => {
            let a = InstanceKey::deserialize(&mut d)?;
            match mode {
                12 => a.owner_key().to_string(),
                13 => a.create_command().to_text(),
                14 => {
                    let b = InstanceKey::deserialize(&mut d)?;
                    let left = Vec::<String>::deserialize(&mut d)?;
                    let right = Vec::<String>::deserialize(&mut d)?;
                    let l = left.iter().map(String::as_str).collect::<Vec<_>>();
                    let r = right.iter().map(String::as_str).collect::<Vec<_>>();
                    u8::from(a.reload_compatible_with_slots(&b, &l, &r)).to_string()
                }
                _ => {
                    let b = InstanceKey::deserialize(&mut d)?;
                    if b.keyed_row_path.len() > 1 {
                        return Err(serde::de::Error::custom("at most one child segment"));
                    }
                    serde_json::to_string(&a.child(
                        b.parent_instance,
                        b.use_or_slot_site,
                        b.keyed_row_path.into_iter().next(),
                        b.mount_incarnation,
                    ))?
                }
            }
        }
        16 => round!(InstanceKey),
        17 => round!(CapabilityInfo),
        18 => round!(Source),
        19 => round!(Kind),
        20 => round!(Recovery),
        21 => round!(Verdict),
        _ => unreachable!(),
    };
    d.end()?;
    Ok(out)
}
fn reference(mode: u32, data: &[u8]) -> Result<String, String> {
    let s = std::str::from_utf8(data).map_err(|_| "Invalid UTF-8.")?;
    match mode {
        1 => Schedule::from_text(s).map(|s| s.to_text()),
        2 => parse_trace(s).map(|t| trace_text(&t)),
        3 => parse_requests(s).map(|r| request_text(&r)),
        4 => DurableState::from_text(s).map(|s| s.to_text()),
        5 => Command::from_text(s).map(|s| s.to_text()),
        _ => expected_json(mode, s).map_err(|_| "Invalid protocol value.".into()),
    }
}
include!("snapshot.rs");

fn sessions(mode: u32) {
    use exact_model::fixtures::Fixture;
    let mut x = SEED;
    let mut accepted = 0;
    let mut refused = 0;
    let mut live = vec![0; 8192];
    let mut work = vec![0; 8192];
    let mut dst = vec![0; 8192];
    let mut carrier = Fixture::Timer.model();
    for c in Fixture::Timer.setup() {
        carrier.step(c);
    }
    let cap = carrier.capability(1).unwrap();
    for i in 0..COUNT {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let mut data = if mode == 2 {
            cmd(x, i)
        } else if x & 1 == 0 {
            format!("deliver 1 0 value {}", x as i64)
        } else {
            format!("deliver 1 {x} failed {}", x as u16)
        }
        .into_bytes();
        if i < 256 {
            data[0] = i as u8;
        } else if i % 7 == 0 {
            data.truncate(x as usize % data.len());
        } else if i % 11 == 0 {
            data.push(0);
        }
        let mut expected = None;
        let mut reference = Fixture::Counter.model();
        if let Ok(t) = std::str::from_utf8(&data) {
            if let Ok(c) = Command::from_text(t) {
                if mode == 2 {
                    expected = Some(reference.step(c).observation);
                } else if let Command::Deliver {
                    ticket: 1,
                    completion,
                } = c
                {
                    reference.deliver(cap.clone(), completion);
                    expected = Some(reference.observe());
                }
            }
        }
        assert_eq!(
            model_session(&mut live, &mut work, &[], &mut dst, 1, 0, 0, 100, 0, 0, 0),
            Ok(0)
        );
        let r = model_session(
            &mut live, &mut work, &data, &mut dst, mode, 0, 0, 100, 0, 3, 0,
        )
        .unwrap_or_else(|e| panic!("session {mode} input {i} {data:?} trap {e:?}"));
        if let Some(o) = expected {
            let mut bytes = String::new();
            snapshot(&mut bytes, o);
            assert_eq!(r, bytes.len() as u64, "session {mode} input {i} {data:?}");
            assert_eq!(
                &dst[..r as usize],
                bytes.as_bytes(),
                "session {mode} input {i} {data:?}"
            );
            let trace = trace_text(&reference.records());
            let n =
                model_session(&mut live, &mut work, &[], &mut dst, 0, 0, 0, 0, 0, 0, 0).unwrap();
            assert_eq!(n, trace.len() as u64, "trace {mode} input {i} {data:?}");
            assert_eq!(
                &dst[..n as usize],
                trace.as_bytes(),
                "trace {mode} input {i} {data:?}"
            );
            accepted += 1;
        } else {
            assert!(
                r >> 32 > 1 && r as u32 == 0,
                "session {mode} input {i} {data:?} K {r}"
            );
            refused += 1;
        }
        assert_eq!(
            model_session(&mut live, &mut work, &[], &mut dst, 13, 0, 0, 0, 0, 0, 0),
            Ok(0)
        );
    }
    println!("generated session{mode} {accepted} {refused} seed {SEED:x}");
}

fn main() {
    sessions(2);
    sessions(3);
    let mut mem = vec![0u64; 8192];
    let mut dst = vec![0u8; 8192];
    let mut x = SEED;
    for mode in (1..=5).chain(12..=21) {
        let mut accepted = 0;
        let mut refused = 0;
        for i in 0..COUNT {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let value = match i % 257 {
                0 => 0,
                1 => 1,
                2 => u64::MAX,
                3 => u32::MAX as u64,
                4 => 1 << 32,
                5 => 1 << 63,
                _ => x,
            };
            let mut data = make(mode, value, i).into_bytes();
            let j = x as usize % data.len();
            if i < 256 {
                data[j] = i as u8;
            } else if i == 256 {
                data.clear();
            } else if mode == 16 && i % 4096 >= 4088 {
                let segment = [
                    r"\uD7FF", r"\uDC00", r"\uDFFE", r"\uDFFF", r"\uE000",
                    r"\uD800\uDFFF", r"\uD800\uE000", r"\uDBFF\uDFFF",
                ][i % 8];
                data = format!(r#"{{"parent_instance":{value},"use_or_slot_site":2,"keyed_row_path":["{segment}"],"mount_incarnation":3}}"#).into_bytes();
            } else if i == 257 && mode == 18 {
                data = format!(
                    "{{\"file\":1,\"start\":0,\"end\":2,\"x\":{}0{}}}",
                    "[".repeat(20000),
                    "]".repeat(20000)
                )
                .into_bytes();
            } else if (i == 258 || i == 259) && mode == 16 {
                data = format!("[1,2,[\"{}\"],3]", "a".repeat(if i == 259 { 2 << 20 } else { 65536 })).into_bytes();
            } else {
                match (x >> 16) % 12 {
                    0 => data.truncate(j),
                    1 => data[j] = (x >> 32) as u8,
                    2 => data.insert(j, b"\r\n\t\0 \x1f"[i % 6]),
                    3 => {
                        data.remove(j);
                    }
                    4 => data.push(b'!'),
                    _ => (),
                }
            }
            let want = reference(mode, &data);
            let code = loop {
                let r = model_run(&mut mem, &data, &mut dst, mode, 100, 0)
                    .unwrap_or_else(|e| panic!("mode {mode} input {i} {data:?} trap {e:?}"));
                if r >> 32 != 1 {
                    break r;
                }
                let next = mem.len().saturating_mul(2).min(u32::MAX as usize);
                assert!(next > mem.len(), "mode {mode} input {i} {data:?} failed retry");
                mem.resize(next, 0);
                dst.resize(next, 0);
            };
            let answer = std::str::from_utf8(&dst[..code as u32 as usize])
                .unwrap_or_else(|_| panic!("invalid output mode {mode} input {i} {data:?}"));
            let success = code >> 32 == 0;
            if success != want.is_ok()
                || &*answer != want.as_ref().unwrap_or_else(|s| s)
                || (std::str::from_utf8(&data).is_err() && code >> 32 != 47)
                || (mode >= 12
                    && !success
                    && std::str::from_utf8(&data).is_ok()
                    && code >> 32 != 48)
            {
                panic!(
                    "mode {mode} input {i} {data:?} text {:?} Rust {want:?} K {} {answer:?}",
                    String::from_utf8_lossy(&data),
                    code >> 32
                );
            }
            if success {
                accepted += 1
            } else {
                refused += 1
            }
        }
        assert!(accepted > 0 && refused > 0);
        println!("generated {mode} {accepted} {refused} seed {SEED:x}");
    }
}
