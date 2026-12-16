// The run loop owns this mailbox. Replies never escape to another run.
let mut request = gm_pacing_jobs::GmRequest { generation: 1, ..Default::default() };
let mut deadline: Option<Instant> = None;
let invalidated = loop {
    let mut input = gm_pacing_jobs::GmLinkJob::default();
    let mut reply = None;
    let (updated, left) = if let Some(end) = deadline {
        input.kind = 6;
        (shared.updated(), end.saturating_duration_since(Instant::now()).as_nanos() as u64)
    } else {
        input.kind = match jobs.try_recv() {
            Ok(Job::Pause) => 0,
            Ok(Job::Resume) => 1,
            Ok(Job::Rate(rate, sender)) => {
                input.present = rate.is_some().into();
                input.value_bits = rate.map_or(0, f32::to_bits);
                reply = Some(sender);
                2
            }
            Ok(Job::Latency(latency, sender)) => {
                input.present = 1;
                input.value_bits = latency.to_bits();
                reply = Some(sender);
                3
            }
            Ok(Job::Stop) => 4,
            Err(_) => 5,
        };
        (false, 0)
    };
    input.reply = reply.is_some().into();
    assert_eq!(gm_pacing_jobs::gm_link_step(&mut request, &input, updated, left).unwrap(), 1);
    let result = match request.operation {
        1280 => native("pause display link", || link.set_paused(true)),
        1281 => native("resume display link", || {
            #[cfg(all(test, any(target_os = "macos", target_env = "sim"), debug_assertions))]
            if shared.seed == crate::pacing_tests::PacingSeed::ResumeRefused {
                CAMetalLayer::new().setMaximumDrawableCount(1);
            }
            link.set_paused(false)
        }),
        1282 => native("set display link frame rate", || {
            #[cfg(all(test, any(target_os = "macos", target_env = "sim"), debug_assertions))]
            if shared.seed == crate::pacing_tests::PacingSeed::RateRejected {
                CAMetalLayer::new().setMaximumDrawableCount(1);
            }
            link.set_rate((request.second != 0).then(|| f32::from_bits(request.first as u32)))
        }),
        1283 => native("set display link preferred frame latency", || {
            link.set_latency(f32::from_bits(request.first as u32))
        }).and_then(|r| r),
        1284 => {
            deadline = Some(Instant::now() + Duration::from_nanos(request.first));
            Ok(())
        }
        1285 | 1286 => {
            #[cfg(all(test, any(target_os = "macos", target_env = "sim"), debug_assertions))]
            if request.operation == 1285 {
                shared.hold.between_runs(shared.seed);
            }
            run_once(&shared, Duration::from_nanos(request.first).as_secs_f64());
            Ok(())
        }
        1287 => {
            #[cfg(all(test, any(target_os = "macos", target_env = "sim"), debug_assertions))]
            if shared.seed == crate::pacing_tests::PacingSeed::JoinFails {
                panic!("seeded pacing thread panic before the link detaches");
            }
            native("invalidate display link", || {
                #[cfg(all(test, any(target_os = "macos", target_env = "sim"), debug_assertions))]
                if shared.seed == crate::pacing_tests::PacingSeed::InvalidateThrows {
                    CAMetalLayer::new().setMaximumDrawableCount(1);
                }
                link.invalidate()
            })
        }
        _ => unreachable!(),
    };
    let answer = gm_pacing_jobs::GmCompletion {
        generation: request.generation,
        ticket: request.ticket,
        status: result.is_err().into(),
        ..Default::default()
    };
    match gm_pacing_jobs::gm_link_done(&mut request, &answer).unwrap() {
        0 | 3 => {}
        1 => shared.fault(result.unwrap_err()),
        2 => { let _ = reply.unwrap().send(result); }
        5 => break Ok(()),
        6 => break Err(result.unwrap_err()),
        _ => unreachable!(),
    }
};
