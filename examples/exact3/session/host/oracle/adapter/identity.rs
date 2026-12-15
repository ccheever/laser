use super::{Identity, Place, SourceIdentity};

fn word(dst: &mut Vec<u8>, n: u32) {
    dst.extend(n.to_le_bytes())
}
fn string(dst: &mut Vec<u8>, s: &str) {
    word(dst, u32::try_from(s.len()).unwrap());
    dst.extend(s.as_bytes());
}
fn place(dst: &mut Vec<u8>, p: &Place) {
    string(dst, &p.file);
    word(dst, p.start);
    word(dst, p.end);
}
fn source(dst: &mut Vec<u8>, s: &SourceIdentity) {
    place(dst, &s.place);
    string(dst, &s.revision);
    dst.push(s.slice.is_some() as u8);
    if let Some(text) = &s.slice {
        string(dst, text)
    }
}
pub fn pack(id: Option<&Identity>) -> Vec<u8> {
    let mut dst = vec![];
    let Some(id) = id else { return dst };
    place(&mut dst, &id.place);
    string(&mut dst, &id.revision);
    word(&mut dst, id.keys.len().try_into().unwrap());
    for key in &id.keys {
        string(&mut dst, key)
    }
    dst.push(id.anchor.is_some() as u8);
    if let Some((name, v)) = &id.anchor {
        string(&mut dst, name);
        string(&mut dst, v)
    }
    dst.push(id.use_id.is_some() as u8);
    if let Some(n) = id.use_id {
        word(&mut dst, n)
    }
    dst.push(id.call.is_some() as u8);
    if let Some(call) = &id.call {
        source(&mut dst, call)
    }
    dst.push(id.enclosing.is_some() as u8);
    if let Some(rows) = &id.enclosing {
        word(&mut dst, rows.len().try_into().unwrap());
        for row in rows {
            source(&mut dst, row)
        }
    }
    dst
}
