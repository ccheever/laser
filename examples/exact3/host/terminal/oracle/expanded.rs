// Complete-row entry points absent from the original generated comparison.
#[allow(dead_code)]
#[path = "../src/color.rs"]
mod palette;

fn palette_cases() {
    use grid::Rgb;
    use palette::ColorDepth::*;
    let mut reduced = 0;
    let mut emitted = 0;
    let mut buf = [0; 17];
    let mut text = String::new();
    for depth in [Monochrome, Ansi16, Ansi256, TrueColor] {
        let bits = depth as u32;
        for raw in 0..=0xffffff_u32 {
            let [_, r, g, b] = raw.to_be_bytes();
            let rgb = Rgb(r, g, b);
            if bits == 4 || bits == 8 || raw % 4099 == 0 {
                let expected = depth
                    .reduce(rgb)
                    .map_or(0x1000000, |Rgb(r, g, b)| u32::from_be_bytes([0, r, g, b]));
                assert_eq!(
                    k::term_color_reduce(bits, raw).unwrap(),
                    expected,
                    "reduce {bits} {raw:x}"
                );
                reduced += 1;
            }
            if raw % 13 == 0 {
                for bg in [false, true] {
                    text.clear();
                    depth.write(&mut text, rgb, bg);
                    let n = k::term_color_write(bits, raw, bg, &mut buf).unwrap();
                    assert_eq!(
                        &buf[..n as usize],
                        text.as_bytes(),
                        "write {bits} {raw:x} {bg}"
                    );
                    emitted += 1;
                }
            }
        }
    }
    println!("reduce {reduced}");
    println!("write {emitted}");
}

fn more_cases(count: usize) {
    use exact_scene::text::{AxisOffer, WhiteSpace};
    use exact_terminal::{CellRect, Grid, Painted, pointer::*};
    use measure::columns;
    struct Para {
        white_space: WhiteSpace,
    }
    struct Req {
        paragraph: Para,
        width: AxisOffer,
    }
    let mut seed = Seed(0xa1314);
    let mut p = Painted {
        grid: Grid::new(1, 1),
        hits: vec![],
        fields: vec![],
        scrollers: vec![],
        images: vec![],
        layer: None,
        runs: vec![],
        shown: vec![],
    };
    let mut tried = 0;
    let mut st = [0u32; 23];
    let mut out = [0; 3];
    for i in 0..count {
        let mut dim = || i32::try_from(seed.next() % 17).unwrap() - 5;
        let (c, r) = (dim(), dim());
        let mut layer = [dim(), dim(), dim(), dim()];
        let rect = [dim(), dim(), dim(), dim(), dim(), dim(), dim(), dim()];
        if i % 8 == 1 {
            layer = [0, 0, 3, 1];
        }
        if i % 8 == 2 {
            layer = [0, 0, 1, 3];
        }
        let plane = if i % 4 == 0 { &[][..] } else { &layer[..] };
        let mk = |a: &[i32]| CellRect {
            x: a[0],
            y: a[1],
            w: a[2],
            h: a[3],
        };
        p.layer = (!plane.is_empty()).then(|| mk(plane));
        p.hits.clear();
        p.runs.clear();
        p.scrollers.clear();
        let n = (i / 4) % 3;
        let m = (i / 12) % 3;
        for j in 0..n {
            let a = mk(&rect[4 * j..]);
            let id = u32::try_from(j + 1).unwrap();
            p.hits.push((id, a));
            p.scrollers.push((id, a, 2.));
        }
        for j in 0..m {
            p.runs.push((
                u32::try_from(j + 1).unwrap(),
                mk(&rect[4 * j..]),
                "a".into(),
            ));
        }
        let hits = &rect[..4 * n];
        let runs = &rect[..4 * m];
        let expected = match hit_test(&p, c, r) {
            Hit::Run { node, .. } => 0x40000000 | node,
            Hit::Node(id) => id,
            Hit::None => 0,
            Hit::OutsideLayer => 0x80000000,
        };
        assert_eq!(
            k::term_pointer_hit_test(plane, runs, hits, c, r).unwrap(),
            expected,
            "hit {i} {plane:?} {runs:?} {hits:?} {c} {r}"
        );
        assert_eq!(
            k::term_pointer_scroller_at(plane, hits, c, r).unwrap(),
            scroller_at(&p, c, r).map_or(0, |s| s.0),
            "scroll {i} {plane:?} {hits:?} {c} {r}"
        );
        assert_eq!(
            k::term_pointer_primary_scroller(n.try_into().unwrap()).unwrap(),
            primary_scroller(&p).map_or(0, |s| s.0),
            "primary {i} {n}"
        );
        let value = seed.next() % 256;
        let size = k::term_color_digit(value, &mut out).unwrap();
        assert_eq!(
            &out[..size as usize],
            value.to_string().as_bytes(),
            "digit {i} {value}"
        );
        let bits = seed.next();
        let px = f32::from_bits(bits);
        assert_eq!(
            k::term_measure_columns(px).unwrap(),
            columns(px) as u64,
            "columns {i} {bits:x}"
        );
        let space = u32::try_from(i % 4).unwrap();
        let kind = u32::try_from(i / 4 % 3).unwrap();
        let request = Req {
            paragraph: Para {
                white_space: [
                    WhiteSpace::Normal,
                    WhiteSpace::Pre,
                    WhiteSpace::PreWrap,
                    WhiteSpace::Nowrap,
                ][space as usize],
            },
            width: match kind {
                0 => AxisOffer::MaxContent,
                1 => AxisOffer::MinContent,
                _ => AxisOffer::Definite(px),
            },
        };
        let (max, pre) = include!("offer.inc");
        let flags = (u64::from(pre) << 33)
            | (u64::from(max.is_some()) << 32)
            | u64::from(u32::try_from(max.unwrap_or(0)).unwrap_or(u32::MAX));
        assert_eq!(
            k::term_measure_offer(space, kind, px).unwrap(),
            flags,
            "offer {i} {space} {kind} {bits:x}"
        );
        st[16] = seed.next() % 1048577;
        let bytes = if i % 7 == 0 {
            seed.next()
        } else {
            seed.next() % 349526
        };
        let need = (u64::from(st[16]) + 3 * u64::from(bytes) + 4).min(MAX_PASTE_BYTES as u64);
        assert_eq!(
            u64::from(k::term_keys_room(&st, bytes).unwrap()),
            need,
            "room {i} {} {bytes}",
            st[16]
        );
        tried += 1;
    }
    for tag in [
        "hit", "scroller", "primary", "digit", "columns", "offer", "room",
    ] {
        println!("{tag} {tried}");
    }
}
