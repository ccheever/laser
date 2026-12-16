// Run separately from the paired comparison. Timers around a phase
// affect short phases, especially handle commit.
fn profile() {
    for (width, mode, live) in [(128, 1, false), (4096, 0, true), (256, 2, false)] {
        let input = inputs(64, width, mode);
        let frame = shipping(&input);
        let oracle = wire(&frame, live);
        let bytes = frame.bytes.len();
        let cmds = oracle.len() - 32 - bytes;
        let mut work = Work::new(input.len(), cmds, bytes);
        let mut times = vec![];
        for _ in 0..630 {
            let t0 = Instant::now();
            work.reset();
            let mut h = GdHandle::default();
            for s in black_box(&input) {
                assert_eq!(
                    rc_module_push(
                        &mut work.handles,
                        &mut work.rows,
                        &mut work.stream,
                        &mut work.commands,
                        &mut work.bytes,
                        &s.text,
                        &s.key,
                        s.force,
                        &mut h
                    )
                    .unwrap(),
                    0
                );
            }
            let t1 = Instant::now();
            assert_eq!(
                rc_module_frame(
                    &mut work.stream,
                    &work.commands,
                    &work.bytes,
                    &mut work.out,
                    live
                )
                .unwrap(),
                0
            );
            let t2 = Instant::now();
            assert!(
                rc_module_decide(&mut work.handles, &mut work.rows, &mut work.stream, true)
                    .unwrap()
            );
            let t3 = Instant::now();
            assert_eq!(work.out, oracle);
            times.push([
                (t1 - t0).as_nanos(),
                (t2 - t1).as_nanos(),
                (t3 - t2).as_nanos(),
            ]);
        }
        let medians: Vec<_> = (0..3)
            .map(|j| {
                let mut ns = times[30..].iter().map(|x| x[j]).collect::<Vec<_>>();
                ns.sort_unstable();
                (ns[299] + ns[300]) / 2
            })
            .collect();
        println!(
            "64-{}-{}-{} {} {} {}",
            width, mode, live as u8, medians[0], medians[1], medians[2]
        );
    }
}
