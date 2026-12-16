use exact_kernel_style::{
    gradient::{
        self as g, BackgroundImage, Direction, Extent, Gradient, GradientKind, Length, RadialSize,
        Stop, StopUnit,
    },
    style, Color, ColorValue,
};
include!("gradients_candidate.inc");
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
fn compare(s: &[u8], mask: bool) -> bool {
    let Ok(text) = std::str::from_utf8(s) else {
        assert_eq!(
            k::ks_grad_layers(s, &mut [0; 4]).unwrap(),
            5,
            "bad layers {s:?}"
        );
        assert_eq!(
            k::ks_grad_header(s, &mut [], &mut [0; 13]).unwrap(),
            6,
            "bad header {s:?}"
        );
        assert_eq!(
            k::ks_grad_stop(s, false, &mut [], &mut [], &mut [0; 4]).unwrap(),
            21,
            "bad stop {s:?}"
        );
        return false;
    };
    let expected = if mask {
        BackgroundImage::check_mask(text)
    } else {
        BackgroundImage::check(text)
    };
    let actual = ks_check(text, mask);
    assert_eq!(
        actual.as_deref().map_err(|&e| e),
        expected.as_ref().map(|m| m.layers()).map_err(|&e| e),
        "mask={mask} {text:?}"
    );
    actual.is_ok()
}
fn main() {
    let n = 1_000_000;
    let mut rng = Gen(203984195);
    let mut good = [0; 8];
    let ws = [
        "", " ", "\t", "\n", "\r\n", "\x0b", "\x0c", "\u{2003}", "\0",
    ];
    let funcs = [
        "linear-gradient",
        "radial-gradient",
        "conic-gradient",
        "REPEATING-LINEAR-GRADIENT",
        "Linear-Gradient",
        "url",
        "image-set",
        "bad",
        "cross-fade",
        "repeating-conic-gradient",
    ];
    let heads = [
        "",
        "to left top,",
        "TO RIGHT,",
        "to bottom top,",
        "0.25turn,",
        "1RAD,",
        "-0grad,",
        "300grad,",
        "to right in oklch longer hue,",
        "from 90deg at 10% 20%,",
        "at center,",
        "at left bottom,",
        "circle,",
        "closest-corner circle,",
        "ellipse 20px 50% at 10px,",
        "0,",
        "-2px,",
        "in xyz-d65,",
        "in oklab,",
        "in srgb,",
        "in display-p3-linear,",
        "in hsl shorter hue,",
        "IN OKLCH LONGER HUE,",
        "in bad,",
    ];
    let colors = [
        "red",
        " #00F",
        "currentcolor",
        "transparent",
        "rgb(2,3,4)",
        "rgba(255 0 0 / 0.5)",
        "lab(10% 1 2)",
        "light-dark(#000,white)",
        "CanvasText",
        "color(display-p3 1 0 0)",
        "no",
        "var(--hi)",
        "",
        "100%",
    ];
    let at = [
        "", " 10%", " 0", " 0px", " 33.2px", " 20% 10%", " +1e-4%", " -10px", " 1.5turn",
        " 180deg", " 1", " 101%", " NaN%", " 1em", " -0%",
    ];
    for i in 0..n {
        let f = rng.pick(&funcs);
        let w = rng.pick(&ws);
        let h = rng.pick(&heads);
        let a = rng.pick(&colors);
        let b = rng.pick(&colors);
        let p = rng.pick(&at);
        let q = rng.pick(&at);
        let arg = format!("{a}{w}{p}");
        let first = format!("{f}({h}{arg},{w}{b}{q})");
        let layer = format!("{}({h}{arg},{b}{q})", rng.pick(&funcs[..3]));
        let mut s = match i % 12 {
            0 => format!(
                "x-{first} ; {}",
                rng.pick(&[
                    "url(",
                    "image-set(",
                    "_cross-fade(",
                    "7url(",
                    "repeating-radial-gradient(",
                    "(url("
                ])
            ),
            1 => format!("{first}, linear-gradient(red,blue)"),
            2 => format!("{w}{first}{w}"),
            3 => format!("{}{}", first, rng.pick(&["x", "(", ")", ",", "\0", ""])),
            4 => format!("{}({h}{a}, {b})", rng.pick(&funcs[..4])),
            5 => format!("linear-gradient({a}, {b})"),
            6 => rng
                .pick(&[
                    "none",
                    "NONE",
                    "",
                    "🍏",
                    "(x,y),z",
                    "url(",
                    "image-set(",
                    "conic-gradient(,)",
                    "linear-gradient(red,blue)",
                ])
                .to_string(),
            7 if i % 997 == 7 => format!(
                "linear-gradient({}blue)",
                "red,".repeat(61 + rng.next() % 6)
            ),
            8 => format!("{layer}, {layer}"),
            9 if i % 101 == 9 => vec!["linear-gradient(red,blue)"; rng.next() % 6 + 1].join(","),
            _ => first.clone(),
        }
        .into_bytes();
        if i % 9973 == 0 {
            s = format!(
                "linear-gradient({}foo{},red)",
                "(".repeat(2048),
                ")".repeat(2048)
            )
            .into_bytes()
        }
        if i % 19 == 0 {
            let pos = rng.next() % (s.len() + 1);
            s.insert(pos, (i / 19) as u8);
        }
        let ok = compare(&s, false);
        let mask = compare(&s, true);
        let mut spans = [0; 4];
        let count = k::ks_grad_open_image(false, false, &s, &mut spans).unwrap();
        let parsed = if let Ok(text) = std::str::from_utf8(&s) {
            let got = ks_parts(text, false, count, spans).ok();
            let want = BackgroundImage::parse(text);
            assert_eq!(
                got.as_deref(),
                want.as_ref().map(BackgroundImage::layers),
                "parse {text:?}"
            );
            got.is_some()
        } else {
            assert_eq!(count, 5, "invalid image {s:?}");
            false
        };
        let ink = match i % 4 {
            0 => a,
            1 => b,
            2 => arg.as_str(),
            _ => layer.as_str(),
        };
        let actual = ks_ink(ink);
        assert_eq!(actual, ColorValue::parse_light_dark(ink), "ink {ink:?}");
        let sep = [' ', ',', '(', ')', '🍏', '\0', ';', '\t', 'e'][rng.next() % 9];
        let (split, refused) = if let Ok(text) = std::str::from_utf8(&s) {
            let parts = split_top(text, sep);
            assert_eq!(parts, g::split_top(text, sep), "sep {sep:?} {text:?}");
            let err = refused_function(text);
            assert_eq!(err, g::refused_function(text), "refused {text:?}");
            (!parts.is_empty(), err.is_some())
        } else {
            assert_eq!(k::ks_grad_split(&s, sep as u32, &mut []).unwrap(), u32::MAX);
            assert_eq!(k::ks_grad_refused(&s, false).unwrap(), 0);
            (false, false)
        };
        let got = ks_one(&layer);
        let want = BackgroundImage::check(&layer);
        assert_eq!(
            got.as_ref().map_err(|&e| e),
            want.as_ref().map(|x| x.gradient().unwrap()).map_err(|&e| e),
            "header {layer:?}"
        );
        let stop = compare(
            format!(
                "{}({arg},black)",
                rng.pick(&["linear-gradient", "conic-gradient"])
            )
            .as_bytes(),
            false,
        );
        for (v, pass) in good.iter_mut().zip([
            ok,
            mask,
            split,
            refused,
            got.is_ok(),
            stop,
            parsed,
            actual.is_some(),
        ]) {
            *v += pass as usize
        }
    }
    println!("{n} {good:?}")
}
