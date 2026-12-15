// Each record starts with an operation byte. Numbers are little endian,
// strings use a u32 byte length. Preserve duplicates and observation order.
use exact_color::{HueMethod, Interpolation, MixSpace, Parsed, Rgba8, Space, Wide};
use private::{A98_TO_XYZ, M3, P3_TO_XYZ, PROPHOTO_TO_XYZ_D50, REC2020_TO_XYZ};
use std::io::Write;
mod mix {
    pub use exact_color::MixSpace;
}

struct Row(Vec<u8>);
impl Row {
    fn new(tag: u8) -> Self {
        Self(vec![tag])
    }
    fn u(&mut self, v: u32) -> &mut Self {
        self.0.extend(v.to_le_bytes());
        self
    }
    fn f(&mut self, v: f64) -> &mut Self {
        self.0
            .extend(if v.is_nan() { f64::NAN } else { v }.to_le_bytes());
        self
    }
    fn t(&mut self, [x, y, z]: [f64; 3]) -> &mut Self {
        self.f(x).f(y).f(z)
    }
    fn wide(&mut self, w: Wide) -> &mut Self {
        let mask = w
            .missing
            .into_iter()
            .enumerate()
            .map(|(i, b)| (b as u32) << i)
            .sum();
        self.t(w.c).f(w.alpha).u(w.space as u32).u(mask)
    }
    fn pixel(&mut self, c: Rgba8) -> &mut Self {
        self.u(u32::from_be_bytes([0, c.r, c.g, c.b])).f(c.a)
    }
    fn text(&mut self, s: &str) -> &mut Self {
        self.u(s.len() as u32);
        self.0.extend(s.as_bytes());
        self
    }
    fn emit(&self) {
        let mut stdout = std::io::stdout().lock();
        stdout
            .write_all(&(self.0.len() as u32).to_le_bytes())
            .unwrap();
        stdout.write_all(&self.0).unwrap();
    }
}
fn mark(name: &str) {
    Row::new(0).text(name).emit()
}
fn matrix(p: [(f64, f64); 3], w: (f64, f64), m: M3) {
    let mut r = Row::new(1);
    for (x, y) in p.into_iter().chain([w]) {
        r.f(x).f(y);
    }
    let id = if m == P3_TO_XYZ {
        2
    } else if m == A98_TO_XYZ {
        4
    } else if m == REC2020_TO_XYZ {
        6
    } else {
        5
    };
    r.u(id);
    for i in 0..3 {
        r.t(m.map(|row| row[i]));
    }
    r.emit();
}
fn parse(s: &str) -> Option<Parsed> {
    let p = exact_color::parse(s);
    let mut r = Row::new(2);
    match p {
        None => r.u(0),
        Some(Parsed::Current) => r.u(3),
        Some(Parsed::Legacy(c, w)) => r.u(1).wide(w).pixel(c),
        Some(Parsed::Wide(w)) => r.u(2).wide(w),
    }
    .text(s)
    .emit();
    p
}
fn refusal(s: &str) -> Option<&'static str> {
    let v = exact_color::refusal(s);
    Row::new(3).text(s).text(v.unwrap_or("")).emit();
    v
}
fn parse_profiled(s: &str) -> Option<(String, Vec<f64>, f64)> {
    let p = exact_color::parse_profiled(s);
    let mut r = Row::new(4);
    if let Some((name, c, a)) = &p {
        r.u(c.len() as u32).f(*a);
        for &v in c {
            r.f(v);
        }
        r.text(name);
    } else {
        r.u(0);
    }
    r.text(s).emit();
    p
}
fn number(s: &str) -> Option<f64> {
    let v = private::number(s);
    Row::new(5)
        .u(v.is_some() as u32)
        .f(v.unwrap_or(0.))
        .text(s)
        .emit();
    v
}
fn pq_nits(v: f64) -> f64 {
    let a = private::pq_nits(v);
    Row::new(6).f(v).f(a).emit();
    a
}
fn srgb_to_linear(v: f64) -> f64 {
    let a = exact_color::srgb_to_linear(v);
    Row::new(7).f(v).f(a).emit();
    a
}
fn linear_to_srgb(v: f64) -> f64 {
    let a = exact_color::linear_to_srgb(v);
    Row::new(8).f(v).f(a).emit();
    a
}
fn wide_new(s: Space, c: [f64; 3], a: f64) -> Wide {
    let w = Wide::new(s, c, a);
    Row::new(9).wide(w).emit();
    w
}
trait TraceWide {
    fn trace_linear_srgb(&self) -> [f64; 3];
    fn trace_in_srgb(&self) -> bool;
    fn trace_srgb8(&self) -> Rgba8;
    fn trace_display_p3_8(&self) -> Rgba8;
    fn trace_css(&self) -> String;
}
impl TraceWide for Wide {
    fn trace_linear_srgb(&self) -> [f64; 3] {
        let a = self.linear_srgb();
        Row::new(10).wide(*self).t(a).emit();
        a
    }
    fn trace_in_srgb(&self) -> bool {
        let a = self.in_srgb();
        Row::new(11).wide(*self).u(a as u32).emit();
        a
    }
    fn trace_srgb8(&self) -> Rgba8 {
        let a = self.srgb8();
        Row::new(12).wide(*self).pixel(a).emit();
        a
    }
    fn trace_display_p3_8(&self) -> Rgba8 {
        let a = self.display_p3_8();
        Row::new(13).wide(*self).pixel(a).emit();
        a
    }
    fn trace_css(&self) -> String {
        let a = self.css();
        Row::new(14).wide(*self).text(&a).emit();
        a
    }
}
fn srgb8_to_p3(v: Rgba8) -> Rgba8 {
    let a = exact_color::srgb8_to_p3(v);
    Row::new(15).pixel(v).pixel(a).emit();
    a
}
fn p3_8_to_srgb(v: Rgba8) -> Rgba8 {
    let a = exact_color::p3_8_to_srgb(v);
    Row::new(16).pixel(v).pixel(a).emit();
    a
}
fn rec2100_from_linear_srgb(s: Space, v: [f64; 3]) -> Option<[f64; 3]> {
    let a = exact_color::rec2100_from_linear_srgb(s, v);
    Row::new(17)
        .u(s as u32)
        .t(v)
        .u(a.is_some() as u32)
        .t(a.unwrap_or_default())
        .emit();
    a
}
trait TraceMix {
    fn trace_from_linear_srgb(self, v: [f64; 3]) -> [f64; 3];
    fn trace_to_linear_srgb(self, v: [f64; 3]) -> [f64; 3];
}
impl TraceMix for MixSpace {
    fn trace_from_linear_srgb(self, v: [f64; 3]) -> [f64; 3] {
        let a = self.from_linear_srgb(v);
        Row::new(18).u(self.own() as u32).t(v).t(a).emit();
        a
    }
    fn trace_to_linear_srgb(self, v: [f64; 3]) -> [f64; 3] {
        let a = self.to_linear_srgb(v);
        Row::new(19).u(self.own() as u32).t(v).t(a).emit();
        a
    }
}
fn mix(a: &Wide, b: &Wide, t: f64, how: Interpolation) -> ([f64; 3], f64) {
    let v = exact_color::mix(a, b, t, how);
    Row::new(20)
        .wide(*a)
        .wide(*b)
        .f(t)
        .u(how.space.own() as u32)
        .u(how.hue as u32)
        .t(v.0)
        .f(v.1)
        .emit();
    v
}
fn method_parse(words: &[&str]) -> Option<(Interpolation, usize)> {
    let v = Interpolation::parse(words);
    let mut r = Row::new(21);
    r.u(v.map_or(0, |(how, n)| {
        how.space.own() as u32 | ((how.hue as u32) << 5) | ((n as u32) << 8)
    }));
    for i in 0..4 {
        r.text(words.get(i).unwrap_or(&""));
    }
    r.emit();
    v
}
trait TraceMethod {
    fn trace_css(self) -> String;
}
impl TraceMethod for Interpolation {
    fn trace_css(self) -> String {
        let v = self.css();
        Row::new(22)
            .u(self.space.own() as u32)
            .u(self.hue as u32)
            .text(&v)
            .emit();
        v
    }
}
fn extra() {
    audit_edges();
    use MixSpace::*;
    let spaces = [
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
        Hsl,
        Hwb,
    ];
    let methods = [
        HueMethod::Shorter,
        HueMethod::Longer,
        HueMethod::Increasing,
        HueMethod::Decreasing,
    ];
    for s in include_str!("cases.txt").lines() {
        parse(s);
        refusal(s);
        parse_profiled(s);
    }
    for (i, (name, platform, n)) in exact_color::PROFILES.into_iter().enumerate() {
        Row::new(23)
            .u(i as u32)
            .u(n as u32)
            .text(name)
            .text(platform)
            .emit();
        parse_profiled(&format!("COLOR({} 10% 20% / 0.25)", name.to_uppercase()));
    }
    for s in [
        "rgb(1e999 0 0)",
        "rgb(0 0 1e-999)",
        "rgb(1e307%,0,0)",
        "rgb(5.\r0 0)",
        "rgb(+. 0 0)",
    ] {
        parse(s);
        refusal(s);
    }
    for space in spaces {
        for hue in methods {
            let how = Interpolation { space, hue };
            let s = how.trace_css();
            method_parse(&s.split_whitespace().collect::<Vec<_>>());
            for written in [true, false] {
                for h in [0., 180., 180.0000001, 179.9999999, 350.] {
                    Row::new(24)
                        .f(h)
                        .u(hue as u32)
                        .u(written as u32)
                        .f(exact_color::hue_arc(0., h, hue, written))
                        .emit();
                }
            }
        }
    }
    for v in [
        0.,
        -0.,
        f64::from_bits(1),
        f64::MIN_POSITIVE,
        f64::MAX,
        0.04045,
        0.0031308,
        1. / 512.,
        0.75,
    ] {
        for x in [v.next_down(), v, v.next_up()] {
            srgb_to_linear(x);
            linear_to_srgb(x);
        }
    }
    let mut seed = 0xc010_0103u64;
    let mut draw = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed
    };
    for i in 0..128 {
        let pixel = Rgba8 {
            r: i as u8,
            g: (255 - i) as u8,
            b: (i * 3) as u8,
            a: 0.375,
        };
        srgb8_to_p3(pixel);
        p3_8_to_srgb(pixel);
        let a = Wide::new(
            spaces[i % 15].own(),
            std::array::from_fn(|_| (draw() as i64) as f64 / 5e18),
            0.75,
        );
        let b = Wide::new(spaces[(i * 7 + 3) % 15].own(), [0.3, 0.6, 0.7], 0.25);
        mix(
            &a,
            &b,
            0.375,
            Interpolation {
                space: spaces[(i * 13 + 4) % 15],
                hue: methods[i % 4],
            },
        );
        let v = [a.c[0], a.c[1], a.c[2]];
        Row::new(25).t(v).t(exact_color::linear_to_oklab(v)).emit();
        parse(&format!("color(srgb {} {} {})", v[0], v[1], v[2]));
        a.trace_css();
    }
}

fn audit_edges() {
    use MixSpace::*;
    fn wide(s: &str) -> Wide {
        match parse(s).unwrap() {
            Parsed::Legacy(_, w) | Parsed::Wide(w) => w,
            _ => unreachable!(),
        }
    }
    parse_profiled("color(--Brand 1 2 3 4 / 50%)");
    parse_profiled("color(--Brand 1 2 3 4 5)");
    parse("rgb(1 2 3 / 1e999)");
    parse("#12345");
    mix(
        &wide("hsl(none none 51.87 / 0)"),
        &wide("color(display-p3-linear 0.698 0.379 0.717 / 0)"),
        0.5,
        Interpolation {
            space: Hsl,
            hue: HueMethod::Longer,
        },
    );
    mix(
        &wide("color(srgb 0.3454 0.3055 0.0679 / 0.835)"),
        &Wide::new(Space::Hsl, [120.26, -0.736, 99.92], 0.00588),
        1.,
        Interpolation {
            space: Oklch,
            hue: HueMethod::Increasing,
        },
    );
    let (y, x) = (854269.0070512583, 1129124.4951496865);
    Row::new(26).f(y).f(x).f(libm::atan2(y, x)).emit();
    // The first output of the three successive matrix products is exactly 2^-9.
    let v = 0.003690175621794435_f64;
    for x in [v.next_down(), v, v.next_up(), -v] {
        ProphotoRgb.trace_from_linear_srgb([x, 0., 0.]);
    }
    for s in ["oklch(0.5 -0 -0)", "lch(0 -0 -0)", "oklch(0 -1 -0)"] {
        parse(s);
    }
    for a in [0., -0., f64::NAN] {
        for b in [0., -0., f64::NAN] {
            for c in [0., -0., f64::NAN] {
                Hsl.trace_from_linear_srgb([a, b, c]);
                Hwb.trace_from_linear_srgb([a, b, c]);
            }
        }
    }
    // Preserve input and output payloads here. K's floating bitcast canonicalizes
    // NaNs, so the native and wasm runners inspect these rows at the ABI too.
    let raw = |op: u32, v: [f64; 3], answer: [f64; 3]| {
        let mut r = Row::new(27);
        r.u(op);
        for x in v.into_iter().chain(answer) {
            r.0.extend(x.to_bits().to_le_bytes());
        }
        r.emit();
    };
    for bits in [
        0x7ff8000000000001u64,
        0xfff8abcd12345678,
        0x7ff0000000000002,
        0xfff0000000000003,
    ] {
        let n = std::hint::black_box(f64::from_bits(bits));
        raw(
            0,
            [n, 0., 0.],
            [
                exact_color::srgb_to_linear(n),
                exact_color::linear_to_srgb(n),
                libm::cbrt(n),
            ],
        );
        for i in 0..3 {
            let mut v = [0.125, 0.25, 0.5];
            v[i] = n;
            raw(1, v, Hsl.from_linear_srgb(v));
            raw(2, v, Srgb.to_linear_srgb(v));
        }
    }
    let hsl = std::hint::black_box([1.0000000000000002e-300, f64::NAN, 4503599627370496.0]);
    raw(1, hsl, Hsl.from_linear_srgb(hsl));
}
