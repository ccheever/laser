// Included as a test-only child of projection::styles in a scratch workspace.
#[test]
fn harvest_styles_vectors() {
    use std::{collections::BTreeSet, fmt::Write};
    let mut cases = BTreeSet::new();
    for case in super::styles_tests::cases() {
        cases.insert(case.authored);
        cases.insert(case.reference);
    }
    for text in ["", "<", "a\0\n", "\\\"'<&>", "雪😀</style>", "&amp;\\"] {
        cases.insert(text.into());
    }
    let mut state = 0x517cc1b7u32;
    for _ in 0..32 {
        let mut s = String::new();
        for _ in 0..16 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push(b"<>&'\"\\ a"[state as usize >> 29] as char);
        }
        cases.insert(s);
    }
    let mut rows = String::new();
    for s in &cases {
        for (tag, result) in [
            html_css(s, HtmlCss::Attribute).into_owned(),
            html_css(s, HtmlCss::StyleElement).into_owned(),
            quoted_css(s),
        ]
        .into_iter()
        .enumerate()
        {
            writeln!(rows, "{}", serde_json::json!([tag, s, result])).unwrap();
        }
    }
    std::fs::write(std::env::var("STYLE_VECTORS").unwrap(), rows).unwrap();
    let mut table = String::new();
    for id in StyleId::ALL {
        let (tag, data, name) = match disposition(id) {
            Disposition::Print(p) => (0, p as u32, css_name(id)),
            Disposition::Behaviour(s) => (1, 0, s),
            Disposition::MergedInto(row) => (2, row as u32, ""),
            Disposition::NotYet(s) => (3, 0, s),
        };
        writeln!(
            table,
            "{}",
            serde_json::json!([
                id as u32,
                format!("{id:?}"),
                id.name(),
                tag,
                data,
                name,
                id.enum_names()
            ])
        )
        .unwrap();
    }
    std::fs::write(std::env::var("STYLE_TABLE").unwrap(), table).unwrap();
}
