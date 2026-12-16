use exact_kernel_style::{
    gradient::{color_text, ColorText},
    style::{BackdropFilter, BackdropOp},
    Color, ColorValue, StyleId, StyleValue, StyleValueError,
};
use laser_style as k;
include!("effects_errors.inc");
pub fn space(kind: u32, s: &str) -> Option<[f32; 5]> {
    let mut v = [0; 5];
    k::ks_fx_space(kind, s.as_bytes(), &mut v)
        .unwrap()
        .then(|| v.map(f32::from_bits))
}
pub fn render(f: impl Fn(&mut [u8]) -> u64) -> String {
    let mut data = vec![0; 96];
    let n = f(&mut data) as usize;
    if n > data.len() {
        data.resize(n, 0);
        assert_eq!(f(&mut data), n as u64)
    }
    data.truncate(n);
    String::from_utf8(data).unwrap()
}
pub fn axis(a: [f32; 3]) -> String {
    render(|d| k::ks_fx_axis_css(a[0], a[1], a[2], d).unwrap())
}
pub fn value(
    style: StyleId,
    v: &StyleValue,
    ready: bool,
    stroke: fn(&str) -> Result<(f32, Option<ColorValue>), &'static str>,
) -> Option<Result<f32, StyleValueError>> {
    use StyleId::*;
    let row = match style {
        Rotate => 1,
        TranslateZ => 2,
        Perspective => 3,
        SymbolValue => 4,
        TextStrokeWidth => 5,
        FontStretch => 6,
        _ => 0,
    };
    let (tag, x, s) = match v {
        StyleValue::Number(x) => (1, *x, ""),
        StyleValue::Percent(x) => (2, *x, ""),
        StyleValue::Text(t) => (3, 0., &**t),
        _ => (0, 0., ""),
    };
    let r = k::ks_fx_value(row, tag, x, s.as_bytes(), ready).unwrap();
    Some(match r >> 32 {
        0 => return None,
        1 => Ok(f32::from_bits(r as u32)),
        2 => Err(StyleValueError::WrongKind {
            style,
            expected: ROW[row as usize],
        }),
        3 => stroke(s)
            .map(|e| e.0)
            .map_err(|reason| StyleValueError::BadTextStroke { style, reason }),
        _ => unreachable!(),
    })
}
pub fn backdrop(s: &str) -> Result<BackdropFilter, &'static str> {
    let mut v = [0; 4];
    let n = k::ks_fx_backdrop(s.as_bytes(), &mut v).unwrap() as usize;
    if n > 2 {
        return Err(BACK[n]);
    }
    Ok(BackdropFilter(
        v[..n * 2]
            .chunks_exact(2)
            .map(|w| {
                let x = f32::from_bits(w[1]);
                match w[0] {
                    2 => BackdropOp::Blur(x),
                    10 => BackdropOp::Saturate(x),
                    _ => unreachable!(),
                }
            })
            .collect(),
    ))
}
pub fn ops(v: &BackdropFilter) -> Vec<u32> {
    v.0.iter()
        .flat_map(|op| match op {
            BackdropOp::Blur(n) => [2, n.to_bits()],
            BackdropOp::Saturate(n) => [10, n.to_bits()],
        })
        .collect()
}
pub fn backdrop_css(v: &BackdropFilter) -> String {
    let op = ops(v);
    render(|d| k::ks_fx_backdrop_css(&op, d).unwrap())
}
pub type Row = ([u32; 5], Option<ColorValue>);
pub fn pack(value: Option<ColorValue>) -> k::KsPackedColor {
    use ColorValue::*;
    let (tag, bits) = match value {
        None => (7, 0),
        Some(Fixed(c)) => (0, u64::from(c.0)),
        Some(LightDark(a, b)) => (1, u64::from(a.0) | (u64::from(b.0) << 32)),
        Some(Role(id)) => (2, id.into()),
        Some(Platform(id)) => (3, id.into()),
        Some(Wide(id)) => (4, id.into()),
        Some(Moving([a, b, c], d)) => (5, a as u16 as u64 | ((b as u16 as u64) << 16)
            | ((c as u16 as u64) << 32) | (u64::from(d) << 48)),
        Some(Profiled(id)) => (6, id.into()),
    };
    k::KsPackedColor { tag, bits }
}

pub fn unpack(c: k::KsPackedColor) -> Option<ColorValue> {
    use ColorValue::*;
    let v = c.bits;
    Some(match c.tag {
        0 => Fixed(Color(v as u32)),
        1 => LightDark(Color(v as u32), Color((v >> 32) as u32)),
        2 => Role(v as u8),
        3 => Platform(v as u16),
        4 => Wide(v as u16),
        5 => Moving([v as i16, (v >> 16) as i16, (v >> 32) as i16], (v >> 48) as u8),
        6 => Profiled(v as u16),
        8 => return None,
        _ => unreachable!(),
    })
}

pub fn paint(kind: u32, s: &str) -> Result<Vec<Row>, &'static str> {
    let (mut state, mut rows, mut tags, mut bits) = ([0; 18], [0; 80], [0; 8], [0; 8]);
    let mut reply = None;
    let mut start = true;
    loop {
        let v = k::ks_fx_layers(kind, s.as_bytes(), start, pack(reply),
                               &mut state, &mut rows, &mut tags, &mut bits).unwrap();
        if v.tag != u32::MAX {
            assert_ne!(v.tag, 0);
            return Ok((0..v.bits as u32).map(|i| {
                let mut data = [0; 5];
                let c = k::ks_fx_layer(v, &rows, i, &mut data).unwrap();
                (data, unpack(c))
            }).collect());
        }
        start = false;
        match v.payload {
            1 | 2 => {
                let word = &s[state[11] as usize..state[12] as usize];
                reply = if v.payload == 1 {
                    ColorValue::parse_light_dark(word)
                } else {
                    Color::parse(word).map(ColorValue::Fixed)
                };
            }
            code => return Err(PAINT[code as usize]),
        }
    }
}
pub fn stroke(s: &str) -> Result<(f32, Option<ColorValue>), &'static str> {
    let rows = paint(3, s)?;
    Ok((f32::from_bits(rows[0].0[1]), rows[0].1))
}
pub fn text(kind: u32, rows: impl Iterator<Item = Row>, mode: ColorText) -> String {
    let mut result = String::new();
    let mut empty = true;
    for (i, (data, c)) in rows.enumerate() {
        empty = false;
        let mut color = String::new();
        if let Some(c) = c {
            color_text(&mut color, c, mode)
        }
        result += &render(|d| k::ks_fx_paint_css(kind, i > 0, &data, color.as_bytes(), d).unwrap());
    }
    if empty {
        return render(|d| k::ks_fx_paint_css(0, false, &[], &[], d).unwrap());
    }
    result
}
