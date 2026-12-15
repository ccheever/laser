pub fn pass_cases() {
    for index in 0..8 {
        let slot = index % 2;
        let mut frame = Frame {
            bytes: vec![],
            commands: vec![],
        };
        let r = Resources {
            base: 20,
            generation: 1,
        };
        let mut cache = GlyphAtlasCache::default();
        let initial = if index & 2 == 0 { 0 } else { (1u64 << 34) | 1 };
        let mut pipelines = initial;
        let mut state = EncodeState {
            frame: &mut frame,
            r,
            dim: 2048,
            slot,
            submission: 10,
            in_flight: &[],
            target_format: d::Format::Bgra8Unorm,
            pipelines: &mut pipelines,
            scratch: true,
            glyph_ready: true,
            glyph_cache: &mut cache,
        };
        let replay = Replay::new(
            d::Handle::new(1, 1),
            d::Handle::new(1, 1),
            512,
            512,
            &PaintList::default(),
        );
        let rect = d::Rect {
            x: 262,
            y: 267,
            width: 7,
            height: 8,
        };
        let mut steps = vec![
            Step::Draw(0, rect.clone(), None, 4, false),
            Step::Copy(rect.clone()),
            Step::Draw(15, rect.clone(), None, 1, false),
            Step::Draw(14, rect.clone(), None, 3, false),
        ];
        for a in [0.2, 0.2, 0.5] {
            steps.push(Step::Draw(
                12,
                rect.clone(),
                Some([0., 0., 0., a]),
                2,
                false,
            ));
            steps.push(Step::Draw(13, rect.clone(), None, 3, false));
        }
        steps.push(Step::Draw(32, rect.clone(), None, 2, true));
        steps.push(Step::Draw(33, rect.clone(), None, 6, true));
        steps.push(Step::Draw(0, rect.clone(), None, 7, false));
        let region = d::Rect {
            x: 0,
            y: 0,
            width: 400,
            height: 400,
        };
        let op = crate::gpu_blur::BlurOp {
            region: region.clone(),
            scissor: region,
            sigma: 3.,
            tint: None,
            clip_mask: None,
        };
        let mut tiles = vec![];
        if index >= 4 {
            for tile in crate::gpu_blur::plan_tiles(&op, 512, 512)
                .into_iter()
                .take(2)
            {
                steps.push(Step::Blur(tiles.len()));
                tiles.push((tile, (index % 2 == 1).then_some(123)));
            }
            steps.push(Step::Copy(rect.clone()));
        }
        let src = step_words(&steps, &tiles);
        let mut dst = Vec::new();
        render_fixture(&mut state, &replay, steps, tiles);
        let mut step = 0;
        let mut copies = 0;
        let mut axis = 0;
        for cmd in frame.commands {
            let record = match cmd {
                Command::CreateRenderPipeline(h, _) => [1, 0, h.index - r.base, 0],
                Command::BeginRenderPass(d) if d.colors[0].view.index != 1 => {
                    axis = 1;
                    [7, step, 0, 0]
                }
                Command::BeginRenderPass(_) if axis == 1 => {
                    axis = 2;
                    [8, step, 0, 0]
                }
                Command::BeginRenderPass(_) => [2, 0, 0, 0],
                Command::SetBindGroup(g, h) => [3, 0, g, h.index - r.base],
                Command::EndRenderPass => [4, 0, 0, 0],
                Command::CopyTexture { target, x, y, .. } => {
                    if target.index == r.base + SCRATCH_TEXTURE {
                        step += 1;
                        [5, step - 1, x, y]
                    } else {
                        let save = target.index != r.base + BLUR_TEX_A;
                        let j = if save {
                            copies - src[step as usize * 11 + 3]
                        } else {
                            copies
                        };
                        copies += 1;
                        [if save { 14 } else { 6 }, step, j, 0]
                    }
                }
                Command::SetScissor(_) => [9, step, axis, 0],
                Command::SetPipeline(h) => [10, 0, h.index - r.base, 0],
                Command::Draw(v, n) => {
                    if axis != 1 {
                        step += 1;
                        axis = 0;
                        copies = 0;
                    }
                    [11, 0, v.end, n.end]
                }
                Command::SetVertexBuffer(_, _, o, n) => [12, 0, o as u32, n as u32],
                Command::SetBlendConstant(_) => [13, step, 0, 0],
                _ => unreachable!(),
            };
            dst.extend(record);
        }
        let pack = |v: &[u32]| {
            v.iter()
                .flat_map(|x| x.to_le_bytes())
                .map(|x| format!("{x:02x}"))
                .collect::<String>()
        };
        println!(
            "passes {slot} {initial} {pipelines} {} {}",
            pack(&src),
            pack(&dst)
        );
    }
}
