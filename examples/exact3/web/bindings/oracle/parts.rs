fn compare_parts(
    i: usize,
    flags: u32,
    css: &str,
    name: &str,
    other: &str,
    record: Option<&mut Vec<serde_json::Value>>,
) {
    let op = (i % 4) as u32;
    let value = style_reference(op, css, name, other);
    let mut dst = vec![0; value.len()];
    let n = crate::web_k::web_bindings_style_text(
        op,
        css.as_bytes(),
        name.as_bytes(),
        other.as_bytes(),
        &mut dst,
    )
    .unwrap();
    assert_eq!(n, value.len() as i64);
    assert_eq!(dst, value.as_bytes());
    let expected = parts_reference(flags, css);
    use exact_kernel_style::{StyleId, StyleMask};
    let style = StyleId::ALL[i % StyleId::ALL.len()];
    let mut mask = StyleMask::default();
    mask.words[0] = 5;
    let mut want = mask;
    if flags & 1 != 0 {
        want.set(style);
    }
    assert_eq!(
        crate::web_k::web_bindings_style_parts(
            flags,
            style as u32,
            css.as_bytes(),
            &mut mask.words
        )
        .unwrap(),
        expected
    );
    assert_eq!(mask, want, "{i} {flags} {css:?}");
    want.set(style);
    assert_eq!(
        crate::web_k::web_bindings_style_parts(64, style as u32, &[], &mut mask.words).unwrap(),
        4
    );
    assert_eq!(mask, want, "{i} pointer");
    if let Some(out) = record {
        out.push(serde_json::json!([
            27,
            op,
            [css, name, other],
            flags,
            value,
            expected
        ]));
    }
}

fn probe_parts(out: &mut Vec<serde_json::Value>) {
    for flags in 0..64u32 {
        for i in 0..4 {
            let css = if flags & 1 == 0 {
                "\"🪴\\u0000\""
            } else {
                "<-->\n\u{2028}\u{2029}π"
            };
            let other = if flags & 2 == 0 { css } else { "\\\t\"\r\0" };
            compare_parts(i, flags, css, "fill", other, Some(out));
        }
        compare_parts(
            0,
            flags,
            if flags & 1 != 0 { "\"\"" } else { " " },
            "",
            "",
            Some(out),
        );
    }
}
