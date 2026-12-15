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
    method_parse(&["in", "hsl", "bogus", "hue"]);
    let how = Interpolation { space: Hsl, hue: HueMethod::Shorter };
    let red = Wide::new(Space::Hsl, [0., 90., 50.], 0.375);
    let cyan = Wide::new(Space::Hsl, [180.0000001, 80., 50.], 1.);
    let gray = Wide::new(Space::Srgb, [0.5; 3], 1.);
    let blue = Wide::new(Space::Srgb, [0., 0., 1.], 1.);
    for (x, y) in [(red, cyan), (cyan, red), (gray, cyan), (cyan, gray), (gray, blue)] {
        mix(&x, &y, 0.375, how);
    }
    red.trace_display_p3_8();
    red.trace_srgb8();
    for space in spaces {
        let mut w = Wide::new(space.own(), [0.25, 0.5, 0.75], 1.);
        for i in 0..4 {
            w.missing = [false; 4];
            w.missing[i] = true;
            w.trace_css();
        }
    }
    for i in 0..3 {
        for edge in [-0.0001_f64, 1.0001] {
            for x in [edge.next_down(), edge, edge.next_up()] {
                let mut v = [0.5; 3];
                v[i] = x;
                Wide::new(Space::SrgbLinear, v, 1.).trace_in_srgb();
            }
        }
    }
    kernel_edges();
    for h in [360., -720., 1095., f64::NAN, f64::INFINITY] {
        Hsl.trace_to_linear_srgb([h, 80., 30.]);
        for w in [50_f64.next_down(), 50., 50_f64.next_up()] {
            Hwb.trace_to_linear_srgb([h, w, 50.]);
        }
    }
    let y = f64::from_bits(0x3fdc000000000026);
    Row::new(26).f(y).f(1.).f(libm::atan2(y, 1.)).emit();
    for bits in [0x4314e17f1d0f1d8d_u64, 0x42bcbf5b965b6990, 0xc2e6a5750d637d24] {
        Wide::new(Space::Lab, [f64::from_bits(bits), 0., 0.], 1.).trace_css();
    }
    for exponent in [-55, -44, -36, -35, -34, -33, -32, -25, -24, 58, 64, 65, 66] {
        let x = f64::from_bits(((1023 + exponent) as u64) << 52);
        Wide::new(Space::Lab, [x, x.next_up(), x.next_down()], 1.).trace_css();
    }
    for n in [0., -0., 1., 1e-7, 1e-6, 1e20, 1e21, f64::MAX, f64::MIN_POSITIVE,
              f64::from_bits(1), f64::from_bits(0x000fffffffffffff), f64::NAN,
              f64::INFINITY, f64::NEG_INFINITY, 1e-307, 9.999999999999998, 1e23] {
        Wide::new(Space::Lab, [n, 0., 0.], 1.).trace_css();
    }
    for exponent in -29..=29 {
        number(&format!("123456789123456789e{exponent}"));
    }
    for s in ["1e-400", "1e309", "-1e-999999999999999", "1.7976931348623157e308",
              "1.7976931348623159e308", "2.2250738585072014e-308", "5e-324",
              "1.00000000000000011102230246251565404236316680908203125",
              "9007199254740993.0", "1e+03", "1e", "+", ".", "", "-0"] {
        number(s);
    }
    number(&format!("1.{}1", "0".repeat(805)));
    // Non-keywords sharing the dispatch hash of real CSS keywords.
    for s in ["c8ure", "d/sque", "a0imson", "b'rkblue", "b'rkmagenta", "b'rkorange",
              "j/ghtsteelblue", "o#roon", "n?legoldenrod"] {
        parse(s);
    }
    for name in include_str!("names.txt").lines() {
        parse(name);
        parse(&name.to_ascii_uppercase());
        parse(&format!("{name}x"));
    }
    // The MixSpace discriminant is distinct from Space from Lab onward.
    for space in spaces {
        Row::new(28).u(space as u32).u(space.own() as u32).emit();
    }
    let n = f64::NAN;
    for v in [[f64::INFINITY, f64::NEG_INFINITY, n], [n, -n, 0.]] {
        DisplayP3.trace_from_linear_srgb(v);
        Hsl.trace_to_linear_srgb(v);
    }
    Hsl.trace_to_linear_srgb([n, n, 50.]);
    for s in [
        "hsl(3.grad 50% 20%)", "hsl(2rad 100% 50%)", "lab(30% 25% -75%)",
        "color(--Ink/Spot 1 2)", "rgb(,1,2)", "rgb(n%,2,3)", "rgb(1%,2,3,10%)",
        "rgb (1 2 3x", "hsl(60,100%,20%,)", "rgb(1 2/3 .5)", "rgb(1 2 3/.5/2)",
        "color(--)", "color(-)", "color(--x 1 2 3 1e999)", "rgb(1e999 2 3)",
        "rgb(1 1e999 3)", "rgb(1 2 1e999)", "rgb(1 2 3 / 1e999)",
    ] {
        parse(s);
        parse_profiled(s);
        refusal(s);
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
    // Keep every input bit. NaN results compare by class on every target.
    let raw = |op: u32, v: [f64; 3], answer: [f64; 3]| {
        let mut r = Row::new(27);
        r.u(op);
        for x in v {
            r.0.extend(x.to_bits().to_le_bytes());
        }
        r.t(answer).emit();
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

// Pinned libm supplies the answers for the private kernels. Use both sides
// of the high-word cutoffs, including inputs unlikely to occur randomly.
fn kernel_edges() {
    for h in [-180., -179.9999999, -180.0000001, -180.000001, -179.999999] {
        for hue in [HueMethod::Shorter, HueMethod::Longer, HueMethod::Increasing, HueMethod::Decreasing] {
            Row::new(24).f(h).u(hue as u32).u(0).f(exact_color::hue_arc(0., h, hue, false)).emit();
        }
    }
    let inf = f64::INFINITY;
    let min = f64::MIN_POSITIVE;
    let tiny = f64::from_bits(1);
    for x in [
        0., -0., 1., -1., 3.375, 8., 27., 0.125, tiny, -tiny, min.next_down(), min,
        min.next_up(), f64::MAX, inf, -inf, f64::NAN, 1e-300, 1e300,
    ] {
        for p in [2.4, 1. / 2.4, 1.8, 32. / 2523.] {
            Row::new(29).f(x).f(p).f(libm::pow(x, p)).f(libm::cbrt(x)).emit();
        }
    }
    // Rounded log2(x)*p hits the limit while the low word puts the
    // true result just inside the last finite double or first subnormal.
    for bits in [0x5a9965fea53d6e84_u64, 0x23f0f38f92d97931] {
        let x = f64::from_bits(bits);
        Row::new(29).f(x).f(2.4).f(libm::pow(x, 2.4)).f(libm::cbrt(x)).emit();
    }
    for z in [1024., -1075.] {
        let p = 2.4;
        let x = libm::exp2(z / p);
        for i in -256_i64..=256 {
            if i.abs() > 5 && i % 32 != 0 { continue; }
            let x = f64::from_bits(x.to_bits().wrapping_add_signed(i));
            Row::new(29).f(x).f(p).f(libm::pow(x, p)).f(libm::cbrt(x)).emit();
        }
    }
    for x in [-0.33_f64, 0., 0.34657359027997264, 1.0397207708399179,
              709.782712893384, 710., 1000., inf, f64::NAN] {
        for v in [x.next_down(), x, x.next_up()] {
            let y = if v > 0. { v } else { 1. };
            Row::new(30).f(v).f(y).f(libm::exp(v)).f(libm::log(y)).emit();
        }
    }
    for y in [0., -0., 1., -1., tiny, inf, -inf, f64::NAN] {
        for x in [0., -0., 1., -1., tiny, inf, -inf, f64::NAN] {
            Row::new(26).f(y).f(x).f(libm::atan2(y, x)).emit();
        }
    }
    let mut angles = vec![0., -0., inf, -inf, f64::NAN, f64::MAX, min, tiny];
    for word in [0x3e400000_u64, 0x3e500000, 0x3e46a09e, 0x3fdc0000, 0x3fe60000,
                 0x3fe921fb, 0x3ff30000, 0x40038000, 0x4002d97c, 0x400f6a7a, 0x4012d97c,
                 0x401921fb, 0x4015fdbc, 0x401c463b, 0x413921fb, 0x44100000] {
        for bits in [(word << 32) - 1, word << 32, (word << 32) + 0xffffffff, (word + 1) << 32] {
            let y = f64::from_bits(bits);
            Row::new(26).f(y).f(1.).f(libm::atan2(y, 1.)).emit();
            angles.push(y);
        }
    }
    for i in [1., 2., 3., 4., 300., 1e6, 1e30, 1e100, 1e300] {
        let a = std::f64::consts::FRAC_PI_2 * i;
        angles.extend([a.next_down(), a, a.next_up()]);
    }
    for e in 20..=72 {
        angles.push(f64::from_bits((1023 + e) << 52));
    }
    for a in angles {
        Row::new(31).f(a).f(libm::cos(a)).f(libm::sin(a)).emit();
    }
}
