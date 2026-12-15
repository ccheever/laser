use port_vector::ffi;
fn view_box(s: &str) -> Option<svg::ViewBox> {
    let mut values = [0; 4];
    let n = ffi::vector_lengths(s.as_bytes(), false, &mut values).unwrap();
    let [x, y, width, height] = values.map(f32::from_bits);
    (n == 4).then_some(svg::ViewBox {
        x,
        y,
        width,
        height,
    })
}
fn aspect(s: &str) -> Option<(Align, bool)> {
    let n = ffi::vector_aspect(s.as_bytes()).unwrap();
    if n == 255 {
        return None;
    }
    let a = (n & 15) as u8;
    Some((
        if a == 0 {
            Align::None
        } else {
            Align::Fit((a - 1) % 3, (a - 1) / 3)
        },
        n & 16 != 0,
    ))
}
fn length(v: Value) -> Option<f32> {
    let bits = match v {
        Value::Str(s) => ffi::vector_length(s.as_bytes()).unwrap(),
        Value::Num(x) => ffi::vector_numeric_length(x).unwrap(),
        _ => return None,
    };
    (bits != u32::MAX).then(|| f32::from_bits(bits))
}
fn dashes(s: &str) -> Option<Vec<f32>> {
    let mut dst = [0; 255];
    let n = ffi::vector_lengths(s.as_bytes(), true, &mut dst).unwrap();
    (n != 255).then(|| {
        dst[..n as usize]
            .iter()
            .copied()
            .map(f32::from_bits)
            .collect()
    })
}
