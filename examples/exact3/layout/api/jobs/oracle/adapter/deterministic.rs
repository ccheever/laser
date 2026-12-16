        let text = req.paragraph.as_bytes();
        let word = |i: usize| u32::try_from(i).expect("paragraph exceeds cluster range");
        let input = [
            word(req.target.start), word(req.target.end), word(req.context.start), word(req.context.end),
            req.font.0, req.font.size().to_bits(), req.features.0, req.level.0.into(), req.script.0,
            req.lang.0, 0, word(text.len()), 0,
        ];
        let capacity = req.target.len();
        let mut glyphs = vec![0; capacity * 5];
        let mut flags = vec![0; capacity * 2];
        let mut run = [0u32; 10];
        assert_eq!(jobs_k::ffi::la_jobs_deterministic(
            self.em.to_bits(), &input, text, &mut glyphs, &mut flags, &mut run,
        ).unwrap(), 2, "deterministic shaping refused");
        let map = |base: usize| (run[base] != 0).then(|| {
            let start = run[base+1] as usize;
            flags[start..start+run[base+2] as usize].iter().map(|&v| v != 0).collect()
        });
        let start = run[0] as usize * 5;
        ShapedRun {
            glyphs: glyphs[start..start+run[1] as usize * 5].chunks_exact(5).map(|g| Glyph {
                id: g[0], advance: f32::from_bits(g[1]), x_offset: f32::from_bits(g[2]),
                y_offset: f32::from_bits(g[3]), cluster: g[4],
            }).collect(),
            font: FontInstance(run[2], run[3]),
            unsafe_to_break: map(4),
            unsafe_to_concat: map(7),
        }
