pub fn scroll(a: [i32; 12]) -> Vec<u32> {
    let [x, y, width, height, l, t, w, h, p, q, r, s] = a.map(LayoutUnit::from_raw);
    let port = LayoutRect {
        x,
        y,
        width,
        height,
    };
    let overflow = LayoutRect {
        x: l,
        y: t,
        width: w,
        height: h,
    };
    let result = scroll_bounds(
        Some(ScrollGeometry { port, overflow }),
        [p, q, r, s].map(LayoutUnit::raw),
    )
    .unwrap();
    let mut dst = vec![
        result.left,
        result.top,
        result.width,
        result.height,
        result.overflow_width,
        result.overflow_height,
        result.overflow_bottom,
    ];
    dst.extend(result.padding);
    dst.into_iter().map(|x| x as u32).collect()
}
