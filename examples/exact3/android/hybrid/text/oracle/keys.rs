fn trace_key(r: &Measurement<'_>, key: &MeasureKey<'_>) {
    let (text, styles, kind, width) = crate::ah_text_marshal::rows(r);
    let mut x = words(&[kind, width, styles.len() as u32]);
    x.extend(words(&styles));
    x.extend(&text);
    let mut y = words(&[
        key.size_bits,
        key.weight as u32,
        key.family as u32,
        key.italic as u32,
        key.line_bits,
        key.tabular as u32,
        key.width_bits,
        key.text.len() as u32,
    ]);
    y.extend(key.text.as_bytes());
    y.extend(&key.runs);
    #[cfg(test)]
    if std::thread::current()
        .name()
        .unwrap_or("")
        .ends_with("ah_generated")
    {
        return crate::ah_native::check_key(&text, &styles, kind, width, &y);
    }
    crate::ah_trace::emit(4, &x, &y);
}
fn words(v: &[u32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}
#[test]
fn trace_fixed() {
    for text in ["", "a", "b\0🌱", "a\u{301}", "abcdefgh"] {
        for (size, line, width) in [
            (0., 0., 0.),
            (16., 20., 5.),
            (70.4375, 180.8125, -0.),
            (-2., 0., 0.),
            (12., -1., -1.),
            (20., 0., f32::INFINITY),
            (10., 0., 5.5),
            (10., 20., 0.),
            (10., 0., f32::from_bits(1)),
        ] {
            let m = FixedMeasure.measure(text, size, 400, line, false, width);
            let mut x = words(&[size.to_bits(), line.to_bits(), width.to_bits()]);
            x.extend(text.as_bytes());
            crate::ah_trace::emit(5, &x, &words(&crate::ah_text_marshal::bits(m)));
        }
    }
}
