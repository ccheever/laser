mod runtime_probe {
    use super::*;
    use crate::gesture::{EdgeYield, RangeMap};
    use crate::{EngineError, HoldStart, SpringConfig};
    use std::cell::{Cell, RefCell};
    use std::sync::atomic::{AtomicU32, Ordering};
    // ROWS
    thread_local! {
     static STAGED: RefCell<Option<(Option<GestureProgram>,bool,[f64;9],u64)>>=RefCell::new(None);
     static SPEC: Cell<[f64;9]>=Cell::new([0.;9]);
     static PAIR:Cell<bool>=Cell::new(false);
     static REQUESTS:RefCell<Vec<[u64;16]>>=RefCell::new(vec![]);
    }
    static OWNER: AtomicU32 = AtomicU32::new(1);
    pub(super) fn stage(p: GestureProgram, clip: bool) {
        STAGED.with(|s| s.replace(Some((Some(p), clip, [0.; 9], 0))));
    }
    pub(super) fn rec(s: &GestureSpec, p: ScrollPolicy) {
        STAGED.with(|v| v.replace(Some((None, false, spec_row(s), p as u64))));
    }
    fn cmd(kind: u64, node: u64, p: u64, id: u64, v: Value) -> [u64; 16] {
        let mut c = [0; 16];
        c[..4].copy_from_slice(&[kind, node, p, id]);
        c[4..9].copy_from_slice(&rt_value(v));
        c
    }
    fn send(c: [u64; 16]) {
        REQUESTS.with(|q| q.borrow_mut().push(c))
    }
    fn serial(t: HoldToken) -> u64 {
        if PAIR.with(Cell::get) {
            1 + t.property() as u64
        } else {
            1
        }
    }
    impl GestureArena {
        pub(super) fn stage_trace(
            &mut self,
            n: u64,
            s: GestureSpec,
            p: ScrollPolicy,
        ) -> Result<GestureId, GestureError> {
            SPEC.with(|r| r.set(spec_row(&s)));
            self.register(n, s, p)
        }
        pub(super) fn trace_pair(
            &mut self,
            n: u64,
            s: GestureSpec,
            p: ScrollPolicy,
            clip: bool,
        ) -> Result<(GestureId, GestureId, Option<GestureId>), GestureError> {
            SPEC.with(|r| r.set(spec_row(&s)));
            self.register_photo_pair(n, s, p, clip)
        }
        pub(super) fn unregister_trace(&mut self, id: GestureId, t: f64) -> Vec<GestureEvent> {
            send(cmd(16, 0, 0, id.0 as u64, Value::ZERO));
            self.unregister(id, t)
        }
    }
    impl Engine {
        pub(super) fn rt_advance(&mut self, t: f64) -> Result<(), EngineError> {
            send(cmd(1, 0, 0, 0, Value::ZERO));
            self.advance(t)
        }
        pub(super) fn rt_observe(&mut self, c: Change) -> Result<(), EngineError> {
            assert!(c.velocity.is_none());
            send(cmd(2, c.node, c.property as u64, 0, c.value));
            self.observe(c)
        }
        pub(super) fn rt_companion(&mut self, c: Change) -> Result<(), EngineError> {
            send(cmd(10, c.node, c.property as u64, 0, c.value));
            self.observe(c)
        }
        pub(super) fn rt_begin_hold(
            &mut self,
            node: u64,
            p: Property,
            t: f64,
            presented: Option<Value>,
        ) -> Result<Option<HoldStart>, EngineError> {
            send(cmd(
                if PAIR.with(Cell::get) { 5 } else { 3 },
                node,
                p as u64,
                0,
                Value::ZERO,
            ));
            self.begin_hold(node, p, t, presented)
        }
        pub(super) fn rt_begin_transform_hold(
            &mut self,
            node: u64,
            t: f64,
            presented: Option<[Value; 2]>,
        ) -> Result<Option<TransformHold>, EngineError> {
            send(cmd(4, node, 0, 0, Value::ZERO));
            self.begin_transform_hold(node, t, presented)
        }
        pub(super) fn rt_update_hold(
            &mut self,
            h: HoldToken,
            t: f64,
            v: Value,
        ) -> Result<bool, EngineError> {
            send(cmd(6, h.node(), h.property() as u64, serial(h), v));
            self.update_hold(h, t, v)
        }
        pub(super) fn rt_update_transform_hold(
            &mut self,
            h: TransformHold,
            t: f64,
            v: [Value; 2],
        ) -> Result<bool, EngineError> {
            let mut c = cmd(7, h.translate().token.node(), 0, 1, v[0]);
            c[9] = v[1].x.to_bits();
            c[10] = 2;
            send(c);
            self.update_transform_hold(h, t, v)
        }
        pub(super) fn rt_end_hold_with_fallback(
            &mut self,
            h: HoldToken,
            t: f64,
            end: HoldEnd,
            f: Option<SpringConfig>,
        ) -> Result<bool, EngineError> {
            let HoldEnd::Release { velocity } = end else {
                panic!()
            };
            let mut c = cmd(8, h.node(), h.property() as u64, serial(h), velocity);
            if let Some(s) = f {
                c[9..13].copy_from_slice(&[1., s.stiffness, s.damping, s.mass].map(f64::to_bits));
            }
            send(c);
            self.end_hold_with_fallback(h, t, end, f)
        }
        pub(super) fn rt_end_hold(
            &mut self,
            h: HoldToken,
            t: f64,
            end: HoldEnd,
        ) -> Result<bool, EngineError> {
            assert!(matches!(end, HoldEnd::Cancel));
            send(cmd(
                9,
                h.node(),
                h.property() as u64,
                serial(h),
                Value::ZERO,
            ));
            self.end_hold(h, t, end)
        }
    }
    fn emitted(e: &GestureProgramEvent) -> [u64; 16] {
        match e {
            GestureProgramEvent::Present {
                node,
                property,
                value,
                ..
            } => cmd(12, *node, *property as u64, 0, *value),
            GestureProgramEvent::Lifecycle {
                node,
                property,
                kind,
                committed_target,
                committed,
                velocity,
                ..
            } => {
                let mut c = cmd(
                    13,
                    *node,
                    *property as u64,
                    *kind as u64,
                    committed_target.unwrap_or(Value::ZERO),
                );
                c[9..13].copy_from_slice(&[
                    committed_target.is_some() as u64,
                    *committed as u64,
                    velocity[0].to_bits(),
                    velocity[1].to_bits(),
                ]);
                c
            }
            GestureProgramEvent::Haptic(h) => cmd(14, h.node, h.kind as u64, 0, Value::ZERO),
            GestureProgramEvent::Commit(c) => {
                use GestureCommitKind::*;
                match c.kind {
                    SwipeRight => cmd(15, c.node, 0, 0, Value::ZERO),
                    SwipeLeft => cmd(15, c.node, 1, 0, Value::ZERO),
                    DetentRelease { target, velocity } => {
                        cmd(15, c.node, 2, 0, Value::new(target, velocity))
                    }
                    HeightRelease { height, velocity } => {
                        cmd(15, c.node, 3, 0, Value::new(height, velocity))
                    }
                    TransformRelease {
                        x,
                        y,
                        scale,
                        vx,
                        vy,
                        vscale,
                    } => {
                        let mut r = cmd(15, c.node, 4, 0, Value::new(x, y));
                        r[9..13].copy_from_slice(&[scale, vx, vy, vscale].map(f64::to_bits));
                        r
                    }
                    _ => panic!(),
                }
            }
        }
    }
    impl GestureRuntime {
        fn capture(&self, mut row: Vec<u64>) {
            if self.trace.get() == 0 {
                self.trace.set(OWNER.fetch_add(1, Ordering::Relaxed));
            }
            row.extend(
                [
                    self.arena.next_deadline(),
                    self.reorder.next_deadline(),
                    self.next_deadline(),
                ]
                .map(|d| d.map_or(u64::MAX, f64::to_bits)),
            );
            let n = (row.len() * 8) as u32;
            println!(
                "RUNTIME {} {}",
                self.trace.get(),
                n.to_le_bytes()
                    .into_iter()
                    .chain(row.into_iter().flat_map(u64::to_le_bytes))
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>()
            );
        }
        pub(super) fn publish_trace(&mut self, id: ProgramId, reg: RegisteredProgram) {
            let (p, clip, initial, scroll) = STAGED.with(|v| v.take()).unwrap();
            let (node, ids, resolved) = match &reg {
                RegisteredProgram::Single {
                    gesture_id,
                    program,
                    ..
                } => (
                    program.node,
                    [gesture_id.0, 0, 0],
                    Some(GestureProgram::Single(program.clone())),
                ),
                RegisteredProgram::TransformPair {
                    pan_id,
                    pinch_id,
                    rotate_id,
                    program,
                    ..
                } => (
                    program.node,
                    [pan_id.0, pinch_id.0, rotate_id.map_or(0, |g| g.0)],
                    Some(GestureProgram::TransformPair(program.clone())),
                ),
                RegisteredProgram::Recognizer {
                    gesture_id, node, ..
                } => (*node, [gesture_id.0, 0, 0], None),
            };
            self.programs.insert(id, reg);
            let mode = if p.is_some() { clip as u64 } else { 2 };
            let mut row = vec![
                1,
                mode,
                node,
                id.0 as u64,
                ids[0] as u64,
                ids[1] as u64,
                ids[2] as u64,
                self.feel.is_some() as u64,
            ];
            row.extend(
                self.platform_feel()
                    .map(profile)
                    .unwrap_or([0.; 5])
                    .map(f64::to_bits),
            );
            let (mut a, d, h, c) =
                p.as_ref()
                    .map(program_rows)
                    .unwrap_or(([0.; 38], &[], vec![], vec![]));
            if mode == 2 {
                a[4] = scroll as f64;
            }
            row.extend([d.len() as u64, h.len() as u64, c.len() as u64]);
            row.extend(initial.map(f64::to_bits));
            row.extend(SPEC.with(Cell::get).map(f64::to_bits));
            row.extend(a.map(f64::to_bits));
            row.extend(
                resolved
                    .as_ref()
                    .map(|g| program_rows(g).0)
                    .unwrap_or(a)
                    .map(f64::to_bits),
            );
            row.extend(d.iter().chain(&h).chain(&c).map(|v| v.to_bits()));
            let bounds = self.handoff_detent_bounds(node);
            row.extend([
                self.primary_gesture_id(id).unwrap().0 as u64,
                bounds.is_some() as u64,
                bounds.map_or(0, |v| v.0.to_bits()),
                bounds.map_or(0, |v| v.1.to_bits()),
            ]);
            let nodes = self.height_program_nodes();
            row.push(nodes.len() as u64);
            row.extend(nodes);
            self.capture(row);
        }
        fn before(&self, id: ProgramId, e: &Engine, time: f64) -> [u64; 36] {
            let (node, p, tokens) = match &self.programs[&id] {
                RegisteredProgram::Single {
                    program, active, ..
                } => (
                    program.node,
                    program.property,
                    [active.as_ref().map(|a| a.token), None, None],
                ),
                RegisteredProgram::TransformPair {
                    program, active, ..
                } => (
                    program.node,
                    Property::Translate,
                    active
                        .as_ref()
                        .map(|a| {
                            [
                                Some(a.pair.translate().token),
                                Some(a.pair.scale().token),
                                a.rotate_token,
                            ]
                        })
                        .unwrap_or([None; 3]),
                ),
                RegisteredProgram::Recognizer { node, active, .. } => {
                    (*node, Property::Translate, [*active, None, None])
                }
            };
            REQUESTS.with(|v| v.borrow_mut().clear());
            PAIR.with(|v| {
                v.set(matches!(
                    &self.programs[&id],
                    RegisteredProgram::TransformPair { .. }
                ))
            });
            let mut z = feedback(e, node, p, time.max(e.now()), tokens);
            z[17] = time.max(e.now()).to_bits();
            z
        }
        fn finish(
            &self,
            op: u64,
            id: ProgramId,
            ev: [u64; 12],
            env: [u64; 36],
            code: u64,
            events: &[GestureProgramEvent],
        ) {
            let commands = REQUESTS.with(|v| v.take());
            let mut row = vec![
                op,
                id.0 as u64,
                code,
                commands.len() as u64,
                events.len() as u64,
            ];
            row.extend(ev);
            row.extend(env);
            for mut c in commands {
                if c[0] == 9 && op == 2 && !PAIR.with(Cell::get) {
                    c[9] = 1;
                }
                row.extend(c);
            }
            for e in events {
                row.extend(emitted(e));
            }
            self.capture(row);
        }
        pub(super) fn apply_arena_event(
            &mut self,
            ev: GestureEvent,
            e: &mut Engine,
            out: &mut Vec<GestureProgramEvent>,
        ) -> Result<(), GestureError> {
            let Some(&id) = self.by_gesture.get(&ev.gesture_id) else {
                return self.raw_event(ev, e, out);
            };
            let mut env = self.before(id, e, ev.time_s);
            let n = out.len();
            let ans = self.raw_event(ev, e, out);
            let code = match ans {
                Ok(()) => 0,
                Err(GestureError::UnobservedSlot { property, .. }) => 400 + property as u64,
                ref other => panic!("{other:?}"),
            };
            let mut events = &out[n..];
            match &self.programs[&id] {
                RegisteredProgram::Single {
                    active, program, ..
                } => {
                    if let Some(a) = active {
                        env[18] = 1;
                        env[19..24].copy_from_slice(&rt_value(a.caught_value));
                    }
                    for (i, c) in program.companions.iter().enumerate() {
                        env[32 + i] = e.value(c.node, c.property).is_some() as u64;
                    }
                }
                RegisteredProgram::TransformPair { active, .. } => {
                    if let Some(a) = active {
                        env[18] = 1;
                        env[19..24].copy_from_slice(&rt_value(a.pair.translate().value));
                        env[24] = 2;
                        env[25..30].copy_from_slice(&rt_value(a.pair.scale().value));
                        if a.rotate_token.is_some() {
                            env[30] = 3;
                            env[31] = a.cur_rotate_deg.to_bits();
                        }
                    }
                }
                RegisteredProgram::Recognizer { node, active, .. } => {
                    let prior = env[10];
                    send(cmd(11, *node, 0, prior, Value::ZERO));
                    env[18] = active.is_some() as u64;
                    events = &[];
                }
            }
            self.finish(2, id, event(&ev), env, code, events);
            ans
        }
        /// Observe removal of a registered binding.
        pub fn unregister(&mut self, id: ProgramId, e: &mut Engine) -> Vec<GestureProgramEvent> {
            if !self.programs.contains_key(&id) {
                return self.raw_unregister(id, e);
            }
            let mut raw = [0; 12];
            raw[3] = self.arena.now().to_bits();
            let env = self.before(id, e, self.arena.now());
            let events = self.raw_unregister(id, e);
            self.finish(3, id, raw, env, 0, &events);
            events
        }
    }
    #[test]
    fn refusals_directions_and_removal() {
        use GestureEventKind::*;
        let pan = |id, kind, time_s, x, y| GestureEvent {
            gesture_id: id,
            node: 97,
            kind,
            time_s,
            payload: GesturePayload::Pan {
                x,
                y,
                translation: [x, y],
                velocity: [0.; 2],
                pointers: 1,
            },
        };
        for direction in [
            CommitDirection::Negative,
            CommitDirection::Either,
            CommitDirection::Positive,
        ] {
            let mut rt = GestureRuntime::new();
            let mut e = Engine::new();
            let mut events = vec![];
            rt.set_platform_feel(PlatformFeel::android());
            let mut p = GestureProgram::swipe(97, direction, 64., 0.2, Some(240.));
            let GestureProgram::Single(s) = &mut p else {
                panic!()
            };
            s.initial_value = None;
            s.spring = None;
            let pid = rt.register(p).unwrap();
            let id = rt.primary_gesture_id(pid).unwrap();
            assert!(rt
                .apply_arena_event(pan(id, Began, 0., 0., 0.), &mut e, &mut events)
                .is_err());
            e.observe(Change {
                node: 97,
                property: Property::Translate,
                value: Value::new(0., 7.),
                velocity: None,
            })
            .unwrap();
            for (i, (kind, x)) in [
                (Began, 0.),
                (Changed, -130.),
                (Ended, -130.),
                (Began, 0.),
                (Changed, 200.),
                (Cancelled, 200.),
                (Began, 0.),
            ]
            .into_iter()
            .enumerate()
            {
                rt.apply_arena_event(pan(id, kind, i as f64 * 0.02, x, 0.), &mut e, &mut events)
                    .unwrap();
            }
            rt.unregister(pid, &mut e);
        }
        for remove in [false, true] {
            let mut rt = GestureRuntime::new();
            let mut e = Engine::new();
            let mut events = vec![];
            let mut p = GestureProgram::photo_transform(97, [4., 8.], 0.5, 2.);
            let GestureProgram::TransformPair(t) = &mut p else {
                panic!()
            };
            t.pan_bounds = Some([-8., 9., -12., 21.]);
            let pid = rt.register(p).unwrap();
            let id = rt.primary_gesture_id(pid).unwrap();
            for (property, value) in [
                (Property::Translate, Value::ZERO),
                (Property::Scale, Value::scalar(1.)),
                (Property::Rotate, Value::scalar(33.)),
            ] {
                if property != Property::Rotate {
                    assert!(rt
                        .apply_arena_event(pan(id, Began, 0., 0., 0.), &mut e, &mut events)
                        .is_err());
                }
                e.observe(Change {
                    node: 97,
                    property,
                    value,
                    velocity: None,
                })
                .unwrap();
            }
            rt.apply_arena_event(pan(id, Began, 0., 0., 0.), &mut e, &mut events)
                .unwrap();
            rt.apply_arena_event(pan(id, Changed, 0.1, 57., -86.), &mut e, &mut events)
                .unwrap();
            e.begin_hold(97, Property::Scale, 0.15, None).unwrap();
            if remove {
                rt.detach_node(97, &mut e);
            } else {
                rt.apply_arena_event(pan(id, Ended, 0.2, 57., -86.), &mut e, &mut events)
                    .unwrap();
            }
        }
        let mut rt = GestureRuntime::new();
        let mut e = Engine::new();
        let mut events = vec![];
        let mut program = GestureProgram::height_drag(97, 40., 400., vec![40., 100., 200., 400.]);
        let GestureProgram::Single(s) = &mut program else {
            panic!()
        };
        s.initial_value = Some(Value::scalar(120.));
        s.scroll = ScrollPolicy::HandoffScroll;
        let pid = rt.register(program).unwrap();
        let id = rt.primary_gesture_id(pid).unwrap();
        for (i, (kind, y)) in [
            (Began, 0.),
            (Changed, 90.),
            (Changed, -300.),
            (Ended, -300.),
        ]
        .into_iter()
        .enumerate()
        {
            rt.apply_arena_event(pan(id, kind, i as f64 * 0.04, 0., y), &mut e, &mut events)
                .unwrap();
        }
        rt.unregister(pid, &mut e);
    }
    // CASES
}
