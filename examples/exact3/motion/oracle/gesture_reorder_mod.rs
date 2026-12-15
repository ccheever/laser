mod reorder_probe {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::sync::atomic::{AtomicU32, Ordering};
    #[derive(Debug, Default)]
    pub(super) struct TraceId(Cell<u32>);
    impl Clone for TraceId {
        fn clone(&self) -> Self {
            let id = OWNER.fetch_add(1, Ordering::Relaxed);
            println!("FORK {} {}", self.0.get(), id);
            Self(Cell::new(id))
        }
    }
    static OWNER: AtomicU32 = AtomicU32::new(1);
    thread_local! {
     static NESTED:Cell<bool>=Cell::new(false);
     static COMMANDS:RefCell<Vec<[u64;8]>>=RefCell::new(Vec::new());
     static FIRST:Cell<Option<[u64;21]>>=Cell::new(None);
    }
    pub(super) fn nested() -> bool {
        NESTED.with(|n| n.replace(true))
    }
    fn command(c: [u64; 8]) {
        COMMANDS.with(|m| m.borrow_mut().push(c))
    }
    fn prop(p: Property) -> u64 {
        match p {
            Property::Translate => 0,
            Property::Scale => 1,
            Property::Opacity => 2,
            _ => panic!(),
        }
    }
    impl Engine {
        pub(super) fn rec_remove(&mut self, n: u64) {
            command([1, n, 0, 0, 0, 0, 0, 0]);
            self.remove(n)
        }
        pub(super) fn rec_advance(&mut self, t: f64) {
            command([2, 0, 0, t.to_bits(), 0, 0, 0, 0]);
            let _ = self.advance(t);
        }
        pub(super) fn rec_set_transitions(&mut self, n: u64, ts: Transitions) {
            assert_eq!(ts.0.len(), 1);
            let tr = &ts.0[0];
            assert_eq!(tr.duration, 0.);
            assert_eq!(tr.delay, 0.);
            assert_eq!(tr.property, TransitionProperty::All);
            let TimingFunction::Spring(s) = &tr.timing else {
                panic!()
            };
            command([
                3,
                n,
                s.mass.to_bits(),
                s.stiffness.to_bits(),
                s.damping.to_bits(),
                0,
                0,
                0,
            ]);
            let _ = self.set_transitions(n, ts);
        }
        pub(super) fn rec_observe(&mut self, c: Change) {
            let v = c.velocity.unwrap_or(Value::new(0., 0.));
            command([
                4,
                c.node,
                prop(c.property),
                c.value.x.to_bits(),
                c.value.y.to_bits(),
                c.velocity.is_some() as u64,
                v.x.to_bits(),
                v.y.to_bits(),
            ]);
            let _ = self.observe(c);
        }
        pub(super) fn rec_value(&self, n: u64, p: Property) -> Option<Value> {
            let v = self.value(n, p);
            command([5, n, prop(p), 0, 0, v.is_some() as u64, 0, 0]);
            v
        }
        pub(super) fn rec_frame(&mut self) {
            command([6, 0, 0, 0, 0, 0, 0, 0]);
            let _ = self.frame();
            FIRST.with(|c| {
                if c.get().is_none() {
                    c.set(Some(snapshot(self)))
                }
            });
        }
        pub(super) fn rec_snap(&mut self, n: u64, p: Property, v: Value) {
            command([7, n, prop(p), v.x.to_bits(), v.y.to_bits(), 0, 0, 0]);
            let _ = self.snap(n, p, v);
        }
    }
    fn commands() -> Vec<u64> {
        let mut result = Vec::new();
        let mut it = COMMANDS.with(|m| m.take().into_iter());
        while let Some(mut c) = it.next() {
            if c[0] == 5 {
                if c[1] != REORDER_OVERLAY_NODE {
                    c[0] = 10;
                }
                if c[5] == 0 {
                    let observe = it.next().unwrap();
                    assert_eq!(observe[0], 4);
                    assert_eq!(&observe[1..3], &c[1..3]);
                    c[3..].copy_from_slice(&observe[3..]);
                    if c[0] == 10 {
                        assert_eq!(it.next().unwrap()[0], 6);
                    }
                }
            }
            result.extend(c);
        }
        result
    }
    pub(super) fn record(
        session: &ReorderSession,
        op: u64,
        env: [u64; 21],
        e: &Engine,
        args: Vec<u64>,
        text: Vec<u8>,
        calls: Vec<u64>,
        answer: u64,
        events: &[GestureProgramEvent],
        actions: Option<&ReorderAvailableActions>,
    ) {
        let mut extra = vec![];
        let mut evs = Vec::new();
        for event in events {
            match event {
                GestureProgramEvent::Haptic(h) => evs.extend([
                    8,
                    h.node,
                    match h.kind {
                        HapticKind::ImpactMedium => 0,
                        HapticKind::Selection => 1,
                        HapticKind::Commit => 2,
                        _ => panic!(),
                    },
                    0,
                    0,
                    0,
                    0,
                    0,
                ]),
                GestureProgramEvent::Commit(c) => {
                    let GestureCommitKind::ReorderDrop(r) = &c.kind else {
                        panic!()
                    };
                    evs.extend([
                        9,
                        c.node,
                        intern(&mut extra, &r.item_key),
                        r.before_key.as_ref().map_or(0, |s| intern(&mut extra, s)),
                        intern(&mut extra, &r.from_list_id),
                        intern(&mut extra, &r.to_list_id),
                        0,
                        0,
                    ]);
                }
                _ => panic!(),
            }
        }
        let mut view = vec![0; 26];
        view[..4].copy_from_slice(&[
            session.phase() as u64,
            session.is_active() as u64,
            session.has_lists() as u64,
            session.next_deadline().map_or(0, f64::to_bits),
        ]);
        if let Some(h) = session.autoscroll_hint() {
            assert_eq!(h.axis, 1);
            view[4..7].copy_from_slice(&[1, h.list_node, h.velocity_dp_s.to_bits()]);
        }
        if let Some(z) = session.lifted_visual(e) {
            view[7..25].copy_from_slice(&[
                1,
                z.origin_row_node,
                z.origin_list_node,
                intern(&mut extra, &z.item_key),
                z.origin_rect[0].to_bits(),
                z.origin_rect[1].to_bits(),
                z.origin_rect[2].to_bits(),
                z.origin_rect[3].to_bits(),
                z.dx.to_bits(),
                z.dy.to_bits(),
                z.scale.to_bits(),
                z.elevation.to_bits(),
                z.opacity.to_bits(),
                z.hidden_row_node.is_some() as u64,
                z.hidden_row_node.unwrap_or_default(),
                z.target_list_node,
                z.target_before_key
                    .as_ref()
                    .map_or(0, |s| intern(&mut extra, s)),
                z.settling as u64,
            ]);
        }
        let siblings = session.active_sibling_nodes();
        view[25] = siblings.len() as u64;
        view.extend(siblings);
        if let Some(a) = actions {
            view.extend([a.can_move_up as u64, a.can_move_down as u64]);
            for (node, id) in &a.target_lists {
                view.extend([*node, intern(&mut extra, id)]);
            }
        }
        let engine_cmd = commands();
        let mut row = vec![
            op,
            args.len() as u64,
            text.len() as u64,
            engine_cmd.len() as u64,
            evs.len() as u64,
            calls.len() as u64,
            view.len() as u64,
            extra.len() as u64,
            answer,
        ];
        row.extend(env);
        row.extend(FIRST.with(|c| c.take()).unwrap_or([0; 21]));
        row.extend(snapshot(e));
        row.extend(args);
        row.extend(engine_cmd);
        row.extend(evs);
        row.extend(calls);
        row.extend(view);
        let bytes = row
            .into_iter()
            .flat_map(u64::to_le_bytes)
            .chain(text)
            .chain(extra)
            .collect::<Vec<_>>();
        let id = session.trace.0.get();
        if id == 0 {
            session.trace.0.set(OWNER.fetch_add(1, Ordering::Relaxed));
        }
        println!(
            "REORDER {} {}",
            session.trace.0.get(),
            (bytes.len() as u32)
                .to_le_bytes()
                .into_iter()
                .chain(bytes)
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
        );
        NESTED.with(|c| c.set(false));
    }
    // CASES
}
