mod jobs {
    #![allow(dead_code, unused_imports)]
    include!(env!("JOBS_TEST"));

    pub fn vectors() {
        for arm in 0..=8 {
            let (mut job, node) = session(32, "second", 4.);
            start(&mut job, node);
            let (t, input) = wait_shape(&mut job);
            let mut candidate = t;
            match arm {
                1 => candidate.session += 1,
                2 => candidate.generation += 1,
                3 => candidate.job_id += 1,
                4 => candidate.node.index += 1,
                5 => candidate.node.generation += 1,
                6 => candidate.epoch.0 += 1,
                7 => candidate.run_index += 1,
                8 => job.cancel(),
                _ => {}
            }
            let run = DeterministicShaper::default().shape(&input.request());
            let live = job.deliver_shaping(candidate, Ok(run.clone())).is_ok();
            let retry = job.deliver_shaping(t, Ok(run));
            // A correct stale ticket is consumed even though neither delivery resumes it.
            if arm == 8 {
                start(&mut job, node);
                loop {
                    match slice(&mut job) {
                        Poll::Yielded => (),
                        Poll::Done(_) => break,
                        _ => panic!("lost cached reply"),
                    }
                }
            }
            println!(
                "ticket {} {} {} {} {} {} {} {arm} {live} {}",
                t.session,
                t.generation,
                t.job_id,
                t.node.index,
                t.node.generation,
                t.epoch.0,
                t.run_index,
                retry.is_err()
            );
        }
        let i = input("abc");
        for prev in [None, Some(0), Some(1), Some(2)] {
            for (a, b) in [(0, 0), (0, 1), (2, 0), (1, 3), (2, 2)] {
                let mut run = DeterministicShaper::default().shape(&i.request());
                run.glyphs[0].cluster = a;
                run.glyphs[1].cluster = b;
                let req = i.request();
                let ok = req.accepts_glyph(&run.glyphs[0], prev)
                    && req.accepts_glyph(&run.glyphs[1], Some(a));
                println!(
                    "glyph {} {} {a} {b} {} {ok}",
                    prev.is_none(),
                    prev.unwrap_or(0),
                    run.font.size().to_bits()
                );
            }
        }
        let mut run = DeterministicShaper::default().shape(&i.request());
        run.font = run.font.at_size(12.);
        println!(
            "glyph true 0 0 1 {} {}",
            run.font.size().to_bits(),
            i.request().accepts(&run)
        );
    }
}
