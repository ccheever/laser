include!("timelines_reference.inc");
use std::cell::Cell;
fn emit(mode: u32, status: u32, s: &str, t: &str, v: [u64; 14]) {
    print!("timelines ");
    for b in [
        mode,
        status,
        u32::try_from(s.len()).unwrap(),
        u32::try_from(t.len()).unwrap(),
    ]
    .into_iter()
    .flat_map(u32::to_le_bytes)
    .chain(v.into_iter().flat_map(u64::to_le_bytes))
    .chain(s.bytes())
    .chain(t.bytes())
    {
        print!("{b:02x}")
    }
    println!();
}
fn parse_unlinked_anonymous(text: &str) -> ([u64; 5], String) {
    let stored = AnimationTimeline(Some(text.to_owned()));
    (anon(stored.anonymous().unwrap()), stored.css())
}

fn main() {
    for (mode, s) in ["--a", "auto", "all", "none", "normal", "auto"]
        .into_iter()
        .enumerate()
    {
        assert_eq!(parse(mode as u32, s), None);
        emit(mode as u32, 2, s, "", [0; 14]);
    }
    assert!(!is_linked());
    let (v, css) = parse_unlinked_anonymous("scroll(root x)");
    let mut data = [0; 14];
    data[..5].copy_from_slice(&v);
    emit(6, 3, "scroll(root x)", &css, data);
    link();
    link();
    assert!(is_linked());
    // The default and a stored literal can print identically.
    assert_eq!(AnimationTimeline::parse("auto"), Some(AnimationTimeline(None)));
    assert_eq!(TimelineName::parse("none"), Some(TimelineName(None)));
    for s in include_str!("timelines_cases.inc").lines().chain([
        " --a,--b ",
        " -exact-clock( Pending ) ",
        "view( 0 -0) ",
    ]) {
        for mode in 0..7 {
            let mut data = [0; 14];
            let Some((v, css)) = parse(mode, s) else {
                emit(mode, 0, s, "", data);
                continue;
            };
            data[..5].copy_from_slice(&v);
            if mode == 2 {
                let scope = TimelineScope::parse(s).unwrap();
                for (i, name) in ["--a", "--b", "--X", "", "--"].into_iter().enumerate() {
                    data[i + 5] = scope.scopes(name) as u64
                }
            }
            if mode == 4 {
                let r = AnimationRange::parse(s).unwrap();
                data[5] = r.lengths().is_some() as u64;
                data[6] = r.is_finite() as u64;
                let sequence = Cell::new(0usize);
                let names = Cell::new([0; 2]);
                let placed = r.place([100., 300.], |n| {
                    let i = sequence.get();
                    let mut a = names.get();
                    a[i] = n as u64 + 1;
                    names.set(a);
                    sequence.set(i + 1);
                    if matches!(n, RangeName::Cover | RangeName::ExitCrossing) {
                        None
                    } else if i == 0 {
                        Some([250., 300.])
                    } else {
                        Some([100., 150.])
                    }
                });
                data[7] = sequence.get() as u64;
                data[8..10].copy_from_slice(&placed.map(f64::to_bits));
                data[10..12].copy_from_slice(&names.get());
                if let Some(edges) = r.0 {
                    data[12..]
                        .copy_from_slice(&edges.map(|e| e.offset.along(100., 300.).to_bits()));
                }
            }
            if mode == 5 {
                data[6] = ViewTimelineInset::parse(s).unwrap().is_finite() as u64
            }
            emit(mode, 1, s, &css, data);
        }
        let t = AnimationTimeline(Some(s.to_string()));
        let mut data = [0; 14];
        data[0] = t.name().is_some() as u64;
        emit(7, 1, s, t.clock().unwrap_or(""), data);
    }
    for (i, key) in [
        RangeName::Cover,
        RangeName::Contain,
        RangeName::Entry,
        RangeName::Exit,
        RangeName::EntryCrossing,
        RangeName::ExitCrossing,
    ]
    .into_iter()
    .enumerate()
    {
        for input in [
            [400., 100., 300., 10., 20.],
            [400., 500., 300., 0., 0.],
            [100., 300., 300., -1., 1.],
            [-20., 2., 0., 20., -30.],
            [0., 0., 0., 0., 0.],
        ] {
            let [start, size, port, a, b] = input;
            let answer = key.offsets(start, size, port, [a, b]);
            let mut v = [0; 14];
            v[..5].copy_from_slice(&input.map(f64::to_bits));
            v[5..7].copy_from_slice(&answer.map(f64::to_bits));
            emit(8, 1 + i as u32, key.name(), "", v);
        }
    }
    for axis in TimelineAxis::ALL {
        let mut v = [0; 14];
        v[0] = axis as u64;
        emit(9, reads_x(axis) as u32, "", "", v)
    }
    emit(13, 1, CLOCK_FUNCTION.0, CLOCK_FUNCTION.1, [0; 14]);
    for text in [
        "normal",
        "10% 50px",
        "exit",
        "10px 10px",
        "exit -100% exit 0%",
        "contain 50%",
        "50px 10%",
        "exit entry",
        "80% 20%",
    ] {
        let r = AnimationRange::parse(text).unwrap();
        let result = r.place([100., 300.], |key| match key {
            RangeName::Exit => Some([250., 300.]),
            RangeName::Entry => Some([100., 150.]),
            _ => None,
        });
        let mut v = [0; 14];
        v[..5].copy_from_slice(&range(r));
        v[5..7].copy_from_slice(&result.map(f64::to_bits));
        emit(12, 1, text, "", v);
    }
    for x in [
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
        f32::MAX,
        f32::MIN,
        0.,
        -0.,
    ] {
        for other in [Offset::Px(x), Offset::Percent(x)] {
            for side in [0, 1] {
                let mut i = ViewTimelineInset::default();
                i.0[side] = Some(other);
                let mut v = [0; 14];
                v[3..5].copy_from_slice(&inset(i));
                emit(10, i.is_finite() as u32, "", &i.css(), v);
                let mut e = [RangeEdge::START, RangeEdge::END];
                e[side].offset = other;
                let r = AnimationRange(Some(e));
                v[..5].copy_from_slice(&range(r));
                emit(11, r.is_finite() as u32, "", &r.css(), v);
            }
        }
    }
}
