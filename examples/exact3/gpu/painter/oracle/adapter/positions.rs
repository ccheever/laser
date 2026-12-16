fn prepare_run(origin: [f32; 2], line: &ExglLine, run: &ExglRun) -> Vec<u32> {
    let mut src = vec![
        origin[0].to_bits(),
        origin[1].to_bits(),
        line.origin_x.to_bits(),
        line.origin_y.to_bits(),
        line.baseline.to_bits(),
        run.size_bits,
        run.decorations as u32,
    ];
    for g in &run.glyphs {
        src.extend([g.x, g.y, g.advance].map(f32::to_bits));
    }
    src
}

#[derive(Default)]
pub(crate) struct RasterLoans {
    keys: Vec<u32>,
    states: Vec<u32>,
    pixels: Vec<Option<Arc<GlyphBitmap>>>,
}

fn complete(
    states: &mut Vec<u32>,
    pixels: &mut Vec<Option<Arc<GlyphBitmap>>>,
    slot: u32,
    value: Option<Arc<GlyphBitmap>>,
) {
    let (w, h) = value.as_ref().map_or((0, 0), |b| (b.width, b.height));
    assert_eq!(slot as usize, pixels.len());
    states.resize(pixels.len() + 1, 0);
    assert!(gp_k::gp_raster_complete(states, slot, value.is_some(), w, h).unwrap());
    pixels.push(value);
}

// Private tests also call prepare_doc with the original HashMap argument.
// Translate the loan on entry and restore it on return.
fn from_map(
    origin: [f32; 2],
    doc: &ExglDoc,
    default_color: Color,
    rast: &mut dyn GlyphRasterizer,
    cache: &mut HashMap<GlyphKey, Option<Arc<GlyphBitmap>>>,
) -> (VecDeque<PreparedGlyph>, Vec<DecoRect>) {
    let mut loans = RasterLoans::default();
    loans.keys.resize(4 + 3 * cache.len(), 0);
    for (k, v) in cache.drain() {
        let p =
            gp_k::gp_raster_key(&mut loans.keys, k.face_index, k.gid.into(), k.size_bits).unwrap();
        assert_eq!(p as u32 as usize, loans.pixels.len());
        complete(&mut loans.states, &mut loans.pixels, p as u32, v);
    }
    let result = positioned(origin, doc, default_color, rast, &mut loans);
    for (k, v) in loans.keys[1..].chunks_exact(3).zip(loans.pixels) {
        cache.insert(
            GlyphKey {
                face_index: k[0],
                gid: k[1] as u16,
                size_bits: k[2],
            },
            v,
        );
    }
    result
}

pub(crate) fn positioned(
    origin: [f32; 2],
    doc: &ExglDoc,
    default_color: Color,
    rast: &mut dyn GlyphRasterizer,
    loans: &mut RasterLoans,
) -> (VecDeque<PreparedGlyph>, Vec<DecoRect>) {
    let mut glyphs = VecDeque::new();
    let mut decos = vec![];
    let keys = &mut loans.keys;
    let cache = &mut loans.pixels;
    for line in &doc.lines {
        for run in &line.runs {
            let color = run_premul_color(run.color_rgba, default_color);
            if !gp_k::gp_visible_run(color[3]).unwrap() {
                continue;
            }
            let src = prepare_run(origin, line, run);
            keys.resize(4 + 3 * (run.glyphs.len() + cache.len()), 0);
            for (i, g) in run.glyphs.iter().enumerate() {
                let key = GlyphKey {
                    face_index: run.face_index,
                    gid: g.gid,
                    size_bits: run.size_bits,
                };
                let request =
                    gp_k::gp_raster_key(keys, key.face_index, key.gid as u32, key.size_bits)
                        .unwrap();
                assert_ne!(request, u64::MAX);
                let slot = request as u32;
                if request >> 32 != 0 {
                    let result = rast
                        .rasterize(key.face_index, key.gid, key.size_bits)
                        .map(Arc::new);
                    complete(&mut loans.states, cache, slot, result);
                }
                match gp_k::gp_raster_action(&loans.states, slot).unwrap() {
                    1 => continue,
                    2 => {}
                    _ => unreachable!(),
                }
                {
                    let bitmap = cache[slot as usize].as_ref().unwrap();
                    let mut dst = [0; 2];
                    assert!(
                        gp_k::gp_position(
                            &src,
                            i as u32,
                            bitmap.bearing_x.into(),
                            bitmap.bearing_y.into(),
                            &mut dst
                        )
                        .unwrap()
                    );
                    let [screen_x, screen_y] = dst.map(f32::from_bits);
                    glyphs.push_back(PreparedGlyph {
                        key,
                        screen_x,
                        screen_y,
                        color,
                        bitmap: bitmap.clone(),
                    });
                }
            }
            let mut dst = [0; 8];
            let n = gp_k::gp_decorations(&src, cfg!(target_arch = "aarch64"), &mut dst).unwrap();
            for p in dst[..n as usize].chunks_exact(4) {
                let [x, y, w, h] = <[u32; 4]>::try_from(p).unwrap().map(f32::from_bits);
                decos.push(DecoRect { x, y, w, h, color });
            }
        }
    }
    (glyphs, decos)
}

fn clipped(g: &PreparedGlyph, clip: &SparseStripMask, cw: u32, ch: u32) -> Option<ClippedGlyph> {
    let b = &g.bitmap;
    let mut src = vec![
        g.screen_x.to_bits(),
        g.screen_y.to_bits(),
        b.width,
        b.height,
        cw,
        ch,
    ];
    src.extend(crate::pack::mask_words(clip));
    let rgba = b.format == GlyphFormat::Rgba8;
    let dst = crate::adapter::output(|v| {
        gp_k::gp_glyph_mask(&src, &b.pixels, rgba, cfg!(debug_assertions), v).unwrap()
    })
    .unwrap();
    if dst.is_empty() {
        return None;
    }
    let mask = crate::adapter::mask(&dst);
    Some(if rgba {
        let shade = Arc::new(ClippedColorGlyph {
            origin_x: g.screen_x as i64,
            origin_y: g.screen_y as i64,
            width: b.width,
            alpha: g.color[3],
            bitmap: b.clone(),
        });
        ClippedGlyph::Color { mask, shade }
    } else {
        ClippedGlyph::Alpha {
            mask,
            color: g.color,
        }
    })
}
