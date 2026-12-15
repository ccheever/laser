// These calls use the adapted crate's Rust API. The generated bindings
// report a name only after the actual K invocation returned successfully.
fn main() {
    let path = Path::rect(-10., -10., 5e9, 5e9);
    assert_eq!(
        blur_samples(&path, 0., 4294967289, 4294967291),
        Some(u64::MAX)
    );
    assert_eq!(blur_samples(&path, 0., 4294967290, 4294967291), None);
    let mut v = [1., 0.];
    let mut line = vec![];
    let mut steps = 0;
    blur::box_pass(&mut v, &mut line, 0, 1, 2, (1, 0), &mut steps);
    assert_eq!(v, [0.5, 0.5]);
    assert_eq!(line, [1., 0.]);
    let path = Path::rect(0., 0., 3., 3.);
    let id = Transform::identity();
    assert_eq!(id.map_point([1., 2.]), [1., 2.]);
    assert_eq!(id.clip_to_device(vec![[3., 2.]]), [[3., 2.]]);
    let mask = rasterize(&path, FillRule::NonZero, id, 4, 4);
    assert_eq!(mask.coverage(1, 1), 255);
    assert_eq!(mask.coverage(3, 1), 0);
    assert_eq!(mask.spans[0].at(0), 255);
    let mut clip = ClipStack::new(4, 4);
    clip.save();
    clip.clip(&path, FillRule::NonZero, id);
    clip.restore();
    assert!(
        !stroke_within(
            path.flatten(id),
            StrokeStyle::default(),
            id,
            &mut Allowance(1000)
        )
        .unwrap()
        .is_empty()
    );
    assert!(gaussian_weights(0.09).1[1] > 0.);
    let doc = ExglDoc::default();
    let data = encode_exgl_v3(&doc);
    assert_eq!(decode_exgl(&data).unwrap().version, 3);
    assert!(CompositeOp::Copy.unbounded());
    assert!(CompositeOp::Overlay.reads_destination());
    let _ = vertex_layout();
    let mut list = PaintList::default();
    list.save();
    list.restore();
    assert_eq!(list.0.len(), 2);
}
