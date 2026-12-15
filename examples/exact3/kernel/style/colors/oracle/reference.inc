use exact_color::Wide;
use exact_kernel_style::style::{profiled as p, wide as w};
use exact_kernel_style::{Color, ColorValue};
type Words = [u64; 14];
fn scope() -> p::DeclarationScope {
    p::declarations([
        ("--Brand", "a.icc", "auto"),
        ("--Brand", "other", "auto"),
        ("--b", "b.icc", "relative"),
        ("--dci-p3", "override", "auto"),
    ])
}
fn wide(v: &mut [u64], c: Wide) {
    v[0..3].copy_from_slice(&c.c.map(f64::to_bits));
    v[3] = c.alpha.to_bits();
    v[4] = c.space as u64;
    for (i, m) in c.missing.into_iter().enumerate() {
        v[4] |= (m as u64) << (8 + i)
    }
}
fn parse(mode: u32, s: &str) -> Option<(Words, String)> {
    let mut v = [0; 14];
    let css = match mode {
        0 | 1 => {
            let c = if mode == 0 {
                Color::parse(s)
            } else {
                Color::parse_hex(s)
            }?;
            v[0] = c.0 as u64;
            String::new()
        }
        2 | 3 => {
            let id = if mode == 2 {
                w::parse_wide(s)
            } else {
                w::parse_written(s)
            }?;
            let ColorValue::Wide(id) = id else { panic!() };
            let c = w::wide(id).unwrap();
            v[0] = c.dark.is_some() as u64 | (c.modern[0] as u64) << 1 | (c.modern[1] as u64) << 2;
            wide(&mut v[1..], c.light);
            if let Some(d) = c.dark {
                wide(&mut v[6..], d)
            }
            match c.fallback() {
                ColorValue::Fixed(a) => v[11] = a.0 as u64,
                ColorValue::LightDark(a, b) => {
                    v[11] = a.0 as u64;
                    v[12] = b.0 as u64
                }
                _ => panic!(),
            }
            assert_eq!(c.half(false), c.light);
            assert_eq!(c.half(true), c.dark.unwrap_or(c.light));
            c.text.to_string()
        }
        4 => {
            let ColorValue::Profiled(id) = p::parse_profiled(s)? else {
                panic!()
            };
            let c = p::profiled(id).unwrap();
            v[0] = match &c.source {
                p::Source::Named(name) => {
                    1 + exact_color::PROFILES
                        .iter()
                        .position(|x| x.1 == *name)
                        .unwrap() as u64
                }
                p::Source::Icc { src, intent } => match (&**src, &**intent) {
                    ("a.icc", "auto") => 13,
                    ("b.icc", "relative") => 15,
                    _ => panic!(),
                },
            };
            v[1] = c.components.len() as u64;
            for (i, x) in c.components.iter().enumerate() {
                v[2 + i] = x.to_bits() as u64
            }
            v[6] = c.alpha.to_bits() as u64;
            c.text.to_string()
        }
        _ => panic!(),
    };
    Some((v, css))
}
