include!("answers.rs");

fn apple_answer() {
    // Use public results only. The scripted framework is reset before
    // each call, including the reference fallback.
    macro_rules! read {
        ($backend:path) => {{
            with(|c| *c = Case::standard());
            let mut session = <$backend>::new();
            let line = session.shape_line("a🔥É漢", 24., true, 7, 0);
            let name = session.face_name(0).map(str::to_owned);
            let pixels = session.rasterize(0, 55, 16f32.to_bits()).map(|b| b.pixels);
            let mut positions = vec![];
            for run in line.runs {
                for g in run.glyphs {
                    positions.push((bits(g.x), g.source_start, g.source_end));
                }
            }
            (positions, name, pixels, session.face_count())
        }};
    }
    check_answer(|| read!(stock_apple::AppleCoreText), || read!(apple_ffi::AppleCoreText))
}
