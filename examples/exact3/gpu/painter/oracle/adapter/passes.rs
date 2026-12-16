fn issue(state: &mut EncodeState<'_>, replay: &Replay, steps: &StepLoan, tiles: &TileLoan) {
    let rows = &steps.slab[..13 * steps.count as usize];
    let mut src = vec![0; 11 * steps.count as usize];
    assert!(gp_engine::gp_compile_steps(rows, &tiles.rows, &mut src).unwrap());
    let mut dst = vec![0; (152 + 36 * u64::from(steps.count)).min(u32::MAX as u64) as usize];
    let mut mask = [*state.pipelines];
    let requests = loop {
        let n = gp_engine::gp_passes(&src, state.slot, &mut mask, &mut dst).unwrap();
        if n != u32::MAX {
            break &dst[..n as usize];
        }
        dst.resize(crate::adapter::next_words(dst.len(), 0), 0);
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
    let tex = |source: u32| match [
        HaloSource::Canvas,
        HaloSource::RowHalo,
        HaloSource::ColHalo,
        HaloSource::StripeHalo,
    ][source as usize]
    {
        HaloSource::Canvas => replay.canvas,
        HaloSource::RowHalo => r.h(BLUR_ROW_HALO),
        HaloSource::ColHalo => r.h(BLUR_COL_HALO),
        HaloSource::StripeHalo => r.h(BLUR_STRIPE_HALO),
    };
    for p in requests.chunks_exact(4) {
        let mut s = gp_engine::gp_Draw::default();
        assert!(gp_engine::gp_view(rows, p[1], &mut s).unwrap());
        let rect = d::Rect {
            x: s.x,
            y: s.y,
            width: s.width,
            height: s.height,
        };
        let (a, b) = (p[2], p[3]);
        let region = || tiles.region(s.tile, p[0], a);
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
            5 => Command::CopyTexture {
                source: replay.canvas,
                region: rect,
                target: r.h(SCRATCH_TEXTURE),
                x: a,
                y: b,
            },
            6 => {
                let (texture, region, x, y) = region();
                Command::CopyTexture {
                    source: tex(texture),
                    region,
                    target: r.h(BLUR_TEX_A),
                    x,
                    y,
                }
            }
            7 => pass(r.h(BLUR_VIEW_B), vec![r.h(BLUR_TEX_A)]),
            8 => pass(replay.view, vec![r.h(BLUR_TEX_B), r.h(BLUR_TEX_A), r.h(0)]),
            9 => Command::SetScissor(if a == 0 { rect } else { region().1 }),
            10 => Command::SetPipeline(r.h(a)),
            11 => Command::Draw(d::Span { start: 0, end: a }, d::Span { start: 0, end: b }),
            12 => Command::SetVertexBuffer(0, r.h(0), a.into(), b.into()),
            13 => {
                let k = [s.red, s.green, s.blue, s.alpha].map(f32::from_bits);
                let [red, green, blue, alpha] = k.map(d::Scalar::new);
                Command::SetBlendConstant(d::BlendConstant {
                    red,
                    green,
                    blue,
                    alpha,
                })
            }
            14 => {
                let (texture, region, x, y) = region();
                Command::CopyTexture {
                    source: r.h(BLUR_TEX_A),
                    region,
                    target: tex(texture),
                    x,
                    y,
                }
            }
            _ => unreachable!(),
        };
        f.commands.push(cmd);
    }
}
