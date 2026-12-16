use crate::{Read, k, pack, scratch};
use exact_kernel_style::{
    Color, ColorValue, StyleId, StyleProps, StyleValue,
    decorations::{Decorations, Range, Span},
};
use exact_plan::Value;
#[cfg(test)]
use serde_json::{Value as Json, json};

#[derive(Debug, Clone, Default)]
pub struct StyleTable(Vec<u32>, Vec<u8>, Vec<StyleProps>);
impl StyleTable {
    pub fn decode(text: &str) -> Result<Self, String> {
        let (mut j, mut d) = scratch(text.as_bytes());
        let mut rows = vec![];
        let mut reply = 0;
        let mut failed = None;
        loop {
            let code = k::kh_style_table(text.as_bytes(), reply, &mut j, &mut d).unwrap();
            match code {
                0 => {
                    rows.resize_with(j[3] as usize, StyleProps::default);
                    return Ok(Self(j, d, rows));
                }
                1 => {
                    let mut buf = vec![0; 256 + text.len() * 8];
                    let n = k::kh_map_error(text.as_bytes(), &mut j, &mut d, &mut buf).unwrap();
                    return Err(crate::text(buf, n));
                }
                7 => {}
                8 => return Err(format!("decoration styles: {:?}", failed.unwrap())),
                _ => {
                    return Err([
                        "decoration styles: expected rows",
                        "decoration styles: invalid row",
                        "decoration styles: unknown row",
                        "decoration styles: invalid number",
                        "decoration styles: expected literal",
                    ][(code - 2) as usize]
                        .into());
                }
            }
            let row = j[2] as usize;
            let index = j[3] as usize;
            rows.resize_with(index + 1, StyleProps::default);
            let v = j[j[row + 2] as usize + 3] as usize;
            let id = StyleId::from_bit(j[row + 8]).unwrap();
            let val = if j[v] == 3 {
                StyleValue::Text(span(&j, &d, v + 6).into())
            } else {
                StyleValue::Number(f64::from_bits(
                    j[row + 9] as u64 | (j[row + 10] as u64) << 32,
                ))
            };
            failed = rows[index].set_dynamic(id, &val).err();
            reply = if failed.is_some() { 2 } else { 1 };
        }
    }
    pub fn get(&self, name: &str) -> Option<&StyleProps> {
        if self.0.is_empty() {
            return None;
        }
        self.2
            .get(k::kh_style_get(&self.0, &self.1, name.as_bytes()).unwrap() as usize)
    }
    pub fn names(&self) -> impl Iterator<Item = &str> {
        let mut pos = self.0.get(14).copied().unwrap_or(0) as usize;
        std::iter::from_fn(move || {
            if pos == 0 {
                return None;
            }
            let name = span(&self.0, &self.1, pos + 4);
            pos = self.0[pos + 3] as usize;
            Some(name)
        })
    }
}
fn span<'a>(j: &[u32], d: &'a [u8], i: usize) -> &'a str {
    std::str::from_utf8(&d[j[i] as usize..][..j[i + 1] as usize]).unwrap()
}
pub fn decode(text: &str) -> Result<Decorations, String> {
    let (mut j, mut d) = scratch(text.as_bytes());
    let mut buf = vec![0; text.len() * 2 + 8];
    let status = k::kh_decode(text.as_bytes(), &mut j, &mut d, &mut buf).unwrap();
    if status >> 32 == 1 {
        return Err(format!("decorations: {}", diagnostic(text)));
    }
    if status >> 32 != 0 {
        return Err(format!(
            "decorations: {}",
            [
                "",
                "invalid JSON",
                "value must be a string",
                "spans must be a list",
                "name must be a string",
                "start must be a finite offset",
                "end must be a finite offset"
            ][(status >> 32) as usize]
        ));
    }
    let mut r = Read(&buf[..status as usize]);
    let value = r.string();
    let mut spans = vec![];
    while !r.0.is_empty() {
        spans.push(Span {
            name: r.string(),
            range: Range {
                start: r.word(),
                end: r.word(),
            },
        });
    }
    Ok(Decorations { value, spans })
}
pub fn encode(r: &Decorations) -> String {
    let mut w = pack::Wire::default();
    w.decoration(r);
    let mut buf = vec![0; w.0.len() * 8 + 64];
    let n = k::kh_encode(&w.0, &mut buf).unwrap();
    crate::text(buf, n)
}
fn convert(v: &Value, faces: bool) -> Result<String, String> {
    let mut w = pack::Wire::default();
    w.value(v);
    let mut buf = vec![0; w.0.len() * 8 + 64];
    let status = if faces {
        k::kh_atom_faces(&w.0, 0, &mut buf)
    } else {
        k::kh_from_value(&w.0, 0, &mut buf)
    }
    .unwrap();
    if status >> 32 != 0 {
        let msg = [
            "",
            "invalid record shape",
            "expected a list",
            "expected text",
            "offset must be finite",
        ][(status >> 32) as usize];
        return Err(format!(
            "{}: {msg}",
            if faces { "atomFaces" } else { "decorations" }
        ));
    }
    Ok(crate::text(buf, status as u32))
}
pub fn atom_faces(v: &Value) -> Result<String, String> {
    convert(v, true)
}
pub fn from_value(v: &Value) -> Result<String, String> {
    convert(v, false)
}
pub fn face_color(text: &str) -> Option<ColorValue> {
    contextual(text, false)
}
pub(crate) fn contextual(text: &str, role: bool) -> Option<ColorValue> {
    use exact_kernel_style::style::theme;
    // K classifies a text; a handle (tags 4..6) is the kernel's interner's,
    // given the exact text Rust's parser reads: a token's value as written
    // (value), or the face text K trimmed.
    let parse = |value: &str, written: bool| {
        let mut c = [0; 2];
        let tag = if role {
            k::kh_role_colour(value.as_bytes(), &mut c)
        } else {
            k::kh_face_color(value.as_bytes(), &mut c)
        }
        .unwrap();
        match tag {
            0 => None,
            1 => Some(ColorValue::Fixed(Color(c[0]))),
            2 => Some(ColorValue::LightDark(Color(c[0]), Color(c[1]))),
            3 => Some(ColorValue::Role(c[0] as u8)),
            6 if role => exact_kernel_style::style::profiled::parse_profiled(value),
            _ if written => intern_color(tag, value),
            _ => intern_color(tag, trimmed(value)),
        }
    };
    if role {
        if theme::bound() && !text.trim_start().starts_with('#') {
            if let Some(result) = theme::resolved(text, |v| parse(v, true)) {
                return result;
            }
        }
        return parse(text, false);
    }
    // face_color: a token found whose value is no colour leaves the text
    // to the legacy parser.
    if theme::bound() && k::kh_token_named(text.as_bytes()).unwrap() != 0 {
        if let Some(result) = theme::resolved(text, |v| parse(v, true)) {
            return result.or_else(|| {
                let mut c = [0; 2];
                (k::kh_legacy_color(text.as_bytes(), &mut c).unwrap() == 1)
                    .then(|| ColorValue::Fixed(Color(c[0])))
            });
        }
    }
    parse(text, false)
}
// The span of `text` K reads after trimming.
fn trimmed(text: &str) -> &str {
    let mut span = [0; 2];
    k::kh_trim(text.as_bytes(), &mut span).unwrap();
    &text[span[0] as usize..span[1] as usize]
}
pub(crate) fn intern_color(tag: u32, text: &str) -> Option<ColorValue> {
    use exact_kernel_style::style::{profiled, roles, wide};
    match tag {
        4 => wide::parse_wide(text),
        5 => roles::parse_platform(text),
        6 => profiled::parse_profiled(text),
        7 => face_color(text),
        _ => unreachable!(),
    }
}
fn diagnostic(s: &str) -> String {
    let (mut j, mut d) = scratch(s.as_bytes());
    let mut buf = vec![0; 256];
    let n = k::kh_syntax(s.as_bytes(), &mut j, &mut d, &mut buf).unwrap();
    if n == 0 {
        "invalid JSON".into()
    } else {
        crate::text(buf, n)
    }
}
