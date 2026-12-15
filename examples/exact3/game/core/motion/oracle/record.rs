include!("inputs.rs");

fn push<const N: usize>(rows: &mut Vec<u8>, values: [u32; N]) {
    for word in values {
        rows.extend(word.to_le_bytes());
    }
}

fn sample(rows: &mut Vec<u8>, c: Case, a: f32, b: f32, x: u32, y: u32) {
    let ((tl, th), (sl, sh)) = (words(c.tick), words(c.start));
    let (bits, k) = (u32::from(c.phase.bits()), c.curve as u32);
    let f = sampling::exact_track_fraction(tl, th, c.at, sl, sh, bits, c.ticks, k, c.full);
    let n = sampling::exact_track_f32(a, b, f, k);
    let col = sampling::exact_track_colour(x, y, f, k);
    push(
        rows,
        [
            tl,
            th,
            c.at.to_bits(),
            sl,
            sh,
            bits,
            c.ticks,
            k,
            c.full as u32,
            a.to_bits(),
            b.to_bits(),
            x,
            y,
            f.to_bits(),
            n.to_bits(),
            col,
        ],
    );
}

fn main() {
    let mut rows = Vec::new();
    for start in STARTS.map(Tick) {
        for tick in DURATIONS.iter().flat_map(|&n| cases(start, n)) {
            let ((tl, th), (sl, sh)) = (words(tick), words(start));
            let started = sampling::exact_track_started(tl, th, sl, sh);
            let past = started && sampling::exact_track_past(tl, th, sl, sh);
            let ticks = sampling::exact_track_ticks(tl, sl);
            push(
                &mut rows,
                [tl, th, sl, sh, started as u32, past as u32, ticks],
            );
        }
    }
    std::fs::write("words.bin", rows).unwrap();
    std::fs::write("sampling.wgsl", sampling::TEXT).unwrap();

    let mut rows = Vec::new();
    for c in every_case() {
        assert_eq!(by_words_values(0, &c), by_track(0, &c));
        sample(
            &mut rows,
            c,
            VALUE,
            TARGET,
            u32::from_le_bytes(COLOUR),
            u32::from_le_bytes(COLOUR_TARGET),
        );
    }
    for curve in CURVES {
        for tick in 0..20 {
            for at in [0.0, 0.3, 0.7] {
                sample(
                    &mut rows,
                    Case {
                        start: Tick(4),
                        ticks: 9,
                        phase: Phase::from_bits(0x4000),
                        curve,
                        tick: Tick(tick),
                        at,
                        full: false,
                    },
                    0.,
                    1.,
                    0xff1e140a,
                    0xff6300fa,
                );
            }
        }
        for tick in [0, 1, 2, u32::MAX as u64] {
            for at in [0., 1. / 800., 0.5, 1.] {
                sample(
                    &mut rows,
                    Case {
                        start: Tick(0),
                        ticks: 2,
                        phase: Phase::ZERO,
                        curve,
                        tick: Tick(tick),
                        at,
                        full: true,
                    },
                    -f32::MAX,
                    if tick == 0 { 1.0e37 } else { f32::MAX },
                    0,
                    0xffffffff,
                );
            }
        }
    }
    let mut seed = 0x6a09e667u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    for _ in 0..1024 {
        let start = Tick(u64::from(next()) | (u64::from(next() >> 1) << 32));
        let ticks = next();
        let c = Case {
            start,
            ticks,
            phase: Phase::from_bits(next() as u16),
            curve: CURVES[next() as usize % 5],
            tick: Tick(start.0 + u64::from(next())),
            at: (next() >> 8) as f32 / 16777216.,
            full: next() >> 31 == 1,
        };
        sample(
            &mut rows,
            c,
            next() as f32,
            -(next() as f32),
            next(),
            next(),
        );
    }
    std::fs::write("sample.bin", rows).unwrap();
    let mut rows = Vec::new();
    for k in [0, 1, 2, 3, 4, 5, u32::MAX] {
        for t in (0..64)
            .map(|i| (i as f32 - 8.) / 47.)
            .chain([-0.5, 0., 0.3, 0.5, 1., 1.5, -0.0, 0.25])
        {
            let whole = next();
            let part = next() & 65535;
            push(
                &mut rows,
                [
                    k,
                    t.to_bits(),
                    sampling::exact_track_ease(k, t).to_bits(),
                    whole,
                    part,
                    sampling::exact_track_units(whole, part).to_bits(),
                    sampling::exact_track_f32(3., -4., t, k).to_bits(),
                    sampling::exact_track_colour(42, u32::MAX, t, k),
                ],
            );
        }
    }
    std::fs::write("ease.bin", rows).unwrap();
    let mut channels = Vec::new();
    for a in 0..=255u8 {
        for b in 0..=255u8 {
            for t in [0., 0.5, 1.] {
                channels.push(a.lerp(b, t));
            }
        }
    }
    std::fs::write("channel.bin", channels).unwrap();
    let mut rows = Vec::new();
    for i in 0..=1024 {
        let t = i as f32 / 1024.;
        push(
            &mut rows,
            [
                mix::exact_colour(0xff80fa03, 0xff8107c8, t),
                u32::from(255u8.lerp(255, t)),
            ],
        );
    }
    std::fs::write("mix.bin", rows).unwrap();
}
