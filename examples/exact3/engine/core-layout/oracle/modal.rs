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

pub fn interior(kind: LayoutKind, scroll: bool, sides: [i32; 8]) -> (bool, [u32; 5]) {
    let mut g = Geometry::default();
    let p = &mut g.padding;
    let b = &mut g.border;
    [
        p.top, p.right, p.bottom, p.left, b.top, b.right, b.bottom, b.left,
    ] = sides.map(LayoutUnit::from_raw);
    if scroll {
        g.scroll = Some(Box::new(ScrollGeometry {
            port: Default::default(),
            overflow: Default::default(),
        }));
    }
    let (tag, edges) = match box_interior(&g, kind) {
        None => (0, [0; 4]),
        #[cfg(exact_native)]
        Some(LayoutInterior::FieldInsets(v)) => (1, v),
        Some(LayoutInterior::Scroll(s)) => (2, s.padding),
    };
    let [a, b, c, d] = edges.map(|x| x as u32);
    (cfg!(exact_native), [tag, a, b, c, d])
}
