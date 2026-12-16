include!("wire_reference.inc");
fn emit(op: u32, id: u32, flags: u32, code: u32, words: [u64; 7], s: &[u8], out: &[u8]) {
    print!("wire ");
    for b in [op, id, flags, code, s.len() as u32, out.len() as u32]
        .into_iter()
        .flat_map(u32::to_le_bytes)
        .chain(words.into_iter().flat_map(u64::to_le_bytes))
        .chain(s.iter().copied())
        .chain(out.iter().copied())
    {
        print!("{b:02x}")
    }
    println!()
}
fn bytes(op: u32, id: u32, auto: bool, s: &[u8]) {
    let (code, w, out) = read(op, id, auto, s);
    emit(op, id, auto as u32, code, w, s, &out);
}
fn json(id: u32, v: RowValue<'_>) {
    let mut text = String::from("start");
    let (t, args, name) = match &v {
        RowValue::Dimension(d) => dim(d),
        RowValue::LineHeight(LineHeight::Normal) => (29, [0; 4], ""),
        RowValue::LineHeight(LineHeight::Number(n)) => (30, [f(*n), 0, 0, 0], ""),
        RowValue::LineHeight(LineHeight::Length(n)) => (31, [f(*n), 0, 0, 0], ""),
        RowValue::Number(n) => (32, [n.to_bits(), 0, 0, 0], ""),
        RowValue::Vec2(p) => (33, [f(p.x), f(p.y), 0, 0], ""),
        RowValue::ColorValue(ColorValue::Fixed(c)) => (34, [c.0 as u64, 0, 0, 0], ""),
        RowValue::ColorValue(ColorValue::LightDark(c, d)) => {
            (35, [c.0 as u64, d.0 as u64, 0, 0], "")
        }
        RowValue::Enum(s) => (36, [0; 4], *s),
        RowValue::Transitions(_) => (37, [0; 4], ""),
        RowValue::Placement(_) => (38, [0; 4], ""),
        _ => unreachable!(),
    };
    row_json::row_json(StyleId::from_bit(id).unwrap(), v, &mut text);
    assert!(text.starts_with("start"));
    emit(
        13,
        id,
        t,
        0,
        [args[0], args[1], args[2], 0, 0, 0, 0],
        name.as_bytes(),
        &text.as_bytes()[5..],
    );
}
fn main() {
    large_and_unvalidated();
    shared_fields();
    for (lanes, alpha) in [
        ([0, 0, 0], 255),
        ([-1, 32767, -32768], 123),
        ([512, 133, -92], 0),
    ] {
        let mut out = String::new();
        row_json::row_json(
            StyleId::Width,
            RowValue::ColorValue(ColorValue::Moving(lanes, alpha)),
            &mut out,
        );
        let [x, y, z] = lanes.map(|n| n as u16 as u64);
        emit(
            18,
            30,
            5,
            0,
            [x, y, z, alpha as u64, 0, 0, 0],
            &[],
            out.as_bytes(),
        );
    }
    motion();
    for i in 0..=255 {
        let mut out = String::new();
        row_json::row_json(
            StyleId::Width,
            RowValue::ColorValue(ColorValue::Role(i)),
            &mut out,
        );
        emit(
            16,
            30,
            2,
            0,
            [i.into(), 0, 0, 0, 0, 0, 0],
            &[],
            out.as_bytes(),
        );
    }
    for (tag, color) in [
        (3, ColorValue::Platform(u16::MAX)),
        (4, ColorValue::Wide(u16::MAX)),
    ] {
        let mut out = String::new();
        row_json::row_json(StyleId::Width, RowValue::ColorValue(color), &mut out);
        emit(
            16,
            30,
            tag,
            0,
            [65535, 0, 0, 0, 0, 0, 0],
            &[],
            out.as_bytes(),
        );
        let mut writer = Writer::new();
        writer.optional_color(Some(color));
        emit(
            17,
            11,
            tag,
            0,
            [65535, 0, 0, 0, 0, 0, 0],
            &[],
            writer.as_slice(),
        );
    }
    let tracks = GridTracks::parse("minmax(80px, 1fr)").unwrap();
    let mut text = String::new();
    row_json::row_json(StyleId::Width, RowValue::Tracks(&tracks), &mut text);
    emit(16, 33, 0, 0, [0; 7], &[], text.as_bytes());
    style::link_segments();
    for op in [0, 1, 2, 3, 7, 8] {
        let s: Vec<u8> = (0..34).map(|i| (i * 39 + 97) as u8).collect();
        for end in 0..=s.len() {
            bytes(op, 0, false, &s[..end])
        }
    }
    for pos in 0..17 {
        for limit in pos..=pos + 9 {
            let s = vec![255; limit];
            let mut r = Reader::new(&s);
            r.bytes(pos).unwrap();
            let aligned = r.align8();
            let mut writer = Writer::new();
            writer.bytes(&s[..pos]);
            writer.pad8();
            assert_eq!(writer.len(), align8(pos));
            emit(
                14,
                pos as u32,
                limit as u32,
                aligned.is_err() as u32,
                [align8(pos) as u64, r.position() as u64, 0, 0, 0, 0, 0],
                &[],
                writer.as_slice(),
            );
        }
    }
    let mut patch = Writer::new();
    patch.u32(0);
    patch.put_u32_at(0, 0x1234ab56);
    bytes(2, 0, false, patch.as_slice());
    for v in 0..=255u8 {
        let mut out = Vec::new();
        for k in 0..13 {
            out.extend(field(k, v).to_le_bytes())
        }
        emit(12, v as u32, 0, 0, [0; 7], &[], &out);
        for op in [4, 5, 6, 10, 11] {
            let mut s = vec![v, 1, 0, 0, 1, 1, 2, 3, 4, 5];
            if op == 11 {
                s[1] = 2
            }
            bytes(op, 0, false, &s)
        }
    }
    let numbers = [
        0, 0x80000000, 1, 0x3f800000, 0xbdcccccd, 0xc0800000, 0x7f7fffff, 0x7f800000, 0xff800000,
        0x7fc00042,
    ];
    for n in numbers.map(f32::from_bits) {
        for op in [4, 5, 6] {
            for tag in 0..=if op == 5 { 29 } else { 3 } {
                if tag == 24 && n.to_bits() == 0 {
                    continue;
                }
                let mut s = vec![tag];
                s.extend(n.to_le_bytes());
                s.extend([1, 2, 3, 4]);
                bytes(op, 0, true, &s);
            }
        }
        for a in [0., 1., -1., f32::INFINITY] {
            let mut s = vec![7];
            s.extend(n.to_le_bytes());
            s.extend(f32::to_le_bytes(a));
            bytes(5, 0, true, &s);
            json(0, RowValue::Dimension(Dimension::Calc(n, a)));
            json(0, RowValue::Vec2(Vec2 { x: n, y: a }))
        }
        for d in [Dimension::Points(n), Dimension::Percent(n)] {
            json(0, RowValue::Dimension(d))
        }
        for l in [
            LineHeight::Normal,
            LineHeight::Length(n),
            LineHeight::Number(n),
        ] {
            json(0, RowValue::LineHeight(l))
        }
    }
    for op in [4, 5, 6, 10, 11] {
        for tag in 0..=if op == 5 { 29 } else { 7 } {
            let mut s = vec![tag, 0, 0, 0, 0x80, 1, 3, 0, 255, 1, 1, 2];
            if op == 11 {
                s.insert(0, 1)
            }
            for end in 0..=s.len() {
                bytes(op, 3, false, &s[..end])
            }
        }
    }
    for tag in [8, 13, 25] {
        for x in [0, 1, 3, 4, 5, 15, 16, 255] {
            for y in [0, 1, 3, 4, 5, 15, 16, 255] {
                bytes(5, 0, false, &[tag, 0, 0, 0, 0, x, y])
            }
        }
    }
    for tag in [26, 27, 28, 29] {
        for id in [0, 1, 2, 4, 5, 21, 22, 23, 255] {
            bytes(5, id, false, &[tag, 0, 0, 0, 0])
        }
    }
    for i in 0..=255 {
        bytes(10, 0, false, &[2, i])
    }
    for text in [
        b"".as_slice(),
        b"abc",
        b"\xc0\x80",
        b"\xfe",
        b"\xed\xa0\x80",
        b"\xf4\x8f\xbf\xbf",
        b"\xf4\x90\x80\x80",
        "東京😀".as_bytes(),
    ] {
        let mut s = (text.len() as u32).to_le_bytes().to_vec();
        s.extend(text);
        for i in 0..=s.len() {
            bytes(9, 0, false, &s[..i])
        }
    }
    for len in [1u32, 16777215, 16777216, 16777217, u32::MAX] {
        bytes(9, 0, false, &len.to_le_bytes())
    }
    for id in [0, 1, 3, 4, 5, 6] {
        json(id, RowValue::Dimension(Dimension::Auto))
    }
    for u in ViewportUnit::ALL {
        json(0, RowValue::Dimension(Dimension::Viewport(u, 0.1)))
    }
    for size in [
        IntrinsicSize::MinContent,
        IntrinsicSize::MaxContent,
        IntrinsicSize::FitContent,
    ] {
        json(0, RowValue::Dimension(Dimension::Intrinsic(size)))
    }
    for n in [0., -0., -0.1, 1.5, f32::INFINITY, f32::NAN] {
        for e in Edge::ALL {
            json(1, RowValue::Dimension(Dimension::Env(e, n)));
            for r in Region::ALL {
                json(1, RowValue::Dimension(Dimension::Region(r, e, n)))
            }
        }
        for v in SegmentVar::ALL {
            json(0, RowValue::Dimension(Dimension::Segment(v, 15, 0, n)))
        }
    }
    for n in [
        -0.,
        0.,
        -1.1,
        1e22,
        f64::MAX,
        f64::MIN_POSITIVE,
        f64::from_bits(1),
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
    ] {
        json(0, RowValue::Number(n))
    }
    for s in [
        "",
        "\\\"",
        "\n\t\r\0\u{8}\u{c}\u{1f} ",
        "😀/a\u{2028}é",
        "line\r\nbreak",
    ] {
        json(0, RowValue::Enum(s))
    }
    for c in [0, 0x123456ff, 0x090a0bfe, 0xaaaaffaa, u32::MAX] {
        json(0, RowValue::ColorValue(ColorValue::Fixed(Color(c))));
        json(
            0,
            RowValue::ColorValue(ColorValue::LightDark(Color(c), Color(!c))),
        )
    }
    json(0, RowValue::Transitions(&Transitions::default()));
    json(
        0,
        RowValue::Placement(&GridPlacement::parse("auto / span 2").unwrap()),
    );
}

fn motion() {
    let check = |mode, s: &[u8]| {
        let (c, p, n, encoded) = sequence(mode, s);
        emit(15, mode, 0, c, [p, n, 0, 0, 0, 0, 0], s, &encoded)
    };
    check(2, &[7, 0, 0, 128, 63, 0, 0, 0, 64, 0, 0, 128, 63]);
    check(2, &[8, 1, 0, 0, 128, 127, 0, 0, 128, 255]);
    check(2, &[8, 1, 0xe4, 0xed, 0xf6, 0x7f, 1, 0, 0x80, 0xff]);
    for t in 0..=4 {
        check(2, &[t]);
        check(0, &motion_bytes(0, 0, &[t], &[]));
        check(1, &motion_bytes(1, 0, &[t], &[3, 2, 4, 0]));
    }
    let mut linear = vec![8, 2];
    for n in [0.0f32, 0.25, 1.0, 0.75] {
        linear.extend(n.to_le_bytes())
    }
    let mut frame = vec![2, 1, 5, 1, 0, 0, 0, 0, 1];
    frame.extend(&linear);
    frame.extend([2, 3]);
    frame.extend(0.125f32.to_le_bytes());
    frame.push(7);
    for n in [1.0f32, 2., 3., 4.] {
        frame.extend(n.to_le_bytes())
    }
    frame.push(1);
    for n in [9.0f32, 8., 7., 6.] {
        frame.extend(n.to_le_bytes())
    }
    check(1, &motion_bytes(1, 0, &[6, 0, 1, 3], &frame));
    check(1, &motion_bytes(1, 0, &linear, &[0, 0, 0, 0]));
    check(0, &motion_bytes(0, 29, &linear, &[]));
    let mut bezier = vec![5];
    for n in [0.75f32, 2., 0.25, -1.] {
        bezier.extend(n.to_le_bytes())
    }
    check(1, &motion_bytes(1, 0, &bezier, &frame));
    let mut multi = motion_bytes(1, 0, &linear, &frame);
    multi[0] = 2;
    multi.extend(&motion_bytes(1, 0, &[1], &[1, 2, 1, 0])[1..]);
    check(1, &multi);
    for n in [-1f32, f32::NAN, 0., 2.] {
        for at in [7, 11, 16, 24] {
            let mut b = motion_bytes(1, 0, &[2], &frame);
            b[at..at + 4].copy_from_slice(&n.to_le_bytes());
            check(1, &b);
        }
    }
    for prop in 0..27 {
        let mut tail = vec![0, 1, 0, 1, 0, 0, 0, 0, 0, 1, prop];
        let property = Property::from_wire(prop).unwrap();
        for v in 0..property.components() {
            tail.extend((v as f32 + 0.5).to_le_bytes());
        }
        if property.is_color() {
            tail.push(0)
        }
        check(1, &motion_bytes(1, 0, &[0], &tail));
    }
    let mut two = vec![0, 0, 1, 2, 0, 0, 0, 0, 0, 0];
    check(1, &motion_bytes(1, 0, &[0], &two));
    two.extend([0, 0, 128, 63, 0, 0]);
    check(1, &motion_bytes(1, 0, &[0], &two));
    for v in 0..=255u8 {
        check(0, &[v]);
        check(1, &[v]);
        check(2, &[v]);
        check(0, &motion_bytes(0, v, &[1], &[]));
    }
    for p in [0, 1, 2, 3, 4, 255] {
        let curve = [6, 1, 0, p];
        check(2, &curve);
        for mode in [0, 1] {
            for timing in [
                &curve[..],
                &[5; 17],
                &[7; 13],
                &[8, 0],
                &[8, 65],
                &[9],
                &[1],
            ] {
                let b = motion_bytes(mode, 1, timing, &[p, p, 4, 0]);
                for n in 0..=b.len() {
                    check(mode, &b[..n])
                }
            }
        }
        check(1, &motion_bytes(1, 0, &[1], &[0, p, 255, 0]));
    }
    for n in [0, 1, 63, 64, 65] {
        let mut b = vec![8, n];
        b.resize(2 + 8 * n as usize, 0);
        check(2, &b);
        if n > 0 {
            check(2, &b[..b.len() - 1])
        }
    }
    for s in [
        vec![1, 1, 0, 0, 0, 255],
        vec![1, 0, 0, 0, 1],
        vec![1, 1, 0, 0, 1],
    ] {
        check(1, &s)
    }
    for n in [0, 1, 31, 32, 33, 34, 35, 255] {
        check(1, &motion_bytes(1, 0, &[0], &[0, 0, 0, n]));
        check(
            1,
            &motion_bytes(1, 0, &[0], &[0, 0, 0, 1, 0, 0, 0, 0, 0, n]),
        );
    }
    for extra in [
        vec![2],
        vec![1, 9],
        vec![1, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        vec![1, 0, 0],
        vec![0, 1, 255],
    ] {
        let mut tail = vec![0, 0, 1, 1, 0, 0, 0, 0];
        tail.extend(extra);
        check(1, &motion_bytes(1, 0, &[0], &tail))
    }
    for prop in [0, 1, 7, 10, 22, 23, 26, 27] {
        for dark in [0, 1, 2] {
            let mut tail = vec![0, 0, 1, 1, 0, 0, 0, 0, 0, 1, prop];
            tail.extend([0; 16]);
            tail.push(dark);
            tail.extend([0; 16]);
            let b = motion_bytes(1, 0, &[1], &tail);
            for n in [
                29,
                30,
                33,
                34,
                36,
                40,
                42,
                44,
                46,
                47,
                48,
                49,
                50,
                51,
                52,
                b.len() - 1,
                b.len(),
            ] {
                check(1, &b[..n])
            }
        }
    }
}

// Two carriers outside the bounded reader corpus. Exercise the public
// writer directly and split an enum spelling inside a UTF-8 character.
fn large_and_unvalidated() {
    use exact_motion::{Animation, Animations, Easing};
    let a = Animation {
        duration: f32::from_bits(std::hint::black_box(0xffc00042)) as f64,
        delay: -0.,
        iterations: f32::from_bits(std::hint::black_box(0x7fc00003)) as f64,
        easing: Easing::Linear,
        ..Animation::default()
    };
    let mut w = Writer::new();
    w.animations(&Animations(vec![a]));
    assert_eq!(
        &w.as_slice()[5..18],
        b"\x42\x00\xc0\xff\x00\x00\x00\x80\x00\x03\x00\xc0\x7f"
    );
    static NAME: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
        let mut name = "a".repeat((1 << 20) - 1);
        name.push_str("😀\n");
        name
    });
    let mut out = String::from("start");
    row_json::row_json(StyleId::Width, RowValue::Enum(NAME.as_str()), &mut out);
    let body = out
        .strip_prefix("start\"")
        .unwrap()
        .strip_suffix("😀\\n\"")
        .unwrap();
    assert_eq!(body.len(), (1 << 20) - 1);
    assert!(body.bytes().all(|b| b == b'a'));
}

fn shared_fields() {
    let tracks = GridTracks::parse("minmax(80px, 1fr)").unwrap();
    let placement = GridPlacement::parse("2 / span 10000").unwrap();
    let mut w = Writer::new();
    w.tracks(&tracks);
    w.placement(&placement);
    let mut r = Reader::new(w.as_slice());
    assert_eq!(r.tracks().unwrap(), tracks);
    assert_eq!(r.placement().unwrap(), placement);
    assert!(r.is_empty());
    let dim = Dimension::parse_calc("max(3px, 5%)").unwrap();
    let mut w = Writer::new();
    w.dimension(dim.clone());
    assert_eq!(w.as_slice()[0], 24);
    let mut r = Reader::new(w.as_slice());
    assert_eq!(r.dimension(StyleId::Width, true).unwrap(), dim);
    let mut text = String::new();
    row_json::row_json(StyleId::Width, RowValue::Dimension(dim), &mut text);
    assert!(text.contains("max("));
    for c in [
        style::roles::parse_platform("-exact-platform-color(red)").unwrap(),
        style::wide::parse_wide("color(display-p3 1 0 0)").unwrap(),
    ] {
        let mut w = Writer::new();
        w.color_value(c);
        assert_eq!(Reader::new(w.as_slice()).color_value().unwrap(), c);
    }
}
