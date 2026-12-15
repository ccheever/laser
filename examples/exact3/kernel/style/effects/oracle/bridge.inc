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
pub fn paint(kind: u32, s: &str) -> Result<Vec<Row>, &'static str> {
    let mut rows = Vec::new();
    let mut state = [0; 14];
    let mut event = 0;
    let mut color = None;
    loop {
        event = match k::ks_fx_paint(kind, s.as_bytes(), event, &mut state).unwrap() {
            0 => return Ok(rows),
            1 => {
                let word = &s[state[11] as usize..state[12] as usize];
                color = ColorValue::parse_light_dark(word)
                    .or_else(|| Color::parse(word).map(ColorValue::Fixed));
                if color.is_none() {
                    2
                } else {
                    if kind == 4 {
                        rows.push(([0; 5], color.take()))
                    }
                    1
                }
            }
            2 => {
                rows.push((state[6..11].try_into().unwrap(), color.take()));
                3
            }
            code => return Err(PAINT[code as usize]),
        };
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
