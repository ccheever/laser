use exact_core_plan::Due;

fn live_completions() {
    let source = include_str!("rekey.contract");
    for (trace, contract) in [
        ("live_rekey", source.to_owned()),
        ("live_repeat", source.replace("key=phase", "mount")),
        (
            "live_frame",
            source
                .replace("key=phase", "mount")
                .replace("1000", "frame"),
        ),
        (
            "live_once",
            source
                .replace("key=phase", "mount")
                .replace("every", "after"),
        ),
        ("live_off", source.replace("key=phase", "when false")),
    ] {
        let p = Plan::decode(&contract::compile(&contract).unwrap().encode()).unwrap();
        let mut s = launch(trace, &p, 0., true).unwrap();
        let rekey = trace == "live_rekey";
        let row = &p.timers[0];
        let flags = row.frame as u64
            | (row.once as u64) << 1
            | (row.change as u64) << 2
            | (row.gated as u64) << 3
            | (row.keyed as u64) << 4
            | (row.interval_ms as u64) << 32;
        let nominal = s.due().map_or(1000., |(at, due)| {
            assert_eq!(due, Due::Timer(0));
            at
        });
        if rekey {
            assert_eq!(nominal, 1000.);
            s.advance(1950.).unwrap();
            s.run_due_at(true, 1950.).unwrap();
            assert_eq!(s.due(), Some((2950., Due::Timer(0))));
        }
        let interval = if row.frame { 1000. / 60. } else { 1000. };
        for (request, done, cutoff) in [
            (Due::Timer(0), 1950., 1950.),
            (Due::Timer(0), nominal + interval * 1.5, nominal),
            (Due::Timer(0), nominal + interval, nominal + interval * 5.),
            (Due::Timer(0), nominal + interval * 5., nominal),
            (Due::Timer(1), nominal, nominal),
            (Due::Timer(usize::MAX), nominal, nominal),
            (Due::LiveTime, nominal, nominal),
            (Due::Then(0), nominal, nominal),
            (Due::Queue(0), nominal, nominal),
        ] {
            let before = s.due();
            s.reschedule_live_due(request, nominal, done, cutoff);
            let after = s.due();
            let mut msg = [0; 10];
            if let Due::Timer(i) = request {
                msg[0] = 1;
                msg[1] = i as u64;
                msg[2] = 1;
                if i == 0 {
                    msg[3] = flags;
                    msg[4] = before.is_some() as u64;
                    msg[5] = rekey as u64;
                    msg[6] = before.map_or(f64::INFINITY, |(t, _)| t).to_bits();
                }
            }
            msg[7..].copy_from_slice(&[nominal, done, cutoff].map(f64::to_bits));
            let out = if request == Due::Timer(0) && before.is_some() {
                let (deadline, due) = after.unwrap();
                assert_eq!(due, request);
                [1, deadline.to_bits()]
            } else {
                assert_eq!(after, before);
                [0, 0]
            };
            record(trace, 53, "", &[], &msg, 0, &out);
        }
    }
}
