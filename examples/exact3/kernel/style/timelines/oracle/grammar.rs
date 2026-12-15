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
            let used = k::ks_timeline_parse(mode, s.as_bytes(), true, &mut v, &mut dst).unwrap();
            let actual = if used == -1 {
                None
            } else if used < -1 {
                let mut big = vec![0; (-2 - used) as usize];
                assert_eq!(
                    k::ks_timeline_parse(mode, s.as_bytes(), true, &mut v, &mut big).unwrap(),
                    big.len() as i64
                );
                Some((v, String::from_utf8(big).unwrap()))
            } else {
                Some((
                    v,
                    std::str::from_utf8(&dst[..used as usize])
                        .unwrap()
                        .to_owned(),
                ))
            };
            assert_eq!(actual, expected, "case {i} mode {mode} s={s:?}");
            counts[m] += actual.is_some() as usize;
            if i < 256 && std::str::from_utf8(&[i as u8]).is_err() {
                assert_eq!(
                    k::ks_timeline_parse(mode, &[i as u8], true, &mut v, &mut dst).unwrap(),
                    -1
                );
            }
        }
    }
    println!("{n} {counts:?}");
}
