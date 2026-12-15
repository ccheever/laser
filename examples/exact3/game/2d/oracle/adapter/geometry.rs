fn shape_kind(kind: ShapeKind) -> [u32; 5] {
    let (tag, args) = match kind {
        ShapeKind::Circle { radius: r } => (KIND_CIRCLE, [r, 0., 0., 0.]),
        ShapeKind::Ring {
            radius: r,
            width: w,
        } => (KIND_RING, [r, w, 0., 0.]),
        ShapeKind::Arc {
            radius: r,
            width: w,
            from,
            to,
        } => (KIND_ARC, [r, w, from, to]),
        ShapeKind::Box { half, corner } => (KIND_BOX, [half.x, half.y, corner, 0.]),
        ShapeKind::Line { to, width } => (KIND_LINE, [to.x, to.y, width, 0.]),
        ShapeKind::Capsule { to, radius } => (KIND_CAPSULE, [to.x, to.y, radius, 0.]),
    };
    let [a, b, c, d] = args.map(f32::to_bits);
    [tag, a, b, c, d]
}
pub(super) fn geometry(kind: ShapeKind) -> (u32, [f32; 4], [f32; 4]) {
    let [tag, x, y, z, w] = shape_kind(kind);
    let args = [x, y, z, w].map(f32::from_bits);
    let [a, b, c, d] = args;
    let mut bits = [0; 8];
    match crate::g2::g2_geometry(
        tag,
        a.to_bits(),
        b.to_bits(),
        c.to_bits(),
        d.to_bits(),
        &mut bits,
    )
    .unwrap()
    {
        0 => (),
        205 => refusal::circle(a),
        206 => refusal::ring(a, b),
        207 => refusal::arc(a, b, c, d),
        208 => refusal::box_corner(a, b, c),
        209 => refusal::line(a, b, c),
        210 => refusal::capsule(a, b, c),
        _ => unreachable!(),
    }
    let f = bits.map(f32::from_bits);
    (tag, f[..4].try_into().unwrap(), f[4..].try_into().unwrap())
}
