include!("timelines_reference.inc");
use laser_style as k;
struct Gen(u64);
impl Gen {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(2685821657736338717) as usize
    }
    fn pick<'a>(&mut self, a: &[&'a str]) -> &'a str {
        a[self.next() % a.len()]
    }
}
fn zero_signs() -> u32 {
    let a = std::hint::black_box(0.0_f64);
    let b = std::hint::black_box(-0.0_f64);
    [a.min(b), b.min(a), a.max(b), b.max(a)]
        .into_iter()
        .enumerate()
        .fold(0, |mask, (i, v)| {
            mask | ((v.is_sign_negative() as u32) << i)
        })
}
// NaN payloads can change in floating point arithmetic. Every other
// result, including each sign of zero, must agree bit for bit.
fn check_pair(got: [u64; 2], expected: [f64; 2], input: &[f64]) {
    for (bits, value) in got.into_iter().zip(expected) {
        if value.is_nan() {
            assert!(f64::from_bits(bits).is_nan(), "{input:?} {bits:x}");
        } else {
            assert_eq!(bits, value.to_bits(), "{input:?}");
        }
    }
}

fn geometry() -> usize {
    let mut count = 0;
    let values = [
        f64::NAN,
        f64::from_bits(0xfff8_0000_0000_0012),
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MAX,
        -f64::MAX,
        0.,
        -0.,
        1.,
        -1.,
    ];
    for x in values {
        for y in values {
            for key in [
                RangeName::Cover,
                RangeName::Contain,
                RangeName::Entry,
                RangeName::Exit,
                RangeName::EntryCrossing,
                RangeName::ExitCrossing,
            ] {
                let input = [x, y, 1., y, -1.];
                let mut got = [0; 2];
                assert!(k::ks_range_name_offsets(
                    key as u32 + 1,
                    zero_signs(),
                    &input.map(f64::to_bits),
                    &mut got
                )
                .unwrap());
                check_pair(got, key.offsets(x, y, 1., [y, -1.]), &input);
                count += 1;
            }
            for text in ["normal", "-10px 0%", "100% 20%", "1px 2px"] {
                let value = AnimationRange::parse(text).unwrap();
                let mut got = [0; 2];
                let basis = [x, y, 0., 0., 0., 0.];
                assert!(k::ks_animation_range_place(
                    &range(value),
                    &basis.map(f64::to_bits),
                    0,
                    zero_signs(),
                    &mut got
                )
                .unwrap());
                check_pair(got, value.place([x, y], |_| None), &basis);
                count += 1;
            }
        }
    }
    count
}

fn scalars() -> usize {
    let mut count = 0;
    for c in (0..=char::MAX as u32).filter_map(char::from_u32) {
        let input = format!("{c}auto{c}");
        let expected = AnimationTimeline::parse(&input).is_some();
        let mut words = [0; 5];
        let mut dst = [0; 16];
        let n = k::ks_time_read(
            k::ks_time_publish().unwrap(),
            1,
            input.as_bytes(),
            &mut words,
            &mut dst,
        )
        .unwrap();
        assert_eq!(n, if expected { 4 } else { -1 }, "{input:?}");
        if expected {
            assert_eq!(&dst[..4], b"auto");
        }
        count += 1;
    }
    count
}

fn main() {
    for key in [RangeName::Contain, RangeName::Entry, RangeName::Exit] {
        for mask in 0..32 {
            let input = std::array::from_fn(|i| if mask & (1 << i) == 0 { 0.0f64 } else { -0.0 });
            let [start, size, port, a, b] = input;
            let expected = key.offsets(start, size, port, [a, b]);
            let mut actual = [0; 2];
            assert!(k::ks_range_name_offsets(
                key as u32 + 1,
                zero_signs(),
                &input.map(f64::to_bits),
                &mut actual
            )
            .unwrap());
            assert_eq!(actual, expected.map(f64::to_bits), "{key:?} {input:?}");
        }
    }
    link();
    let session = k::ks_time_publish().unwrap();
    let mut rng = Gen(0x871965);
    let mut counts = [0usize; 10];
    let mut n = 0u64;
    let mut v = [0; 5];
    let mut dst = [0; 256];
    for i in 0..1_000_000usize {
        n += 1;
        let space = rng.pick(&[" ", "\t", "\u{b}", "\u{a0}", "\r\n", "  ", "", " "]);
        let axis = rng.pick(&[
            "", "block", "INLINE", "x", "Y", "root", "nearest", "none", "self", "inline y", "all",
        ]);
        let side = rng.pick(&[
            "0",
            "0%",
            "-0%",
            "100%",
            "-.5px",
            "AUTO",
            "1.0PX",
            "10.",
            "1e-30",
            "4px",
            "-2%",
            "nan",
            "-inf",
            "auto auto",
            "1e38",
            "1e309",
            "normal",
        ]);
        let second = rng.pick(&[
            "", " ", "100%", "10px", side, axis, "AUTO", "-0", "50% 0", "1e",
        ]);
        let mut name = rng
            .pick(&[
                "--", "--x", "--A_3", "--a", "--a,--b", "---", "--a b", "--a, --a", "none", "ALL",
                "auto", "--ü", "--0", "", "--🎈",
            ])
            .to_string();
        if i % 65536 == 1 {
            name = "--".to_string() + &"a".repeat(4096)
        }
        let phase = rng.pick(&[
            "",
            "cover",
            "contain",
            "Exit",
            "ENTRY",
            "exit-crossing",
            "entry-crossing",
            "normal",
            side,
        ]);
        let list = match rng.next() % 4 {
            0 => format!("{axis}{space}{side}{space}{second}"),
            1 => format!("{side} {axis}"),
            2 => axis.into(),
            _ => String::new(),
        };
        let func = rng.pick(&[
            "view",
            "scroll",
            "SCROLL",
            "view ",
            "scroll\n",
            "v",
            "view(calc",
        ]);
        let anon = format!("{func}({list})");
        let clock = format!(
            "-exact-clock({space}{}{space})",
            rng.pick(&["abc", "a-1", "a b", "--z", "_test", "0z", "", "p)", "Z", "É"])
        );
        let animation = rng.pick(&[&name, &clock, &anon, &anon, "auto"]);
        let scope = if rng.next() % 2 == 0 {
            format!("{name},{space}--u")
        } else {
            name.clone()
        };
        let inputs = [
            format!("{name}{space}{axis}"),
            animation.into(),
            scope,
            name,
            format!("{phase}{space}{side} {second}"),
            format!("{side}{space}{second}"),
            anon,
        ];
        for (m, mut s) in inputs.into_iter().enumerate() {
            let mode = m as u32;
            match i % 19 {
                0 => s.push((i as u8) as char),
                1 => s.insert(0, (i % 32) as u8 as char),
                2 => {
                    let index = rng.next() % (s.len() + 1);
                    if s.is_char_boundary(index) {
                        s.truncate(index)
                    }
                }
                3 => s = format!("{space}{s}{space}"),
                4 => s.make_ascii_uppercase(),
                5 => s.insert(0, '('),
                6 => s.push(')'),
                _ => {}
            }
            if mode == 1 {
                let stored = AnimationTimeline(Some(s.clone()));
                let span = k::ks_animation_timeline_clock(s.as_bytes()).unwrap();
                let clock =
                    (span.count != 0).then(|| &s[span.first as usize..][..span.count as usize]);
                assert_eq!(clock, stored.clock(), "clock {i} {s:?}");
                counts[7] += clock.is_some() as usize;
                let named = k::ks_animation_timeline_name(s.as_bytes()).unwrap();
                assert_eq!(named.then_some(s.as_str()), stored.name(), "name {i} {s:?}");
                counts[8] += named as usize;
            }
            if mode == 2 {
                let stored = TimelineScope::Names(s.clone());
                let query = ["--a", "--u", "", "--x", "--", "--0", &s][i % 7];
                let found = k::ks_timeline_scope_scopes(2, s.as_bytes(), query.as_bytes()).unwrap();
                assert_eq!(found, stored.scopes(query), "scope {i} {s:?} {query:?}");
                counts[9] += found as usize;
            }
            let expected = parse(mode, &s);
            let used = k::ks_time_read(session, mode, s.as_bytes(), &mut v, &mut dst).unwrap();
            let actual = if used == -1 {
                None
            } else if used < -1 {
                let mut big = vec![0; usize::try_from(u32::try_from(-2 - used).unwrap()).unwrap()];
                assert_eq!(
                    k::ks_time_read(session, mode, s.as_bytes(), &mut v, &mut big).unwrap(),
                    i64::try_from(big.len()).unwrap()
                );
                Some((v, String::from_utf8(big).unwrap()))
            } else {
                Some((
                    v,
                    std::str::from_utf8(&dst[..usize::try_from(used).unwrap()])
                        .unwrap()
                        .to_owned(),
                ))
            };
            assert_eq!(actual, expected, "case {i} mode {mode} s={s:?}");
            counts[m] += actual.is_some() as usize;
            if i < 256 && std::str::from_utf8(&[i as u8]).is_err() {
                assert_eq!(
                    k::ks_time_read(session, mode, &[i as u8], &mut v, &mut dst).unwrap(),
                    -1
                );
            }
        }
    }
    println!("{n} {} {} {counts:?}", geometry(), scalars());
}
