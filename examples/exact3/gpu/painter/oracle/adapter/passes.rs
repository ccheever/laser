fn issue(
    state: &mut EncodeState<'_>,
    replay: &Replay,
    steps: &[Step],
    tiles: &[(BlurTile, Option<u32>)],
) {
    let src = step_words(steps, tiles);
    let mut dst = vec![0; 4 * (38 + steps.len() * 9)];
    let mut mask = [*state.pipelines];
    let requests = loop {
        let n = gp_engine::gp_passes(&src, state.slot, &mut mask, &mut dst).unwrap();
        if n != u32::MAX {
            break &dst[..n as usize];
        }
        dst.resize(dst.len() * 2, 0);
    };
    *state.pipelines = mask[0];
    let r = state.r;
    let f = &mut *state.frame;
    let pass = |view, reads| {
        Command::BeginRenderPass(d::PassDesc {
            colors: vec![d::ColorAttachment {
                view,
                resolve: None,
                load: d::ColorLoad::Load,
                store: d::Store::Store,
            }],
            depth: None,
            reads,
            pass: 0,
        })
    };
    let tex = |source| match source {
        HaloSource::Canvas => replay.canvas,
        HaloSource::RowHalo => r.h(BLUR_ROW_HALO),
        HaloSource::ColHalo => r.h(BLUR_COL_HALO),
        HaloSource::StripeHalo => r.h(BLUR_STRIPE_HALO),
    };
    for p in requests.chunks_exact(4) {
        let s = &steps[p[1] as usize];
        let (a, b) = (p[2], p[3]);
        let tile = || {
            let Step::Blur(i) = s else { unreachable!() };
            &tiles[*i].0
        };
        let cmd = match p[0] {
            1 => {
                r.create_pipeline(f, a, state.target_format);
                continue;
            }
            2 => {
                let mut reads = vec![r.h(0)];
                if state.scratch {
                    reads.push(r.h(SCRATCH_TEXTURE));
                }
                if state.glyph_ready {
                    reads.extend([r.h(GLYPH_ALPHA_TEXTURE), r.h(GLYPH_COLOR_TEXTURE)]);
                }
                pass(replay.view, reads)
            }
            3 => Command::SetBindGroup(a, r.h(b)),
            4 => Command::EndRenderPass,
            5 => {
                let Step::Copy(rect) = s else { unreachable!() };
                Command::CopyTexture {
                    source: replay.canvas,
                    region: rect.clone(),
                    target: r.h(SCRATCH_TEXTURE),
                    x: a,
                    y: b,
                }
            }
            6 => {
                let c = &tile().assemble[a as usize];
                Command::CopyTexture {
                    source: tex(c.source),
                    region: c.src_rect.clone(),
                    target: r.h(BLUR_TEX_A),
                    x: c.dst_x,
                    y: c.dst_y,
                }
            }
            7 => pass(r.h(BLUR_VIEW_B), vec![r.h(BLUR_TEX_A)]),
            8 => pass(replay.view, vec![r.h(BLUR_TEX_B), r.h(BLUR_TEX_A), r.h(0)]),
            9 => Command::SetScissor(match a {
                0 => {
                    let Step::Draw(_, rect, ..) = s else {
                        unreachable!()
                    };
                    rect.clone()
                }
                1 => {
                    let [width, height] = tile().halo_size;
                    d::Rect {
                        x: 0,
                        y: 0,
                        width,
                        height,
                    }
                }
                2 => tile().scissor.clone(),
                _ => unreachable!(),
            }),
            10 => Command::SetPipeline(r.h(a)),
            11 => Command::Draw(d::Span { start: 0, end: a }, d::Span { start: 0, end: b }),
            12 => Command::SetVertexBuffer(0, r.h(0), a.into(), b.into()),
            13 => {
                let Step::Draw(_, _, Some(k), ..) = s else {
                    unreachable!()
                };
                let [red, green, blue, alpha] = k.map(d::Scalar::new);
                Command::SetBlendConstant(d::BlendConstant {
                    red,
                    green,
                    blue,
                    alpha,
                })
            }
            14 => {
                let c = &tile().saves[a as usize];
                Command::CopyTexture {
                    source: r.h(BLUR_TEX_A),
                    region: c.src_rect.clone(),
                    target: tex(c.target),
                    x: c.dst_x,
                    y: c.dst_y,
                }
            }
            _ => unreachable!(),
        };
        f.commands.push(cmd);
    }
}
