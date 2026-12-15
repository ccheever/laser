fn unit(px: f64, rounding: Rounding) -> LayoutUnit {
    LayoutUnit::from_raw(k::ct_unit_px(px, rounding as u32).unwrap())
}
fn style_row(style: &TextStyle, unsupported: bool) -> [u32; 11] {
    [
        style.line_break as u32,
        style.word_break as u32,
        style.text_wrap as u32,
        style.white_space as u32,
        style.letter_spacing.raw() as u32,
        style.word_spacing.raw() as u32,
        style.line_height.is_some() as u32,
        style.line_height.map_or(0, |v| v.raw() as u32),
        style.unicode_bidi as u32,
        style.text_align as u32,
        unsupported as u32,
    ]
}
fn wrap(styles: &[TextStyle], direction: Direction) -> Result<Wrap, Refusal> {
    let writing = Writing {
        direction,
        ..Default::default()
    };
    let props: Vec<_> = styles
        .iter()
        .map(|s| {
            s.properties
                .as_ref()
                .and_then(|p| p.unsupported_measurement(s, writing))
        })
        .collect();
    let rows: Vec<_> = styles
        .iter()
        .zip(&props)
        .flat_map(|(s, p)| style_row(s, p.is_some()))
        .collect();
    let name = match k::ct_wrap(&rows).unwrap() {
        0 => return Ok(Wrap::Word),
        1 => return Ok(Wrap::Cluster),
        2 => return Ok(Wrap::Never),
        3 => "line-break",
        4 => "word-break: keep-all",
        5 => "text-wrap: balance",
        6 => "white-space: break-spaces",
        7 => "letter-spacing",
        8 => "mixed wrapping in one paragraph",
        9 => "unicode-bidi",
        10 => "text-align: justify",
        n => props[n as usize - 16].unwrap(),
    };
    Err(Refusal(name))
}
