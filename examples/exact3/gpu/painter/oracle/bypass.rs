// These calls use the adapted crate's Rust API. The generated bindings
// report a name only after the actual K invocation returned successfully.
fn main() {
    let red = Color { r: 255, g: 0, b: 0, a: 255 };
    assert_eq!(gpu_blur::premul_color(red), [1., 0., 0., 1.]);
    assert_eq!(glyph::run_premul_color(0, red), [1., 0., 0., 1.]);
    let mut p = Painter::new(exact_gpu_device::ShaderKey([7; 32]), 16, exact_gpu_device::SubmissionId(1));
    let mut replies = exact_gpu_device::reply_examples();
    replies.push(exact_gpu_device::Reply {
        submission: exact_gpu_device::SubmissionId(u64::MAX),
        generation: u32::MAX,
        body: exact_gpu_device::ReplyBody::PresentSkipped { surface: exact_gpu_device::SurfaceId(97) },
    });
    let _ = p.observe_replies(replies.clone());
    assert_eq!(p.take_other_replies(), replies);
    assert!(p.take_other_replies().is_empty());
    let _ = p.observe_replies(replies);
    p.reset_for_generation();
    assert!(p.take_other_replies().is_empty());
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
    assert_eq!(decode_exgl(&[]).unwrap_err(), "truncated exgl header");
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
    assert_eq!(Transform::rotate(0.).map_point([2., 3.]), [2., 3.]);
    let mut budget = Allowance(2);
    assert!(budget.take(2).is_ok() && budget.take(1).is_err());
    assert_eq!(CompositeOp::Multiply.entry(), Some(0));
    let mut copies = destination::Copies::default();
    let mut batches = std::collections::VecDeque::new();
    destination::batches(
        CompositeOp::Multiply,
        mask.spans,
        None,
        Ink::Solid([1.; 4]),
        exact_gpu_device::Rect {
            x: 0,
            y: 0,
            width: 4,
            height: 4,
        },
        &mut copies,
        &mut batches,
    )
    .unwrap();
    copies.close();
    assert_eq!(copies.spent.copies, 1);
    assert!(gpu::fits(0, 0));
    let painter = Painter::new(
        exact_gpu_device::ShaderKey([7; 32]),
        16,
        exact_gpu_device::SubmissionId(1),
    )
    .with_glyph_atlas_dim(1);
    assert_eq!(painter.glyph_cache().dim(), 16);
    assert_eq!(resources::blur_group_offset(1, 15, true), 68);
    assert_eq!(resources::blur_uniform_offset(1, 15, true), 63 * 256);
    let uniform =
        gpu_blur::encode_blur_uniform([1.; 4], [2, 4], [0, 0], [1, 1], 1, None, &[0.; 36], None);
    assert_eq!(&uniform[16..20], &0.5f32.to_le_bytes());
    struct Empty;
    impl GlyphRasterizer for Empty {
        fn rasterize(&mut self, _: u32, _: u16, _: u32) -> Option<GlyphBitmap> {
            None
        }
    }
    let key = GlyphKey {
        face_index: 0,
        gid: 1,
        size_bits: 10f32.to_bits(),
    };
    assert!(
        GlyphAtlasCache::new(32)
            .insert_with(key, &mut Empty, 1, &[])
            .is_none()
    );
    let g = glyph::PreparedGlyph {
        key,
        screen_x: 0.,
        screen_y: 0.,
        color: [1.; 4],
        bitmap: std::sync::Arc::new(GlyphBitmap {
            width: 1,
            height: 1,
            bearing_x: 0,
            bearing_y: 0,
            format: GlyphFormat::Rgba8,
            pixels: vec![255, 0, 255, 255],
        }),
    };
    let mut atlas = GlyphAtlasCache::new(32);
    let _ = atlas.place(key, &g.bitmap, 1, &[]);
    assert!(atlas.insert_with(key, &mut Empty, 2, &[]).is_some());
    let mut raster_cache = std::collections::HashMap::from([(key, Some(g.bitmap.clone()))]);
    let (placed, decos) = glyph::prepare_doc([0., 0.], &doc, red, &mut Empty, &mut raster_cache);
    assert!(placed.is_empty() && decos.is_empty());
    assert_eq!(raster_cache[&key].as_ref().unwrap().pixels, [255, 0, 255, 255]);
    let clip = rasterize(&path, FillRule::NonZero, id, 4, 4);
    let Some(glyph::ClippedGlyph::Color { shade, .. }) = glyph::clip_glyph_to_mask(&g, &clip, 4, 4)
    else {
        panic!("missing color glyph")
    };
    assert_eq!(shade.sample(0, 0), [1., 0., 1., 1.]);
}
