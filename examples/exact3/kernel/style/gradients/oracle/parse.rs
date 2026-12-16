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
pub fn split_top(s: &str, sep: char) -> Vec<&str> {
    let mut parts = vec![0; s.len() + 1];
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
fn ks_one(s: &str) -> Result<Gradient, &'static str> {
    let mut words = vec![0; s.len() + 1];
    let mut v = [0; 13];
    let err = k::ks_grad_header(s.as_bytes(), &mut words, &mut v).unwrap();
    if err != 0 {
        return Err(reason(err));
    }
    let mut count = 0;
    let mut points = Vec::new();
    let mut tags = Vec::new();
    let mut payloads = Vec::new();
    let mut text = vec![0; s.len()];
    if v[12] != 0 {
        let args = split_top(&s[v[10] as usize..v[11] as usize], ',');
        let cap = args.len() * 2;
        points.resize(cap, 0);
        tags.resize(cap, 0);
        payloads.resize(cap, 0);
        for arg in args {
            let mut req = [0; 4];
            let status =
                k::ks_grad_stop(arg.as_bytes(), v[0] == 2, &mut words, &mut text, &mut req)
                    .unwrap();
            let token = std::str::from_utf8(&text[..req[0] as usize]).unwrap();
            let mut color = None;
            let mut stage = 0;
            loop {
                stage = k::ks_grad_color_request(req[0] as u32, stage, color.is_some()).unwrap();
                color = match stage {
                    0 => break,
                    1 => crate::style::wide::parse_written(token),
                    2 => ColorValue::parse_light_dark(token),
                    3 => Color::parse(token).map(ColorValue::Fixed),
                    _ => unreachable!(),
                }
            }
            let tag = match color {
                None => 0,
                Some(ColorValue::Profiled(_)) => 2,
                _ => 1,
            };
            let err = k::ks_grad_result(status, tag).unwrap();
            if err != 0 {
                return Err(reason(err));
            }
            let [tag, a, b, c, d] = authored(color.unwrap());
            count = k::ks_grad_append(
                &req,
                &[k::KsColorValue { tag, a, b, c, d }],
                count,
                &mut points,
                &mut tags,
                &mut payloads,
            )
            .unwrap();
            assert_ne!(count, u32::MAX);
        }
    }
    points.truncate(count as usize);
    let err = k::ks_grad_finish(v[0] == 3, &mut points).unwrap();
    if err != 0 {
        return Err(reason(err));
    }
    let stops = points
        .into_iter()
        .enumerate()
        .map(|(i, w)| Stop {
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
