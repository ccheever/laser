fn pacer() -> Pacer {
    Pacer {
        shared: Arc::default(),
        link: ffi::LinkThread::default(),
        outcome: None,
    }
}
fn lifecycle() {
    for ns in [0, 4_999_999, 5_000_000, 5_000_001, u64::MAX] {
        println!(
            "gm_pacing_wait(left_ns: {ns})=={}",
            wait_slice(Duration::from_nanos(ns)).as_nanos()
        );
    }
    for report in 0..=2 {
        let make = || {
            let p = pacer();
            p.shared.slot().detached = match report {
                0 => None,
                1 => Some(Ok(())),
                _ => Some(Err("detach".into())),
            };
            p
        };
        for finished in [false, true] {
            let mut p = make();
            p.link.ended = finished;
            let action = match p.detached() {
                None => 0,
                Some(Err(msg)) if msg.contains("without detaching") => 2,
                _ => 1,
            };
            p.detached();
            assert_eq!(p.link.joined, action != 0);
            println!("gm_link_retire(report: {report}, finished: {finished})=={action}");
        }
        for ok in [false, true] {
            let p = make();
            let transfer = match p.orphan(()) {
                None => 0,
                Some((_, true)) => 1,
                Some((_, false)) => 2,
            };
            let mut released = false;
            p.shared
                .detached(if ok { Ok(()) } else { Err("failure".into()) }, |_| {
                    released = true
                });
            let orphan = p.shared.slot().orphan.is_some();
            println!(
                "gm_test_detach(report: {report}, ok: {ok}, transfer: {transfer}, released: {released}, orphan: {orphan})"
            );
        }
        for (kind, mode) in [
            Paced::Off("layer"),
            Paced::Link(make()),
            Paced::Stopping(make(), "end"),
            Paced::Undetached("error".into()),
        ]
        .into_iter()
        .enumerate()
        {
            let public = match mode.pacing() {
                Pacing::DisplayLink => 0,
                Pacing::NextDrawable(_) => 1,
                Pacing::Stopping(_) => 2,
                Pacing::Undetached => 3,
            };
            assert_eq!(mode.layer_free(), public == 1);
            println!("gm_pacing_state(kind: {kind}, report: {report})=={public}");
        }
    }
    for mask in 0..16 {
        let held = mask & 1 != 0;
        let paused = mask & 2 != 0;
        let fault = mask & 4 != 0;
        let resize = mask & 8 != 0;
        let p = pacer();
        {
            let mut s = p.shared.slot();
            s.pending = held.then(|| loan(0));
            s.paused = paused;
            s.awaiting_resize = resize;
            s.idle = 3;
            s.last_resumed_ns = 17;
        }
        if fault {
            p.shared.fault("first".into());
            p.shared.fault("second".into());
        }
        let result = match p.next(Duration::ZERO) {
            Ok(None) => 0,
            Ok(Some(_)) => 2,
            Err(msg) => {
                assert_eq!(msg, "first");
                3
            }
        };
        let s = p.shared.slot();
        assert_eq!((s.idle, s.paused), (0, false));
        println!(
            "gm_test_take(held: {held}, paused: {paused}, fault: {fault}, resize: {resize}, resumed: {}, result: {result}, pending: {}, last: {})",
            p.link.resumed.get(),
            s.pending.is_some(),
            s.last_resumed_ns
        );
        drop(s);
        p.stop();
        assert!(p.link.stopped.get());
        let s = p.shared.slot();
        assert!(s.pending.is_none() && s.stopping);
    }
    for mask in 0..8 {
        let shared = mask & 1 != 0;
        let pending = mask & 2 != 0 && shared;
        let link = mask & 4 != 0;
        let p = pacer();
        if pending {
            p.shared.slot().pending = Some(loan(0));
        }
        let probe = PacingProbe {
            shared: Arc::downgrade(&p.shared),
            link: link.then_some(WeakLink),
        };
        if !shared {
            drop(p)
        }
        println!(
            "gm_pacing_alive(shared: {shared}, pending: {pending}, link: {link})=={}",
            probe.alive()
        );
    }
    for kind in 0..4 {
        for (metal, ca) in [(false, false), (false, true), (true, false), (true, true)] {
            ffi::CLASSES.set((metal, ca));
            let pacing = match kind {
                0 => Paced::Off("off"),
                1 => Paced::Link(pacer()),
                2 => Paced::Stopping(pacer(), "end"),
                _ => Paced::Undetached("failure".into()),
            };
            let layer = Surface {
                pacing,
                presentations: None,
                layer: (),
                source: surface::NextDrawable::NextFromLayer,
            };
            let mut d = MetalDevice {
                layers: [(5, layer)].into(),
                pacing_seed: Default::default(),
            };
            d.record_presentations(5).unwrap();
            let cap = d.layers[&5]
                .presentations
                .as_ref()
                .unwrap()
                .lock()
                .unwrap()
                .capacity();
            if kind == 0 && !metal && !ca {
                println!("gm_pacing_capacity()=={cap}");
            }
            let choice = match d.pace_metal_layer(5, Some(60.0)) {
                Ok(Pacing::NextDrawable(_)) => 2,
                Ok(Pacing::DisplayLink) => u32::from(d.layers[&5].pacing.pacer().unwrap().link.ca),
                Err(e) if e.contains("retry") => 3,
                Err(e) if e.contains("replace") => 4,
                other => panic!("{other:?}"),
            };
            println!("gm_pacing_start(kind: {kind}, metal: {metal}, ca: {ca})=={choice}");
        }
    }
}
