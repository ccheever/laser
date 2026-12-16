// Loan lengths in the K ABI are u32. Visit the final representable
// size once, even when a doubling would skip it. Never retry it.
pub fn next_capacity(n: usize) -> Option<usize> {
    let next = n.saturating_mul(2).max(1).min(u32::MAX as usize);
    (next > n).then_some(next)
}

pub mod k {
    include!(env!("BINDINGS"));
}

pub fn emit(op: u32, flags: u32, source: &str) -> Result<String, String> {
    let mut status = [9];
    let mut dst = vec![0; source.len() + 256];
    loop {
        let size =
            k::web_bindings_emit(op, flags, source.as_bytes(), &mut status, &mut dst).unwrap();
        if size == -1 {
            dst.resize(next_capacity(dst.len()).expect("binding output exceeds K slice length"), 0);
            continue;
        }
        dst.truncate(usize::try_from(size).unwrap());
        let text = String::from_utf8(dst).unwrap();
        return match status[0] {
            0 => Ok(text),
            5 => Err(text),
            _ => panic!("unexpected binding status"),
        };
    }
}
pub use k::*;

pub fn extended(
    op: u32,
    flags: u32,
    source: &str,
    pins: &str,
    placement: &str,
    nodes: u32,
    slots: u32,
) -> Result<String, String> {
    let mut status = [9];
    let mut dst = vec![0; source.len() + 4096];
    loop {
        let size = match op {
            12 => k::web_bindings_dom(
                source.as_bytes(),
                pins.as_bytes(),
                placement.as_bytes(),
                flags,
                &mut status,
                &mut dst,
            ),
            13 => k::web_bindings_scope_runtime(
                source.as_bytes(),
                flags,
                nodes,
                slots,
                &mut status,
                &mut dst,
            ),
            _ => unreachable!(),
        }
        .unwrap();
        if size == -1 {
            dst.resize(next_capacity(dst.len()).expect("binding output exceeds K slice length"), 0);
            continue;
        }
        dst.truncate(usize::try_from(size).unwrap());
        let text = String::from_utf8(dst).unwrap();
        return match status[0] {
            0 => Ok(text),
            5 => Err(text),
            _ => panic!("unexpected status"),
        };
    }
}

#[path = "../../../shared/adapter/file_map.rs"]
pub mod file_map;
#[path = "../../../shared/adapter/style_parts.rs"]
pub mod style_parts;

pub type StyleRows = (Vec<String>, Vec<(u16, String)>, Option<String>, Vec<(usize, usize)>);

pub fn publish_style(
    writes: u32, style: u16, site: u32, text: &str,
    statics: &[String], live: &[(u16, String)], ink: Option<&str>, paint: &[(usize, usize)],
) -> StyleRows {
    let prior = style_parts::flat(statics, live, ink);
    let old = style_parts::paint_words(paint);
    let mut pairs = vec![0; (old.len() + 2).min(u32::MAX as usize)];
    let mut dst = vec![0; (prior.len() + 2 * (8 + text.len())).min(u32::MAX as usize)];
    let packed = web_bindings_style_publish(
        writes, style.into(), site, &prior, text.as_bytes(), &old, &mut pairs, &mut dst,
    ).unwrap();
    let sizes = u64::try_from(packed).expect("invalid style result");
    let rows = style_parts::unflat(&dst[..sizes as u32 as usize]);
    let (statics, live, ink) = style_parts::split(rows);
    (statics, live, ink, style_parts::paint_pairs(&pairs[..2 * (sizes >> 32) as usize]))
}

pub fn style_tokens(tokens: &file_map::Files, name: &str, value: &str) -> file_map::Files {
    let prior = file_map::flat(tokens);
    let mut dst = vec![0; (prior.len() + 8 + name.len() + value.len()).min(u32::MAX as usize)];
    let n = web_bindings_style_token(&prior, name.as_bytes(), value.as_bytes(), &mut dst).unwrap();
    file_map::unflat(&dst[..usize::try_from(n).expect("invalid token result")])
}
