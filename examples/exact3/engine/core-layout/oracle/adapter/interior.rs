fn box_interior(geometry: &Geometry, kind: LayoutKind) -> Option<LayoutInterior> {
    let p = geometry.padding;
    let b = geometry.border;
    let words = [
        p.top, p.right, p.bottom, p.left, b.top, b.right, b.bottom, b.left,
    ]
    .map(|x| x.raw() as u32);
    let mut edges = [0; 4];
    match cl_abi::cl_interior(
        kind as u32,
        cfg!(exact_native),
        geometry.scroll.is_some(),
        &words,
        &mut edges,
    )
    .unwrap()
    {
        0 => None,
        #[cfg(exact_native)]
        1 => Some(LayoutInterior::FieldInsets(edges.map(|x| x as i32))),
        2 => scroll_bounds(geometry.scroll.as_deref().copied(), edges.map(|x| x as i32))
            .map(LayoutInterior::Scroll),
        _ => unreachable!(),
    }
}
