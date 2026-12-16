include!("colors_reference.inc");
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
fn candidate(mode: u32, s: &[u8], decl: &[u8]) -> Option<(Words, String)> {
    let mut v = [0; 14];
    if mode <= 1 {
        let n = if mode == 0 {
            k::ks_color_parse(s)
        } else {
            k::ks_color_parse_hex(s)
        }
        .unwrap();
        if n == 0 {
            return None;
        }
        v[0] = n as u32 as u64;
        return Some((v, String::new()));
    }
    let mut tmp = vec![0; s.len()];
    let mut dst = vec![0; 64];
    let mut run = |dst: &mut [u8]| {
        if mode == 4 {
            k::ks_profile_parse(s, decl, false, &mut tmp, &mut v, dst).unwrap()
        } else {
            k::ks_wide_parse(s, mode == 3, &mut v, dst).unwrap()
        }
    };
    let mut n = run(&mut dst);
    if n == -1 {
        return None;
    }
    if n < -1 {
        dst.resize(usize::try_from(-2 - n).unwrap(), 0);
        n = run(&mut dst);
        assert_eq!(n, dst.len() as i64)
    }
    dst.truncate(usize::try_from(n).unwrap());
    if mode != 4 {
        v[11] = k::ks_wide_clip(&v[1..6]).unwrap() as u64;
        if v[0] & 1 != 0 {
            v[12] = k::ks_wide_clip(&v[6..11]).unwrap() as u64
        }
    }
    Some((v, String::from_utf8(dst).unwrap()))
}
// Only the IEEE output lanes admit NaN equivalence. Compare all
// non-NaNs, including the sign bit of zero, without conversion.
fn comparable(mode: u32, mut answer: Option<(Words, String)>) -> Option<(Words, String)> {
    if let Some((v, _)) = &mut answer {
        if mode == 2 || mode == 3 {
            for index in [1, 2, 3, 4, 6, 7, 8, 9] {
                if f64::from_bits(v[index]).is_nan() {
                    v[index] = f64::NAN.to_bits();
                }
            }
        } else if mode == 4 {
            for lane in &mut v[2..7] {
                if f32::from_bits(u32::try_from(*lane).unwrap()).is_nan() {
                    *lane = u64::from(f32::NAN.to_bits());
                }
            }
        }
    }
    answer
}
fn window(s: &str, i: usize, profile: bool) {
    let split = s.floor_char_boundary(i % (s.len() + 1));
    let mut state = [0; 3];
    for part in [&s[..split], &s[split..]] {
        assert!(k::ks_color_window(profile, part.as_bytes(), &mut state).unwrap());
    }
    let stock = if profile {
        s.trim_matches([' ', '\t', '\n', '\r', '\x0c'].as_slice())
    } else {
        s.trim()
    };
    assert_eq!(state[0], s.len() as u64);
    assert_eq!(&s[state[1] as usize..state[2] as usize], stock, "window {i} {split} {s:?}");
}
fn main() {
    let _scope = scope();
    assert!(!k::ks_declare(b"", b"", b"", &mut [0; 4], &mut [], &mut []).unwrap());
    let mut frames = [k::KsProfileFrame::default(); 2];
    let mut cursors = [0; 3];
    let guard = k::ks_scope_open(7, b"", b"", &[], &mut cursors, &mut frames, &mut [], &mut []).unwrap();
    assert_eq!((guard.previous, guard.thread, cursors), (0, 7, [1, 0, 0]));
    let holder = w::Holder::new();
    let decl = ["--Brand", "--Brand", "--b", "--dci-p3"]
        .into_iter()
        .flat_map(|s| (u32::try_from(s.len()).unwrap()).to_le_bytes().into_iter().chain(s.bytes()))
        .collect::<Vec<_>>();
    let mut g = Gen(0x336587);
    let mut ok = [0usize; 5];
    let mut n = 0;
    for i in 0..1_000_000usize {
        let a = g.pick(&[
            ".25", "1", "0", "1e-1", "none", "-5%", "50%", "1e500", "45deg", "3.", "256", ".5%",
        ]);
        let b = g.pick(&["1", "33%", "0.1", "0", "20%", "none", ""]);
        let c = g.pick(&["0", "50%", "1", "none", "-1.5", "2e-1"]);
        let sep = g.pick(&[" ", " ", "  ", "\n", "\t", ", ", "\r\n", "\u{a0}", ""]);
        let alpha = g.pick(&["", " / .5", " / 25%", " / none", " / 2", " / ", ""]);
        let modern = g.pick(&["lab", "LCH", "oklab", "oklch", "color", "hsl", "rgb", "hwb"]);
        let space = g.pick(&[
            "display-p3",
            "srgb",
            "rec2020",
            "xyz",
            "rec2100-hlg",
            "not-a-space",
        ]);
        let plain = g.pick(&[
            "black",
            "Red",
            "TRANSPARENT",
            "currentColor",
            "orange",
            "ALICEblue",
            "no",
            "rgb(5.5 0 0)",
            "hsl(0 0% 50%)",
            "lab(70 18 0)",
        ]);
        let legacy = g.pick(&["rgb", "rgbA", "hsl", "HSLA", "hwb", "RGB", "rgba ", ""]);
        let base = format!("{legacy}({a}{sep}{b}{sep}{c}{alpha})");
        let big = if modern == "color" {
            format!("color({space} {a}{sep}{b} {c}{alpha})")
        } else {
            format!("{modern}({a}{sep}{b}{sep}{c}{alpha})")
        };
        let hex = format!("#{:08x}", g.next() as u32);
        let hex = &hex[..g.next() % 10];
        let me = g.pick(&[&base, &big, plain, hex]);
        let other = g.pick(&[&big, &base, plain, hex, "light-dark(black,white)"]);
        let pair = format!("light-dark({me},{sep}{other})");
        let name = g.pick(&[
            "--Brand",
            "--brand",
            "--b",
            "--dci-p3",
            "--GRAY-LINEAR",
            "--rec709",
            "--Missing",
        ]);
        let parts = g.pick(&[
            "0 1 .5",
            "1",
            "100%",
            "2 3 4 5",
            "none",
            "1 2",
            "1 2 3 4 5",
            "1e500",
        ]);
        let prof = format!("color({name}{sep}{parts}{alpha})");
        let forms = [
            g.pick(&[&base, plain, hex, &big]),
            hex,
            g.pick(&[&big, &pair, plain]),
            g.pick(&[&base, &pair, plain]),
            &prof,
        ];
        for (m, t) in forms.into_iter().enumerate() {
            let mut s = t.to_owned();
            match i % 23 {
                0 => s.push((i as u8) as char),
                1 => s.insert(0, (i % 32) as u8 as char),
                2 => {
                    let p = g.next() % (s.len() + 1);
                    if s.is_char_boundary(p) {
                        s.truncate(p)
                    }
                }
                3 => s = format!("{sep}{s}{sep}"),
                4 => s.make_ascii_uppercase(),
                5 => s.push(')'),
                _ => {}
            }
            if i % 65536 == 0 {
                s = " ".repeat(4096) + &s
            }
            let mode = m as u32;
            if m == 0 || m == 4 {
                window(&s, i, m == 4);
            }
            let expected = parse(mode, &s);
            let actual = candidate(mode, s.as_bytes(), &decl);
            ok[m] += actual.is_some() as usize;
            assert_eq!(comparable(mode, actual), comparable(mode, expected), "case {i} mode {m} input {s:?}");
            if (128..256).contains(&i) {
                assert_eq!(candidate(mode, &[i as u8], &decl), None)
            }
        }
        if i % 128 == 0 {
            holder.publish(w::WideMark::default())
        }
        n += 1;
    }
    let (linear, clips) = floats(&mut g, n);
    println!("{n} {linear} {clips} {ok:?}")
}

// Exercise each independent parameter, including NaN payloads and
// non-normal inputs that cannot be spelled in a CSS component.
fn floats(g: &mut Gen, n: usize) -> (usize, usize) {
    use exact_color::Space::*;
    let mut checks = 0;
    let mut clips = 0;
    for i in 0..n {
        let mut bits = [0u64; 4];
        for x in &mut bits {
            *x = g.next() as u64;
        }
        let c = [bits[0], bits[1], bits[2]].map(f64::from_bits);
        let a = f64::from_bits(bits[3]);
        let actual = k::ks_color_from_linear_srgb(bits[0], bits[1], bits[2], bits[3]).unwrap();
        let expected = exact_kernel_style::style::probe_linear(c, a).0;
        assert_eq!(actual, expected, "linear {i} {bits:x?}");
        checks += 1;
    }
    for lane in 0..4 {
        for value in [
            -0.0,
            0.0,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NAN,
            f64::from_bits(1),
            f64::from_bits(0x8000000000000001),
            f64::from_bits(0xfff8000000000001),
        ] {
            let mut vars = [0.25, 0.5, 0.75, 0.5];
            vars[lane] = value;
            let [x, y, z, a] = vars;
            let [r, g, b, t] = vars.map(f64::to_bits);
            assert_eq!(
                k::ks_color_from_linear_srgb(r, g, b, t).unwrap(),
                exact_kernel_style::style::probe_linear([x, y, z], a).0,
                "linear edge {vars:?}"
            );
            checks += 1;
            for space in [
                Srgb,
                SrgbLinear,
                DisplayP3,
                DisplayP3Linear,
                A98Rgb,
                ProphotoRgb,
                Rec2020,
                XyzD50,
                XyzD65,
                Lab,
                Lch,
                Oklab,
                Oklch,
                Rec2100Pq,
                Rec2100Hlg,
                Rec2100Linear,
                Hsl,
                Hwb,
            ] {
                let half = Wide {
                    space,
                    c: [x, y, z],
                    alpha: a,
                    missing: [false; 4],
                };
                let pixel = half.srgb8();
                let expected =
                    Color::rgba(pixel.r, pixel.g, pixel.b, (pixel.a * 255.).round() as u8).0;
                let actual = k::ks_wide_clip(&[r, g, b, t, space as u64]).unwrap();
                assert_eq!(actual, expected, "clip {space:?} lane {lane} {vars:?}");
                clips += 1;
            }
        }
    }
    (checks, clips)
}
