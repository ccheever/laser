include!("svg_reference.inc");
mod candidate {
    include!("svg_bridge.inc");
}
use candidate as c;
use laser_style as k;
struct G(u64);
impl G {
    fn n(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 as usize) % n
    }
    fn word(&mut self, v: &[&'static str]) -> &'static str {
        v[self.n(v.len())]
    }
    fn gap(&mut self) -> &'static str {
        self.word(&[" ", " ", ",", "", "\n", "\r\n", "\t", "\u{2000}", "\x0b"])
    }
    fn number(&mut self) -> &'static str {
        self.word(&[
            "0", "-0", "1", "2.375", "-3", "1e-4", "-.7", "+.1", "1e999", "1e-400", "1e38",
            "5e-46", "0.", "NaN", "inf", ".", "17", "+1", "1.2e+2",
        ])
    }
    fn length(&mut self) -> String {
        format!(
            "{}{}",
            self.number(),
            self.word(&[
                "", "", "px", "px", "PX", "em", "pc", "in", "PT", "cm", "mm", "%", " %", "e1",
                "pt ", "ex"
            ])
        )
    }
    fn text(&mut self, i: usize) -> String {
        let tone = self.word(&[
            "red",
            "blue",
            "currentcolor",
            "none",
            "",
            "#ff0",
            "rgb(20, 2, 3)",
            "light-dark(#aaa,red)",
            "x",
            "rgba(1 2 3/0.5)",
        ]);
        let id = self.word(&[
            "#x",
            "#",
            "x",
            "'#shade 1'",
            "\"#a\"",
            " #深 ",
            "#a)b",
            "##x",
            " #",
            "\x00",
            "",
        ]);
        let mut s = match i % 14 {
            0 => self.length(),
            1 => format!(
                "{}{}{}{}{}",
                self.length(),
                self.gap(),
                self.length(),
                self.gap(),
                self.length()
            ),
            2 => format!(
                "{}{}{}{}{}",
                self.word(&["center", "top", "left", "bottom", "right", "1px", "2%"]),
                self.gap(),
                self.word(&["right", "top", "left", "0", "BOTTOM", "center", "-2in", ""]),
                self.gap(),
                self.word(&["", "0px", "-0", "0%", "", "1em", ""])
            ),
            3 => format!(
                "{}{}{} {}",
                self.word(&["normal", "markers", "stroke", "fill", "Fill", "f"]),
                self.gap(),
                self.word(&["fill", "markers", "stroke", ""]),
                self.word(&["", "", "", "fill", "stroke"])
            ),
            4 => format!(
                "{}{}{}{}{}",
                self.number(),
                self.gap(),
                self.number(),
                self.gap(),
                self.word(&["2px", "px", "2", "3.", "", "0", "2PX"])
            ),
            5 => format!("url({id}) {tone}"),
            6 => format!("URL({id})"),
            7 => format!(
                "{}({}{}){}{}",
                self.word(&[
                    "blur",
                    "brightness",
                    "contrast",
                    "grayscale",
                    "invert",
                    "opacity",
                    "saturate",
                    "sepia",
                    "hue-rotate",
                    "URL",
                    "abc"
                ]),
                self.number(),
                self.word(&["", "px", "deg", "rad", "grad", "turn", "%", ""]),
                self.gap(),
                self.word(&["", "blur()", "opacity(1)", "url(#a)"])
            ),
            8 => format!(
                "drop-shadow({}px {}px {} {tone})",
                self.number(),
                self.number(),
                self.word(&["0", "2px", "", "-1px"])
            ),
            9 => format!(
                "{} {}{}{} {}",
                self.number(),
                self.number(),
                self.gap(),
                self.number(),
                self.number()
            ),
            10 => format!(
                "M{},{}{}{}{}",
                self.number(),
                self.number(),
                self.word(&[" l", "t", "Q.5 3 ", "A5 6 45 01", "c1 1 2 2 ", "Z", ""]),
                self.number(),
                self.word(&[" 2Z", "-2", "", ",0", "1.0"])
            ),
            11 => tone.into(),
            12 => self
                .word(&[
                    "none", "left", "right", "center", "0", "1", "M0 0", "0 0 1 1", "stroke",
                    "url(#i)", "blur(0)", "",
                ])
                .into(),
            _ => format!("{}{}{}", self.gap(), self.length(), self.gap()),
        };
        if i % 9 == 0 {
            let off = self.n(s.len() + 1);
            if s.is_char_boundary(off) {
                s.insert(off, char::from((i / 9) as u8))
            }
        }
        if i % 13 == 0 {
            let off = self.n(s.len() + 1);
            if s.is_char_boundary(off) {
                s.truncate(off)
            }
        }
        if i % 32768 == 0 {
            s = "1 ".repeat(63 + i / 32768 % 3)
        }
        if i % 65536 == 1 {
            s = "blur(".repeat(128) + &")".repeat(128)
        }
        if i % 65536 == 2 {
            s = "a".repeat(16384)
        }
        s
    }
}
fn main() {
    let mut g = G(495158);
    let env = Env::default();
    let mut counts = [0usize; 15];
    let mut transforms = G(495158);
    let n = 1_000_000;
    for i in 0..n {
        let text = g.text(i);
        counts[14] += usize::from(transform_values(&mut transforms, i));
        let s = &*text;
        macro_rules! cmp {
            ($slot:expr,$a:expr,$b:expr) => {{
                let stock = $a;
                let got = $b;
                assert_eq!(stock, got, "{} {i} {s:?}", stringify!($a));
                counts[$slot] += stock.is_some() as usize;
            }};
        }
        cmp!(
            0,
            Length::parse(s).map(|x| dim(&x.dimension())),
            c::length(s).map(|x| dim(&x.dimension()))
        );
        for (j, list) in [false, true].into_iter().enumerate() {
            let a = attribute(list);
            cmp!(
                j + 1,
                a.accepts(s).then_some(()),
                c::attribute(a, s).then_some(())
            );
        }
        let axes = |p: TransformOrigin| [dim(&p.x), dim(&p.y)];
        cmp!(
            3,
            TransformOrigin::parse(s).map(axes),
            c::origin(s).map(axes)
        );
        cmp!(4, PaintOrder::parse(s), c::order(s));
        let bits = |d: DashArray| d.0.into_iter().map(f32::to_bits).collect::<Vec<_>>();
        cmp!(5, DashArray::parse(s).map(bits), c::dash(s).map(bits));
        cmp!(6, Paint::parse(s), c::paint(s));
        cmp!(7, MarkerRef::parse(s), c::marker(s));
        cmp!(8, ks_filter(s), c::filters(s));
        assert_eq!(filter::FilterList::parse(s), c::filter_rows(s, Some((false,false))), "public filter {i} {s:?}");
        let rect = |v: ViewBox| [v.x, v.y, v.width, v.height].map(f32::to_bits);
        cmp!(9, view(s).map(rect), c::view_box(s).map(rect));
        let path = |p: exact_motion::PathValue| {
            p.0.into_iter()
                .map(|t| (t.verb, t.args.map(f64::to_bits)))
                .collect::<Vec<_>>()
        };
        cmp!(10, parse_d_motion(s).map(path), c::motion(s).map(path));
        let (prefix, ends) = path::parse_d_commands(s);
        let (got, actual) = c::path(s, false);
        counts[11] += usize::from(!prefix.0.is_empty());
        assert_eq!(ends, actual, "commands {i} {s:?}");
        assert_eq!(
            shape_words(Some(prefix)),
            shape_words(Some(got)),
            "prefix {i} {s:?}"
        );
        let whole = parse_d_whole(s);
        counts[12] += usize::from(whole.is_some());
        assert_eq!(
            shape_words(whole),
            shape_words(Some(c::path(s, true).0)),
            "whole {i} {s:?}"
        );
        let coords = |v: Vec<(f32, f32)>| {
            v.into_iter()
                .map(|(x, y)| [x.to_bits(), y.to_bits()])
                .collect::<Vec<_>>()
        };
        let pts = coords(parse_points(s));
        counts[13] += usize::from(!pts.is_empty());
        assert_eq!(pts, coords(c::points(s)), "points {i} {s:?}");
        let mut f = || f32::from_bits(g.n(1usize << 32) as u32);
        let [x, y, w, h, u, v] = std::array::from_fn(|_| f());
        let a = (i & 1 != 0).then_some(u);
        let b = (i & 2 != 0).then_some(v);
        let r = i & 4 != 0;
        let p = if r {
            ks_rectangle(x, y, w, h, a, b)
        } else {
            ellipse(x, y, a, b)
        };
        assert_eq!(
            shape_words(p),
            shape_words(c::shape(r, x, y, w, h, a, b)),
            "{i} {x} {y} {w} {h} {a:?} {b:?}"
        );
        let d = Viewport {
            env: &env,
            width: w,
            height: h,
        }
        .diagonal();
        let q = k::ks_svg_diagonal(w, h).unwrap();
        assert!(
            d.to_bits() == q.to_bits() || (d.is_nan() && q.is_nan()),
            "{i} {w} {h}"
        );
        if i % 1024 == 0 {
            let mut bad = text.into_bytes();
            bad.push(255);
            assert_eq!(k::ks_svg_length(&bad).unwrap(), 0);
            assert_eq!(k::ks_svg_motion(&bad, &mut [], &mut []).unwrap(), 0);
            assert_eq!(k::ks_svg_filter(&bad, &mut []).unwrap(), u32::MAX);
        }
    }
    println!("{n} {counts:?}");
    println!(
        "{:?}|{:?}",
        length::ks_sqrt_stats(),
        exact_svg_parse::path::ks_stats()
    );
}
// Compare every authored transform argument before composing matrices.
fn transform_values(g: &mut G, i: usize) -> bool {
    use transform::TransformFn::*;
    let mut s = String::new();
    let count = if i % 32768 == 0 {
        31 + i / 32768 % 3
    } else {
        1 + g.n(4)
    };
    for _ in 0..count {
        if i % 32768 == 0 {
            s.push_str("scale(1)");
            continue;
        }
        s.push_str(g.word(&[
            "translate",
            "translateX",
            "scale",
            "scaleY",
            "rotate",
            "skew",
            "skewY",
            "matrix",
            "bad",
        ]));
        s.push('(');
        s.push_str(g.number());
        s.push_str(g.word(&["", "px", "rad", "deg", "grad", "turn", "", "%"]));
        s.push_str(g.word(&["", ",1", " 2 3", ",0,0,1,3,7", ""]));
        s.push(')');
        s.push_str(g.gap());
    }
    if i % 11 == 0 {
        let off = g.n(s.len() + 1);
        if s.is_char_boundary(off) {
            s.insert(off, (i as u8) as char);
        }
    }
    let stock = TransformList::parse(&s).map(|v| {
        let mut words = vec![];
        for item in v.0 {
            let (kind, p) = match item {
                Matrix(m) => (1, m),
                Translate(a, b) => (2, [a, b, 0., 0., 0., 0.]),
                Scale(a, b) => (3, [a, b, 0., 0., 0., 0.]),
                Rotate(a, b, c) => (4, [a, b, c, 0., 0., 0.]),
                Skew(a, b) => (5, [a, b, 0., 0., 0., 0.]),
            };
            words.push(kind);
            words.extend(p.map(f32::to_bits));
        }
        words
    });
    let mut rows = [0; 224];
    let n = k::svg_parse_transforms(s.as_bytes(), &mut rows).unwrap();
    let candidate = (n != u32::MAX).then(|| &rows[..n as usize * 7]);
    assert_eq!(stock.as_deref(), candidate, "transform {i} {s:?}");
    stock.is_some()
}
