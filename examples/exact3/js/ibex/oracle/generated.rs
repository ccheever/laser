// Added only to the stock oracle. The projection module contains the same
// K adapters used for integration, renamed by module scope, never by body.
use super::*;
use crate::k;
use exact_plan::builder::PlanBuilder;
use std::num::NonZeroU32;
const N: usize = 1_000_000;
struct Rng(u64);
impl Rng {
    fn word(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn n(&mut self, n: usize) -> usize {
        self.word() as usize % n
    }
}
fn diagnostic(v: Result<(), RuntimeFault>) -> Option<String> {
    match v {
        Ok(()) => None,
        Err(RuntimeFault::BadArguments { detail }) => Some(detail),
        e => panic!("{e:?}"),
    }
}
fn number(b: &mut Vec<u8>, x: u64) {
    b.push(0);
    b.extend(x.to_le_bytes());
}
fn count(b: &mut Vec<u8>, tag: u8, n: u32) {
    b.push(tag);
    b.extend(n.to_le_bytes());
}

#[test]
fn generated_frames() {
    let mut rng = Rng(0x1208_0000_0000_0001);
    let mut p = PlanBuilder::new(0, 0);
    let num = p.primitive(TypeKind::Number);
    let st = p.primitive(TypeKind::String);
    let opt = p.option(st);
    let unit = p.primitive(TypeKind::Unit);
    let yes = p.primitive(TypeKind::Bool);
    let li = p.list_with_maximum(num, NonZeroU32::new(3));
    let code = p.string_enum(&["open".into(), "closed".into()]);
    let rec = p.record("Item", &[("id", num), ("status", code), ("note", opt)]);
    let types = [num, yes, st, unit, opt, opt, li, rec];
    let plan = p.finish().unwrap();
    let mut bytes = Vec::new();
    let mut params = Vec::new();
    let mut accepted = [0; 2];
    let mut rejected = [0; 2];
    for i in 0..N {
        bytes.clear();
        params.clear();
        let len = rng.n(5);
        count(&mut bytes, 6, u32::try_from(len).unwrap());
        for _ in 0..len {
            let tag = rng.n(8);
            params.push(types[tag]);
            match tag {
                0 => number(&mut bytes, rng.word()),
                1 => bytes.extend([1, rng.word() as u8]),
                2 | 5 => {
                    if tag == 5 {
                        bytes.push(5);
                    }
                    let n = rng.n(32);
                    count(&mut bytes, 2, u32::try_from(n).unwrap());
                    for _ in 0..n {
                        bytes.push((rng.word() & 127) as u8);
                    }
                }
                3 | 4 => bytes.push(tag as u8),
                6 => {
                    let count_items = rng.n(5);
                    count(&mut bytes, 6, u32::try_from(count_items).unwrap());
                    for _ in 0..count_items {
                        number(&mut bytes, rng.word());
                    }
                }
                _ => {
                    count(&mut bytes, 7, 3);
                    number(&mut bytes, rng.word());
                    let s = if rng.n(3) == 0 { b"shut" } else { b"open" };
                    count(&mut bytes, 2, 4);
                    bytes.extend(s);
                    bytes.push(4);
                }
            }
        }
        let at = rng.n(bytes.len());
        match (i / 256) % 12 {
            0 => {
                bytes[at] = i as u8;
            }
            1 => bytes.truncate(at),
            2 => bytes.push(i as u8),
            3 => {
                bytes[1..5].copy_from_slice(
                    &[0, 1, 67108863, 67108864, 67108865, u32::MAX][rng.n(6)].to_le_bytes(),
                );
            }
            4 | 5 => {
                bytes.clear();
                count(&mut bytes, 6, 1);
                params.clear();
                params.push(st);
                if i % 2 == 0 {
                    for _ in 0..(62 + rng.n(5)) {
                        bytes.push(5);
                    }
                }
                count(&mut bytes, 2, 2);
                bytes.extend([i as u8, rng.word() as u8]);
            }
            6 => {
                bytes.clear();
                count(&mut bytes, 6, 1);
                bytes.push(i as u8);
                params.clear();
                params.push(num);
            }
            _ => {}
        }
        for (j, (expected, actual)) in [
            (
                validate_plan_list_bytes(&bytes),
                projection::validate_plan_list_bytes(&bytes),
            ),
            (
                validate_plan_args_bytes(&bytes, &plan, &params),
                projection::validate_plan_args_bytes(&bytes, &plan, &params),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let expected = diagnostic(expected);
            assert_eq!(
                expected,
                diagnostic(actual),
                "i={i} parser={j} params={params:?} input={bytes:?}"
            );
            if expected.is_none() {
                accepted[j] += 1;
            } else {
                rejected[j] += 1;
            }
        }
    }
    for (j, name) in ["list", "typed"].into_iter().enumerate() {
        report(name, accepted[j], rejected[j]);
    }
}
fn report(name: &str, ok: usize, err: usize) {
    assert_eq!(ok + err, N);
    assert!(ok > 0 && err > 0);
    println!("IBX_GENERATED {name} {ok} {err}");
}

// Preserve the original random stream. Exercise the full low byte at
// each position within an eight-unit block as well as homogeneous blocks.
fn compare_blocks() {
    let mut counts = [0usize; 2];
    for unit in [0xe9u16].into_iter().chain(0x7f..=0x100) {
        for lane in (0..=8).rev() {
            let raw: Vec<_> = (0..40)
                .flat_map(|i| if lane == 8 || i % 8 == lane { unit } else { 0x7f }.to_le_bytes())
                .collect();
            let mut reference = ReplyWriter::new(256);
            reference.write_utf16(&raw).unwrap();
            let size = reference.out.len();
            for limit in [256, size, size - 1] {
                let mut stock = ReplyWriter::new(limit);
                stock.out = Vec::new();
                let result = stock.write_utf16(&raw);
                let mut dst = [0x55; 256];
                let end = k::ibx_string(&raw, true, &mut dst, 0, limit as u64).unwrap() as usize;
                let reserve = k::ibx_reservation(&raw, true, limit as u64).unwrap() as usize;
                let expected = match result {
                    Ok(()) => {
                        counts[0] += 1;
                        assert_eq!(stock.out, reference.out);
                        stock.out.capacity()
                    }
                    Err(ReplyDecodeErr::Fault(RuntimeFault::MemoryLimitExceeded { limit_bytes })) => {
                        counts[1] += 1;
                        assert_eq!(limit_bytes, limit);
                        assert!(stock.out.is_empty());
                        0
                    }
                    other => panic!("unexpected block result {other:?}"),
                };
                assert_eq!((end, reserve), (stock.out.len(), expected),
                           "UTF16 block {unit:#06x} lane={lane} limit={limit} raw={raw:?}");
                assert_eq!(&dst[..end], &stock.out, "UTF16 block {unit:#06x} lane={lane}");
                assert!(dst[end..].iter().all(|&b| b == 0x55));
            }
        }
    }
    println!("IBX_BLOCKS {} {}", counts[0], counts[1]);
}

#[test]
fn generated_strings() {
    compare_blocks();
    let mut rng = Rng(0x1209_0000_0000_0001);
    for wide in [false, true] {
        let mut raw = [0u8; 97];
        let mut dst = [0u8; 210];
        let mut successes = 0;
        let mut refused = 0;
        for i in 0..N {
            let len = rng.n(raw.len() + 1);
            for c in raw[..len].chunks_mut(8) {
                c.copy_from_slice(&rng.word().to_le_bytes()[..c.len()]);
            }
            if i % 4 == 0 {
                for (j, b) in raw[..len].iter_mut().enumerate() {
                    if wide && j % 2 == 1 {
                        *b = 0;
                    } else {
                        *b &= 127;
                    }
                }
            }
            if len >= 4 && i % 4 == 1 {
                let j = (rng.n((len - 2) / 2)) * 2;
                raw[j..j + 2].copy_from_slice(&(0xd7ff + ((i / 4) % 2050) as u16).to_le_bytes());
                raw[j + 2..j + 4].copy_from_slice(&0xdc00u16.to_le_bytes());
            }
            let b = &raw[..len];
            let mut w = ReplyWriter::new(usize::MAX);
            w.out.push(3);
            if wide {
                w.write_utf16(b)
            } else {
                w.write_latin1(b)
            }
            .unwrap();
            let size = w.out.len();
            assert_eq!(
                k::ibx_measure(b, wide).unwrap() as usize,
                size - 1,
                "measure {i} {wide} {b:?}"
            );
            let limit = [size - 1, size, size + 1, 0, 210, rng.n(size + 1)][rng.n(6)];
            let mut stock = ReplyWriter::new(limit);
            stock.out = Vec::with_capacity(1);
            stock.out.push(3);
            let res = if wide {
                stock.write_utf16(b)
            } else {
                stock.write_latin1(b)
            };
            let predicted =
                k::ibx_reservation(b, wide, limit.saturating_sub(1) as u64).unwrap() as usize;
            dst.fill(91);
            dst[0] = 3;
            let end = k::ibx_string(b, wide, &mut dst, 1, limit as u64).unwrap() as usize;
            match res {
                Ok(()) => {
                    assert_eq!(end, size, "end {i} {wide} {limit} {b:?}");
                    assert_eq!(&dst[..end], stock.out, "payload {i} {wide} {limit} {b:?}");
                    assert_eq!(
                        predicted,
                        stock.out.capacity() - 1,
                        "reserve {i} {wide} {limit} {b:?}"
                    );
                    successes += 1;
                }
                Err(ReplyDecodeErr::Fault(RuntimeFault::MemoryLimitExceeded { limit_bytes })) => {
                    assert_eq!(
                        (end, predicted, limit_bytes),
                        (0, 0, limit),
                        "refusal {i} {wide} {limit} {b:?}"
                    );
                    assert_eq!(dst[0], 3);
                    refused += 1;
                }
                other => panic!("{i} {wide} {limit} {b:?} {other:?}"),
            }
            assert!(
                dst[end.max(1)..].iter().all(|&b| b == 91),
                "suffix {i} {wide} {limit} {b:?}"
            );
        }
        report(if wide { "utf16" } else { "latin1" }, successes, refused);
    }
}

#[test]
fn generated_urls() {
    let mut rng = Rng(0x1209_0000_0000_0002);
    let mut accepted = 0;
    let mut refused = 0;
    let mut domain = [0; 4096];
    let mut key = [0; 4110];
    let allowed = [
        "https://[::1]",
        "http://127.0.0.1",
        "wss://api.example.test",
    ];
    let actor = crate::IbexActorRuntime::new(
        crate::EngineConfig::default(),
        7,
        exact_js_api::ExecutionMode::StatefulActor,
        allowed.map(String::from),
    )
    .unwrap();
    let mut records = [0u8; 256];
    let mut used = 0;
    for input in allowed {
        let n = k::ibx_origin(input.as_bytes(), &mut domain, &mut key).unwrap() as usize;
        used = k::ibx_insert_origin(&mut records, used, &key[..n]).unwrap();
        assert!(used != 0);
    }
    let mut hits = 0;
    let schemes = [
        "http", "https", "WS", "wss", "ftp", "ht+tps", "file", "hTtP",
    ];
    let labels = [
        "api",
        "exAmple",
        "é",
        "e\u{301}",
        "β",
        "日本",
        "%61",
        "bad%zz",
        "xn--example-tge",
        "0",
        "-",
        "a b",
        "\0",
        "\t",
        "\n",
        "",
        "127",
        "a_b",
        "💡",
    ];
    let ports = [
        "", ":", ":0", ":80", ":443", ":65535", ":65536", ":-1", ":a",
    ];
    for i in 0..N {
        let scheme = schemes[rng.n(schemes.len())];
        let a = labels[rng.n(labels.len())];
        let b = labels[rng.n(labels.len())];
        let port = ports[rng.n(ports.len())];
        let mut url = format!("{scheme}://{a}.{b}.test{port}/{}?x={i}#end", rng.word());
        if i % 16 == 0 {
            url = format!("{scheme}://[::1]{port}");
        }
        if i % 16 == 1 {
            url = format!("{scheme}://127.0.0.{}{port}", rng.n(258));
        }
        if i % 16 == 2 {
            url = format!("{scheme}://user:p@{a}.example{port}/x");
        }
        if i % 16 == 3 {
            url = format!("{scheme}:\\\\{a}.org{port}");
        }
        let expected = exact_grants::origin_of(&url)
            .ok()
            .filter(|o| matches!(o.scheme.as_str(), "http" | "https" | "ws" | "wss"))
            .map(|o| format!("{}://{}:{}", o.scheme, o.host, o.port))
            .unwrap_or_default();
        let n = k::ibx_origin(url.as_bytes(), &mut domain, &mut key)
            .unwrap_or_else(|e| panic!("i={i} {url:?} {e:?}")) as usize;
        assert_eq!(
            expected.as_bytes(),
            &key[..n],
            "origin {i}: {url:?} {:?}",
            String::from_utf8_lossy(&key[..n])
        );
        let expected_gate = match actor.check_origin_grant(&url) {
            Ok(()) => {
                hits += 1;
                0
            }
            Err(RuntimeFault::BadArguments { detail }) => {
                assert_eq!(detail, format!("invalid URL origin: {url}"));
                3
            }
            Err(RuntimeFault::ForbiddenGlobal { name }) => {
                assert_eq!(name, format!("fetch({expected})"));
                1
            }
            other => panic!("origin {i} {url:?} {other:?}"),
        };
        assert_eq!(
            expected_gate,
            k::ibx_grant(0, &records[..used as usize], &key[..n]).unwrap(),
            "grant {i} {url:?}"
        );
        if n == 0 {
            refused += 1;
        } else {
            accepted += 1;
        }
    }
    report("origin", accepted, refused);
    assert!(hits > 0 && hits < N);
    println!("IBX_ORIGIN_GRANTS {hits} {}", N - hits);
}

#[test]
fn generated_messages() {
    let mut buf = [0; 128];
    let mut n = 0;
    for x in 0..=0x10ffff {
        if let Some(ch) = char::from_u32(x) {
            let text = format!("a{ch}\r\n\u{2028}");
            for reply in [true, false] {
                let expected = if reply {
                    let RuntimeFault::RuntimeError { detail } = crate::reply_fault(text.clone())
                    else {
                        unreachable!()
                    };
                    detail
                } else {
                    crate::one_line(&text)
                };
                let size = k::ibx_message(text.as_bytes(), reply, &mut buf).unwrap() as usize;
                assert_eq!(
                    expected.as_bytes(),
                    &buf[..size],
                    "message U+{x:04X} reply={reply}"
                );
            }
            n += 1;
        }
    }
    println!("IBX_GENERATED message {n} 0");
    println!("IBX_GENERATED reply_fault {n} 0");
}

#[test]
fn generated_sections() {
    let mut rng = Rng(0x1209_0000_0000_0003);
    let mut cases = [with_capabilities(), with_every_optional_section()];
    let mut n = 0;
    let mut refused = 0;
    let mut skipped = 0;
    while n + refused < N {
        let data = &mut cases[rng.n(2)];
        let len = data.len();
        let j = if n % 2 == 0 {
            len - 1 - rng.n(16)
        } else {
            rng.n(len)
        };
        let old = data[j];
        data[j] = rng.word() as u8;
        if let Ok(view) = ibex_bc::verify_module_header(data) {
            let expected = crate::ibc_end(&view);
            let actual = k::ibx_ibc_end(data).unwrap();
            assert_eq!(
                expected.unwrap_or_default() as u64,
                actual,
                "section {n} {data:?}"
            );
            if expected.is_some() {
                n += 1;
            } else {
                refused += 1;
            }
        } else {
            skipped += 1;
        }
        data[j] = old;
        assert!(skipped < N * 10);
    }
    println!("IBX_GENERATED section_end {n} {refused}");
    println!("IBX_HEADER_REFUSALS {skipped}");
}

// Inputs that share lengths or prefixes still have to match the complete name.
#[test]
fn generated_names() {
    let mut rng = Rng(0xd122_6800_06f0_3a21);
    let headers = ["authorization", "proxy-authorization", "cookie", "x", "cookie2", ""];
    let sources = ["exactAccount", "exactSignIn", "exactSignOut", "exactPage", "exactTime",
                   "exactMIDI", "startActivity", "endActivity", "exact", "exac", "user"];
    let mut counts = [0usize; 3];
    for i in 0..N {
        let mut raw = headers[rng.n(headers.len())].as_bytes().to_vec();
        for ch in &mut raw {
            if rng.word() & 1 == 1 { ch.make_ascii_uppercase(); }
        }
        if !raw.is_empty() && i % 3 == 0 {
            let j = rng.n(raw.len());
            raw[j] = (rng.word() & 127) as u8;
        }
        let mut name = String::from_utf8(raw).unwrap();
        if i % 7 == 0 { name.push(char::from_u32(0x80 + rng.n(0x700) as u32).unwrap()); }
        let stripped = crate::capsec_carriers::ibx_stripped(&name);
        assert_eq!(k::ibx_sensitive(name.as_bytes()).unwrap(), stripped, "header {i} {name:?}");
        counts[0] += usize::from(stripped);

        let mut source = sources[rng.n(sources.len())].to_owned();
        match i % 4 {
            0 => source.push_str(&rng.word().to_string()),
            1 => source.make_ascii_uppercase(),
            2 => source.truncate(1 + rng.n(source.len())),
            _ => {}
        }
        let allowed = !exact_plan::host_owned_source(&source);
        assert_eq!(k::ibx_app_source(source.as_bytes(), false, false).unwrap(), allowed,
                   "app source {i} {source:?}");
        counts[1] += usize::from(allowed);
        let mut b = PlanBuilder::new(0, 0);
        let unit = b.primitive(TypeKind::Unit);
        b.source(&source, &[], unit);
        let plan = b.finish().unwrap();
        let signature = crate::signatures_from_plan(&plan).unwrap().contains_key(&source);
        assert_eq!(k::ibx_signature(source.as_bytes()).unwrap(), signature,
                   "runtime signature {i} {source:?}");
        counts[2] += usize::from(signature);
    }
    for (i, name) in ["sensitive", "app_source", "signature"].iter().enumerate() {
        report(name, counts[i], N - counts[i]);
    }
}
