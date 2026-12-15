// A fixed stream of user text, byte boundaries, names and phase records.
// Each iteration compares the public Rust interface or its exact Rust
// primitive for the private wire format.
use super::*;
use exact_engine_api::{Metrics, ReadKind};
use port::ffi;
use serde_json::json;

fn next(seed: &mut u64) -> u64 {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *seed
}

fn metric_bits(m: Metrics) -> [u32; 3] {
    [m.width, m.height, m.baseline].map(|v| {
        if v.is_nan() {
            f32::NAN.to_bits()
        } else {
            v.to_bits()
        }
    })
}

fn number(x: u64) -> f32 {
    match x & 15 {
        0 => 0.,
        1 => -0.,
        2 => f32::INFINITY,
        3 => f32::NEG_INFINITY,
        4 => f32::NAN,
        5 => f32::from_bits(1),
        6 => 8388609.,
        7 => -1.,
        _ => f32::from_bits((x >> 16) as u32),
    }
}

fn phase(bytes: &[u8]) -> (u32, [u32; 4]) {
    let bad = (2, [0; 4]);
    match bytes.first() {
        None => (0, [0; 4]),
        Some(b'.') => bad,
        Some(tag) if tag.is_ascii_uppercase() => {
            let Some(end) = bytes.iter().position(|&b| b == b'.') else {
                return bad;
            };
            if end == 1 || bytes[1..end].iter().any(u8::is_ascii_uppercase) {
                return bad;
            }
            (1, [1 + end as u32, 1, end as u32, *tag as u32])
        }
        _ => (1, [1, 0, 1, 0]),
    }
}

fn reports(text: &str, r: u64, i: u32) {
    let mut a = stock::Sample::default();
    let mut b = port::Sample::default();
    a.read_names.push(text.into());
    b.read_names.clone_from(&a.read_names);
    if i % 3 != 0 {
        a.write_names.push(format!("{text}\n"));
        b.write_names.clone_from(&a.write_names);
        a.phases.push((
            text.into(),
            stock::Cost {
                instructions: r,
                ns: !r,
            },
        ));
        b.phases.push((
            text.into(),
            port::Cost {
                instructions: r,
                ns: !r,
            },
        ));
    }
    a.publications = vec![i as usize, r as usize];
    b.publications.clone_from(&a.publications);
    a.bytes = r as usize;
    b.bytes = a.bytes;
    assert_eq!(
        stock::summary(std::slice::from_ref(&a)),
        port::summary(std::slice::from_ref(&b)),
        "report i={i} r={r} text={text:?}"
    );
    let mut c = a.clone();
    let mut d = b.clone();
    if i % 2 != 0 {
        c.url = text.into();
        d.url = c.url.clone();
    }
    let frame = exact_scene::Snapshot::default().tables();
    a.frames.push((frame.clone(), text.into()));
    b.frames.push((frame.clone(), text.into()));
    let url = if i % 4 == 2 { "" } else { text };
    c.frames.push((frame.clone(), url.into()));
    d.frames.push((frame, url.into()));
    assert_eq!(
        stock::same(&a, &c),
        port::same(&b, &d),
        "same i={i} text={text:?}"
    );
}

pub fn compare() {
    let mut seed = 0xec05_7a11_37a9_0042;
    let parts = [
        "",
        "a",
        "\"",
        "\\",
        "\r\n",
        "\0",
        "\t",
        "é",
        "漢",
        "🦀",
        "\u{10ffff}",
        "\u{7f}",
        "\u{2028}\u{2029}",
        "\u{feff}",
        "x\u{301}",
        "/notes",
    ];
    let mut done = 0;
    for i in 0..1_000_000u32 {
        let r = next(&mut seed);
        let size = number(next(&mut seed) >> 8);
        let width = number(next(&mut seed) >> 13);
        let mut text = String::new();
        for _ in 0..(r >> 32) % 9 {
            text.push_str(parts[(next(&mut seed) >> 52) as usize % parts.len()]);
        }
        if i % 7 == 0 {
            text.push((i % 32) as u8 as char);
        }
        if i % 19 == 0 {
            text.push(char::from_u32((r % 0x110000) as u32).unwrap_or('\u{fffd}'));
        }
        if i % 65536 == 0 {
            text.push_str(&"\x01".repeat(2048));
        }
        let w = Platform::measure(&stock::Font, &text, size, width);
        let k = Platform::measure(&port::Font, &text, size, width);
        assert_eq!(
            metric_bits(w),
            metric_bits(k),
            "font i={i} {text:?} {size:?} {width:?}"
        );
        let split = text
            .char_indices()
            .nth((i % 5) as usize)
            .map_or(text.len(), |p| p.0);
        let mut style = ResolvedStyle::initial();
        style.font_size = size;
        let runs = [
            TextRun::new(&text[..split], style),
            TextRun::new(&text[split..], ResolvedStyle::initial()),
        ];
        let offer = match i % 3 {
            0 => AxisOffer::MinContent,
            1 => AxisOffer::MaxContent,
            _ => AxisOffer::Definite(width),
        };
        let m = styled(&runs, offer);
        assert_eq!(
            metric_bits(StyledPlatform::measure(&stock::Font, &m)),
            metric_bits(StyledPlatform::measure(&port::Font, &m)),
            "styled i={i} {text:?} {size:?} {offer:?}"
        );
        reports(&text, r, i);

        let bytes = text.as_bytes();
        let raw = r.to_le_bytes();
        let data = &raw[..(i % 9) as usize];
        let valid = std::str::from_utf8(data).is_ok();
        let mut out = [0; 3];
        assert_eq!(
            ffi::ec_font(data, size, width, 0, &mut out).unwrap(),
            valid,
            "utf8 i={i} {data:?}"
        );
        let mut buf = vec![0; bytes.len() + 20];
        assert_eq!(
            ffi::ec_name(5, data, &mut buf).unwrap() != u32::MAX,
            valid,
            "name i={i} {data:?}"
        );
        let kind = i % 7;
        let tags = [
            ReadKind::State,
            ReadKind::Derive,
            ReadKind::Resource,
            ReadKind::Mutation,
            ReadKind::Param,
        ];
        let want = if kind < 5 {
            format!("{:?}:{text}", tags[kind as usize])
        } else {
            text.clone()
        };
        let cap = if i % 3 == 0 {
            want.len().saturating_sub(1)
        } else {
            want.len()
        };
        let n = ffi::ec_name(kind, bytes, &mut buf[..cap]).unwrap();
        if kind == 6 || cap < want.len() {
            assert_eq!(n, u32::MAX, "name limit i={i} {text:?}");
        } else {
            assert_eq!(
                buf.get(..n as usize),
                Some(want.as_bytes()),
                "name i={i} {text:?}"
            );
        }
        let turn = i % 5;
        let expected = match turn {
            1 => "Note 1 1",
            0 | 2 => "Note 1 0",
            _ => "Note 1x 0",
        };
        let value = if r >> 63 == 0 { &text } else { expected };
        assert_eq!(
            ffi::ec_row_text(turn, value.as_bytes()).unwrap(),
            turn == 2 || value == expected,
            "row i={i} {value:?}"
        );
        let suffix = if i % 3 == 0 { "/notes" } else { &text[split..] };
        let method = if i % 5 == 0 { "PATCH" } else { "GET" };
        let count = (r >> 32) as u32 % 3;
        assert_eq!(
            ffi::ec_work(count, method.as_bytes(), bytes, b"GET", suffix.as_bytes()).unwrap(),
            count == 1 && method == "GET" && text.ends_with(suffix),
            "work i={i} {text:?} {suffix:?}"
        );
        let mut ops = raw;
        ops[0] = i as u8;
        if i % 3 == 0 {
            ops[4] = b'.';
        }
        let ops = &ops[..(i % 9) as usize];
        let mut cursor = [0; 4];
        assert_eq!(
            (ffi::ec_next(ops, &mut cursor).unwrap(), cursor),
            phase(ops),
            "cursor i={i} {ops:?}"
        );
        done += 1;
    }
    for n in [0, 1, 10, 100000] {
        for mode in 0..3 {
            let rust=serde_json::to_vec(&(1..=n).map(|id|json!({
                "id":id,"title":format!("Note {id}{}",if mode==2 || (mode==1 && id==1) {"x"} else {""})
            })).collect::<Vec<_>>()).unwrap();
            let mut buf = vec![0; rust.len()];
            assert_eq!(
                ffi::ec_bodies(n, mode, &mut buf[..rust.len() - 1]).unwrap(),
                u32::MAX
            );
            assert_eq!(
                ffi::ec_bodies(n, mode, &mut buf).unwrap() as usize,
                rust.len()
            );
            assert!(buf == rust, "bodies n={n} mode={mode}");
        }
    }
    println!(
        "{}",
        json!({"plain":done,"styled":done,"summary_report":done,"same_frame":done,
        "name":done,"raw_utf8":done,"work":done,"row_text":done,"phase_cursor":done})
    );
}
