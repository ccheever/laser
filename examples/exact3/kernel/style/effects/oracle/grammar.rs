include!("effects_reference.inc");
mod candidate {
    include!("effects_bridge.inc");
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
    fn word_set(&mut self, i: usize) -> String {
        let n = self.number();
        let x = self.length();
        let y = self.length();
        let a = self.gap();
        let b = self.gap();
        let color = self.word(&[
            "red",
            "blue",
            "#0f0",
            "currentcolor",
            "CanvasText",
            "rgb(1, 3, 4)",
            "light-dark(#000, #fff)",
            "rgba(0 2 3 / .3)",
            "bad",
            "inset",
            "",
            ")",
            "none",
            "(x(y z)",
        ]);
        let unit = self.word(&["deg", "deg", "grad", "", "rad", "turn", "RAD", "%"]);
        let axis = self.word(&[
            "x",
            "Y",
            "z",
            "0 0 -1",
            "1 2 3",
            "0 0 0",
            "x y",
            "1e999 0 0",
            "",
        ]);
        let op = self.word(&[
            "blur",
            "saturate",
            "BLUR",
            "hue-rotate",
            "url",
            "saturate",
            "invert",
            "hue",
            "",
        ]);
        match i % 32 {
            0 => format!("{n}{a}{}", self.number()),
            1 => format!("{axis}{a}{n}{unit}"),
            2 => format!("{n}{unit}{b}{axis}"),
            3 => format!("{n} {y} {x} {n}"),
            4 => format!("{x}{a}{y}{b}0"),
            5 => format!("{n}% {x}"),
            6 => format!("{n}px"),
            7 => format!("{n}%"),
            8 => format!(
                "{a}{}{b}",
                self.word(&[
                    "x",
                    "Y",
                    "z",
                    "none",
                    "normal",
                    "condensed",
                    "extra-expanded",
                    "ULTRA-CONDENSED",
                    "0",
                    ""
                ])
            ),
            9 => format!("{op}({n}{unit}){a}blur({x})"),
            10 => format!("blur({n}px){b}saturate({n}%)"),
            11 => format!("saturate({n}){a}{op}({x})"),
            12 => format!(
                "{}{}{}",
                self.word(&["none", "None", "blur()", "saturate()", ""]),
                a,
                self.word(&["", "saturate()", "blur(2px)", "none"])
            ),
            13 => format!("{x} {color}"),
            14 => format!("{color} {n}px"),
            15 => format!("{color} 2px 0 {n}px"),
            16 => format!("inset 0 0 red,{a}{color} {x} {y}"),
            17 => format!("0 0 blue{}", ", inset 0 0 red".repeat(self.n(11))),
            18 => format!("{color}{a}red{b}blue"),
            19 => format!("{color}{}", " red".repeat(self.n(6))),
            20 => format!("{n} {n} {n}"),
            21 => format!("{x}{a}{color}{b}{y}"),
            22 => format!("{n}{unit}"),
            23 => format!("{n} 1"),
            24 => format!("{}px {}px {}px {}px {color}", n, n, n, n),
            25 => format!("0{a}0{b}{color}"),
            26 => format!("{n}\u{a0}{n}"),
            27 => format!("{color}"),
            28 => format!(
                "{op}({}x{})",
                "(".repeat(self.n(14)),
                ")".repeat(self.n(14))
            ),
            29 => format!(
                "{}{}{}",
                self.word(&["\x00", "\r", "\u{a0}", "\u{b}", "\n", "深", "("]),
                x,
                b
            ),
            30 => format!("{n} 1 0 {n}{unit}"),
            _ => format!("{n}{}", self.word(&["", "px", "%", "px\n", "em"])),
        }
    }
}
fn same(a: f32, b: f32) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}
// Check reachability of the two f32 cutoffs in the byte color domain.
fn thresholds() -> usize {
    let channel: [f32; 256] = std::array::from_fn(|i| {
        let v = i as f32 / 255.;
        if v <= 0.04045 {
            v / 12.92
        } else {
            libm::powf((v + 0.055) / 1.055, 2.4)
        }
    });
    let mut total = 0;
    for (r, &x) in channel.iter().enumerate() {
        for (g, &y) in channel.iter().enumerate() {
            for (b, &z) in channel.iter().enumerate() {
                let lum = 0.2126 * x + 0.7152 * y + 0.0722 * z;
                assert_ne!(lum, 0.83077, "light cutoff {r} {g} {b}");
                assert_eq!(
                    lum == 0.014443844,
                    (r, g, b) == (32, 32, 32),
                    "dark cutoff {r} {g} {b}"
                );
                total += 1;
            }
        }
    }
    total
}
fn selectors(i: usize, token: &str, hits: &mut [usize]) {
    use exact_kernel_style::{clip::ClipPath,svg::filter::FilterList};
    let mut shape = [0; 130];
    let mut rows = [0; 84];
    let mut commands = [0; 128];
    let mut select = |kind, s:&str| {
        let v=k::ks_fx_select(2, i%2==0, kind, s.as_bytes(), &mut shape, &mut rows, &mut commands).unwrap();
        assert_eq!(v.route, if i%2==0 {2} else {1});
        assert!(matches!(v.status,0|2),"{i} {kind} {s:?}");
        if v.status==0 { hits[kind as usize]+=1; Some(v) } else { None }
    };
    let n=i%4096;
    let filter=match i%7 {
        0=>format!("blur({n}px) saturate({i}%)"),
        1=>format!("blur(-{n}px)"),
        2=>format!("drop-shadow(0 {n}px {n}px red)"),
        3=>format!("contrast({n}%)\ninvert()"),
        4=>format!("url(#a{i})"),
        5=>format!("hue-rotate({i}deg)"),
        _=>format!("blur(({token})"),
    };
    let want=FilterList::parse(&filter).map(|p|p.0.len() as u32);
    assert_eq!(select(0,&filter).map(|p|p.count),want,"filter {i} {filter:?}");
    let clip=match i%7 {
        0=>format!("path('M0 0L{n} {i}Z')"),
        1=>format!("url(#a{i})"),
        2=>format!("circle({n}px)"),
        3=>format!("inset(0 {n}px)"),
        4=>format!("url(no-id{i})"),
        5=>format!("path('broken ({token}"),
        _=>String::from("none"),
    };
    let want=ClipPath::parse(&clip).map(|p|{
        if let Some(id)=p.url() { (1,id.len() as u32) }
        else if !p.commands().is_empty() { (2,p.commands().len() as u32) }
        else if p==ClipPath::default() { (0,0) } else { (3,0) }
    });
    let got=select(1,&clip).map(|p|(p.clip.tag,p.clip.commands));
    assert_eq!(got,want,"clip {i} {clip:?}");
}
fn main() {
    st::link_backdrop_filter();
    let mut g = G(495158);
    let mut counts = [0usize; 15];
    let mut props = StyleProps::default();
    let mut env = Env::default();
    let count = 1_000_000;
    for i in 0..count {
        let mut s = g.word_set(i);
        if i % 10007 == 0 {
            s = format!("{}{}{}", "(".repeat(i % 4096), s, ")".repeat(i % 4096))
        }
        if i % 30011 == 0 {
            s = format!("0.{}1px", "0".repeat(i % 8192))
        }
        if i % 50021 == 0 {
            s = format!("{} 1", "\u{2001}".repeat(i % 8192))
        }
        selectors(i,&s,&mut counts[13..]);
        let bytes = s.as_bytes();
        for kind in 1..=6 {
            let expect = vector(kind, &s);
            let got = c::space(kind, &s).map(|v| v.map(f32::to_bits));
            assert_eq!(expect, got, "{kind} {i} {s:?}");
            let idx = if kind > 4 { kind } else { kind - 1 };
            counts[idx as usize] += usize::from(expect.is_some());
            if kind == 4 {
                counts[4] += usize::from(expect.is_some())
            }
            if kind == 3 {
                if let Some(a) = space::RotateAxis::parse(&s) {
                    assert_eq!(a.css(), c::axis(a.0), "{i} {s:?}")
                }
            }
        }
        let expect = BackdropFilter::check(&s);
        let got = c::backdrop(&s);
        assert_eq!(
            BackdropFilter::parse(&s).as_ref().map(ops),
            got.as_ref().ok().map(c::ops),
            "parse {i} {s:?}"
        );
        if i % 64 == 0 {
            let data = BackdropFilter(
                (0..(i / 64) % 13)
                    .map(|j| {
                        let v = f32::from_bits(g.0.rotate_left(j as u32) as u32);
                        if j % 3 == 0 {
                            BackdropOp::Blur(v)
                        } else {
                            BackdropOp::Saturate(v)
                        }
                    })
                    .collect(),
            );
            assert_eq!(
                data.css(),
                c::backdrop_css(&data),
                "structured {i} {data:?}"
            );
            assert_eq!(
                data.is_finite(),
                k::ks_fx_finite(&ops(&data)).unwrap(),
                "finite {i} {data:?}"
            );
            let axis = space::RotateAxis([
                f32::from_bits(g.0 as u32),
                f32::from_bits((g.0 >> 32) as u32),
                -0.,
            ]);
            assert_eq!(axis.css(), c::axis(axis.0), "axis {i} {axis:?}");
        }
        assert_eq!(
            expect.as_ref().map(ops),
            got.as_ref().map(c::ops),
            "backdrop {i} {s:?}"
        );
        if let Ok(v) = expect {
            counts[7] += 1;
            assert_eq!(v.css(), c::backdrop_css(&v), "{i} {s:?}");
            assert_eq!(v.is_finite(), k::ks_fx_finite(&ops(&v)).unwrap());
        }
        for kind in 1..=4 {
            let a = paint(kind, &s);
            let b = c::paint(kind, &s);
            if kind<=2 {
                let fast=c::shadow(kind,&s,4);
                assert_eq!(a.as_ref().ok(),fast.as_ref(),"shadow picker {kind} {i} {s:?}");
            }
            assert_eq!(a, b, "paint {kind} {i} {s:?}");
            if kind == 1 || kind == 2 || kind == 4 {
                let text = match kind {
                    1 => BoxShadows::parse(&s).map(|v| (v.css(), v.wire())),
                    2 => TextShadow::parse(&s).map(|v| (v.css(), v.wire())),
                    _ => SymbolPalette::parse(&s).map(|v| (v.css(), v.wire())),
                };
                let actual = b.as_ref().ok().map(|v| {
                    use exact_kernel_style::gradient::ColorText;
                    (
                        c::text(kind, v.iter().copied(), ColorText::Css),
                        c::text(kind, v.iter().copied(), ColorText::Wire),
                    )
                });
                assert_eq!(text, actual, "render {kind} {i} {s:?}");
            }
            if a.is_ok() {
                counts[7 + kind as usize] += 1
            }
        }
        let row = g.n(7);
        let tag = g.n(6).min(3) as u32;
        let num = match g.n(6) {
            0 => 0.,
            1 => 1.,
            2 => -1.,
            3 => f64::NAN,
            _ => {
                g.n(128);
                f64::from_bits(g.0)
            }
        };
        let v = typed(tag, num, &s);
        let a = space::f32_row(&v, IDS[row]).map(|v| v.map(f32::to_bits));
        let b = c::value(IDS[row], &v, true, c::stroke).map(|v| v.map(f32::to_bits));
        assert_eq!(a, b, "row {row} {i} {num} {s:?}");
        if matches!(a, Some(Ok(_))) {
            counts[12] += 1
        }
        let side = g.n(4);
        let style = g.n(6);
        let cells = g.n(5) == 0;
        let x = if g.n(10) == 0 {
            -0.
        } else {
            f32::from_bits(g.0 as u32)
        };
        let scale = match g.n(6) {
            0 => None,
            1 => Some(1.5),
            _ => Some(f32::from_bits((g.0 >> 32) as u32)),
        };
        let a = border(&mut props, &mut env, style, x, cells, scale)[side];
        let b = f32::from_bits(
            k::ks_fx_width(
                style as u32,
                side as u32,
                x,
                cells,
                scale.is_some(),
                scale.unwrap_or(0.),
            )
            .unwrap(),
        );
        assert!(
            same(a, b),
            "width {i} {x} {style} {cells} {scale:?} {a} {b}"
        );
        let shadow = g.n(2) == 0;
        let rgba = g.0 as u32;
        assert_eq!(
            st::inset_color(Some(Color(rgba)), shadow).0,
            k::ks_fx_shade(rgba, true, shadow).unwrap(),
            "shade {i} {rgba:x}"
        );
        let mut rgb = std::array::from_fn(|_| g.n(70000) as f64 / 10000. - 2.);
        let a = st::ks_fx_components(rgb, shadow);
        assert!(k::ks_fx_wide(shadow, &mut rgb).unwrap());
        assert_eq!(a.map(f64::to_bits), rgb.map(f64::to_bits), "wide {i}");
        if i < 256 {
            let mut raw = bytes.to_vec();
            raw.push(i as u8);
            if std::str::from_utf8(&raw).is_err() {
                for knd in 1..=6 {
                    assert!(!k::ks_fx_space(knd, &raw, &mut [0; 5]).unwrap())
                }
                assert_eq!(k::ks_fx_backdrop(&raw, &mut [0; 4]).unwrap(), 3);
                for knd in 1..=4 {
                    assert_eq!(k::ks_fx_paint(knd, &raw, 0, &mut [0; 14]).unwrap(), 19)
                }
            }
        }
    }
    println!("{count} {counts:?}");
    println!("{}", thresholds());
    println!("{:?}", st::ks_fx_math());
}
