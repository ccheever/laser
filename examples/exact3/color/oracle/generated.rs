// The Rust functions taking &str cannot be called on ill-formed UTF-8.
// Test the byte boundary separately, then compare every valid input.
use super::*;

struct Stream(u64);
impl Stream {
    fn index(&mut self, n: usize) -> usize {
        ((draw(&mut self.0) >> 32) as usize) % n
    }
    fn word<'a>(&mut self, words: &[&'a str]) -> &'a str {
        words[self.index(words.len())]
    }
    fn case(&mut self, word: &str) -> String {
        let mask = draw(&mut self.0);
        word.chars()
            .enumerate()
            .map(|(i, c)| {
                if mask >> (i % 64) & 1 == 1 {
                    c.to_ascii_uppercase()
                } else {
                    c
                }
            })
            .collect()
    }
    fn number(&mut self) -> String {
        let sign = self.word(&["", "", "+", "-"]);
        let n = self.index(1_000_000);
        match self.index(8) {
            0 => self
                .word(&[
                    "", ".", "1.", "1e", "0e+", "-.e", "1e2e3", "1-2", "NaN", "inf", "-0",
                    "5e-324", "1e309",
                ])
                .into(),
            1 => format!("{sign}.{n}"),
            2 => format!("{sign}{n}.{:06}", self.index(1_000_000)),
            3 => format!("{sign}{n}E+{}", self.index(310)),
            4 => format!("{sign}{n}e-{}", self.index(340)),
            _ => format!("{sign}{n}"),
        }
    }
    fn channel(&mut self) -> String {
        match self.index(9) {
            0 => self
                .word(&[
                    "", "none", "NONE", "-0", "0%", "100%", "1", "1e", "5.", "0.25", "1px",
                ])
                .into(),
            1 => format!(
                "{}{}",
                self.number(),
                self.word(&["deg", "GrAd", "turn", "rad"])
            ),
            2 | 3 => format!("{}%", self.number()),
            _ => self.number(),
        }
    }
    fn css(&mut self, name: &str, profile: &str) -> String {
        let function = self.word(&[
            "rgb", "rgba", "hsla", "hsl", "hwb", "lab", "lch", "oklab", "oklch", "color",
        ]);
        let sep = self.word(&[" ", " ", "\n", "\t", " \r\x0c", ",", ", ", " / "]);
        let [x, y, z, a] = std::array::from_fn(|_| self.channel());
        let alpha = self.word(&["", " / ", "/", " ", ","]);
        let tail = if alpha.is_empty() {
            String::new()
        } else {
            format!("{alpha}{a}")
        };
        let space = SPACES[self.index(SPACES.len())].name();
        let mut s = match self.index(16) {
            0 => format!("#{:0width$x}", self.index(1 << 24), width = self.index(10)),
            1 => name.to_owned(),
            2 => format!("color({space} {x} {y} {z}{tail})"),
            3 => format!("color({profile} {x} {y} {z} {a} / 50%)"),
            4 => format!("color(--{name} {x}{sep}{y}{tail})"),
            5 => format!("color({profile} {x} {y} {z}{tail})"),
            6 => format!("{} ({x} {y} {z})", self.case(function)),
            7 => format!("{function}(rgb({x},{y},{z}) {a})"),
            8 => format!("{function}({x},{y},{z},{a})"),
            9 => format!("{function}({x} {y} {z} {a})"),
            _ => format!("{}({x}{sep}{y}{sep}{z}{tail})", self.case(function)),
        };
        match self.index(15) {
            0 => s.push(char::from(self.index(256) as u8)),
            1 => {
                s.pop();
            }
            2 => s = format!("\n\t{s}\x0c\r"),
            3 => s.insert(0, '\0'),
            _ => {}
        }
        s
    }
}

fn invalid(bytes: &[u8]) {
    let mut scratch = vec![0; bytes.len() + 8];
    assert_eq!(k::color_parse(bytes).unwrap().tag, 0, "{bytes:?}");
    assert_eq!(
        k::color_refusal(bytes, &mut scratch).unwrap(),
        0,
        "{bytes:?}"
    );
    assert_eq!(
        k::color_parse_profiled(bytes, &mut scratch).unwrap().count,
        0,
        "{bytes:?}"
    );
    assert_eq!(k::color_named(bytes).unwrap(), 0, "{bytes:?}");
    assert_ne!(k::color_number_probe(bytes).unwrap().status, 0, "{bytes:?}");
    for i in 0..4 {
        let mut w: [&[u8]; 4] = [b"in", b"hsl", b"longer", b"hue"];
        w[i] = bytes;
        assert_eq!(
            k::color_interpolation(w[0], w[1], w[2], w[3]).unwrap(),
            0,
            "{bytes:?}"
        );
    }
}

fn interpolation(words: &[&str]) {
    let [a, b, c, d] = [0, 1, 2, 3].map(|i| words.get(i).unwrap_or(&"").as_bytes());
    let got = k::color_interpolation(a, b, c, d).unwrap();
    let expected = Interpolation::parse(words).map_or(0, |(v, n)| {
        v.space.own() as u32 | ((v.hue as u32) << 5) | ((n as u32) << 8)
    });
    assert_eq!(got, expected, "{words:?}");
}

fn check_number(s: &str) {
    let got = k::color_number_probe(s.as_bytes()).unwrap();
    assert_eq!(
        (got.status == 0).then_some(got.bits),
        private::number(s).map(bits),
        "{s:?}"
    );
}

fn limits() {
    for len in [
        0, 1, 20, 21, 127, 128, 255, 256, 767, 768, 769, 1024, 65536, 1_000_000,
    ] {
        let name = "A".repeat(len);
        compare_text(&format!("color(--{name} 1 2 3 4 / .5)"));
        compare_text(&format!("rgb({}1,2,3)", " ".repeat(len)));
        compare_text(&format!("rgb({}1 2 3{})", "(".repeat(len), ")".repeat(len)));
        interpolation(&["in", "hsl", &name, "hue"]);
        check_number(&format!("1.{}1", "0".repeat(len)));
    }
}

pub fn check(n: usize) {
    limits();
    let mut rng = Stream(0x5eeda11c);
    let names: Vec<_> = include_str!("names.txt").lines().collect();
    let mut bad = 0;
    let mut tags = 0;
    for byte in 0..=255u8 {
        let bytes = [b'r', b'g', b'b', b'(', byte, b' ', b'0', b' ', b'0', b')'];
        match std::str::from_utf8(&bytes) {
            Ok(s) => compare_text(s),
            Err(_) => {
                invalid(&bytes);
                bad += 1;
            }
        }
        tags += 1;
    }
    for bytes in [
        &b"\xc0\x80"[..],
        b"\xed\xa0\x80",
        b"\xf4\x90\x80\x80",
        b"\xe2\x82",
    ] {
        invalid(bytes);
        bad += 1;
    }
    let mut matched = 0;
    for _ in 0..n {
        let key = rng.word(&names);
        let mut name = rng.case(key);
        match rng.index(6) {
            0 => name.push_str("é"),
            1 => name.push(char::from(rng.index(128) as u8)),
            2 => name.push_str(&rng.index(1000000).to_string()),
            _ => {}
        }
        let expected = named::named(&name).map_or(0, |[r, g, b]| u32::from_be_bytes([1, r, g, b]));
        assert_eq!(
            k::color_named(name.as_bytes()).unwrap(),
            expected,
            "{name:?}"
        );
        check_number(&rng.number());
        let profile = PROFILES[rng.index(PROFILES.len())].0;
        let profile = rng.case(profile);
        let s = rng.css(&name, &profile);
        compare_text(&s);
        let first = rng.word(&["in", "in", "in", "on", "", "\n", "in"]);
        let space = match rng.index(6) {
            0 => rng.word(&["xyz", "hsla", "rgba", "rgb", "", "xYz-D50"]),
            1 => &name,
            _ => MIX[rng.index(MIX.len())].own().name(),
        };
        let method = rng.word(&["shorter", "longer", "increasing", "decreasing", "", &name]);
        let last = rng.word(&["hue", "hue", "hue", "", "wrong", &name]);
        let w = [first, space, method, last, "extra"].map(|s| rng.case(s));
        let count = if rng.index(3) == 0 { rng.index(6) } else { 4 };
        interpolation(&w.each_ref().map(String::as_str)[..count]);
        matched += 1;
    }
    println!("Matched {matched} generated inputs each for parse, refusal, parse_profiled, Interpolation::parse, named, number. Tested {tags} byte values and {bad} invalid UTF-8 sequences");
}

// Rotate every edge through every floating input, including alpha and t.
// The conversion sweep also tests adjacent representable arguments.
pub fn float_edges() {
    let edges = [
        -0.0,
        0.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(1),
    ];
    let mut count = 0;
    for (i, &x) in edges.iter().enumerate() {
        let next = |j: usize| edges[(i + j) % edges.len()];
        let v = [x, next(1), next(2)];
        let alpha = next(3);
        let pix = Rgba8 {
            r: 0,
            g: 128,
            b: 255,
            a: alpha,
        };
        check_pixel(k::color_srgb8_to_p3(kp(pix)).unwrap(), srgb8_to_p3(pix));
        check_pixel(k::color_p3_8_to_srgb(kp(pix)).unwrap(), p3_8_to_srgb(pix));
        assert_eq!(
            bits(k::color_pq_probe(x).unwrap()),
            bits(private::pq_nits(x))
        );
        for space in SPACES {
            let w = Wide::new(space, v, alpha);
            let a = k::color_new(space as u32, &kt(v), alpha).unwrap();
            assert_eq!(
                (a.space, a.missing, triple([a.x, a.y, a.z]), bits(a.alpha)),
                (space as u32, 0, triple(w.c), bits(w.alpha))
            );
            compare_css(w);
            check_pixel(k::color_srgb8(&a).unwrap(), w.srgb8());
            check_pixel(k::color_display_p3_8(&a).unwrap(), w.display_p3_8());
            assert_eq!(
                value(k::color_linear_srgb(&a).unwrap()),
                triple(w.linear_srgb())
            );
            assert_eq!(k::color_in_srgb(&a).unwrap(), w.in_srgb());
        }
        for hue in METHODS {
            for written in [false, true] {
                assert_eq!(
                    bits(k::color_hue(x, next(1), hue as u32, written).unwrap()),
                    bits(hue_arc(x, next(1), hue, written))
                );
            }
            for space in MIX {
                let a = Wide::new(space.own(), v, alpha);
                let b = Wide::new(Space::Srgb, [next(1), next(2), alpha], x);
                compare_mix(a, b, next(4), Interpolation { space, hue });
                count += 1;
            }
        }
    }
    println!(
        "Matched {} floating edge rotations and {count} edge mixes",
        edges.len()
    );
}
