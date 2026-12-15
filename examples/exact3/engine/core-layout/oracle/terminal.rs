pub fn kind_id(kind: LayoutKind) -> u32 {
    terminal_kind(kind) as u32
}
pub fn quantized(words: &[u32]) -> Vec<u32> {
    let mut style = ComputedStyle::default();
    style.border = StyleValue::Length(words[0] as i32);
    for i in 0..4 {
        style.border_style[i] = words[1 + i * 2] as u8;
        style.border_width[i] = words[2 + i * 2];
    }
    for (p, value) in words[9..29].chunks_exact(2).zip(
        style
            .padding
            .iter_mut()
            .chain(&mut style.margin)
            .chain(&mut style.gap),
    ) {
        *value = unpack(p, StyleValue::Auto);
    }
    let out = quantize_terminal_style(&style);
    let mut dst = vec![pack(out.border)[1]];
    for i in 0..4 {
        dst.extend([out.border_style[i] as u32, out.border_width[i]]);
    }
    for v in out.padding.iter().chain(&out.margin).chain(&out.gap) {
        dst.extend(pack(*v));
    }
    dst.push(out.border_box as u32);
    dst
}
