mod k {
    include!(concat!(env!("TMPDIR"), "/abi/production.rs"));
    #[link(name = "wire", kind = "static")]
    unsafe extern "C" {}
}
use exact_sdui_wire::*;
fn random(x: &mut u64) -> u64 {
    *x ^= *x << 13;
    *x ^= *x >> 7;
    *x ^= *x << 17;
    *x
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("bench") {
        return bench();
    }
    formats();
    eval_cases();
    standalone();
    styles();
    events();
    let mut x = 0x1210;
    let mut buf = vec![];
    for _ in 0..=1024 {
        assert_eq!(compute_skeleton_id(&buf), k::sw_skeleton_id(&buf).unwrap());
        buf.push(random(&mut x) as u8);
    }
    println!("1025 skeleton ids");
}

fn formats() {
    let mut x = 0x5d01;
    let mut b = [0; 64];
    for v in [
        0.,
        -0.,
        f64::NAN,
        f64::INFINITY,
        1e30,
        1e-6,
        1e21,
        0.065,
        2528.272,
        400000.,
        f64::MAX,
        f64::from_bits(1),
    ]
    .into_iter()
    .chain((0..1024).map(|_| f64::from_bits(random(&mut x))))
    {
        let n = k::sw_json(v.to_bits(), &mut b).unwrap();
        assert_eq!(
            format_canonical_json_number(v).as_bytes(),
            &b[..n as usize],
            "{v} json"
        );
        for t in 0..10 {
            let expected = format_number(v, NumFmt::from_tag(t).unwrap());
            let n = k::sw_print(v.to_bits(), t.into(), &mut b).unwrap();
            assert_eq!(expected.as_bytes(), &b[..n as usize], "{v} fmt {t}");
        }
    }
    println!("10360 numeric formats + 1036 JSON numbers");
}

fn styles() {
    let mut x = 0x5d01;
    for i in 0..8192 {
        let w = random(&mut x) as u32 & [0xffffffff, 0xffffff, 0x337777, 0x111111][i % 4];
        let mut b = b"SPT1\x01".to_vec();
        b.extend(w.to_le_bytes());
        if i % 7 == 0 {
            b.truncate(i % 9);
        }
        let mut entries = [0; 65];
        let status = k::sw_style_decode(&b, (b.len() as u64) << 32, &mut entries).unwrap();
        match StylePresetTable::decode(&b) {
            Ok(t) => {
                assert_eq!(status, 0);
                assert_eq!(t.entries(), &entries[1..1 + entries[0] as usize]);
            }
            Err(e) => assert_eq!(status, e as u32 + 1),
        }
        let v = k::sw_unpack(w).unwrap();
        match StylePreset::unpack(w) {
            Ok(p) => assert_eq!(
                &v.to_le_bytes()[..6],
                &[p.surface, p.tone, p.emphasis, p.padding, p.gap, p.align]
            ),
            Err(_) => assert_eq!(v, u64::MAX),
        }
    }
    println!("8192 styles and tables");
}

fn span(p: usize, n: usize) -> u64 {
    (n as u64) << 32 | p as u64
}
fn events() {
    let mut x = 0x5d01;
    let mut b = vec![0; 70000];
    for i in 0..512 {
        let v = f64::from_bits(random(&mut x));
        let text: String = (0..i % 48)
            .map(|_| char::from((random(&mut x) % 128) as u8))
            .collect();
        let data = format!("vstr{text}");
        let mut f = [
            span(0, 1),
            0,
            v.to_bits(),
            span(1, 3),
            2,
            span(4, text.len()),
        ];
        let json = encode_widget_event_json(&[
            ("v", &ScalarValue::Number(v)),
            ("str", &ScalarValue::Str(text.clone())),
        ])
        .unwrap();
        let c = k::sw_event_json(data.as_bytes(), &f, &mut b).unwrap();
        assert_eq!(c.err, 0);
        assert_eq!(json.as_bytes(), &b[..c.p as usize]);
        f[3] = f[0];
        assert_eq!(
            k::sw_event_json(data.as_bytes(), &f, &mut b).unwrap().err,
            4
        );
        let mut frame = encode_length_prefixed_event(&text, &json).unwrap();
        let c = k::sw_event_encode(text.as_bytes(), json.as_bytes(), &mut b).unwrap();
        assert_eq!(c.err, 0);
        assert_eq!(frame, &b[..c.p as usize]);
        if i % 2 == 0 {
            let at = random(&mut x) as usize % frame.len();
            frame[at] ^= 255;
        }
        let mut pair = [0; 2];
        let e = k::sw_event_decode(&frame, &mut pair).unwrap();
        match decode_length_prefixed_event(&frame) {
            Ok((a, p)) => {
                assert_eq!(e, 0);
                assert_eq!(pair, [span(2, a.len()), span(6 + a.len(), p.len())]);
            }
            Err(err) => assert_eq!(e, err as u32 + 1),
        }
    }
    for n in [4095, 4096, 4097, 65536] {
        let s = "x".repeat(n);
        let c = k::sw_event_encode(b"a", s.as_bytes(), &mut b).unwrap();
        assert_eq!(
            c.err,
            encode_length_prefixed_event("a", &s)
                .err()
                .map_or(0, |e| e as u32 + 1)
        );
    }
    println!("512 JSON and event traces + 4 sizes");
}

fn bench() {
    let mut x = 0x5d01;
    let input: Vec<_> = (0..4096).map(|_| random(&mut x) as u8).collect();
    let run = |k_mode: bool| {
        let now = std::time::Instant::now();
        let mut h = 0u64;
        for _ in 0..4096 {
            let b = std::hint::black_box(&input);
            h = h.wrapping_add(if k_mode {
                k::sw_skeleton_id(b).unwrap()
            } else {
                compute_skeleton_id(b)
            });
        }
        (now.elapsed().as_nanos(), h)
    };
    for i in 0..3 {
        let a = run(i == 1);
        let b = run(i != 1);
        assert_eq!(a.1, b.1);
        let (r, k) = if i == 1 { (b, a) } else { (a, b) };
        println!("paired {i} rust_ns={} k_ns={} checksum={}", r.0, k.0, r.1);
    }
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        for line in status.lines().filter(|x| x.starts_with("VmHWM:")) {
            println!("paired_process {line}");
        }
    }
}

// Compare standalone evaluation at raw binary64 boundaries, including
// the expensive transcendental cases. Rust computes every expected value.
#[allow(dead_code)]
#[path = "adapter/tape.rs"]
mod tape;
fn eval_cases() {
    use FormulaExpr::*;
    let graph = WidgetCellGraph::build(vec![], vec![], vec![], vec![]).unwrap();
    let mut seed = 0x5d01;
    let mut count = 0;
    for i in 0..2048 {
        let x = f64::from_bits(random(&mut seed));
        let y = f64::from_bits(random(&mut seed));
        let lit = |v| Lit(ScalarValue::Number(v));
        for (f, args) in [
            (MathFn::Log, vec![lit(x.abs())]),
            (MathFn::Pow, vec![lit(x.abs()), lit(y)]),
            (MathFn::Mod, vec![lit(x), lit(y)]),
            (MathFn::Exp, vec![lit((i as f64 - 1024.) * 0.72)]),
            (MathFn::Pow, vec![lit(1. + i as f64 / 500.), lit(1.0 / 3.)]),
        ] {
            let expr = Math(f, args);
            let mut t = tape::Tape::default();
            t.expr(&expr);
            let expected = graph.eval(&expr).unwrap().as_number();
            let mut state = [0; 680];
            let a = k::sw_turn(
                21,
                0,
                &[],
                &[0; 4],
                &[],
                &t.words,
                k::SwTurn {
                    words: 1,
                    ..Default::default()
                },
                &mut state,
                &mut [],
                &mut [],
            )
            .unwrap();
            assert_eq!(a.err, 0);
            assert_eq!(
                format::canonical_f64(expected).to_bits(),
                state[2],
                "{expr:?} expected {expected} got {}",
                f64::from_bits(state[2])
            );
            count += 1;
        }
    }
    println!("{count} graph math evaluations");
}

// Standalone layout deliberately exceeds both wire bounds. These inputs
// cannot be transported as an encoded MathBox.
fn standalone() {
    let check_geometry = |actual: u64, expected: f32| {
        if expected.is_nan() {
            assert!(f32::from_bits(u32::try_from(actual).unwrap()).is_nan());
        } else {
            assert_eq!(actual, expected.to_bits() as u64);
        }
    };
    use exact_sdui_wire::math_layout::*;
    struct Custom;
    impl MathTextMeasurer for Custom {
        fn measure(&self, s: &str, f: f32, _: bool) -> GlyphMetrics {
            GlyphMetrics {
                width: f + s.len() as f32,
                ascent: 9.25,
                descent: 3.75,
            }
        }
    }
    let mut ast = MathBox::Row(vec![MathBox::Ident("λ".into()); 300]);
    let mut t = [0, 1].repeat(20);
    for _ in 0..20 {
        ast = MathBox::Row(vec![ast]);
    }
    t.extend([0, 300]);
    let mut metrics = vec![];
    for _ in 0..300 {
        t.extend([1, 2u64 << 32]);
        let m = Custom.measure("λ", 21., true);
        metrics.extend([m.width, m.ascent, m.descent].map(f32::to_bits))
    }
    let expected = layout_math(&ast, 21., true, &Custom);
    let mut text = vec![0; 600];
    let n = 12 * (t.len() + 1);
    let mut words = vec![0; n];
    let a = k::sw_layout_in(
        "λ".as_bytes(),
        &mut t,
        21f32.to_bits(),
        true,
        false,
        &metrics,
        &mut words,
        &mut text,
        &mut vec![0; n],
        &mut vec![0.; n],
        false,
    )
    .unwrap();
    assert_eq!(a.err, 0);
    assert_eq!(a.p as usize, 5 + 8 * expected.runs.len());
    for (i, v) in [expected.width, expected.height, expected.baseline]
        .into_iter()
        .enumerate()
    {
        check_geometry(words[i], v);
    }
    for (r, fields) in expected.runs.iter().zip(words[5..].chunks_exact(8)) {
        for (&actual, expected) in
            fields[..6]
                .iter()
                .zip([r.x, r.y, r.width, r.height, r.baseline_y, r.font_size_pt])
        {
            check_geometry(actual, expected);
        }
        assert_eq!(fields[6], r.bold as u64);
        let s = fields[7];
        assert_eq!(
            &text[s as u32 as usize..][..(s >> 32) as usize],
            r.text.as_bytes()
        );
    }
    println!("300 standalone runs with custom metrics");
}
