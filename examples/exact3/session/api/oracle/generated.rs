// Link the unmodified Rust package and the native K ABI into one process.
use exact_session_api::*;
use serde_json::{Value, from_slice, to_vec};
mod k {
    include!(concat!(env!("K_ABI"), "/port.rs"));
}

fn document(i: usize, n: u64) -> Vec<u8> {
    let b = (n >> 32) as u8;
    let leaf = match i % 11 {
        0 => "true".into(),
        1 => "null".into(),
        2 => r#""""#.into(),
        3 => r#""\uD83C\uDF3F\n\u0000""#.into(),
        4 => format!(r#""\u{:04x}""#, n & 65535),
        5 => format!("-{}.25e{}", n % 999, n % 350),
        6 => format!(r#""{n}/α""#),
        _ => n.to_string(),
    };
    let depth = match i % 61 {
        0 => 127,
        1 => 128,
        _ => (n >> 61) as usize,
    };
    let mut s = match i % 10 {
        0 => Vec::new(),
        1 => vec![b],
        2 => format!(r#"{{"a":0,"z":1,"\u0061":{leaf}}}"#).into_bytes(),
        3 => format!("{leaf}\ntrue").into_bytes(),
        4 => format!("[{leaf},null,true,{{\"x\":{leaf}}}]").into_bytes(),
        5 => vec![34, b, 34],
        6 => format!(" {}{}{}\t", "[".repeat(depth), leaf, "]".repeat(depth)).into_bytes(),
        _ => leaf.into_bytes(),
    };
    if !s.is_empty() {
        let j = n as usize % s.len();
        match i % 17 {
            0 => s.truncate(j),
            1 => s.insert(j, b),
            2 => s[j] = b,
            _ => {}
        }
    }
    s
}

fn positional(n: u64) -> (u32, String) {
    // All arities, including an extra trailing element. Vary defaults and required slots.
    let number = n.to_string();
    let small = match (n >> 32) % 5 {
        0 => "4294967295",
        1 => "4294967296",
        2 => "null",
        _ => "9",
    };
    let field = match (n >> 24) % 4 {
        0 => r#""a\tβ""#,
        1 => "false",
        _ => "null",
    };
    let settled = format!(r#"{{"settled":{n}}}"#);
    let list = |items: &[&str]| {
        let k = ((n >> 40) as usize) % (items.len() + 2);
        let mut v = items[..k.min(items.len())].join(",");
        if k > items.len() {
            v.push_str(",null");
        }
        format!("[{v}]")
    };
    match (n >> 8) % 8 {
        0 => (
            10,
            format!(
                r#"{{"seq":{n},"op":{{"wait":{}}}}}"#,
                list(&[&settled, &number, field])
            ),
        ),
        1 => (
            10,
            format!(
                r#"{{"seq":{n},"op":{{"start_verify":{}}}}}"#,
                list(&[small, &number, field])
            ),
        ),
        2 => (49, list(&[&number, "2", "3", "4", "5", field])),
        3 => (
            77,
            list(&[
                r#""s""#,
                &number,
                r#"{"site":1,"keys":[]}"#,
                "null",
                "null",
                "null",
                field,
            ]),
        ),
        4 => (39, list(&[r#""Queued""#, field])),
        5 => (
            75,
            list(&[
                &number,
                "null",
                "3",
                if n & 1 == 0 { "true" } else { "false" },
            ]),
        ),
        6 => (
            40,
            list(&[
                r#""h""#, r#""k""#, r#""a""#, r#""u""#, &number, r#""s""#, r#""x""#, "1", "null",
            ]),
        ),
        _ => (41, list(&[&number, r#""t""#, "[]"])),
    }
}

fn typed<T: serde::de::DeserializeOwned + serde::Serialize>(src: &str) -> Option<Vec<u8>> {
    receive::<T>(&mut src.as_bytes())
        .ok()
        .flatten()
        .map(|t| to_vec(&t).unwrap())
}

fn escaped_node(n: u64) -> String {
    let mut prefix = String::new();
    for (j, b) in (if n & 32 == 0 { b"node " } else { b"nodeX" })
        .iter()
        .enumerate()
    {
        if n & (1 << j) == 0 {
            prefix.push(*b as char)
        } else {
            prefix.push_str(&format!(r"\u{b:04x}"))
        }
    }
    format!(
        r#"{{"node":{{"subject":"{prefix}{n}","node":{n},"mount":{{"site":1,"keys":[]}},"declared":null,"mounted":null,"handler":null}}}}"#
    )
}

fn large_maps() -> usize {
    let mut largest = 0;
    for size in [5000, 10000, 20000] {
        let mut src = String::from(r#"{"text":"","findings":[],"result":{"#);
        for j in 0..size {
            src.push_str(&format!(r#""k{j:05}":{j},"#));
        }
        src.push_str(r#""\u006b00001":true}}"#);
        let mut tape = vec![0; src.len()];
        let mut dst = vec![0; src.len() + 32];
        let now = std::time::Instant::now();
        let rust = typed::<OpenVerdict>(&src).unwrap();
        let rust_time = now.elapsed();
        let now = std::time::Instant::now();
        let n = k::sa_encode(41, src.as_bytes(), &mut tape, &mut [], &mut [], &mut dst).unwrap();
        let k_time = now.elapsed();
        assert_eq!(n, rust.len() as i64, "map {size}");
        assert_eq!(&dst[..n as usize], rust, "map {size}");
        println!("map {size} keys Rust {rust_time:?} K {k_time:?}");
        largest = size;
    }
    largest
}

// The reader hands the typed visitor the original numeric lexemes.
// Compare all other bytes exactly and require each number to be present
// verbatim in the input before comparing the visitor's serialized result.
fn check_value(input: &[u8], actual: &[u8], expected: &[u8], case: usize) {
    if actual == expected {
        return;
    }
    let mut normalized = Vec::new();
    let mut i = 0;
    while i < actual.len() {
        let start = i;
        match actual[i] {
            b'"' => {
                i += 1;
                while actual[i] != b'"' {
                    if actual[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
                i += 1;
            }
            b'-' | b'0'..=b'9' => {
                while i < actual.len() && b"-+0123456789.eE".contains(&actual[i]) {
                    i += 1;
                }
                let raw = &actual[start..i];
                assert!(
                    input.windows(raw.len()).any(|w| w == raw),
                    "case {case} {input:?} {raw:?}"
                );
                let value: Value = from_slice(raw).unwrap();
                normalized.extend(to_vec(&value).unwrap());
                continue;
            }
            _ => i += 1,
        }
        normalized.extend_from_slice(&actual[start..i]);
    }
    assert_eq!(normalized, expected, "case {case} {input:?} {actual:?}");
}

// Feed K the same map events Serde sees, including ignored and duplicate
// keys. The unmodified derives decide acceptance and the output order.
fn visitor(seed: u64) {
    let (tag, names, values): (u32, &[&str], &[&str]) = if seed & 1 == 0 {
        (41, &["result", "text", "findings"], &["1", r#""a""#, "[]"])
    } else {
        (
            40,
            &[
                "handle",
                "kind",
                "host",
                "url",
                "started_at_ms",
                "state",
                "stage",
                "stage_elapsed_ms",
                "verdict",
            ],
            &[
                r#""h""#, r#""t""#, r#""a""#, r#""/""#, "7", r#""s""#, r#""x""#, "9", "null",
            ],
        )
    };
    let mut order: Vec<_> = (0..names.len()).collect();
    order.rotate_left((seed >> 3) as usize % names.len());
    if seed & 2 != 0 {
        order.reverse();
    }
    let at = (seed >> 17) as usize % names.len();
    match (seed >> 32) % 4 {
        0 => {
            order.remove(at);
        }
        1 => {
            order.push(at);
        }
        2 => {
            order.insert(at, names.len());
        }
        _ => {}
    }
    let mut f = k::SaFields { seen: 0 };
    let mut pairs = Vec::new();
    let mut duplicate = false;
    for slot in order {
        let name = names.get(slot).copied().unwrap_or("unused");
        let value = values.get(slot).copied().unwrap_or("0");
        pairs.push(format!(r#""{name}":{value}"#));
        let got = k::sa_visit(tag, 1, name.as_bytes(), 0, &mut f).unwrap();
        if got > 100 {
            duplicate = true;
        } else {
            assert_eq!(got as usize, if slot == names.len() { 0 } else { slot + 1 });
        }
    }
    let raw = format!("{{{}}}", pairs.join(","));
    let stock = if tag == 40 {
        serde_json::from_str::<WorkHandle>(&raw).map(|v| serde_json::to_string(&v).unwrap())
    } else {
        serde_json::from_str::<OpenVerdict>(&raw).map(|v| serde_json::to_string(&v).unwrap())
    };
    let accepted = !duplicate && k::sa_visit(tag, 3, &[], 0, &mut f).unwrap() == 0;
    assert_eq!(accepted, stock.is_ok(), "{raw}");
    if let Ok(expected) = stock {
        f.seen = 0;
        pairs.clear();
        let size = k::sa_visit(tag, 4, &[], 0, &mut f).unwrap() as usize;
        assert_eq!(size, names.len());
        for _ in 0..size {
            let at = k::sa_visit(tag, 0, &[], 0, &mut f).unwrap() as usize - 1;
            pairs.push(format!(r#""{}":{}"#, names[at], values[at]));
        }
        assert_eq!(k::sa_visit(tag, 0, &[], 0, &mut f).unwrap(), 0);
        assert_eq!(expected, format!("{{{}}}", pairs.join(",")));
    }
}

fn ordinary_fields(seed: u64) {
    let second = seed.rotate_left(31);
    let mut fields = k::SaFields { seen: 0 };
    let rev = Revisions {
        engine: seed,
        presented: second,
    };
    let mut parts = Vec::new();
    for _ in 0..2 {
        parts.push(match k::sa_struct(58, 0, &[], 0, &mut fields).unwrap() {
            1 => format!(r#""engine":{seed}"#),
            2 => format!(r#""presented":{second}"#),
            other => panic!("unexpected field {other}"),
        });
    }
    assert_eq!(k::sa_struct(58, 0, &[], 0, &mut fields).unwrap(), 0);
    assert_eq!(
        format!("{{{}}}", parts.join(",")),
        serde_json::to_string(&rev).unwrap()
    );
    fields.seen = 0;
    let key = ["target", "message", "ignored", "targetX"][(seed as usize >> 4) & 3];
    let mut raw = format!(r#"{{"message":"{seed}""#);
    raw.push_str(&format!(r#","{key}":false}}"#));
    assert_eq!(k::sa_struct(50, 1, b"message", 0, &mut fields).unwrap(), 2);
    let slot = k::sa_struct(50, 1, key.as_bytes(), 0, &mut fields).unwrap();
    let valid = slot <= 2 && k::sa_struct(50, 3, &[], 0, &mut fields).unwrap() == 0;
    assert_eq!(
        valid,
        serde_json::from_str::<EditRefused>(&raw).is_ok(),
        "{raw}"
    );
}

fn main() {
    let large_keys = large_maps();
    let (mut typed_ok, mut escaped) = (0, 0);
    let mut seed = 0x5eed123456789abcu64;
    let mut preserved = 0;
    let (mut count, mut accepted, mut parsed) = (0, 0, 0);
    let mut tape = [0; 4096];
    let mut dst = [0; 4096];
    let mut row = [0; 4096];
    let mut nodes = [0; 1024];
    let mut text = [0; 1024];
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let b = (seed >> 32) as u8;
        let id = match i % 9 {
            0 => format!("+{seed}.+{seed:020X}"),
            1 => format!("0{seed}.{:x}", seed as u128 + u64::MAX as u128),
            2 => format!("{seed}0.{seed:x}"),
            3 => format!("{seed}.{}", char::from(b)),
            4 => format!(".{seed}.0"),
            5 => format!("{}.{seed:x}", char::from(b)),
            _ => checkpoint(seed, seed.rotate_left(13)),
        };
        let mut pair = [0; 2];
        let ok = k::sa_parse(id.as_bytes(), &mut pair).unwrap();
        assert_eq!(
            ok.then_some((pair[0], pair[1])),
            parse_checkpoint(&id),
            "case {i} {id:?}"
        );
        parsed += usize::from(ok);
        let s = document(i, seed);
        let mut rest = &s[..];
        let answer = receive::<Value>(&mut rest);
        let line = &s[..s.len() - rest.len()];
        assert_eq!(
            k::sa_next(0, &s).unwrap(),
            line.len() as i64,
            "case {i} {s:?}"
        );
        let fill = k::sa_fill(0, 0, &s, &mut dst).unwrap();
        assert_eq!(fill & 0xffffffff, line.len() as u64, "case {i} {s:?}");
        assert_eq!(&dst[..line.len()], line, "case {i} {s:?}");
        let status = match &answer {
            Ok(Some(_)) => 1,
            Ok(None) => 0,
            Err(_) => -2,
        };
        assert_eq!(k::sa_receive(line).unwrap(), status, "case {i} {s:?}");
        let len = k::sa_encode(6, line, &mut tape, &mut nodes, &mut text, &mut dst).unwrap();
        if let Ok(Some(value)) = answer {
            accepted += 1;
            let bytes = to_vec(&value).unwrap();
            assert!(len >= 0, "case {i} {s:?} {len}");
            check_value(line, &dst[..len as usize], &bytes, i);
        } else {
            assert_eq!(len, -2, "case {i} {s:?}");
        }

        let name = match i % 5 {
            0 => String::new(),
            1 => format!("a\n{seed}\t\"\\🍀"),
            _ => format!("{}-{seed}", char::from(b)),
        };
        let input = match i % 7 {
            0 => Input::Open { url: name.clone() },
            1 => Input::Press {
                target: name.clone(),
            },
            2 => Input::Edit {
                token: name.clone(),
            },
            3 => Input::Back,
            4 => Input::Deliver {
                ticket: seed,
                reply: name.clone(),
            },
            5 => Input::Type {
                target: name.clone(),
                text: id.clone(),
            },
            _ => Input::Other { kind: name.clone() },
        };
        let turn = Recorded {
            turn: seed,
            checkpoint: id,
            input,
            arrival: None,
            handler: Handler::Router,
            writes: vec![],
            issued: vec![],
            cancelled: vec![],
            completed: None,
            commit: Commit::Accepted,
            url: name.clone(),
            revisions: Revisions::default(),
            mounted: vec![],
            unmounted: vec![],
        };
        let src = to_vec(&turn).unwrap();
        let n = k::sa_cite(&src, &mut dst).unwrap();
        assert!(n >= 0, "case {i} {turn:?}");
        assert_eq!(
            &dst[..n as usize],
            to_vec(&Cited::of(&turn)).unwrap(),
            "case {i} {turn:?}"
        );
        let n = k::sa_render(4, &src, &mut row, &mut dst).unwrap();
        assert!(n >= 0, "case {i} {turn:?}");
        assert_eq!(
            &dst[..n as usize],
            turn.to_string().as_bytes(),
            "case {i} {turn:?}"
        );
        let rendered = k::sa_format(54, &src, &mut tape, &mut nodes, &mut text, &mut dst).unwrap();
        assert_eq!(rendered, n, "format case {i} {turn:?}");
        assert_eq!(
            &dst[..rendered as usize],
            turn.to_string().as_bytes(),
            "format {i}"
        );
        let mut wire = Vec::new();
        send(&mut wire, &turn).unwrap();
        let n = k::sa_send(&src, &mut dst).unwrap();
        assert!(n >= 0, "case {i} {turn:?}");
        assert_eq!(&dst[..n as usize], wire, "case {i} {turn:?}");
        let mut v = format!(
            r#"{{"text":{},"result":[{seed},{{"b":null,"a":true}}],"findings":[]}}"#,
            serde_json::to_string(&name).unwrap()
        )
        .into_bytes();
        match i % 13 {
            0 => v.insert(seed as usize % v.len(), b),
            1 => v.truncate(seed as usize % v.len()),
            2 => v[8] = b,
            _ => {}
        }
        let expected = from_slice::<OpenVerdict>(&v).map(|x| to_vec(&x).unwrap());
        let n = k::sa_encode(41, &v, &mut tape, &mut nodes, &mut text, &mut dst).unwrap();
        match expected {
            Ok(bytes) => {
                assert!(n >= 0, "case {i} {v:?}");
                check_value(&v, &dst[..n as usize], &bytes, i);
            }
            Err(_) => assert_eq!(n, -2, "case {i} {v:?}"),
        }
        // The entire expected record is known without parsing the
        // number. Match its full spelling, including exponent and sign.
        let token = format!("-{}.{:010}E{:+}", seed, i, (seed % 601) as i32 - 320);
        let source = format!(r#"{{"result":[{{"x":{token}}}],"text":"n","findings":[]}}"#);
        let raw = source.as_bytes();
        let kind = if i % 2 == 0 { 41 } else { 41 | (1 << 31) };
        let n = k::sa_encode(kind, raw, &mut tape, &mut nodes, &mut text, &mut dst).unwrap();
        assert_eq!(n, raw.len() as i64, "case {i} {source}");
        assert_eq!(&dst[..n as usize], raw, "case {i} {source}");
        preserved += 1;
        ordinary_fields(seed);
        visitor(seed);
        // Vary both positional diagnostic depth and the spelling of
        // a defaulted usize. Compare with the pinned typed reader.
        let diagnostic =
            format!(r#"["E{seed}","finding","error","m",null,null,null,null,[],null,[],"d",[]]"#);
        let finding = if i & 1 == 0 {
            diagnostic
        } else {
            format!(r#"["outer","finding","error","m",null,null,null,null,[],null,[],"d",[{diagnostic}]]"#)
        };
        let end = if i & 2 == 0 { "\n" } else { "" };
        let verdict = format!(r#"{{"result":1,"text":"t","findings":[{finding}]}}{end}"#);
        let expected = typed::<OpenVerdict>(&verdict).unwrap();
        let used = k::sa_encode(
            41,
            verdict.as_bytes(),
            &mut tape,
            &mut nodes,
            &mut text,
            &mut dst,
        )
        .unwrap();
        assert_eq!(used, expected.len() as i64, "case {i} {verdict}");
        assert_eq!(&dst[..used as usize], expected, "case {i} {verdict}");
        let token = [
            "0",
            "0.5",
            "0e0",
            "0.0",
            "0E+1",
            "1",
            "18446744073709551615",
            "18446744073709551616",
        ][(i >> 2) % 8];
        let ended = format!(
            r#"{{"unsaved":{seed},"refused":2,"unconfirmed":3,"within_ms":4,"unstored_replies":{token}}}{end}"#
        );
        let used = k::sa_encode(
            49,
            ended.as_bytes(),
            &mut tape,
            &mut nodes,
            &mut text,
            &mut dst,
        )
        .unwrap();
        match typed::<Ended>(&ended) {
            None => assert_eq!(used, -2, "case {i} {ended}"),
            Some(bytes) => {
                assert_eq!(used, bytes.len() as i64, "case {i} {ended}");
                assert_eq!(&dst[..used as usize], bytes, "case {i} {ended}");
            }
        }
        let (kind, src) = positional(seed);
        let name = match kind {
            10 => std::any::type_name::<Request>(),
            49 => std::any::type_name::<Ended>(),
            77 => std::any::type_name::<Noded>(),
            39 => std::any::type_name::<DeliveryReport>(),
            75 => std::any::type_name::<ProvenanceExpired>(),
            40 => std::any::type_name::<WorkHandle>(),
            41 => std::any::type_name::<OpenVerdict>(),
            _ => unreachable!(),
        };
        let mut plan = k::SaPlan {
            kind: 0,
            capacity: 0,
            scratch: 0,
        };
        assert!(k::sa_plan(name.as_bytes(), i % 2 == 0, src.len() as u32, 0, &mut plan).unwrap());
        assert_eq!(plan.kind, kind | if i % 2 == 0 { 1 << 31 } else { 0 });
        assert_eq!(plan.capacity as usize, src.len() + 32);
        let expected = match kind {
            10 => typed::<Request>(&src),
            49 => typed::<Ended>(&src),
            77 => typed::<Noded>(&src),
            39 => typed::<DeliveryReport>(&src),
            75 => typed::<ProvenanceExpired>(&src),
            40 => typed::<WorkHandle>(&src),
            41 => typed::<OpenVerdict>(&src),
            _ => unreachable!(),
        };
        let n = k::sa_encode(
            kind,
            src.as_bytes(),
            &mut tape,
            &mut nodes,
            &mut text,
            &mut dst,
        )
        .unwrap();
        if let Some(bytes) = expected {
            assert_eq!(n, bytes.len() as i64, "case {i} kind {kind} {src}");
            assert_eq!(&dst[..n as usize], bytes, "case {i} kind {kind} {src}");
            typed_ok += 1;
        } else {
            assert_eq!(n, -2, "case {i} kind {kind} {src}");
        }
        let src = escaped_node(seed);
        let bytes = from_slice::<Why>(src.as_bytes()).unwrap().to_string();
        let n = k::sa_render(6, src.as_bytes(), &mut row, &mut dst).unwrap();
        assert_eq!(n, bytes.len() as i64, "case {i} {src}");
        assert_eq!(&dst[..n as usize], bytes.as_bytes(), "case {i} {src}");
        escaped += 1;
        count += 1;
    }
    println!(
        "cases={count} diagnostics={count} ended={count} visits={count} accepted={accepted} parsed={parsed} typed_ok={typed_ok} typed_invalid={} escaped={escaped} large_keys={large_keys} preserved={preserved}",
        count - typed_ok
    );
}
