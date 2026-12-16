//! Host crossing for shared/style_parts.lsrk: web's style `Parts`
//! (web/src/binding-styles.rs) as the flat lists the K reads and writes.
//! These functions convert and decide nothing.
//!
//! - css: per string the id (u32 LE: 65536 static, 65537 link, else the
//!   live style id), the text length (u32 LE) and the text, in push order
//!   (web_style_load / web_style_store);
//! - tokens: file_map.lsrk's flat list (shared/adapter/file_map.rs);
//! - declared: the StyleMask words, passed as they are;
//! - paint: (site, static index) pairs as u32 words.
//!
//! `Parts::tokens` has `&'static str` keys (style names). The flat list
//! carries their bytes; the caller maps a name back with
//! `StyleId::name()` over its own table.

pub const STATIC: u32 = 65536;
pub const LINK: u32 = 65537;

/// One CSS string of a `Parts`, in the K's row order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Css {
    Static(String),
    Live(u16, String),
    Link(String),
}

/// The flat css list of `static_css`, `live_css` and `link_ink`. Static and
/// live strings keep their own orders; the K's lists do not depend on how
/// the two interleave.
pub fn flat(static_css: &[String], live_css: &[(u16, String)], link_ink: Option<&str>) -> Vec<u8> {
    let mut out = Vec::new();
    let mut row = |id: u32, text: &str| {
        out.extend(id.to_le_bytes());
        out.extend(u32::try_from(text.len()).expect("css over 4 GiB").to_le_bytes());
        out.extend(text.as_bytes());
    };
    for text in static_css {
        row(STATIC, text);
    }
    for (id, text) in live_css {
        row(u32::from(*id), text);
    }
    if let Some(text) = link_ink {
        row(LINK, text);
    }
    out
}

/// The rows a flat css list holds. Panics on a list K did not write.
pub fn unflat(mut bytes: &[u8]) -> Vec<Css> {
    let mut rows = Vec::new();
    while !bytes.is_empty() {
        let id = u32::from_le_bytes(bytes[..4].try_into().unwrap());
        let len = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
        let text = String::from_utf8(bytes[8..8 + len].to_vec()).expect("K wrote UTF-8 css");
        bytes = &bytes[8 + len..];
        rows.push(match id {
            STATIC => Css::Static(text),
            LINK => Css::Link(text),
            id => Css::Live(u16::try_from(id).expect("K wrote a u16 live id"), text),
        });
    }
    rows
}

/// `static_css`, `live_css` and `link_ink` (the last link row) of the rows.
pub fn split(rows: Vec<Css>) -> (Vec<String>, Vec<(u16, String)>, Option<String>) {
    let (mut statics, mut live, mut link) = (Vec::new(), Vec::new(), None);
    for row in rows {
        match row {
            Css::Static(text) => statics.push(text),
            Css::Live(id, text) => live.push((id, text)),
            Css::Link(text) => link = Some(text),
        }
    }
    (statics, live, link)
}

/// `paint_parts` as words, and back.
pub fn paint_words(paint: &[(usize, usize)]) -> Vec<u32> {
    paint
        .iter()
        .flat_map(|&(site, at)| [u32::try_from(site).unwrap(), u32::try_from(at).unwrap()])
        .collect()
}

pub fn paint_pairs(words: &[u32]) -> Vec<(usize, usize)> {
    words.chunks_exact(2).map(|p| (p[0] as usize, p[1] as usize)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn css_round_trip() {
        let statics = vec!["color:red".to_string(), String::new()];
        let live = vec![(7u16, "v.a".to_string()), (65535, "é".to_string())];
        let rows = unflat(&flat(&statics, &live, Some("#00f")));
        assert_eq!(split(rows), (statics, live, Some("#00f".to_string())));
        assert_eq!(paint_pairs(&paint_words(&[(4, 0), (9, 1)])), vec![(4, 0), (9, 1)]);
    }
}
