include!("abi/origin.rs");
include!("sources.in");
use crate::ffi as k;
include!("text.rs");
mod windows {
    use crate::ffi as k;
    include!("windows.rs");
}
use windows::{origin_prefix, origin_pair};
include!("reason.rs");
fn main() {
    let mut seed = 0xc018_9151u32;
    let mut invalid = 0;
    let mut n = 0;
    let corpus: &[&[u8]] = &[
        b"",
        b"/",
        b"/detail",
        b"TrUe",
        b"Password",
        b"MARKDOWN",
        b"log",
        b"blog",
        b"menu log",
        b"log\nstatus",
        b"\x0blog",
        b"\xff",
        b"\x00",
        b"\xed\xa0\x80",
        "🍂".as_bytes(),
    ];
    let mut input = Vec::new();
    for i in 0..1_000_000 {
        input.clear();
        for _ in 0..=i % 4 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            input.extend_from_slice(corpus[seed as usize % corpus.len()]);
        }
        if seed & 8 == 0 {
            input.push((seed >> 17) as u8);
        }
        if i % 127 == 0 {
            input.extend(0u8..=255);
        }
        let (url, word) = match std::str::from_utf8(&input) {
            Err(_) => {
                invalid += 1;
                (0, 255)
            }
            Ok(s) => {
                let url = match s {
                    "" => 1,
                    "/" => 2,
                    _ => 3,
                };
                let word = if s.eq_ignore_ascii_case("password") {
                    1
                } else if s.eq_ignore_ascii_case("true") {
                    2
                } else if s.eq_ignore_ascii_case("markdown") {
                    3
                } else if s.split_ascii_whitespace().any(|w| w == "log") {
                    4
                } else {
                    0
                };
                (url, word)
            }
        };
        assert_eq!(
            (
                ce_origin_url(&input).unwrap(),
                ce_origin_keyword(&input).unwrap()
            ),
            (url, word),
            "{input:?}"
        );
        if let Ok(value) = core::str::from_utf8(&input) {
            assert_eq!(origin_keyword(value, 24), word, "{i} {value:?}");
            assert_eq!(ce_origin_url(origin_prefix(value, 8).as_bytes()).unwrap(), url);
            let longer = format!("{value}🍂");
            for other in [value, &longer] {
                let (x, y) = origin_pair(value, other, 8);
                assert_eq!(ce_act_by_name(true, true, x, y).unwrap() == 2, value == other);
            }
        }
        let name = match i % 23 {
            0..=11 => RUNNER_OWNED_SOURCES[i % 23].as_bytes(),
            12 => b"exactAccount",
            13 => b"exactSignIn",
            14 => b"exactSignOut",
            _ => input.as_slice(),
        };
        let fetch = seed & 32 != 0;
        let module = seed & 64 != 0;
        let valid = std::str::from_utf8(name);
        let app = !fetch && !module && valid.is_ok_and(|s| !host_owned_source(s));
        let candidate = if seed & 128 == 0 { name } else { &input };
        let opened = seed & 256 != 0;
        let present = seed & 512 != 0;
        let action = if !opened {
            0
        } else if !present || valid.is_err() {
            3
        } else if name == candidate {
            2
        } else {
            1
        };
        assert_eq!(
            (
                ce_own_app_sources(name, fetch, module).unwrap(),
                ce_has_app_sources(name, fetch, module).unwrap(),
                ce_act_by_name(opened, present, name, candidate).unwrap()
            ),
            (app, app, action),
            "{i} {name:?} {candidate:?} {seed}"
        );
        let mut rows = [CeOriginEntry::default(); 2];
        let mut source = rows;
        let mut fields = [CeOriginText::default(); 18];
        let mut labels = [CeOriginText::default(); 16];
        let mut text = vec![0; input.len() * 2];
        let span = CeOriginText {
            first: 0,
            count: input.len() as u32,
            present: 1,
        };
        source[0].number = seed;
        source[1].number = if i % 3 == 0 { seed } else { !seed };
        source[1].meta.flags = 1;
        fields[0] = span;
        fields[17] = span;
        let mut order = [0; 2];
        let count = ce_origin_catalog(
            &source,
            &fields,
            &input,
            &mut order,
            &mut rows,
            &mut labels,
            &mut text,
        )
        .unwrap();
        if url == 0 {
            assert_eq!(count, 2u64 << 32, "{i} {input:?}");
        } else {
            let mut chunks = vec![None; 18];
            let value = String::from_utf8(input.clone()).unwrap();
            chunks[0] = Some(value.clone());
            chunks[17] = Some(value.clone());
            chunks[11] = Some(value.clone());
            if i % 2 == 0 { chunks[10] = Some(String::new()); }
            let (streamed, output) = origin_catalog(&source, &chunks, 4 + seed % 19);
            let expected = std::collections::BTreeMap::from([(seed, 0u32), (source[1].number, 1)]);
            assert_eq!(count, expected.len() as u64, "{i} {input:?}");
            for (pos, (key, which)) in expected.into_iter().enumerate() {
                assert_eq!(
                    (rows[pos].number, rows[pos].meta.flags),
                    (key, which),
                    "{i} {input:?}"
                );
                assert_eq!(streamed[pos].number, key);
                let from_role = which == 1 && i % 2 != 0;
                let label_text = if which == 0 || from_role { value.as_str() } else { "" };
                assert_eq!(output[pos * 8 + which as usize].as_deref(), Some(label_text), "{i} {input:?}");
                assert_eq!(output[pos * 8 + 2].as_deref(), (which == 1 && !value.is_empty()).then_some(value.as_str()));
                let label = labels[pos * 8 + which as usize];
                assert_eq!(label.present, 1);
                assert_eq!(
                    &text[label.first as usize..(label.first + label.count) as usize],
                    input,
                    "{i} {input:?}"
                );
            }
        }
        let mut stage = ce_origin_stage(i as u64, opened, &input).unwrap();
        assert_eq!(stage.url, url, "{i} {input:?}");
        let mut next = ce_origin_resume(&mut stage, true, &input, b"").unwrap();
        if url == 0 {
            assert_eq!(next, 0);
        } else {
            assert_eq!(next, if opened { 1 } else { 2 });
            assert_eq!(ce_origin_resume(&mut stage, true, &input, b"").unwrap(), 3);
            assert_eq!(ce_origin_resume(&mut stage, true, &input, b"").unwrap(), 4);
            let final_url = if present { &input[..] } else { b"/" };
            next = ce_origin_resume(&mut stage, true, &input, final_url).unwrap();
            assert_eq!(
                (next, stage.published, stage.reset),
                (5, 1, (url == 3 && !present) as u8),
                "{i} {input:?}"
            );
        }
        let mut dst = vec![0; input.len() + 64];
        let tag = (i % 3 + 1) as u32;
        let size = ce_origin_reason(tag, &input, &mut dst).unwrap();
        if let Ok(detail) = std::str::from_utf8(&input) {
            let reason = match tag {
                1 => format!("open / for a plan without routes (got {detail})"),
                2 => format!("{detail} launches at a location the table refuses"),
                _ => format!("terminal source refresh failed: {detail}"),
            };
            assert_eq!(origin_reason_parts(tag, detail, 8), reason, "{i} {input:?}");
            assert_eq!(&dst[..size as usize], reason.as_bytes(), "{i} {input:?}");
            assert_eq!(
                ce_origin_reason(tag, &input, &mut dst[..reason.len() - 1]).unwrap(),
                1u64 << 32
            );
        } else {
            assert_eq!(size, 2u64 << 32, "{i} {input:?}");
        }
        n += 1;
    }
    println!("{n} {invalid}");
}
