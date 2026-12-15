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
        let err = k::kh_style_table(text.as_bytes(), &mut j, &mut d).unwrap();
        if err == 1 {
            return Err(diagnostic(text));
        }
        if err != 0 {
            return Err([
                "",
                "invalid JSON",
                "decoration styles: expected rows",
                "decoration styles: invalid row",
                "decoration styles: unknown row",
                "decoration styles: invalid number",
                "decoration styles: expected literal",
            ][err as usize]
                .into());
        }
        let mut rows = vec![];
        let mut group = j[14] as usize;
        while group != 0 {
            let mut style = StyleProps::default();
            let mut row = j[group + 2] as usize;
            while row != 0 {
                let v = j[j[row + 2] as usize + 3] as usize;
                let id = StyleId::from_bit(j[row + 8]).unwrap();
                let val = if j[v] == 3 {
                    StyleValue::Text(span(&j, &d, v + 6).into())
                } else {
                    StyleValue::Number(f64::from_bits(
                        j[row + 9] as u64 | (j[row + 10] as u64) << 32,
                    ))
                };
                style
                    .set_dynamic(id, &val)
                    .map_err(|e| format!("decoration styles: {e:?}"))?;
                row = j[row + 3] as usize;
            }
            rows.push(style);
            group = j[group + 3] as usize;
        }
        Ok(Self(j, d, rows))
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
    let mut c = [0; 2];
    match k::kh_face_color(text.as_bytes(), &mut c).unwrap() {
        0 => None,
        1 => Some(ColorValue::Fixed(Color(c[0]))),
        2 => Some(ColorValue::LightDark(Color(c[0]), Color(c[1]))),
        3 => Some(ColorValue::Role(c[0] as u8)),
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
