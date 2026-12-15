fn scroll_bounds(scroll: Option<ScrollGeometry>, padding: [i32; 4]) -> Option<ScrollBounds> {
    let ScrollGeometry {
        port: p,
        overflow: o,
    } = scroll?;
    let mut words = [0; 12];
    for (slot, value) in words
        .iter_mut()
        .zip([p.x, p.y, p.width, p.height, o.x, o.y, o.width, o.height])
    {
        *slot = value.raw() as u32;
    }
    words[8..].copy_from_slice(&padding.map(|v| v as u32));
    let mut result = [0; 11];
    assert_eq!(cl_abi::cl_scroll_bounds(&words, &mut result), Ok(true));
    let [left, top, width, height, overflow_width, overflow_height, overflow_bottom, a, b, c, d] =
        result.map(|x| x as i32);
    Some(ScrollBounds {
        left,
        top,
        width,
        height,
        overflow_width,
        overflow_height,
        overflow_bottom,
        padding: [a, b, c, d],
    })
}
