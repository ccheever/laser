use exact_kernel_style::{
    style::{metrics::Column, relative::Unit, scale, theme::typeface::TypeParts},
    DecodeError, MetricValue, StyleId, StyleValue, StyleValueError, ViewportUnit,
};
use laser_style as k;
pub const COLS: [Column; 6] = [
    Column::Web,
    Column::Ios,
    Column::Mac,
    Column::Neutral,
    Column::Material,
    Column::Terminal,
];

pub fn output(mut f: impl FnMut(&mut [u8]) -> u64) -> String {
    let mut b = vec![0; 64];
    loop {
        let n = f(&mut b) as usize;
        if n <= b.len() {
            b.truncate(n);
            return String::from_utf8(b).unwrap();
        }
        b.resize(n, 0);
    }
}
pub fn components(unit: &Unit) -> (u32, u32) {
    match unit {
        Unit::Rem => (0, 0),
        Unit::Em => (1, 0),
        Unit::TextStyle(i) => (2, *i as u32),
        Unit::Hairline => (3, 0),
        Unit::Ramp(i) => (4, *i as u32),
        Unit::TextStyleAtMost(i) => (5, *i as u32),
        Unit::Viewport(i) => (6, *i as u32),
        Unit::FontMath(_) => (7, 0),
    }
}
pub fn unit(tag: u32, index: u32) -> Unit {
    match tag {
        0 => Unit::Rem,
        1 => Unit::Em,
        2 => Unit::TextStyle(index as u8),
        3 => Unit::Hairline,
        4 => Unit::Ramp(index as u8),
        5 => Unit::TextStyleAtMost(index as u8),
        6 => Unit::Viewport(ViewportUnit::ALL[index as usize]),
        _ => unreachable!(),
    }
}
pub fn parse(s: &str, mode: u32) -> Option<(Unit, f32)> {
    let v = k::ks_len_parse(mode, s.as_bytes()).unwrap();
    (v != u64::MAX).then(|| {
        (
            unit(v as u32 & 255, (v as u32) >> 8),
            f32::from_bits((v >> 32) as u32),
        )
    })
}
pub fn bad(style: StyleId, code: u32) -> StyleValueError {
    let expected = match code {
        2 => "a length: a text style is a `font-size`",
        3 => "a size of text: `-exact-hairline` is a width",
        4 => "px: relative units are not built on this row",
        5 => "no length: relative units are lengths",
        6 => "a nonnegative length",
        _ => unreachable!(),
    };
    StyleValueError::WrongKind { style, expected }
}
pub fn relative(id: StyleId, s: &str) -> Result<Option<(Unit, f32)>, StyleValueError> {
    let Some((unit, n)) = parse(s, 0) else {
        return Ok(None);
    };
    match k::ks_len_accept(id.bit(), components(&unit).0, n).unwrap() {
        0 => Ok(None),
        1 => Ok(Some((unit, n))),
        code => Err(bad(id, code)),
    }
}
pub fn plain(
    id: StyleId,
    s: &str,
    zero: bool,
) -> Result<Option<StyleValue<'static>>, StyleValueError> {
    let z = k::ks_len_plain(id.bit(), s.as_bytes(), zero).unwrap();
    match (z >> 32) as u32 {
        0 => Ok(None),
        1 => Ok(Some(StyleValue::Number(f32::from_bits(z as u32) as f64))),
        code => Err(bad(id, code)),
    }
}
pub fn written(id: StyleId, m: MetricValue) -> Option<StyleValue<'static>> {
    let (tag, value, s) = match m {
        MetricValue::Number(v) => (0, v, ""),
        MetricValue::Text(t) => (1, 0., t),
        MetricValue::Em(v) => (2, v, ""),
        MetricValue::Rem(v) => (3, v, ""),
    };
    let mut out = [0.];
    match k::ks_len_written(id.bit(), tag, value, s.as_bytes(), &mut out).unwrap() {
        0 => None,
        1 => Some(StyleValue::Number(out[0])),
        2 => Some(StyleValue::Text(s.into())),
        3 => Some(StyleValue::Auto),
        4 => Some(StyleValue::Percent(out[0])),
        _ => unreachable!(),
    }
}
pub fn parts(s: &str) -> Option<TypeParts<'_>> {
    let mut d = [0; 10];
    if !k::ks_len_parts(s.as_bytes(), &mut d).unwrap() {
        return None;
    }
    let get = |i: usize| (d[i] != u32::MAX).then(|| &s[d[i] as usize..d[i + 1] as usize]);
    Some(TypeParts {
        style: get(0),
        weight: get(2),
        size: get(4)?,
        leading: get(6),
        family: get(8),
    })
}
pub fn members(mut s: &str) -> Vec<(bool, String)> {
    let mut result = Vec::new();
    loop {
        let mut d = [0; 3];
        let kind = k::ks_len_member(s.as_bytes(), &mut d).unwrap();
        let name = &s[d[1] as usize..d[2] as usize];
        let value = output(|buf| k::ks_len_member_text(kind, name.as_bytes(), buf).unwrap());
        result.push((kind == 0, value));
        if d[0] as usize == s.len() {
            return result;
        }
        s = &s[d[0] as usize + 1..];
    }
}
pub fn key(family: bool, comma: bool, s: &str) -> String {
    output(|dst| k::ks_len_key(s.as_bytes(), family, comma, dst).unwrap())
}
pub fn names(s: &str) -> Vec<&'static str> {
    let mut ids = [0; 32];
    let n = k::ks_len_references(s.as_bytes(), &mut ids).unwrap();
    ids[..n as usize]
        .iter()
        .map(|&id| scale::SCALE[id as usize].name)
        .collect()
}
fn compose(s: &str, mode: u32, mut submit: impl FnMut(&str) -> Option<String>) -> Option<String> {
    let mut dst = vec![0; s.len()];
    let mut state = [0; 6];
    let mut reply = 0;
    let mut word = None::<String>;
    loop {
        let value = word.as_deref().unwrap_or("");
        match k::ks_len_step(
            s.as_bytes(),
            mode,
            reply,
            value.as_bytes(),
            &mut state,
            &mut dst,
        )
        .unwrap()
        {
            0 => return None,
            1 => {
                dst.truncate(state[1] as usize);
                return Some(String::from_utf8(dst).unwrap());
            }
            2 => {
                assert!(state[2] < state[3]);
                word = submit(&s[state[2] as usize..state[3] as usize]);
                reply = if word.is_some() { 2 } else { 1 };
            }
            3 => {
                assert!(state[5] > dst.len() as u64);
                dst.resize(state[5] as usize, 0);
            }
            _ => unreachable!(),
        }
    }
}

pub fn rewrite(s: &str, math: bool, lookup: impl FnMut(&str) -> Option<String>) -> Option<String> {
    compose(s, math as u32, lookup)
}
pub fn fold(
    s: &str,
    linked: bool,
    mut lookup: impl FnMut(&str) -> Option<String>,
) -> Option<String> {
    compose(s, 2, |item| {
        let expr = rewrite(item, false, &mut lookup)?;
        evaluate(&expr, Column::Web, linked, true).map(|p| p.1)
    })
}
pub fn prefix(row: u32, tag: u32, id: u32, n: f32) -> Vec<u8> {
    let mut data = [0; 10];
    let end = k::ks_len_encode(row, tag, id, n.to_bits(), &mut data).unwrap();
    assert_ne!(end, 0);
    data[..end as usize].to_vec()
}
pub fn failure(needed: u32, available: usize) -> DecodeError {
    if needed == 0 {
        DecodeError::InvalidRelativeLength
    } else {
        DecodeError::Truncated {
            needed: needed as usize,
            available,
        }
    }
}

pub fn project(kind: u32, id: StyleId, s: &str) -> Option<StyleValue<'static>> {
    let mut data = [0; 3];
    let end = k::ks_len_longhand(kind, id.bit(), s.as_bytes(), &mut data).unwrap();
    if end == u32::MAX {
        return None;
    }
    Some(match data[0] as u32 {
        0 => StyleValue::Number(f64::from_bits(data[1])),
        1 => StyleValue::Text(s[(data[0] >> 32) as usize..end as usize].to_owned().into()),
        _ => unreachable!(),
    })
}
pub fn entry(kind: u32, s: &str, stack: impl Fn(&str) -> Option<u16>) -> Option<String> {
    let mut request = [0; 2];
    let mut reply = u32::MAX;
    let mut buf = vec![0; s.len()];
    loop {
        let n = k::ks_len_entry(kind, s.as_bytes(), reply, &mut request, &mut buf).unwrap();
        if n == u64::MAX {
            return None;
        }
        if n == u64::MAX - 1 {
            assert_eq!(reply, u32::MAX);
            reply = stack(&s[request[0] as usize..request[1] as usize])? as u32;
        } else if n > buf.len() as u64 {
            buf.resize(n as usize, 0);
        } else {
            buf.truncate(n as usize);
            return Some(String::from_utf8(buf).unwrap());
        }
    }
}

pub fn scale_value(name: &str, column: Column) -> Option<scale::ScaleValue> {
    let mut number = [0.];
    match k::ks_len_scale(name.as_bytes(), column as u32, &mut number).unwrap() {
        0 => Some(scale::ScaleValue::Px(number[0])),
        1 => Some(scale::ScaleValue::Cells(number[0])),
        2 => Some(scale::ScaleValue::Full),
        _ => None,
    }
}
pub fn source(cell: scale::ScaleCell) -> String {
    use scale::ScaleSource::*;
    let (tag, name, why) = match cell.source {
        Metric(m) => (0, m, ""),
        Stretch { metric, why } => (1, metric, why),
        Measured(id) => (2, id, ""),
        Guideline(id) => (3, id, ""),
        Full => (4, "", ""),
        Terminal => (5, "", ""),
    };
    output(|b| k::ks_len_describe(tag, name.as_bytes(), why.as_bytes(), b).unwrap())
}
pub fn folded(text: &str, linked: bool) -> Option<f32> {
    let mut cap = 64usize;
    loop {
        let v = k::ks_len_fold(
            text.as_bytes(),
            linked,
            &mut vec![0; cap],
            &mut vec![
                0;
                cap.saturating_mul(4)
                    .saturating_add(4)
                    .min(u32::MAX as usize)
            ],
            &mut vec![0; cap],
        )
        .unwrap();
        if v != u64::MAX {
            return (v != 0).then(|| f32::from_bits(v as u32));
        }
        let next = cap.saturating_mul(2).min(u32::MAX as usize);
        assert!(next > cap, "scale calculation exceeds the K scratch extent");
        cap = next;
    }
}

pub fn evaluate(s: &str, column: Column, linked: bool, shadow: bool) -> Option<(f32, String)> {
    let mut bytes = vec![0; s.len()];
    let mut css = vec![0; 64];
    let mut cap = 64usize;
    loop {
        let v = k::ks_len_evaluate(
            s.as_bytes(),
            column as u32,
            shadow,
            linked,
            &mut bytes,
            &mut vec![0; cap],
            &mut vec![
                0;
                cap.saturating_mul(4)
                    .saturating_add(4)
                    .min(u32::MAX as usize)
            ],
            &mut vec![0; cap],
            &mut css,
        )
        .unwrap();
        let size = v as u32 as usize;
        match v >> 32 {
            0 => return None,
            1 => return Some((f32::from_bits(v as u32), String::new())),
            2 => bytes.resize(size, 0),
            3 => {
                let next = cap.saturating_mul(2).min(u32::MAX as usize);
                assert!(next > cap);
                cap = next;
            }
            4 if size > css.len() => css.resize(size, 0),
            4 => {
                css.truncate(size);
                return Some((0., String::from_utf8(css).unwrap()));
            }
            _ => unreachable!(),
        }
    }
}

pub fn scale_text(name: &str, column: Column) -> Option<String> {
    let out = output(|b| k::ks_len_render(name.as_bytes(), column as u32, b).unwrap());
    (!out.is_empty()).then_some(out)
}
