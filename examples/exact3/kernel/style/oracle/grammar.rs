// A stock-crate example. No symbols from the overlay are linked.
use exact_kernel_style::{
    position_try::PositionTryFallbacks,
    ratio::AspectRatio,
    style::{cells, env},
    Dimension,
};
use laser_style as k;
mod pixel {
    include!("pixel.inc");
}
mod viewport {
    use super::pixel::parse_pixel_length;
    use exact_kernel_style::{Dimension, ViewportUnit};
    pub mod inner {
        use super::{Dimension, ViewportUnit};
        include!("viewport.inc");
    }
    pub fn parse(s: &str) -> Option<Dimension> {
        inner::parse(s)
    }
}
struct Rng(u64);
impl Rng {
    fn word(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as u32
    }
    fn pick<'a>(&mut self, v: &'a [&'a str]) -> &'a str {
        v[self.word() as usize % v.len()]
    }
    fn ws(&mut self) -> &'static str {
        self.pick(&[
            " ", "", "", "\x0c", "  ", "\u{2000}", "\n", "\t", "\r", "\x0b", "\u{0085}",
        ])
    }
    fn number(&mut self) -> String {
        let mut s = self.pick(&["-", "+", "", "", "++"]).to_owned();
        if self.word() % 3 == 0 {
            s.push_str(self.pick(&[
                "0",
                "1",
                "",
                "3.4028235e38",
                "0e-9999",
                "-0",
                "1e999",
                "NaN",
                "1.",
                "(2)",
                "界",
                "\0",
                "0.0000000000000000001",
            ]));
        } else {
            if self.word() % 6 != 0 {
                s.push_str(&(self.word() % 10000).to_string())
            }
            if self.word() % 2 == 0 {
                s.push('.');
                s.push_str(&self.word().to_string())
            }
            if self.word() % 4 == 0 {
                s.push_str(self.pick(&["e", "E-", "e+", "e--"]));
                s.push_str(&(self.word() % 360).to_string())
            }
        }
        s
    }
    fn list(&mut self, words: &[&str], delim: &[&str]) -> String {
        let mut s = String::from(self.ws());
        for i in 0..self.word() % 7 {
            if i != 0 {
                s.push_str(self.pick(delim))
            }
            s.push_str(self.pick(words));
        }
        s.push_str(self.ws());
        s
    }
}
fn main() {
    let mut rng = Rng(0xae11_fad8_2376_3007);
    let mut count = 0u64;
    for i in 0..1_000_000 {
        let num = if i == 0 {
            "0".repeat(4096)
        } else {
            rng.number()
        };
        let px = format!(
            "{}{}",
            num,
            rng.pick(&["px", "Px", "PX", "", "", "p", "\tpx", "\0"])
        );
        assert_eq!(
            pixel::parse_pixel_length(&px)
                .map(f32::to_bits)
                .unwrap_or(u32::MAX),
            k::ks_style_parse_pixel_length(px.as_bytes()).unwrap(),
            "pixel {i} {px:?}"
        );
        let v = format!(
            "{}{}{}{}",
            rng.ws(),
            num,
            rng.pick(&[
                "vw", "VH", "vmin", "vMAX", "svw", "svH", "lvW", "lvh", "Dvw", "dvh", "dvw)", "v",
                ""
            ]),
            rng.ws()
        );
        let expected = match viewport::parse(&v) {
            Some(Dimension::Viewport(u, n)) => (u as u32, n.to_bits()),
            _ => (u32::MAX, 0),
        };
        let got = k::ks_viewport_parse(v.as_bytes()).unwrap();
        assert_eq!(expected, (got.unit, got.valueBits), "viewport {i} {v:?}");
        let ratio = format!(
            "{}{}{}{}{}{}",
            rng.pick(&["auto ", "", "AUTO\t", "", " "]),
            num,
            rng.pick(&["/", " / ", " /\n", "", " ", "//"]),
            rng.number(),
            rng.ws(),
            rng.pick(&["", "auto", "", "/", ""])
        );
        let want = AspectRatio::parse(&ratio)
            .map(|r| {
                (
                    u32::from(r.auto) + 2 * u32::from(r.ratio.is_some()),
                    r.ratio.unwrap_or_default().map(f32::to_bits),
                )
            })
            .unwrap_or_default();
        let a = k::ks_aspect_ratio_parse(ratio.as_bytes()).unwrap();
        assert_eq!(
            want,
            (a.flags, [a.widthBits, a.heightBits]),
            "ratio {i} {ratio:?}"
        );
        let f = rng.list(
            &[
                "flip-start",
                "FLIP-inline",
                "flip-block",
                "flip-inline",
                "flip-block",
                "flip-START",
                "none",
                "",
                ",",
                "\0",
            ],
            &[" ", ",\n", "\x0c", "\t", ",", " ", ",,"],
        );
        let want = PositionTryFallbacks::parse(&f).map(|v| v.css());
        let mut bytes = vec![0; f.len()];
        let n = k::ks_position_try_fallbacks_parse(f.as_bytes(), &mut bytes).unwrap();
        let got = if n == -1 {
            None
        } else {
            let mut buf = vec![0; f.len() * 2 + 4];
            let size = k::ks_position_try_fallbacks_css(&bytes[..n as usize], &mut buf).unwrap();
            Some(
                std::str::from_utf8(&buf[..size as usize])
                    .unwrap()
                    .to_owned(),
            )
        };
        assert_eq!(want, got, "fallback {i} {f:?}");
        let s = rng.list(
            &[
                "auto",
                "none",
                "top",
                "bottom",
                "keyboard",
                "container",
                "left",
                "right",
                "align",
                "align bottom",
                "\0",
                "",
            ],
            &[" ", "\t", "\n", " ", "\x0b", "\x0c"],
        );
        let want = exact_schema::safe_area::Ignore::from_plan(s.trim_ascii())
            .map_or(u32::MAX, |v| v.bits() as u32);
        assert_eq!(
            want,
            k::ks_generated_safe_area_bits(s.as_bytes()).unwrap(),
            "safe area {i} {s:?}"
        );
        environment(&mut rng, i, &num);
        count += 1;
    }
    for byte in 0..=255 {
        if std::str::from_utf8(&[byte]).is_err() {
            let s = [byte];
            assert_eq!(k::ks_aspect_ratio_parse(&s).unwrap().flags, 0);
            assert_eq!(k::ks_viewport_parse(&s).unwrap().unit, u32::MAX);
            assert_eq!(k::ks_style_cells_parse(&s).unwrap(), u32::MAX);
            assert_eq!(k::ks_style_parse_pixel_length(&s).unwrap(), u32::MAX);
            assert_eq!(k::ks_position_try_fallbacks_parse(&s, &mut []).unwrap(), -1);
            assert_eq!(k::ks_generated_safe_area_bits(&s).unwrap(), u32::MAX);
            assert_eq!(k::ks_style_env_parse(&s, true).unwrap(), 4);
        }
    }
    println!("compared {count} seed ae11fad823763007");
}
include!("environment.inc");
