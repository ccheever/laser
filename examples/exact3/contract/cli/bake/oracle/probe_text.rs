pub fn text_case(x: f32, y: f32, spacing: f32, seed: u32) {
    use exact_kernel_style::{LineHeight, OverflowWrap, TextBoxEdge, TextBoxTrim, WhiteSpace};
    let mut style = StyleProps::default();
    let mut q = seed as usize;
    let text = [
        "",
        "  ",
        "one two three",
        "ab\t  de\n\n xyz",
        "   a\n b\n",
        "λ界😀",
        "\u{200b}\n漢",
        "a\u{a0}g\u{2003}j",
        "multisyllabic wide",
    ][q % 9];
    q /= 9;
    let known = [
        (q & 1 != 0).then_some(px(22.5)),
        (q & 2 != 0).then_some(px(57.25)),
    ];
    let textarea = q & 4 != 0;
    if q & 8 != 0 {
        style.mask.set(StyleId::WhiteSpace);
    }
    q /= 16;
    style.white_space = WhiteSpace::ALL[q % 5];
    style.overflow_wrap = OverflowWrap::ALL[(q / 5) % 3];
    style.line_height = match (q / 15) % 3 {
        0 => LineHeight::Normal,
        1 => LineHeight::Number(y),
        _ => LineHeight::Length(y),
    };
    style.letter_spacing = spacing;
    style.line_clamp = ((seed >> 8) % 4) as u32;
    style.text_box_trim = TextBoxTrim::ALL[(seed as usize >> 5) % 4];
    style.text_box_edge = TextBoxEdge::ALL[(seed as usize >> 7) % 7];
    let input = crate::text_loan::offer(crate::text_loan::pack(text, &style, x, textarea), known);
    style.font_size = x;
    if textarea && !style.mask.has(StyleId::WhiteSpace) {
        style.white_space = WhiteSpace::PreWrap;
    }
    let leaf = TextLeaf {
        text: text.into(),
        paragraph: Paragraph::from_style(&style),
    };
    emit_metrics("text_leaf", input, leaf.measure(known).unwrap());
}

pub fn probe_text() {
    for i in 0..96 {
        text_case(11.25, 1.5, 0.125, i * 197);
    }
}
