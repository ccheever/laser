fn encoded_direction(d: Direction) -> (u32, u32) {
    match d {
        Direction::Angle(a) => (0, a.to_bits()),
        Direction::Corner { right, bottom } => (1, right as u32 | ((bottom as u32) << 1)),
    }
}
fn packed_kind(kind: GradientKind) -> [u32; 8] {
    let mut v = [0; 8];
    let length = |x: Length, bit: u32, v: &mut [u32; 8]| match x {
        Length::Px(p) => p.to_bits(),
        Length::Percent(n) => {
            v[4] |= bit;
            n.to_bits()
        }
    };
    let at = match kind {
        GradientKind::Linear(d) => {
            (v[0], v[1]) = encoded_direction(d);
            return v;
        }
        GradientKind::Conic { from, at } => {
            v[0] = 2;
            v[1] = from.to_bits();
            at
        }
        GradientKind::Radial { circle, size, at } => {
            v[0] = 3;
            v[4] = (circle as u32) << 4;
            match size {
                RadialSize::Extent(e) => v[5] = e as u32,
                RadialSize::Radii([a, b]) => {
                    v[5] = 4;
                    v[6] = length(a, 4, &mut v);
                    v[7] = length(b, 8, &mut v)
                }
            }
            at
        }
    };
    v[2] = length(at[0], 1, &mut v);
    v[3] = length(at[1], 2, &mut v);
    v
}
fn packed_point(at: f32, tag: u32) -> u64 {
    u64::from(at.to_bits()) | (u64::from(tag) << 32)
}
fn positions(stops: &[Stop]) -> Vec<u64> {
    stops
        .iter()
        .map(|s| packed_point(s.at, s.unit as u32))
        .collect()
}
fn pixels(stops: &[(f32, Color)]) -> Vec<u64> {
    stops.iter().map(|&(p, c)| packed_point(p, c.0)).collect()
}
fn authored(c: ColorValue) -> [u32; 5] {
    use ColorValue::*;
    match c {
        Fixed(x) => [0, x.0, 0, 0, 0],
        LightDark(a, b) => [1, a.0, b.0, 0, 0],
        Role(x) => [2, x.into(), 0, 0, 0],
        Platform(x) => [3, x.into(), 0, 0, 0],
        Wide(x) => [4, x.into(), 0, 0, 0],
        Moving([a, b, c], alpha) => [
            5,
            a as u16 as u32,
            b as u16 as u32,
            c as u16 as u32,
            alpha.into(),
        ],
        Profiled(x) => [6, x.into(), 0, 0, 0],
    }
}
fn method_code(h: Option<exact_color::Interpolation>) -> u32 {
    h.map_or(0, |h| (1 + h.space as u32) | ((h.hue as u32) << 8))
}
fn half(row: &mut [u64], w: exact_color::Wide) {
    row[..3].copy_from_slice(&w.c.map(f64::to_bits));
    row[3] = w.alpha.to_bits();
    row[4] = w.space as u64;
    for (i, flag) in w.missing.into_iter().enumerate() {
        row[4] |= (flag as u64) << (8 + i);
    }
}
fn response(
    s: &Stop,
    dark: bool,
    lookup: Lookup<'_>,
    pixels: bool,
    resolve: impl FnOnce(ColorValue, bool) -> u32,
) -> [u64; 12] {
    let mut row = [0; 12];
    row[0] = packed_point(s.at, authored(s.color)[0]);
    if let ColorValue::Wide(id) = s.color {
        if let Some(w) = lookup(id) {
            row[1] =
                8 | w.dark.is_some() as u64 | (w.modern[0] as u64) << 1 | (w.modern[1] as u64) << 2;
            half(&mut row[2..], w.light);
            if let Some(d) = w.dark {
                half(&mut row[7..], d)
            }
        }
    } else if pixels {
        row[1] = resolve(s.color, dark).into();
    }
    row
}
fn layer_header(g: &Gradient) -> [u32; 11] {
    let mut v = [0; 11];
    v[..8].copy_from_slice(&packed_kind(g.kind));
    v[8] = method_code(g.interpolation);
    v[9] = g.repeating as u32;
    v[10] = u32::try_from(g.stops.len()).unwrap();
    v
}
fn source_text(c: ColorValue, mode: ColorText) -> String {
    use crate::style::{profiled, roles, wide};
    let mut text = String::new();
    match c {
        ColorValue::Role(_) | ColorValue::Platform(_) => roles::reference_css(&mut text, c, mode),
        ColorValue::Wide(i) => {
            if let Some(w) = wide::wide(i) {
                text.push_str(&w.text)
            }
        }
        ColorValue::Profiled(i) => {
            if let Some(w) = profiled::profiled(i) {
                text.push_str(&w.text)
            }
        }
        _ => {}
    }
    text
}
