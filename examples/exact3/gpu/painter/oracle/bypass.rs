// These calls use the adapted crate's Rust API. The generated bindings
// report a name only after the actual K invocation returned successfully.
fn main() {
    if let Some(depth) = std::env::args().nth(1) {
        return clip_growth(depth.parse().unwrap());
    }
    #[cfg(adapted_probe)]
    {
        assert_eq!(adapter::next_words(3, 5), 11);
        assert_eq!(adapter::next_words(1 << 31, 0), u32::MAX as usize);
        assert_eq!(adapter::next_words((1 << 31) - 1, 5), u32::MAX as usize);
    }
    assert_eq!(vertex_layout().stride, 36);
    assert_eq!(StrokeStyle::default().width, 1.);
    assert_eq!(Transform::identity().map_point([1., 2.]), [1., 2.]);
    // Give each probe a result the caller must consume, even when a
    // different fixture would already be refused for another reason.
    use exact_gpu_device::{Frame, Handle, ShaderKey, SubmissionId};
    struct CachedOnly;
    impl GlyphRasterizer for CachedOnly {
        fn rasterize(&mut self, _: u32, _: u16, _: u32) -> Option<GlyphBitmap> {
            panic!("resident key was rasterized again")
        }
    }
    let mut resident = GlyphAtlasCache::new(32);
    let warm = GlyphKey {
        face_index: 0,
        gid: 9,
        size_bits: 10f32.to_bits(),
    };
    let image = GlyphBitmap {
        width: 1,
        height: 1,
        bearing_x: 0,
        bearing_y: 0,
        format: GlyphFormat::Alpha8,
        pixels: vec![127],
    };
    let _ = resident.place(warm, &image, 1, &[]);
    assert_eq!(resident.take_uploads().len(), 1);
    assert!(
        resident
            .insert_with(warm, &mut CachedOnly, 2, &[])
            .is_some()
    );
    assert_eq!(resources::pipeline(0), 0);
    let r = resources::Resources {
        base: 16,
        generation: 1,
    };
    assert!(!r.destroy(1, false, false, false).commands.is_empty());
    assert_eq!(gaussian_weights(0.09).0, 1);
    let shape = Path::rect(0., 0., 4., 4.);
    assert!(blur_samples(&shape, 1., 8, 8).unwrap() > 0);
    let list = PaintList(vec![PainterCommand::Blurred {
        path: shape.into(),
        rule: FillRule::NonZero,
        ink: Ink::Solid([1.; 4]),
        sigma: 1.,
    }]);
    let mut replay = Replay::new(Handle::new(1, 1), Handle::new(1, 1), 8, 8, &list);
    let mut painter = Painter::new(ShaderKey([0; 32]), 16, SubmissionId(1));
    let mut frame = Frame {
        bytes: vec![],
        commands: vec![],
    };
    assert!(
        painter
            .encode_step(1, &mut replay, &mut frame)
            .unwrap()
            .1
            .is_some()
    );
    compare_atlas();
    compare_refusals();
    let red = Color {
        r: 255,
        g: 0,
        b: 0,
        a: 255,
    };
    assert_eq!(gpu_blur::premul_color(red), [1., 0., 0., 1.]);
    assert_eq!(glyph::run_premul_color(0, red), [1., 0., 0., 1.]);
    let mut p = Painter::new(
        exact_gpu_device::ShaderKey([7; 32]),
        16,
        exact_gpu_device::SubmissionId(1),
    );
    let mut replies = exact_gpu_device::reply_examples();
    replies.push(exact_gpu_device::Reply {
        submission: exact_gpu_device::SubmissionId(u64::MAX),
        generation: u32::MAX,
        body: exact_gpu_device::ReplyBody::PresentSkipped {
            surface: exact_gpu_device::SurfaceId(97),
        },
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
    assert!(matches!(clip.current, ClipState::Unclipped));
    clip_growth(3);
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
    let (radius, weights) = gaussian_weights(f32::NAN);
    assert_eq!(radius, 0);
    assert_eq!(weights[0].to_bits(), 1f32.to_bits());
    assert!(weights[1..].iter().all(|w| w.to_bits() == 0));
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
    assert_eq!(glyph::glyph_upload_staging_bytes(&g.bitmap), 512);
    let _ = atlas.place(key, &g.bitmap, 1, &[]);
    assert!(atlas.insert_with(key, &mut Empty, 2, &[]).is_some());
    let mut raster_cache = std::collections::HashMap::from([(key, Some(g.bitmap.clone()))]);
    let marked = ExglDoc {
        lines: vec![ExglLine {
            runs: vec![ExglRun {
                size_bits: 10f32.to_bits(),
                decorations: EXGL_DECO_UNDERLINE,
                glyphs: vec![ExglGlyph {
                    advance: 4.,
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        }],
        ..Default::default()
    };
    let (_, marks) =
        glyph::prepare_doc([0., 0.], &marked, red, &mut Empty, &mut Default::default());
    assert_eq!(marks.len(), 1);
    let (placed, decos) = glyph::prepare_doc([0., 0.], &doc, red, &mut Empty, &mut raster_cache);
    assert!(placed.is_empty() && decos.is_empty());
    assert_eq!(
        raster_cache[&key].as_ref().unwrap().pixels,
        [255, 0, 255, 255]
    );
    let clip = rasterize(&path, FillRule::NonZero, id, 4, 4);
    let Some(glyph::ClippedGlyph::Color { shade, .. }) = glyph::clip_glyph_to_mask(&g, &clip, 4, 4)
    else {
        panic!("missing color glyph")
    };
    assert_eq!(shade.sample(0, 0), [1., 0., 1., 1.]);
}

// Compare the public cache plus the encoder's admission and placement API.
// Preserve every byte of the uploads. The size is an opaque float bit pattern.
fn compare_atlas() {
    struct Raster(GlyphBitmap);
    impl GlyphRasterizer for Raster {
        fn rasterize(&mut self, _: u32, _: u16, _: u32) -> Option<GlyphBitmap> {
            Some(self.0.clone())
        }
    }
    let mut atlas = GlyphAtlasCache::new(32);
    let mut seed = 0xc481_12a3u32;
    let sizes = [
        0, 0x80000000, 0x7f800000, 0xff800000, 0x7fc00001, 1, 0x41200000,
    ];
    let dims = [0, 1, 2, 7, 14, 16, 29, 30, 31, 32, 63, 64];
    for i in 1u64..=512 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let key = GlyphKey {
            face_index: seed % 3,
            gid: ((seed >> 12) % 4) as u16,
            size_bits: sizes[i as usize % sizes.len()],
        };
        let width = dims[(seed >> 24) as usize % dims.len()];
        let height = dims[(seed >> 16) as usize % 10];
        let color = seed & 2 != 0;
        let mut raster = Raster(GlyphBitmap {
            width,
            height,
            bearing_x: seed as i16,
            bearing_y: (seed >> 16) as i16,
            format: if color {
                GlyphFormat::Rgba8
            } else {
                GlyphFormat::Alpha8
            },
            pixels: (0..width * height * if color { 4 } else { 1 })
                .map(|j| (j ^ seed) as u8)
                .collect(),
        });
        let flight = [i - 1, i.saturating_sub(2)];
        let budget = atlas.planned_upload_bytes(key, &raster.0);
        let first = atlas.place(key, &raster.0, i, &flight);
        let second = atlas.insert_with(key, &mut raster, i, &flight);
        let count = atlas.cached_count();
        let uploads = atlas.take_uploads();
        println!("atlas {i} {budget} {first:?} {second:?} {count} {uploads:?}");
        if i % 91 == 0 {
            atlas.clear();
        }
    }
}

// Drive all formatted errors through both versions of the public painter
// or through the crate's copy planner. The synthetic rows deliberately
// overfill a single tile, independent of how a path would be rasterized.
fn compare_refusals() {
    #[derive(Debug)]
    struct Sample;
    impl Shade for Sample {
        fn sample(&self, _: u32, _: u32) -> [f32; 4] {
            [0.5; 4]
        }
    }
    use CompositeOp::*;
    let span = RowSpan {
        x: 0,
        y: 0,
        width: 64,
        bytes: vec![127; 64],
    };
    let rect = exact_gpu_device::Rect {
        x: 0,
        y: 0,
        width: 64,
        height: 64,
    };
    for op in [
        SourceIn,
        SourceOut,
        DestinationIn,
        DestinationAtop,
        Multiply,
        Overlay,
        Darken,
        Lighten,
        ColorDodge,
        ColorBurn,
        HardLight,
        SoftLight,
        Difference,
        Exclusion,
        Hue,
        Saturation,
        Color,
        Luminosity,
    ] {
        let text = destination::batches(
            op,
            vec![span.clone(); 240],
            Some(vec![span.clone()]),
            Ink::Shaded(std::sync::Arc::new(Sample)),
            rect.clone(),
            &mut destination::Copies::default(),
            &mut std::collections::VecDeque::new(),
        )
        .unwrap_err();
        println!("refusal {text}");
    }
    let many = (0..257)
        .map(|i| RowSpan {
            x: i * 256,
            ..span.clone()
        })
        .collect();
    let text = destination::batches(
        Multiply,
        many,
        None,
        Ink::Solid([1.; 4]),
        rect,
        &mut destination::Copies::default(),
        &mut std::collections::VecDeque::new(),
    )
    .unwrap_err();
    println!("refusal {text}");
    let list = PaintList(vec![PainterCommand::Blurred {
        path: Path::rect(0., 0., 2048., 2048.).into(),
        rule: FillRule::NonZero,
        ink: Ink::Solid([1.; 4]),
        sigma: 2.,
    }]);
    use exact_gpu_device::{Frame, Handle, ShaderKey, SubmissionId};
    let mut replay = Replay::new(Handle::new(1, 1), Handle::new(1, 1), 2048, 2048, &list);
    let mut painter = Painter::new(ShaderKey([0; 32]), 16, SubmissionId(1));
    let text = painter
        .encode_step(
            1,
            &mut replay,
            &mut Frame {
                bytes: vec![],
                commands: vec![],
            },
        )
        .unwrap_err();
    println!("refusal {text}");
}
