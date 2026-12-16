use exact_kernel_style::{
    gradient::ColorText,
    style::{BackdropFilter, BackdropOp, roles, theme, wide, profiled},
    Color, ColorValue, StyleId, StyleValue, StyleValueError,
};
use laser_style as k;
include!("effects_errors.inc");
pub fn space(kind: u32, s: &str) -> Option<[f32; 5]> {
    transform(kind,s,0,false)
}
pub fn transform(kind:u32, s:&str, flags:u32, web:bool) -> Option<[f32;5]> {
    let mut v = [0; 5];
    k::ks_fx_transform(flags, web, kind, s.as_bytes(), &mut v)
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
    let mut raw = k::KsStyleValue::default();
    let mut s = "";
    raw.tag = match v {
        StyleValue::Number(x) => { raw.bits=x.to_bits(); 0 }
        StyleValue::Text(t) => { s=t; 1 }
        StyleValue::Percent(x) => { raw.bits=x.to_bits(); 2 }
        StyleValue::Auto => 3,
        StyleValue::Vec2(x,y) => { raw.xBits=x.to_bits(); raw.yBits=y.to_bits(); 4 }
    };
    let mut error = k::KsError::default();
    let r = k::ks_fx_scalar(style as u32, &raw, s.as_bytes(), ready, &mut error).unwrap();
    Some(match r >> 32 {
        0 => return None,
        1 => Ok(f32::from_bits(r as u32)),
        2 => Err(StyleValueError::WrongKind {
            style,
            expected: ROW[error.detail as usize],
        }),
        3 => stroke(s)
            .map(|e| e.0)
            .map_err(|reason| StyleValueError::BadTextStroke { style, reason }),
        _ => unreachable!(),
    })
}
pub fn backdrop(s: &str) -> Result<BackdropFilter, &'static str> {
    backdrop_linked(s, 32)
}
pub fn backdrop_linked(s: &str, flags: u32) -> Result<BackdropFilter, &'static str> {
    let mut v = [0; 4];
    let n = k::ks_fx_filter(flags,s.as_bytes(), &mut v).unwrap() as usize;
    if n == u32::MAX as usize {
        return Err("`backdrop-filter` is not linked into this artifact (LLP 1053.000 §2)");
    }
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

fn pigment(op: u32, word: &str) -> Option<ColorValue> {
    let c = k::ks_fx_pigment(op, word.as_bytes(), &mut vec![0; word.len()]).unwrap();
    match c.tag {
        3 => roles::parse_platform(word),
        4 => wide::parse_wide(word),
        6 => profiled::parse_profiled(word),
        7 => None,
        _ => unpack(c),
    }
}
fn request_color(op: u32, word: &str) -> Option<ColorValue> {
    if op == 1 {
        if let Some(result) = theme::resolved(word, |replacement| {
            pigment(1, replacement).or_else(|| pigment(2, replacement))
        }) {
            return result;
        }
    }
    pigment(op, word)
}
fn project(v: k::KsRowValue, rows: &[u32]) -> Vec<Row> {
    assert_ne!(v.tag, 0);
    (0..v.bits as u32).map(|i| {
        let mut data = [0; 5];
        let c = k::ks_fx_layer(v, rows, i, &mut data).unwrap();
        (data, unpack(c))
    }).collect()
}
pub fn shadow(kind: u32, s: &str, flags: u32) -> Option<Vec<Row>> {
    let mut rows = [0; 80];
    let v = k::ks_fx_shadow(flags, cfg!(target_arch="wasm32"), kind==2, theme::bound(),
                            s.as_bytes(), &mut rows).unwrap();
    match (v.tag, v.payload) {
        (u32::MAX, 23) => paint(kind, s).ok(),
        (u32::MAX, _) => None,
        _ => Some(project(v, &rows)),
    }
}

// Borrow the registry's strings and return their ranges in one byte pool.
pub fn resources(color: ColorValue) -> (Vec<k::KsPaintRow>, Vec<u8>) {
    use ColorValue::*;
    let mut rows = Vec::new();
    let mut pool = Vec::new();
    let mut current = color;
    loop {
        let v = pack(Some(current));
        let mut row = k::KsPaintRow { tag:v.tag, id:v.bits as u32,
            value:pack(None), ..Default::default() };
        match current {
            Role(id) => {
                let Some(next) = roles::overridden(id) else { break };
                if rows.iter().any(|r: &k::KsPaintRow| r.tag==2 && r.id==id as u32) { break }
                row.value = pack(Some(next));
                rows.push(row);
                current = next;
                continue;
            }
            Platform(id) => {
                let Some(resource) = roles::platform(id) else { break };
                row.value = pack(Some(resource.fallback));
                pool.extend_from_slice(resource.text.as_bytes());
                row.count = pool.len().try_into().unwrap();
                if let Some(web) = &resource.web {
                    row.flags = 4;
                    row.web = row.count;
                    row.size = web.len().try_into().unwrap();
                    pool.extend_from_slice(web.as_bytes());
                }
            }
            Wide(id) => {
                let Some(resource) = wide::wide(id) else { break };
                pool.extend_from_slice(resource.text.as_bytes());
                row.count = pool.len().try_into().unwrap();
            }
            Profiled(id) => {
                let Some(resource) = profiled::profiled(id) else { break };
                pool.extend_from_slice(resource.text.as_bytes());
                row.count = pool.len().try_into().unwrap();
            }
            _ => break,
        }
        rows.push(row);
        break;
    }
    (rows, pool)
}
pub fn neutral() -> bool {
    matches!(roles::column(), roles::Column::Neutral)
}
fn spelling(c: ColorValue, mode: ColorText) -> String {
    let (rows, pool) = resources(c);
    render(|dst| k::ks_fx_spelling(pack(Some(c)), &rows, &pool, neutral(),
            roles::ks_fx_live(), mode == ColorText::Wire, dst).unwrap())
}
pub fn paint(kind: u32, s: &str) -> Result<Vec<Row>, &'static str> {
    session(kind,s,0,false)
}
pub fn session(kind:u32, s:&str, flags:u32, web:bool) -> Result<Vec<Row>, &'static str> {
    let (mut state, mut rows, mut tags, mut bits) = ([0; 18], [0; 80], [0; 8], [0; 8]);
    let mut reply = None;
    let mut start = true;
    loop {
        let v = k::ks_fx_session(flags, web, kind, s.as_bytes(), start, pack(reply),
                               &mut state, &mut rows, &mut tags, &mut bits).unwrap();
        if v.tag != u32::MAX {
            return Ok(project(v, &rows));
        }
        start = false;
        match v.payload {
            1 | 2 => {
                let word = &s[state[11] as usize..state[12] as usize];
                reply = request_color(v.payload, word);
            }
            22 => return Err("`-webkit-text-stroke` is not linked into this artifact"),
            code => return Err(PAINT[code as usize]),
        }
    }
}
pub fn stroke(s: &str) -> Result<(f32, Option<ColorValue>), &'static str> {
    stroke_linked(s,0,false)
}
pub fn stroke_linked(s:&str, flags:u32, web:bool) -> Result<(f32, Option<ColorValue>), &'static str> {
    let rows = session(3,s,flags,web)?;
    Ok((f32::from_bits(rows[0].0[1]), rows[0].1))
}
pub fn text(kind: u32, rows: impl Iterator<Item = Row>, mode: ColorText) -> String {
    let mut result = String::new();
    let mut empty = true;
    for (i, (data, c)) in rows.enumerate() {
        empty = false;
        let mut color = String::new();
        if let Some(c) = c {
            color = spelling(c, mode)
        }
        result += &render(|d| k::ks_fx_paint_css(kind, i > 0, &data, color.as_bytes(), d).unwrap());
    }
    if empty {
        return render(|d| k::ks_fx_paint_css(0, false, &[], &[], d).unwrap());
    }
    result
}
pub fn filter_color(word:&str) -> Option<ColorValue> {
    request_color(1,word).or_else(||request_color(2,word))
}
