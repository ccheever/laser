use super::{k, parts};
use exact_engine_api::Mounted;
use std::borrow::Cow;

fn quote(mut id: &str, page: usize) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut first = true;
    loop {
        let end = id.floor_char_boundary(page.max(4).min(id.len()));
        let (part, tail) = id.split_at(end);
        let page = parts::render(|dst| {
            k::ses_inspect_debug_page(part.as_bytes(), first, tail.is_empty(), dst)
        })?;
        out.extend(page);
        if tail.is_empty() {
            return Ok(out);
        }
        id = tail;
        first = false;
    }
}

fn encode<'a>(
    nodes: &'a [Mounted],
    mut fields: Option<&mut parts::Fields<'a>>,
    page: usize,
) -> Result<Vec<u8>, String> {
    let mut b = vec![];
    let size = |n: usize| {
        u32::try_from(n)
            .map(u32::to_le_bytes)
            .map_err(|_| "too many mounted fields")
    };
    for node in nodes {
        b.push(node.node.is_some() as u8);
        if let Some(id) = node.node {
            b.extend(id.to_le_bytes());
        }
        b.extend(node.site.to_le_bytes());
        b.push(node.keys.is_some() as u8);
        if let Some(keys) = &node.keys {
            b.extend(size(keys.len())?);
            for key in keys {
                if let Some(slots) = fields.as_mut() {
                    let slot = parts::reference(slots.len())?;
                    slots.push(Cow::Borrowed(key.as_bytes()));
                    b.extend(size(slot.len())?);
                    b.extend(slot);
                } else {
                    b.extend(size(key.len())?);
                    b.extend(key.as_bytes());
                }
            }
        }
        if let Some(id) = &node.test_id {
            if let Some(slots) = fields.as_mut() {
                b.push(3);
                b.extend(parts::reference(slots.len())?);
                slots.push(Cow::Owned(quote(id, page)?));
            } else {
                b.push(1);
                b.extend(size(id.len())?);
                b.extend(id.as_bytes());
            }
        } else {
            b.push(0);
        }
    }
    Ok(b)
}

pub fn project(nodes: &[Mounted]) -> Result<Vec<u8>, String> {
    encode(nodes, None, parts::PAGE)
}

pub fn render(file: &str, p: [u32; 4], nodes: &[Mounted], page: usize) -> Result<String, String> {
    let mut fields = vec![Cow::Borrowed(file.as_bytes())];
    let name = parts::reference(0)?;
    let data = encode(nodes, Some(&mut fields), page)?;
    let plan =
        parts::render(|dst| k::ses_inspect_located(&name, p[0], p[1], p[2], p[3], &data, dst))?;
    let mut out = vec![];
    parts::expand(&plan, &fields, &mut out, page)?;
    String::from_utf8(out).map_err(|e| e.to_string())
}
