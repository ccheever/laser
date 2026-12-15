#[derive(Default)]
struct Batch {
    rows: Vec<i32>,
    points: Vec<i32>,
    data: Vec<u8>,
}
impl Batch {
    fn encode(shapes: &[PlacedShape]) -> Self {
        let mut b = Batch::default();
        for s in shapes {
            let mut row = [0; 17];
            row[1] = s.origin.x.raw();
            row[2] = s.origin.y.raw();
            row[3] = s.shape_margin.raw();
            row[4] = match s.wrap_flow {
                WrapFlow::Both => 0,
                WrapFlow::Start => 1,
                WrapFlow::End => 2,
                WrapFlow::Clear => 3,
            };
            match &s.shape {
                ShapeOutside::Inset { rect, radii } => {
                    row[5..9].copy_from_slice(&[
                        rect.x.raw(),
                        rect.y.raw(),
                        rect.width.raw(),
                        rect.height.raw(),
                    ]);
                    for (dst, r) in row[9..].chunks_exact_mut(2).zip(radii) {
                        dst.copy_from_slice(&[r.width.raw(), r.height.raw()]);
                    }
                }
                ShapeOutside::Circle { cx, cy, r } => {
                    row[0] = 1;
                    row[5..8].copy_from_slice(&[cx.raw(), cy.raw(), r.raw()]);
                }
                ShapeOutside::Ellipse { cx, cy, rx, ry } => {
                    row[0] = 2;
                    row[5..9].copy_from_slice(&[cx.raw(), cy.raw(), rx.raw(), ry.raw()]);
                }
                ShapeOutside::Polygon { points, even_odd } => {
                    row[0] = 3;
                    row[5..8].copy_from_slice(&[
                        u32::try_from(b.points.len()).unwrap() as i32,
                        u32::try_from(points.len()).unwrap() as i32,
                        *even_odd as i32,
                    ]);
                    for p in points {
                        b.points.extend([p.x.raw(), p.y.raw()]);
                    }
                }
                ShapeOutside::AlphaMask {
                    width,
                    height,
                    threshold,
                    data,
                } => {
                    row[0] = 4;
                    row[5..12].copy_from_slice(&[
                        u32::try_from(b.data.len()).unwrap() as i32,
                        u32::try_from(data.len()).unwrap() as i32,
                        *threshold as i32,
                        *width as i32,
                        (*width as u64 >> 32) as i32,
                        *height as i32,
                        (*height as u64 >> 32) as i32,
                    ]);
                    b.data.extend(data);
                }
            }
            b.rows.extend(row);
        }
        b
    }
}
