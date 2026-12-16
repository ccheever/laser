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

fn double(x: u64, index: u32) -> f64 {
    match index & 15 {
        0 => 0.,
        1 => -0.,
        2 => f64::INFINITY,
        3 => f64::NEG_INFINITY,
        4 => f64::NAN,
        5 => f64::from_bits(1),
        6 => 1.,
        _ => f64::from_bits(x),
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

// The same node union as batch(), with full-width Scene keys, both
// values of Side::BY_NODE, non-Node removals and repeated low words.
fn drain(r: u64, i: u32) {
    let mut rows = [ffi::EcChange::default(); 6];
    let mut ids = std::collections::BTreeSet::new();
    for (j, row) in rows.iter_mut().enumerate() {
        let x = r.rotate_left(7 * j as u32);
        row.source = j as u32 % 3;
        row.table = (x & 3) as u32;
        row.by_node = ((x >> 4) & 1) as u32;
        row.key = (x & 0xffff_ffff_0000_0007) | (r & 0xffff_fff8);
        if row.source == 0
            || (row.source == 1 && row.by_node != 0)
            || (row.source == 2 && row.table == 0)
        {
            ids.insert(row.key as u32);
        }
    }
    let mut state = [ffi::EcDrain::default()];
    let mut pubs = [42; 128];
    let mut ops = [0; 4];
    let found = i % 7 != 0;
    let blocked = i % 2 == 0;
    let n = ffi::ec_drain(
        found,
        blocked,
        r,
        &rows,
        &mut [0; 6],
        &mut [0; 12],
        &mut state,
        &mut pubs,
        &mut ops,
    )
    .unwrap();
    let want: &[u8] = if !found {
        b""
    } else if blocked {
        b"akcf"
    } else {
        b"acf"
    };
    assert_eq!(&ops[..n as usize], want);
    let k = if found { ids.len() as u32 } else { 0 };
    assert_eq!(pubs[0], k);
    assert_eq!(pubs[1], if found && blocked { 0 } else { 42 });
    assert_eq!(
        state[0],
        ffi::EcDrain {
            bytes: if found { r } else { 0 },
            changed: k as u64,
            revisions: found as u64,
            completed: 1,
            count: 1 + (found && blocked) as u32,
        }
    );
}

fn press_reports() -> u32 {
    let mut seed = 8876513;
    let mut buf = [0; 3072];
    let mut names = [0; 192];
    let mut facts = [ffi::EcFact::default(); 5];
    let mut costs = [ffi::EcCost::default(); 168];
    for i in 0..8192 {
        for c in &mut costs {
            let r = next(&mut seed);
            c.instructions = match i % 8 {
                0 => 0,
                1 => u64::MAX,
                2 => r % 3,
                _ => r,
            };
            c.ns = next(&mut seed);
        }
        let (log, reference) = crate::press::reference(costs.iter().map(|c| stock::Cost {
            instructions: c.instructions,
            ns: c.ns,
        }));
        let size = ffi::ec_press_report(&costs, &mut buf, &mut names, &mut facts).unwrap();
        assert_eq!(log.as_bytes(), &buf[..size as usize]);
        assert_eq!(reference.len(), facts.len());
        for ((key, ratio, bound), f) in reference.into_iter().zip(facts) {
            let at = f.offset as usize;
            assert_eq!(key.as_bytes(), &names[at..at + f.length as usize]);
            if ratio.is_nan() {
                assert!(f.ratio.is_nan());
            } else {
                assert_eq!(ratio.to_bits(), f.ratio.to_bits());
            }
            assert_eq!(bound.to_bits(), f.bound.to_bits());
        }
    }
    8192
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
        assert_eq!(
            metric_bits(Platform::measure(&stock::Font, &text, size, width)),
            metric_bits(port::text_parts(
                std::iter::once((text.as_str(), size)),
                width,
                0,
                7
            )),
            "chunked plain {i} {text:?} {size:?} {width:?}"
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
        let (tag, constraint) = match offer {
            AxisOffer::Definite(w) => (0, w),
            AxisOffer::MinContent => (1, 0.),
            AxisOffer::MaxContent => (2, 0.),
        };
        let segments = runs
            .iter()
            .map(|run| (run.text.as_ref(), run.style.font_size));
        assert_eq!(
            metric_bits(StyledPlatform::measure(&stock::Font, &m)),
            metric_bits(port::text_parts(segments, constraint, tag, 5)),
            "chunked styled {i} {text:?} {size:?} {offer:?}"
        );
        reports(&text, r, i);
        drain(r, i);
        let ratio = double(r, i);
        let bound = double(r.rotate_right(13), i >> 4);
        let old = (i & 4096 != 0).then(|| double(r.rotate_right(31), i >> 8));
        assert_eq!(
            stock::law(ratio, bound, old),
            port::law(ratio, bound, old),
            "law {i} {ratio:?} {bound:?} {old:?}"
        );
        let empty = r % 30000;
        let b = if i % 2 == 0 { r } else { r.rotate_right(17) };
        assert_eq!(
            stock::calibration(empty, r, b),
            port::calibration(empty, r, b)
        );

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
        let target = if turn == 1 { "Note 1 1" } else { "Note 2 1" };
        let mut texts = port::drive::text_column([text.as_str(), value].into_iter());
        let chosen = if turn == 1 { 1 } else { 2 };
        let missing = value != target && text != target;
        assert_eq!(
            ffi::ec_witness(turn, 10, chosen, 1, &texts).unwrap(),
            missing as u32
        );
        let found = turn == 2 || value == expected || text == expected;
        let changed = match turn {
            2 => 0,
            4 => 10,
            _ => 1,
        };
        assert_eq!(
            ffi::ec_witness(turn, 10, 0, changed, &texts).unwrap(),
            (!found) as u32
        );
        texts.pop();
        assert_eq!(
            ffi::ec_witness(turn, 10, chosen, 1, &texts).unwrap(),
            u32::MAX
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
    for n in [1, 2, 3, 16, 17, 129, 4097, 1_048_577] {
        let values: Vec<_> = (0..n).map(|_| next(&mut seed)).collect();
        let expected = stock::median(values.clone());
        assert_eq!(
            port::median_parts(&values, if n < 5000 { 3 } else { 65536 }),
            expected
        );
        assert_eq!(port::median(values), expected);
    }
    for n in [1_048_576, 1_048_577] {
        let label = "a".repeat(n - 1) + "🦀";
        let mut a = stock::Sample::default();
        let mut b = port::Sample::default();
        a.texts.push(label.clone());
        b.texts.clone_from(&a.texts);
        let mut c = a.clone();
        let mut d = b.clone();
        assert_eq!(stock::same(&a, &c), port::same(&b, &d));
        c.texts[0].pop();
        c.texts[0].push('🌏');
        d.texts.clone_from(&c.texts);
        assert_eq!(stock::same(&a, &c), port::same(&b, &d));
        assert_eq!(
            metric_bits(Platform::measure(&stock::Font, &label, 9., 13.)),
            metric_bits(Platform::measure(&port::Font, &label, 9., 13.))
        );
        let runs = [TextRun::new(&label, ResolvedStyle::initial())];
        let m = styled(&runs, AxisOffer::MaxContent);
        assert_eq!(
            metric_bits(StyledPlatform::measure(&stock::Font, &m)),
            metric_bits(StyledPlatform::measure(&port::Font, &m))
        );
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
        json!({"plain":done,"chunked_plain":done,"chunked_styled":done,"styled":done,"summary_report":done,"same_frame":done,
        "name":done,"raw_utf8":done,"work":done,"row_text":done,"phase_cursor":done,"law":done,"calibration":done,"drain":done,"witness":done,"press_reports":press_reports()})
    );
}
