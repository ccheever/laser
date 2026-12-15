mod c {
    include!("svg_bridge.inc");
}
use exact_kernel_style::{
    style::Dimension as D,
    svg::{
        filter::{ks_filter, FilterFn as F, FilterList},
        DashArray, TransformOrigin,
    },
};
use laser_style as k;
struct G(u64);
impl G {
    fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        match self.0 >> 60 {
            0 => -0.,
            1 => 0.,
            2 => f32::INFINITY,
            3 => f32::NEG_INFINITY,
            4 => f32::NAN,
            _ => f32::from_bits(self.0 as u32),
        }
    }
}
fn bits(v: f32) -> u32 {
    if v.is_nan() {
        f32::NAN.to_bits()
    } else {
        v.to_bits()
    }
}
fn filter_bits(list: FilterList) -> Vec<u32> {
    let mut data = vec![];
    for item in list.0 {
        match item {
            F::Url(_) => {}
            F::DropShadow(x, y, z, _) => data.extend([x, y, z].map(f32::to_bits)),
            F::Blur(v)
            | F::Brightness(v)
            | F::Contrast(v)
            | F::Grayscale(v)
            | F::HueRotate(v)
            | F::Invert(v)
            | F::Opacity(v)
            | F::Saturate(v)
            | F::Sepia(v) => data.push(v.to_bits()),
        }
    }
    data
}
fn main() {
    let mut g = G(451078);
    let mut accepted = 0;
    let mut nonempty = 0;
    let n = 1_000_000;
    for i in 0..n {
        let mut d = DashArray(vec![]);
        let length = if i % 4096 == 0 {
            63 + i / 4096 % 4
        } else {
            i % 8
        };
        for _ in 0..length {
            d.0.push(g.f());
        }
        let scale = g.f();
        let stock = d.pattern(scale);
        nonempty += usize::from(!stock.is_empty());
        let got = c::pattern(&d, scale);
        assert_eq!(
            stock.iter().copied().map(bits).collect::<Vec<_>>(),
            got.iter().copied().map(bits).collect::<Vec<_>>(),
            "{i} {d:?} {scale}"
        );
        let dx = g.f();
        let dy = g.f();
        let origin = TransformOrigin {
            x: D::Calc(g.f(), g.f()),
            y: if i & 1 == 0 {
                D::Points(g.f())
            } else {
                D::Percent(g.f())
            },
        };
        let (x, y) = origin.resolve(dx, dy);
        assert_eq!(
            [bits(x), bits(y)],
            [
                bits(c::resolve(&origin.x, dx)),
                bits(c::resolve(&origin.y, dy))
            ],
            "{i} {origin:?} {dx} {dy}"
        );
        if i % 64 == 0 {
            let text = c::render(|dst| {
                k::ks_svg_origin_css(c::pack(&origin.x).0, c::pack(&origin.y).0, dst).unwrap()
            });
            assert_eq!(origin.css(), text, "{i} {origin:?}");
            let raw = d.0.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
            assert_eq!(
                d.css(),
                c::render(|dst| k::ks_svg_dash_css(&raw, dst).unwrap()),
                "{i} {d:?}"
            );
        }
        let op = [
            "hue-rotate",
            "opacity",
            "blur",
            "brightness",
            "contrast",
            "invert",
            "grayscale",
            "saturate",
            "sepia",
            "drop-shadow",
        ][i % 10];
        let unit = match op {
            "blur" | "drop-shadow" => "px",
            "hue-rotate" => ["deg", "grad", "turn", "rad"][(i / 10) % 4],
            _ => {
                if (i / 10) % 2 == 0 {
                    "%"
                } else {
                    ""
                }
            }
        };
        let arg = g.f();
        let text = if op == "drop-shadow" {
            format!("{op}({arg}px -0px 1px)")
        } else {
            format!("{op}({arg}{unit})")
        };
        let result = ks_filter(&text);
        accepted += usize::from(result.is_some());
        assert_eq!(
            result.map(filter_bits),
            c::filters(&text).map(filter_bits),
            "{i} {text}"
        );
    }
    println!("{n} arrays, origins and filter inputs, {nonempty} nonempty patterns, {accepted} accepted filters");
}
