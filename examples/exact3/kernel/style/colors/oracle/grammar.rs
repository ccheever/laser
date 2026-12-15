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
        dst.resize((-2 - n) as usize, 0);
        n = run(&mut dst);
        assert_eq!(n, dst.len() as i64)
    }
    dst.truncate(n as usize);
    if mode != 4 {
        v[11] = k::ks_wide_clip(&v[1..6]).unwrap() as u64;
        if v[0] & 1 != 0 {
            v[12] = k::ks_wide_clip(&v[6..11]).unwrap() as u64
        }
    }
    Some((v, String::from_utf8(dst).unwrap()))
}
fn main() {
    let _scope = scope();
    let holder = w::Holder::new();
    let decl = ["--Brand", "--Brand", "--b", "--dci-p3"]
        .into_iter()
        .flat_map(|s| (s.len() as u32).to_le_bytes().into_iter().chain(s.bytes()))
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
            let expected = parse(mode, &s);
            let actual = candidate(mode, s.as_bytes(), &decl);
            assert_eq!(actual, expected, "case {i} mode {m} input {s:?}");
            ok[m] += actual.is_some() as usize;
            if (128..256).contains(&i) {
                assert_eq!(candidate(mode, &[i as u8], &decl), None)
            }
        }
        if i % 128 == 0 {
            holder.publish(w::WideMark::default())
        }
        n += 1;
    }
    println!("{n} {ok:?}")
}
