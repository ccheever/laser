use laser_style as k;
fn reason(code: u32) -> &'static str {
    use std::sync::OnceLock;
    static TEXT: [OnceLock<String>; 32] = [const { OnceLock::new() }; 32];
    TEXT[code as usize].get_or_init(|| {
        let mut bytes = vec![0; k::ks_grad_diagnostic(code, &mut []).unwrap() as usize];
        assert_eq!(
            k::ks_grad_diagnostic(code, &mut bytes).unwrap() as usize,
            bytes.len()
        );
        String::from_utf8(bytes).unwrap()
    })
}
fn slice(s: &str, w: u64) -> &str {
    let start = w as u32 as usize;
    &s[start..start + (w >> 32) as usize]
}
fn ks_slots(s: &str) -> usize {
    usize::try_from(
        u32::try_from(s.len())
            .ok()
            .and_then(|n| n.checked_add(1))
            .expect("gradient input exceeds the K span table"),
    )
    .unwrap()
}
pub fn split_top(s: &str, sep: char) -> Vec<&str> {
    let mut parts = vec![0; ks_slots(s)];
    let n = k::ks_grad_split(s.as_bytes(), sep as u32, &mut parts).unwrap() as usize;
    parts[..n].iter().map(|&w| slice(s, w)).collect()
}
pub fn refused_function(s: &str) -> Option<&'static str> {
    let n = k::ks_grad_refused(s.as_bytes(), false).unwrap();
    (n != 0).then(|| reason(n))
}
fn position(x: u32, percent: bool) -> Length {
    if percent {
        Length::Percent(f32::from_bits(x))
    } else {
        Length::Px(f32::from_bits(x))
    }
}
fn descriptor(v: &[u32]) -> GradientKind {
    let at = [position(v[2], v[4] & 1 != 0), position(v[3], v[4] & 2 != 0)];
    match v[0] {
        0 => GradientKind::Linear(Direction::Angle(f32::from_bits(v[1]))),
        1 => GradientKind::Linear(Direction::Corner {
            right: v[1] & 1 != 0,
            bottom: v[1] & 2 != 0,
        }),
        2 => GradientKind::Conic {
            from: f32::from_bits(v[1]),
            at,
        },
        3 => GradientKind::Radial {
            circle: v[4] & 16 != 0,
            at,
            size: match v[5] {
                4 => RadialSize::Radii([
                    position(v[6], v[4] & 4 != 0),
                    position(v[7], v[4] & 8 != 0),
                ]),
                i => RadialSize::Extent(
                    [
                        Extent::ClosestSide,
                        Extent::ClosestCorner,
                        Extent::FarthestSide,
                        Extent::FarthestCorner,
                    ][i as usize],
                ),
            },
        },
        _ => unreachable!(),
    }
}
fn how(code: u32) -> Option<exact_color::Interpolation> {
    use exact_color::{HueMethod::*, MixSpace::*};
    (code != 0).then(|| exact_color::Interpolation {
        space: match code & 31 {
            0 => Srgb,
            1 => SrgbLinear,
            2 => DisplayP3,
            3 => DisplayP3Linear,
            4 => A98Rgb,
            5 => ProphotoRgb,
            6 => Rec2020,
            7 => XyzD50,
            8 => XyzD65,
            9 => Lab,
            10 => Lch,
            11 => Oklab,
            12 => Oklch,
            16 => Hsl,
            17 => Hwb,
            _ => unreachable!(),
        },
        hue: [Shorter, Longer, Increasing, Decreasing][((code >> 5) & 3) as usize],
    })
}
fn ks_plain(s: &str) -> Option<ColorValue> {
    let v = k::ks_color_parse(s.as_bytes()).unwrap();
    (v >> 32 != 0).then(|| ColorValue::Fixed(Color(v as u32)))
}
fn ks_ink(s: &str) -> Option<ColorValue> {
    let answer = k::ks_grad_parse_ink(s.as_bytes(), &mut vec![0; s.len()]).unwrap();
    match answer.tag {
        3 => crate::style::roles::parse_platform(s),
        4 => crate::style::wide::parse_wide(s),
        6 => crate::style::profiled::parse_profiled(s),
        7 => None,
        tag => Some(from_packed(tag, answer.bits)),
    }
}
fn ks_one(s: &str) -> Result<Gradient, &'static str> {
    let mut args = vec![0; ks_slots(s)];
    let mut words = vec![0; ks_slots(s)];
    let mut text = vec![0; s.len()];
    let mut v = [0; 18];
    let mut req = [0; 4];
    let mut points = [0; 66];
    let mut tags = [0; 66];
    let mut payloads = [0; 66];
    let mut color = None;
    loop {
        let [tag, a, b, c, d] = color.map(authored).unwrap_or([7, 0, 0, 0, 0]);
        let action = k::ks_gradient_step(
            s.as_bytes(),
            &[k::KsColorValue { tag, a, b, c, d }],
            &mut v,
            &mut args,
            &mut words,
            &mut text,
            &mut req,
            &mut points,
            &mut tags,
            &mut payloads,
        )
        .unwrap();
        let token = std::str::from_utf8(&text[..req[0] as usize]).unwrap();
        color = match action {
            1 => crate::style::wide::parse_written(token),
            2 => crate::style::theme::resolved(token, |v| ks_ink(v).or_else(|| ks_plain(v)))
                .unwrap_or_else(|| ks_ink(token)),
            3 => ks_plain(token),
            4 => break,
            257..=287 => return Err(reason(action - 256)),
            _ => panic!("invalid K layer transaction {action} for {s:?}"),
        }
    }
    let stops = points[..v[15] as usize]
        .iter()
        .enumerate()
        .map(|(i, &w)| Stop {
            color: from_packed(tags[i], payloads[i]),
            at: f32::from_bits(w as u32),
            unit: [StopUnit::Percent, StopUnit::Px, StopUnit::Auto][(w >> 32) as usize],
        })
        .collect();
    Ok(Gradient {
        repeating: v[9] != 0,
        kind: descriptor(&v),
        stops,
        interpolation: how(v[8]),
    })
}
fn ks_check(s: &str, mask: bool) -> Result<Vec<Gradient>, &'static str> {
    let mut parts = [0; 4];
    let n = k::ks_grad_layers(s.as_bytes(), &mut parts).unwrap();
    ks_parts(s, mask, n, parts)
}
fn ks_parts(s: &str, mask: bool, n: u32, parts: [u64; 4]) -> Result<Vec<Gradient>, &'static str> {
    if n == 5 {
        return Err(reason(7));
    }
    let layers = parts[..n as usize]
        .iter()
        .map(|&w| ks_one(slice(s, w)))
        .collect::<Result<Vec<_>, _>>()?;
    if mask && !k::ks_grad_mask(n).unwrap() {
        return Err(reason(8));
    }
    Ok(layers)
}
fn from_packed(tag: u32, x: u64) -> ColorValue {
    use ColorValue::*;
    match tag {
        0 => Fixed(Color(x as u32)),
        1 => LightDark(Color(x as u32), Color((x >> 32) as u32)),
        2 => Role(x as u8),
        3 => Platform(x as u16),
        4 => Wide(x as u16),
        5 => Moving(
            [x as i16, (x >> 16) as i16, (x >> 32) as i16],
            (x >> 48) as u8,
        ),
        6 => Profiled(x as u16),
        _ => unreachable!(),
    }
}
