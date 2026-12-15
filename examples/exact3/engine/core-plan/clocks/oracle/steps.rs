#[test]
fn cp_clock_step_vectors() {
    use crate::{boot_linked, Constraints, PlanRef, DYNAMIC};
    // Extract the three original contracts in source order without rebuilding them by hand.
    let source = include_str!("timers.rs");
    let cases: Vec<_> = source
        .split("r#\"component App")
        .skip(1)
        .take(3)
        .map(|s| format!("component App{}", s.split("\"#").next().unwrap()))
        .collect();
    assert_eq!(cases.len(), 3);
    for (case, source) in cases.into_iter().enumerate() {
        let c = contract::compile(&source).unwrap();
        let p = Plan::decode(&c.encode()).unwrap();
        let base = if case == 0 { 1000. } else { 0. };
        let mut session = boot_linked::<true, { u32::MAX }>(
            &p,
            1,
            Constraints::new(320, 240),
            "/",
            base,
            DYNAMIC,
        )
        .unwrap();
        if case == 0 {
            for r in &mut PlanRef::make_mut(&mut session.plan).timers {
                r.frame = true;
                r.interval_ms = 0;
            }
            init::<true>(
                &session.plan,
                exact_core_eval::lower,
                session.state.as_mut().unwrap(),
                &BTreeMap::new(),
            )
            .unwrap();
            session.advance(5.).unwrap();
            let enable = session
                .plan
                .actions
                .iter()
                .position(|a| session.plan.str(a.name) == "enable")
                .unwrap();
            session
                .invoke(ActionsId(enable as u32), &[], Context::default(), |_, _| {
                    Ok(())
                })
                .unwrap();
            session.advance(FRAME_MS).unwrap();
        }
        if case == 2 {
            session.advance(1950.).unwrap();
        }
        while let Some((nominal, index)) =
            due(&session.state.as_ref().unwrap().timers, &session.plan)
        {
            if case == 1 {
                if nominal > 250. {
                    break;
                }
                session.advance((nominal - session.now()).max(0.)).unwrap();
            }
            let live = case != 1;
            let now = session.now();
            let cutoff = if case == 2 { 1950. } else { nominal };
            let before = session.state.as_ref().unwrap().timers[index].clone();
            let r = session.plan.timers[index].clone();
            let flags = u32::from(r.frame)
                | u32::from(r.once) << 1
                | u32::from(r.change) << 2
                | u32::from(r.gated) << 3
                | u32::from(r.keyed) << 4;
            step(&mut session, index, live, cutoff).unwrap();
            let s = &session.state.as_ref().unwrap().timers[index];
            let after = s.next_ms;
            let k = s.frame_k;
            let rearmed = s.rearmed_live;
            let done = if case == 0 {
                nominal + FRAME_MS * 1.5
            } else {
                now
            };
            if live {
                session.reschedule_live_due(crate::Due::Timer(index), nominal, done, cutoff);
            }
            let final_ms = session.state.as_ref().unwrap().timers[index].next_ms;
            println!(
                "CLOCK step {flags} {} {} {} {} {} {} {} {} {k} {} {} {}",
                r.interval_ms,
                u8::from(live),
                now.to_bits(),
                cutoff.to_bits(),
                nominal.to_bits(),
                before.frame_base.to_bits(),
                before.frame_k,
                after.to_bits(),
                u8::from(rearmed),
                done.to_bits(),
                final_ms.to_bits()
            );
            if case != 1 {
                break;
            }
        }
    }
}
