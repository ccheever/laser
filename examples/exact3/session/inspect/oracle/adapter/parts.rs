// Own or borrow payloads independently of the small K format plan. A
// transfer can split any UTF-8 scalar. Only decode after the last page.
use super::k;
use std::borrow::Cow;

pub type Fields<'a> = Vec<Cow<'a, [u8]>>;
pub const PAGE: usize = 65536;

pub fn reference(index: usize) -> Result<[u8; 9], String> {
    let mut dst = [0; 9];
    let n = k::ses_inspect_ref(index.try_into().map_err(|_| "too many fields")?, &mut dst)
        .map_err(|e| format!("field reference: {e:?}"))?;
    if n != 9 {
        return Err("invalid field reference".into());
    }
    Ok(dst)
}

pub fn append(out: &mut Vec<u8>, data: &[u8], page: usize) -> Result<(), String> {
    for part in data.chunks(page) {
        let start = out.len();
        out.try_reserve(part.len()).map_err(|e| e.to_string())?;
        out.resize(start + part.len(), 0);
        let n = k::ses_inspect_chunk(part, &mut out[start..])
            .map_err(|e| format!("text page: {e:?}"))?;
        if n != part.len() as i64 {
            return Err("incomplete text page".into());
        }
    }
    Ok(())
}

pub fn expand(
    mut plan: &[u8],
    fields: &Fields,
    out: &mut Vec<u8>,
    page: usize,
) -> Result<(), String> {
    while !plan.is_empty() {
        let n = k::ses_inspect_next(plan).map_err(|e| format!("text plan: {e:?}"))?;
        if n > 0 {
            let (prefix, tail) = plan.split_at(n as usize);
            out.extend_from_slice(prefix);
            plan = tail;
        } else if n <= -2 {
            let field = fields.get((-2 - n) as usize).ok_or("invalid text slot")?;
            append(out, field, page)?;
            plan = &plan[9..];
        } else {
            return Err("incomplete reference in text plan".into());
        }
    }
    Ok(())
}

pub fn render(
    mut call: impl FnMut(&mut [u8]) -> Result<i64, k::LaserError>,
) -> Result<Vec<u8>, String> {
    let mut dst = vec![0; 256];
    loop {
        let n = call(&mut dst).map_err(|e| format!("inspection binding: {e:?}"))?;
        if n == -1 {
            let capacity = dst.len().saturating_mul(2).min(u32::MAX as usize);
            if capacity <= dst.len() {
                return Err("inspection metadata exceeds a single loan".into());
            }
            dst.try_reserve(capacity - dst.len())
                .map_err(|e| e.to_string())?;
            dst.resize(capacity, 0);
            continue;
        }
        if n < 0 || n as usize > dst.len() {
            return Err(format!("invalid inspection result {n}"));
        }
        dst.truncate(n as usize);
        return Ok(dst);
    }
}

pub fn pretty(wire: &[u8], newline: bool, page: usize) -> Result<String, String> {
    let mut rest = std::str::from_utf8(wire).map_err(|e| e.to_string())?;
    let mut state = k::SesInspectJson {
        depth: 0,
        quoted: false,
        escape: false,
        previous: 0,
    };
    let mut out = Vec::new();
    while !rest.is_empty() {
        let end = rest.floor_char_boundary(page.max(4).min(rest.len()));
        let (part, tail) = rest.split_at(end);
        let following = tail.as_bytes().first().copied().unwrap_or_default();
        let bytes = render(|dst| {
            k::ses_inspect_pretty_page(
                part.as_bytes(),
                following,
                tail.is_empty(),
                newline,
                &mut state,
                dst,
            )
        })?;
        out.extend_from_slice(&bytes);
        rest = tail;
    }
    String::from_utf8(out).map_err(|e| e.to_string())
}

pub fn text<const N: usize>(
    fields: [&str; N],
    mut call: impl FnMut(&[[u8; 9]; N], &mut [u8]) -> Result<i64, k::LaserError>,
) -> String {
    let mut write = || -> Result<String, String> {
        let mut slots = [[0; 9]; N];
        for (i, v) in slots.iter_mut().enumerate() {
            *v = reference(i)?;
        }
        let plan = render(|dst| call(&slots, dst))?;
        let fields = fields.iter().map(|s| Cow::Borrowed(s.as_bytes())).collect();
        let mut out = Vec::new();
        expand(&plan, &fields, &mut out, PAGE)?;
        String::from_utf8(out).map_err(|e| e.to_string())
    };
    write().unwrap_or_else(|e| e)
}
