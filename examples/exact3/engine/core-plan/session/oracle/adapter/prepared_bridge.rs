{
    // Providers lend the typed products once. The request list and
    // all unconsumed values stay on the stack during installation.
    let (commands, timer_updates, mut live_times) = match prepared.effects {
        Some(effects) => (effects.commands, effects.timer_updates, effects.live_times),
        None => (Vec::new(), port::TimerBatch::default(), None),
    };
    let mut order = [0; 9];
    let count = port::native::ffi::cp_session_install_order(
        SELECT, DATA, !prepared.lines.is_empty(), !commands.is_empty(),
        !timer_updates.is_empty(), prepared.work.is_some(), prepared.region_reads.is_some(),
        live_times.is_some(), &mut order,
    ).unwrap() as usize;
    assert!((2..=order.len()).contains(&count));
    let mut names = Some(prepared.names);
    let mut lines = Some(prepared.lines);
    let mut candidate = Some(prepared.candidate);
    let mut timers = Some(timer_updates);
    let mut work = prepared.work;
    let mut region_reads = prepared.region_reads;
    for &request in &order[..count] {
        #[cfg(test)]
        if request == 4 && std::env::var("CP_INSTALL_FAULT").as_deref() == Ok("skip") {
            continue;
        }
        match request {
            1 => sites.names = names.take().unwrap(),
            2 => journal.extend(lines.take().unwrap()),
            3 => {
                state.session_port.as_ref().unwrap().enqueue(&mut state.commands, &commands, true);
                state.open_modals.take();
            }
            4 => candidate.take().unwrap().install(&mut state.graph),
            5 => timers::apply(&mut state.timers, timers.take().unwrap()),
            6 => state.data.as_mut().expect("prepared resource work")
                .install(work.take().unwrap(), state.now_ms),
            7 => {
                if let Some(data) = &mut state.data { data.settled_failures(); }
            }
            8 => {
                if const { SELECT & crate::WINDOWS != 0 } {
                    if let Some(RegionChange::WithWindows(change)) = region_reads {
                        let (outer, change) = *change
                            .downcast::<(Option<RegionChange>, list::forest::Changes)>()
                            .expect("window changes");
                        let payload = state.region.as_mut().unwrap().program
                            .downcast_mut::<list::forest::Payload>()
                            .expect("mounted windows");
                        change.install(&mut payload.windows);
                        region_reads = outer;
                    }
                }
                if let Some(change) = region_reads.take() {
                    state.region.as_mut().expect("mounted region").install_region(change);
                }
            }
            9 => state.live_times = Some(live_times.take().unwrap()),
            _ => panic!("invalid prepared product {request}"),
        }
    }
}
