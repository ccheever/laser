fn pack(value: StyleValue) -> [u32; 2] {
    match value {
        StyleValue::Length(x) => [1, x as u32],
        StyleValue::Points(x) => [2, x],
        _ => [0, 0],
    }
}

fn unpack(pair: &[u32], original: StyleValue) -> StyleValue {
    match pair[0] {
        1 => StyleValue::Length(pair[1] as i32),
        2 => StyleValue::Points(pair[1]),
        _ => original,
    }
}

pub(crate) fn quantize_terminal_style(style: &ComputedStyle) -> ComputedStyle {
    let mut dst = style.clone();
    let mut words = [0; 30];
    words[0] = style.border.length(0).ok().flatten().unwrap_or_default() as u32;
    for i in 0..4 {
        words[1 + i * 2] = style.border_style[i] as u32;
        words[2 + i * 2] = style.border_width[i];
    }
    for (p, value) in words[9..29]
        .chunks_exact_mut(2)
        .zip(style.padding.iter().chain(&style.margin).chain(&style.gap))
    {
        p.copy_from_slice(&pack(*value));
    }
    assert_eq!(cl_abi::cl_quantize_terminal_style(&mut words), Ok(true));
    dst.border_box = words[29] != 0;
    dst.border = StyleValue::Length(words[0] as i32);
    for i in 0..4 {
        dst.border_style[i] = words[1 + i * 2] as u8;
        dst.border_width[i] = words[2 + i * 2];
    }
    for (p, value) in words[9..29].chunks_exact(2).zip(
        dst.padding
            .iter_mut()
            .chain(&mut dst.margin)
            .chain(&mut dst.gap),
    ) {
        *value = unpack(p, *value);
    }
    dst
}

fn terminal_kind(kind: LayoutKind) -> LayoutKind {
    LayoutKind::ALL[cl_abi::cl_terminal_kind(kind as u32).unwrap() as usize]
}
