fn encode_loans(state: &mut EncodeState<'_>, replay: &mut Replay) -> bool {
    let atlas_base = gp_driver::gp_atlas_base(state.slot, state.dim).unwrap();
    assert_ne!(atlas_base, u32::MAX);
    let mut atlas = ByteLoan::default();
    let mut instances = ByteLoan::default();
    let mut steps = StepLoan::default();
    let mut tiles = TileLoan::default();
    let mut uniforms = ByteLoan::default();
    let mut staging = 0;
    while let Some(b) = replay.batches.front_mut() {
        let mut src = [0; 18];
        src[..6].copy_from_slice(&[
            instances.end,
            staging,
            atlas.end,
            steps.count,
            atlas_base,
            tiles.rows.len() as u32,
        ]);
        if let Some(s) = b.spans.as_slice().first() {
            src[6..11].copy_from_slice(&[
                s.width,
                b.leading,
                s.x,
                (!s.bytes.is_empty()) as u32,
                matches!(b.ink, Ink::Shaded(_)) as u32,
            ]);
        }
        if let Some((i, a)) = b.group {
            src[11..14].copy_from_slice(&[1, i, a]);
        }
        if let Some(g) = b.glyphs.as_ref().and_then(BatchQueue::front) {
            src[14] = 1;
            src[15] = state.glyph_cache.planned_upload_bytes(g.key, &g.bitmap);
        }
        if let Some(t) = b.blur_tiles.as_ref().and_then(BatchQueue::front) {
            src[16] = 1;
            src[17] = t.clip_mask.as_ref().map_or(0, |m| m.len() as u32);
        }
        let mut dst = [0; 5];
        match gp_driver::gp_work(&src, &mut dst).unwrap() {
            0 => {
                #[cfg(test)]
                {
                    replay.glyph_moves += b.glyphs.as_ref().map_or(0, BatchQueue::consumed_moves);
                    replay.blur_moves +=
                        b.blur_tiles.as_ref().map_or(0, BatchQueue::consumed_moves);
                }
                replay.batches.pop_front();
            }
            1 => {
                let [x, w, origin, next, copies] = dst;
                if copies != 0 {
                    b.group = None;
                    for r in std::mem::take(&mut b.copies) {
                        steps.append(Step::Copy(r));
                    }
                }
                let s = &b.spans.as_slice()[0];
                if origin != SOLID {
                    atlas.append(&s.bytes[b.leading as usize..(b.leading + w) as usize]);
                }
                let mut record = [0; 36];
                assert!(
                    gp_engine::gp_instance(
                        (x as f32).to_bits(),
                        (s.y as f32).to_bits(),
                        (w as f32).to_bits(),
                        1f32.to_bits(),
                        origin,
                        &b.ink.sample(x, s.y).map(f32::to_bits),
                        &mut record
                    )
                    .unwrap()
                );
                instances.append(&record);
                steps.append(Step::Draw(
                    b.pipeline,
                    b.scissor.clone(),
                    b.constant,
                    1,
                    false,
                ));
                b.leading = next;
                if next == 0 {
                    b.spans.next();
                }
            }
            2 => {
                let q = b.glyphs.as_mut().unwrap();
                let g = q.front().unwrap();
                let (code, x, y, format, charge, size) = match state.glyph_cache.place(
                    g.key,
                    &g.bitmap,
                    state.submission,
                    state.in_flight,
                ) {
                    CacheOutcome::Hit {
                        cached: c,
                        upload_bytes: n,
                    } => (
                        0,
                        c.atlas_x,
                        c.atlas_y,
                        c.format as u32,
                        n,
                        [c.width, c.height],
                    ),
                    CacheOutcome::TooLarge => (1, 0, 0, 0, 0, [0; 2]),
                    CacheOutcome::Busy => (2, 0, 0, 0, 0, [0; 2]),
                };
                let mut values = [0; 2];
                match gp_driver::gp_placed(
                    code,
                    format,
                    x.into(),
                    y.into(),
                    charge,
                    &mut staging,
                    &mut values,
                )
                .unwrap()
                {
                    0 => {
                        let g = q.pop_front().unwrap();
                        let [pipe, origin] = values;
                        let mut record = [0; 36];
                        assert!(
                            gp_engine::gp_instance(
                                g.screen_x.to_bits(),
                                g.screen_y.to_bits(),
                                f32::from(size[0]).to_bits(),
                                f32::from(size[1]).to_bits(),
                                origin,
                                &g.color.map(f32::to_bits),
                                &mut record
                            )
                            .unwrap()
                        );
                        instances.append(&record);
                        steps.append(Step::Draw(pipe, b.scissor.clone(), None, 1, true));
                    }
                    1 => {
                        q.pop_front();
                    }
                    2 => break,
                    _ => unreachable!(),
                }
            }
            3 => {
                let tile = b.blur_tiles.as_mut().unwrap().pop_front().unwrap();
                let origin = tile.clip_mask.as_ref().map(|m| {
                    atlas.append(m);
                    dst[2]
                });
                steps.append(Step::Blur(tiles.rows.len()));
                let src = pair_source(&tile, [replay.size.width, replay.size.height], origin);
                let mut pair = [0; 128];
                assert!(gp_driver::gp_pair(&src, &mut pair).unwrap());
                uniforms.append(
                    &pair
                        .into_iter()
                        .flat_map(u32::to_le_bytes)
                        .collect::<Vec<_>>(),
                );
                tiles.append(&tile, origin.is_some());
            }
            4 => break,
            _ => unreachable!(),
        }
    }
    if steps.count == 0 {
        return false;
    }
    uploads(
        state,
        replay,
        atlas.bytes(),
        instances.bytes(),
        uniforms.bytes(),
    );
    issue(state, replay, &steps, &tiles);
    true
}
