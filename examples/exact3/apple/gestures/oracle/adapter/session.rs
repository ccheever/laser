// Rust owns only the type projection and backing allocations. Index
// plans returned by K select payload transfers, including for detach.
mod k {
    include!(env!("GESTURE_BINDINGS"));
}
use core::ptr;
use k::*;
const PROPS: [Property; 5] = [
    Property::Translate,
    Property::Scale,
    Property::Rotate,
    Property::Opacity,
    Property::Height,
];
const PHASES: [PointerPhase; 5] = [
    PointerPhase::Down,
    PointerPhase::Move,
    PointerPhase::Up,
    PointerPhase::Cancel,
    PointerPhase::LostCapture,
];

pub struct AppleGestureSession {
    engine: Engine,
    runtime: GestureRuntime,
    header: [u64; 5],
    request: [u64; 6],
    pending_commits: MotionStore,
    last_events: Vec<GestureProgramEvent>,
}
impl Drop for AppleGestureSession {
    fn drop(&mut self) {
        self.pending_commits.0.get_mut().destroy(0).unwrap();
        assert!(apple_gesture_session_free(&mut self.header).unwrap());
    }
}
impl Default for AppleGestureSession {
    fn default() -> Self {
        Self::new()
    }
}

impl AppleGestureSession {
    pub fn new() -> Self {
        let mut header = [0; 5];
        assert!(apple_gesture_session_create(&mut header, 1, 2).unwrap());
        let mut store = host::Session::new(1).unwrap();
        store.create(0).unwrap();
        let mut runtime = GestureRuntime::new();
        runtime.set_platform_feel(PlatformFeel::ios());
        Self {
            engine: Engine::new(),
            runtime,
            header,
            request: [1, 1, 0, 0, 0, 0],
            pending_commits: MotionStore(std::cell::RefCell::new(store)),
            last_events: vec![],
        }
    }
    fn publish(&mut self, events: Vec<GestureProgramEvent>, detach: Option<u64>) -> u32 {
        use GestureProgramEvent::*;
        let (tags, nodes): (Vec<u32>, Vec<u64>) = events
            .iter()
            .map(|e| match e {
                Lifecycle { kind, node, .. } => (*kind as u32, *node),
                Present { node, .. } => (4, *node),
                Haptic(c) => (5, c.node),
                Commit(c) => (6, c.node),
            })
            .unzip();
        let (purge, node) = (detach.is_some(), detach.unwrap_or_default());
        let (mut cue_rows, old, mut commit_rows) = self.project_rows();
        let space = |rows: &[u64], kind| {
            usize::try_from(apple_gesture_space(&tags, rows, kind, purge, node).unwrap()).unwrap()
        };
        let mut a = vec![0; space(&cue_rows, 5)];
        let mut b = vec![0; space(&commit_rows, 6)];
        cue_rows.resize(a.len().max(cue_rows.len()), 0);
        commit_rows.resize(b.len().max(commit_rows.len()), 0);
        let mut grant = self.header;
        let state = apple_gesture_record(
            &mut grant,
            &mut cue_rows,
            &mut commit_rows,
            &mut a,
            &mut b,
            &tags,
            &nodes,
            purge,
            node,
        )
        .unwrap();
        assert!(state >= 0);
        let incoming: Vec<_> = events
            .iter()
            .map(|e| match e {
                Haptic(c) => c.kind as u64,
                _ => u64::MAX,
            })
            .collect();
        let mut kinds = vec![0; a.len()];
        assert!(apple_gesture_cues(&a, &old, &incoming, &mut kinds).unwrap());
        let keep = self
            .pending_commits
            .0
            .get_mut()
            .transfer(0, &commit_rows, &b)
            .unwrap();
        assert!(keep >= 0);
        for &op in &b[keep as usize..] {
            let Commit(c) = &events[op as u32 as usize] else {
                unreachable!()
            };
            let row = CommitStorage::from_motion(c, c.node);
            assert!(self
                .pending_commits
                .0
                .get_mut()
                .append_commit(0, c.node, u32::MAX, &row.words, &row.pool)
                .unwrap());
        }
        assert!(self
            .pending_commits
            .0
            .get_mut()
            .save_cues(0, &cue_rows, &kinds, grant[3] as u32)
            .unwrap());
        assert!(self
            .pending_commits
            .0
            .get_mut()
            .publish_loans(0, &tags, &nodes, purge, node)
            .unwrap());
        self.header = grant;
        self.last_events = events;
        state as u32
    }
    fn record_events(&mut self, e: Vec<GestureProgramEvent>) -> u32 {
        self.publish(e, None)
    }
    pub fn last_events(&self) -> &[GestureProgramEvent] {
        let count = apple_gesture_last_events(&self.header).unwrap();
        let end = self.pending_commits.end(count);
        &self.last_events[..end]
    }
    fn cues(&mut self, cap: u32) -> Vec<HapticCue> {
        let (mut cue_rows, mut retained, _) = self.project_rows();
        let mut ids = vec![0; cue_rows.len()];
        let mut codes = vec![0; ids.len()];
        let n = apple_gesture_drain_cues(
            &mut self.header,
            &mut cue_rows,
            &mut retained,
            cap,
            &mut ids,
            &mut codes,
        )
        .unwrap();
        assert!(self
            .pending_commits
            .0
            .get_mut()
            .save_cues(0, &cue_rows, &retained, self.header[3] as u32)
            .unwrap());
        let kinds = [
            HapticKind::Selection,
            HapticKind::ImpactLight,
            HapticKind::ImpactMedium,
            HapticKind::Commit,
        ];
        ids.into_iter()
            .zip(codes)
            .take(usize::try_from(n).unwrap())
            .map(|(node, kind)| HapticCue {
                node,
                kind: kinds[kind as usize],
            })
            .collect()
    }
    pub fn take_haptics(&mut self) -> Vec<HapticCue> {
        self.cues(u32::MAX)
    }
    pub fn take_commits(&mut self) -> Vec<GestureCommit> {
        let n = self.header[4] as u32;
        let mut result = Vec::with_capacity(n as usize);
        for i in 0..n {
            let mut words = [0; 8];
            let bytes = self
                .pending_commits
                .0
                .get_mut()
                .read_commit(0, i, &mut words, &mut [])
                .unwrap();
            let mut pool = vec![0; usize::try_from(bytes).unwrap()];
            if bytes != 0 {
                assert_eq!(
                    self.pending_commits
                        .0
                        .get_mut()
                        .read_commit(0, i, &mut words, &mut pool)
                        .unwrap(),
                    bytes
                );
            }
            result.push(
                CommitStorage {
                    node: words[0],
                    words: words[1..].try_into().unwrap(),
                    pool,
                }
                .project(),
            );
        }
        assert_eq!(
            self.pending_commits
                .0
                .get_mut()
                .clear_commits(0, &mut self.header)
                .unwrap(),
            n
        );
        result
    }
    pub fn observe(&mut self, node: u64, property: Property, value: Value, time_s: f64) -> bool {
        let mut step = 0;
        let mut ok = true;
        loop {
            step = apple_gesture_observe_next(step, ok).unwrap();
            match step {
                1 => {
                    ok = self
                        .engine
                        .advance(apple_gesture_observe(time_s, self.engine.now()).unwrap())
                        .is_ok()
                }
                2 => {
                    ok = self
                        .engine
                        .observe(Change {
                            node,
                            property,
                            value,
                            velocity: None,
                        })
                        .is_ok()
                }
                3 => {
                    let _ = self.engine.frame();
                }
                _ => return ok,
            }
        }
    }
    fn height(&self, node: u64) -> bool {
        apple_gesture_height(&self.runtime.height_program_nodes(), node).unwrap()
    }
    pub fn observe_when_idle(&mut self, node: u64, p: Property, v: Value, t: f64) -> bool {
        let target = self.engine.target(node, p);
        let old = target.unwrap_or(Value::new(0., 0.));
        apple_gesture_observe_when_idle(
            p == Property::Height,
            self.height(node),
            self.engine.is_held(node, p),
            apple_gesture_target_equal(
                target.is_some(),
                v.x,
                v.y,
                v.z,
                v.w,
                v.oklab,
                old.x,
                old.y,
                old.z,
                old.w,
                old.oklab,
            )
            .unwrap(),
        )
        .unwrap()
            && self.observe(node, p, v, t)
    }
    pub fn register_dsl(&mut self, node: u64, dsl: &str) -> Result<Vec<ProgramId>, String> {
        let now = self.engine.now();
        let mut step = 0;
        loop {
            let mut mask = 0;
            for (i, &p) in PROPS.iter().enumerate() {
                mask |= (self.engine.value(node, p).is_some() as u32) << i;
            }
            step = apple_gesture_register_next(mask, step).unwrap();
            match step {
                1..=4 => {
                    let i = step - 1;
                    self.observe(
                        node,
                        PROPS[i as usize],
                        Value::new(apple_gesture_seed(i).unwrap(), 0.),
                        now,
                    );
                }
                5 => {
                    let _ = self.engine.set_transitions(
                        node,
                        Transitions(vec![Transition::new(
                            TransitionProperty::All,
                            0.,
                            TimingFunction::Spring(PlatformFeel::ios().spring),
                        )]),
                    );
                }
                6 => {
                    return self
                        .runtime
                        .register_dsl(node, dsl)
                        .map_err(|e| e.to_string())
                }
                _ => unreachable!(),
            }
        }
    }
    fn frame(&mut self, t: f64) {
        let mut op = 0;
        loop {
            op = apple_gesture_frame_next(op).unwrap();
            match op {
                306 => {
                    let _ = self
                        .engine
                        .advance(apple_gesture_observe(t, self.engine.now()).unwrap());
                }
                307 => {
                    let _ = self.engine.frame();
                }
                _ => break,
            }
        }
    }
    pub fn sample_transform(&mut self, node: u64, t: f64) -> ([f64; 6], bool) {
        self.frame(t);
        let mut v = [0.; 6];
        let mut mask = 0;
        for (i, &p) in PROPS.iter().enumerate() {
            if let Some(a) = self.engine.value(node, p) {
                mask |= 1 << i;
                if i == 0 {
                    v[0] = a.x;
                    v[1] = a.y;
                } else {
                    v[i + 1] = a.x;
                }
            }
        }
        let active = apple_gesture_sample_transform(
            mask,
            self.height(node),
            self.engine.settle_time().is_some(),
            apple_gesture_held(
                &Property::ALL
                    .iter()
                    .map(|p| self.engine.is_held(node, *p) as u8)
                    .collect::<Vec<_>>(),
            )
            .unwrap(),
            &mut v,
        )
        .unwrap();
        (v, active)
    }
    pub fn primary_gesture_id(&self, pid: ProgramId) -> Option<GestureId> {
        self.runtime.primary_gesture_id(pid)
    }
    pub fn handoff_bounds(&self, node: u64) -> Option<(f64, f64)> {
        let answer = self.runtime.handoff_detent_bounds(node);
        let (lo, hi) = answer.unwrap_or_default();
        let mut v = [0.; 2];
        apple_gesture_handoff_bounds(answer.is_some(), lo, hi, &mut v)
            .unwrap()
            .then_some((v[0], v[1]))
    }
    pub fn scroll_arbitration(&self, id: GestureId, axes: ScrollAxes) -> u32 {
        let d = self.runtime.arena().scroll_arbitration(id, axes);
        apple_gesture_scroll_arbitration(
            d.is_some_and(|v| v.allow_simultaneous),
            d.is_some_and(|v| v.require_scroll_failure),
            d.is_some_and(|v| v.block_scroll_intercept),
        )
        .unwrap()
    }
    fn execute(
        &mut self,
        op: u32,
        sample: Option<PointerSample>,
        hits: &[u64],
        t: f64,
        node: u64,
    ) -> Result<u32, String> {
        let ticket = apple_gesture_request(&mut self.request, op, node, 1).unwrap();
        assert_ne!(ticket, 0);
        let r = &mut self.runtime;
        let e = &mut self.engine;
        let res = match op {
            301 => r.step_down(sample.unwrap(), hits, e),
            302 => r.step(sample.unwrap(), e),
            303 => r.advance(t, e),
            304 => Ok(r.unregister(ProgramId(node as u32), e)),
            305 => Ok(r.detach_node(node, e)),
            321 => Ok(r.reorder_mut().reject_hold(t, e)),
            322 => Ok(r.reorder_mut().cancel(t, e)),
            _ => unreachable!(),
        };
        let [session, generation, ..] = self.request;
        let flags = apple_gesture_motion_reply(
            &mut self.request,
            op,
            session,
            generation,
            ticket,
            res.is_ok(),
        )
        .unwrap();
        if flags < 0 {
            return Err(res.unwrap_err().to_string());
        }
        if flags & 2 != 0 {
            e.remove(node);
        }
        assert_ne!(flags & 1, 0);
        Ok(self.publish(res.unwrap(), (flags & 4 != 0).then_some(node)))
    }
    pub fn step_pointer(&mut self, s: PointerSample, h: &[u64]) -> Result<u32, String> {
        self.execute(
            apple_gesture_step_pointer(s.phase as u32).unwrap(),
            Some(s),
            h,
            0.,
            0,
        )
    }
    pub fn advance(&mut self, t: f64) -> Result<u32, String> {
        self.execute(apple_gesture_advance().unwrap(), None, &[], t, 0)
    }
    pub fn next_deadline(&self) -> Option<f64> {
        self.runtime.next_deadline()
    }
    pub fn remove(&mut self, p: ProgramId) {
        self.execute(apple_gesture_remove().unwrap(), None, &[], 0., p.0.into())
            .unwrap();
    }
    pub fn detach_node(&mut self, node: u64) {
        self.execute(apple_gesture_detach_node().unwrap(), None, &[], 0., node)
            .unwrap();
    }
}
