//! Gesture runtime storage and request transport.
use super::{
    arena::GestureArena,
    commit::{GestureCommit, GestureCommitKind},
    dsl::{parse_gesture_dsl, relation_error, DslRelation, GestureClause},
    program::{
        program_rows, scroll_from_tag, GestureProgram, GestureProgramEvent, HapticCue, HapticKind,
    },
    reorder::ReorderSession,
    types::{
        GestureError, GestureEvent, GestureEventKind, GestureId, GesturePayload, GestureSpec,
        PlatformFeel, PointerSample, ProgramId, Relation, TouchAction,
    },
};
use crate::{
    Change, Engine, HoldEnd, HoldStart, HoldToken, Property, SpringConfig, TransformHold, Value,
};
use laser_motion as k;
// ROWS
fn spring(f: &[f64]) -> SpringConfig {
    SpringConfig {
        stiffness: f[0],
        damping: f[1],
        mass: f[2],
    }
}
fn value(r: &[u64]) -> Value {
    Value {
        x: f64::from_bits(r[0]),
        y: f64::from_bits(r[1]),
        z: f64::from_bits(r[2]),
        w: f64::from_bits(r[3]),
        oklab: r[4] != 0,
    }
}
fn property(p: u64) -> Property {
    Property::from_slot(p as u32)
}
fn optional_token(node: u64, p: Property, serial: u64) -> Option<HoldToken> {
    (serial != 0).then(|| HoldToken::from_session(node, p, serial))
}
/// Storage for the K runtime, arena and reorder session.
#[derive(Debug, Clone)]
pub struct GestureRuntime {
    arena: GestureArena,
    words: Vec<u64>,
    reorder: ReorderSession,
}
impl Default for GestureRuntime {
    fn default() -> Self {
        Self::new()
    }
}
impl GestureRuntime {
    /// Start a session.
    pub fn new() -> Self {
        let mut words = vec![0; k::motion_gesture_runtime_new(&mut []).unwrap() as usize];
        assert_eq!(k::motion_gesture_runtime_new(&mut words).unwrap(), 0);
        Self {
            words,
            arena: GestureArena::new(),
            reorder: ReorderSession::new(),
        }
    }
    /// Install the platform gesture defaults.
    pub fn set_platform_feel(&mut self, feel: PlatformFeel) {
        k::motion_gesture_runtime_set_platform_feel(&mut self.words, &profile(feel)).unwrap();
    }
    /// Current platform defaults.
    pub fn platform_feel(&self) -> Option<PlatformFeel> {
        let mut f = [0.; 5];
        k::motion_gesture_runtime_platform_feel(&self.words, &mut f)
            .unwrap()
            .then(|| PlatformFeel {
                slop: f[0],
                deceleration_tau_s: f[1],
                spring: spring(&f[2..]),
            })
    }
    /// Primary arena binding.
    pub fn primary_gesture_id(&self, pid: ProgramId) -> Option<GestureId> {
        let id = k::motion_gesture_runtime_primary_gesture_id(&self.words, pid.0).unwrap();
        (id != 0).then_some(GestureId(id))
    }
    /// Endpoints for handoff scrolling.
    pub fn handoff_detent_bounds(&self, node: u64) -> Option<(f64, f64)> {
        let mut z = [0.; 2];
        k::motion_gesture_runtime_handoff_detent_bounds(&self.words, node, &mut z)
            .unwrap()
            .then_some((z[0], z[1]))
    }
    /// Recognizer arena.
    pub fn arena(&self) -> &GestureArena {
        &self.arena
    }
    /// Mutable recognizer arena.
    pub fn arena_mut(&mut self) -> &mut GestureArena {
        &mut self.arena
    }
    /// Reorder owner.
    pub fn reorder(&self) -> &ReorderSession {
        &self.reorder
    }
    /// Mutable reorder owner.
    pub fn reorder_mut(&mut self) -> &mut ReorderSession {
        &mut self.reorder
    }
    /// Browser touch mask.
    pub fn touch_action_for_node(&self, node: u64) -> TouchAction {
        self.arena.touch_action_for_node(node)
    }
    /// Earliest pending deadline.
    pub fn next_deadline(&self) -> Option<f64> {
        let a = self.arena.next_deadline().map_or(u64::MAX, f64::to_bits);
        let b = self.reorder.next_deadline().map_or(u64::MAX, f64::to_bits);
        let n = k::motion_gesture_runtime_next_deadline(a, b).unwrap();
        (n != u64::MAX).then(|| f64::from_bits(n))
    }
    /// Nodes with a height binding in registration order.
    pub fn height_program_nodes(&self) -> Vec<u64> {
        let mut dst = vec![0; self.words[1] as usize];
        let n = k::motion_gesture_runtime_height_program_nodes(&self.words, &mut dst).unwrap();
        dst.truncate(n as usize);
        dst
    }
    fn stage(
        &mut self,
        mode: u32,
        node: u64,
        input: &[f64],
        d: &[f64],
        h: &[f64],
        c: &[f64],
        mut spec: [f64; 9],
    ) -> Result<ProgramId, GestureError> {
        let at = self.words.len();
        let n = k::motion_runtime_reserve(&self.words).unwrap();
        assert_ne!(n, 0);
        self.words.resize(n as usize, 0);
        let code = k::motion_gesture_runtime_register(
            &mut self.words,
            mode,
            node,
            input,
            d,
            h,
            c,
            &mut spec,
        )
        .unwrap();
        if code != 0 {
            self.words.truncate(at);
            return Err(relation_error(code));
        }
        let row = &self.words[at..];
        let node = row[5];
        let spec = GestureSpec::unpack(&spec);
        let scroll = scroll_from_tag(f64::from_bits(row[20]) as usize);
        let ans = match row[1] {
            1 => self
                .arena
                .register_photo_pair(node, spec, scroll, mode == 1)
                .map(|(a, b, c)| [a.0 as u64, b.0 as u64, c.map_or(0, |v| v.0 as u64)]),
            _ => self
                .arena
                .register(node, spec, scroll)
                .map(|id| [id.0 as u64, 0, 0]),
        };
        match ans {
            Ok(ids) => Ok(ProgramId(
                k::motion_runtime_publish(&mut self.words, &ids).unwrap(),
            )),
            Err(e) => {
                self.words.truncate(at);
                Err(e)
            }
        }
    }
    /// Bind a validated program.
    pub fn register(&mut self, program: GestureProgram) -> Result<ProgramId, GestureError> {
        let (p, d, h, c) = program_rows(&program);
        self.stage(0, 0, &p, d, &h, &c, [0.; 9])
    }
    /// Register the clipped photo pair.
    pub fn register_photo_drag(&mut self, node: u64) -> Result<ProgramId, GestureError> {
        let mut p = [0.; 38];
        k::motion_gesture_runtime_register_photo_drag(node, &mut p).unwrap();
        self.stage(1, node, &p, &[], &[], &[], [0.; 9])
    }
    /// Bind a parsed list of recognizers and relations.
    pub fn register_dsl(&mut self, node: u64, dsl: &str) -> Result<Vec<ProgramId>, GestureError> {
        let parsed = parse_gesture_dsl(dsl)?;
        let start = self.words[1] as u32;
        let mut ids = Vec::new();
        for clause in parsed.clauses {
            let result = match clause {
                GestureClause::Program(p) => self.register(p.with_node(node)),
                GestureClause::Recognizer { spec, scroll } => {
                    let mut p = [0.; 38];
                    p[4] = scroll as u32 as f64;
                    self.stage(2, node, &p, &[], &[], &[], spec.row())
                }
            };
            match result {
                Ok(id) => ids.push(id),
                Err(e) => {
                    let mut undo = vec![0; ids.len()];
                    let n = k::motion_runtime_rollback(&mut self.words, start, &mut undo).unwrap();
                    self.words.truncate(self.words[0] as usize);
                    for &gid in &undo[..n as usize] {
                        let _ = self
                            .arena
                            .unregister(GestureId(gid as u32), self.arena.now());
                    }
                    return Err(e);
                }
            }
        }
        for rel in parsed.relations {
            let pair = |i: usize, j: usize| {
                let b =
                    k::motion_gesture_runtime_register_dsl(&self.words, start, i as u32, j as u32)
                        .unwrap();
                (GestureId(b as u32), GestureId((b >> 32) as u32))
            };
            let relation = match rel {
                DslRelation::Simultaneous(i, j) => {
                    let (a, b) = pair(i, j);
                    Relation::Simultaneous(a, b)
                }
                DslRelation::Exclusive { winner, loser } => {
                    let (winner, loser) = pair(winner, loser);
                    Relation::Exclusive { winner, loser }
                }
                DslRelation::Sequence {
                    first,
                    second,
                    mode,
                } => {
                    let (first, second) = pair(first, second);
                    Relation::Sequence {
                        first,
                        second,
                        mode,
                    }
                }
                DslRelation::RequireFailure { waiter, dependency } => {
                    let (waiter, dependency) = pair(waiter, dependency);
                    Relation::RequireFailure { waiter, dependency }
                }
            };
            self.arena.add_relation(relation)?;
        }
        Ok(ids)
    }
    fn companions(&self, r: usize, e: &Engine, env: &mut [u64; 36]) {
        for i in 0..self.words[r + 10] as usize {
            let node = k::motion_runtime_companion(&self.words, r as u32, i as u32).unwrap();
            let p = f64::from_bits(self.words[r + 134 + 8 * i]) as u64;
            env[32 + i] = e.value(node, property(p)).is_some() as u64;
        }
    }
    fn env(&self, r: usize, e: &Engine, when: f64) -> [u64; 36] {
        let a = &self.words[r..];
        let node = a[5];
        let p = property(a[6]);
        let tokens = [
            optional_token(node, p, a[12]),
            optional_token(node, Property::Scale, a[13]),
            optional_token(node, Property::Rotate, a[14]),
        ];
        let mut z = feedback(
            e,
            node,
            p,
            k::motion_runtime_event_time(when, e.now()).unwrap(),
            tokens,
        );
        self.companions(r, e, &mut z);
        z
    }
    fn commands(
        &mut self,
        r: usize,
        ev: Option<GestureEvent>,
        q: &[u64],
        start: usize,
        env: &mut [u64; 36],
        e: &mut Engine,
        out: &mut Vec<GestureProgramEvent>,
    ) -> Result<(), GestureError> {
        use GestureProgramEvent as E;
        let now = f64::from_bits(q[1]);
        let pid = ProgramId(q[2] as u32);
        for c in q[start..q[0] as usize].chunks_exact(16) {
            let node = c[1];
            let p = || property(c[2]);
            let token = || HoldToken::from_session(node, p(), c[3]);
            let v = || value(&c[4..]);
            let f = |i: usize| f64::from_bits(c[i]);
            let change = || Change {
                node,
                property: p(),
                value: v(),
                velocity: None,
            };
            match c[0] {
                1 => {
                    e.advance(now)?;
                }
                2 => {
                    e.observe(change())?;
                }
                3 => {
                    if let Some(h) = e.begin_hold(node, p(), now, None)? {
                        env[18] = h.token.serial();
                        env[19..24].copy_from_slice(&rt_value(h.value));
                    }
                }
                4 => {
                    if let Some(pair) = e.begin_transform_hold(node, now, None)? {
                        for (h, j) in [(pair.translate(), 18), (pair.scale(), 24)] {
                            env[j] = h.token.serial();
                            env[j + 1..j + 6].copy_from_slice(&rt_value(h.value));
                        }
                    } else {
                        break;
                    }
                }
                5 => {
                    if let Some(h) = e.begin_hold(node, p(), now, None)? {
                        env[30] = h.token.serial();
                        env[31] = h.value.x.to_bits();
                    }
                }
                6 => {
                    let _ = e.update_hold(token(), now, v())?;
                }
                7 => {
                    let pair = TransformHold::from_session(
                        HoldStart {
                            token: token(),
                            value: value(&self.words[r + 182..]),
                        },
                        HoldStart {
                            token: HoldToken::from_session(node, Property::Scale, c[10]),
                            value: value(&self.words[r + 187..]),
                        },
                    );
                    let _ = e.update_transform_hold(pair, now, [v(), Value::scalar(f(9))])?;
                }
                8 => {
                    let fallback = (c[9] != 0).then(|| spring(&[f(10), f(11), f(12)]));
                    let _ = e.end_hold_with_fallback(
                        token(),
                        now,
                        HoldEnd::Release { velocity: v() },
                        fallback,
                    )?;
                }
                9 => {
                    let result = e.end_hold(token(), now, HoldEnd::Cancel);
                    if c[9] != 0 {
                        let _ = result?;
                    }
                }
                10 => {
                    let _ = e.advance(now);
                    let _ = e.observe(change());
                }
                11 => {
                    let mut active = optional_token(node, p(), c[3]);
                    let answer = super::commit::apply_recognizer_event(
                        pid,
                        node,
                        &mut active,
                        ev.unwrap(),
                        now,
                        e,
                        out,
                    );
                    k::motion_runtime_recognizer(
                        &mut self.words,
                        r as u32,
                        active.map_or(0, HoldToken::serial),
                    )
                    .unwrap();
                    answer?;
                }
                12 => out.push(E::Present {
                    program_id: pid,
                    node,
                    property: p(),
                    value: v(),
                }),
                13 => out.push(E::Lifecycle {
                    program_id: pid,
                    node,
                    property: p(),
                    kind: [
                        GestureEventKind::Began,
                        GestureEventKind::Changed,
                        GestureEventKind::Ended,
                        GestureEventKind::Cancelled,
                    ][c[3] as usize],
                    committed_target: (c[9] != 0).then(v),
                    committed: c[10] != 0,
                    velocity: [f(11), f(12)],
                }),
                14 => out.push(E::Haptic(HapticCue {
                    node,
                    kind: [
                        HapticKind::Selection,
                        HapticKind::ImpactLight,
                        HapticKind::ImpactMedium,
                        HapticKind::Commit,
                    ][c[2] as usize],
                })),
                15 => {
                    use GestureCommitKind::*;
                    let kind = match c[2] {
                        0 => SwipeRight,
                        1 => SwipeLeft,
                        2 => DetentRelease {
                            target: f(4),
                            velocity: f(5),
                        },
                        3 => HeightRelease {
                            height: f(4),
                            velocity: f(5),
                        },
                        4 => TransformRelease {
                            x: f(4),
                            y: f(5),
                            scale: f(9),
                            vx: f(10),
                            vy: f(11),
                            vscale: f(12),
                        },
                        _ => unreachable!(),
                    };
                    out.push(E::Commit(GestureCommit { node, kind }));
                }
                16 => {
                    let _ = self.arena.unregister(GestureId(c[3] as u32), now);
                }
                _ => unreachable!(),
            }
        }
        Ok(())
    }
    fn dispatch(
        &mut self,
        ev: GestureEvent,
        e: &mut Engine,
        out: &mut Vec<GestureProgramEvent>,
    ) -> Result<(), GestureError> {
        let r = k::motion_runtime_gesture(&self.words, ev.gesture_id.0 as u64).unwrap();
        assert_ne!(r, u32::MAX, "indexed program");
        if r == 0 {
            return Ok(());
        }
        let raw = event(&ev);
        let mut env = self.env(r as usize, e, ev.time_s);
        let mut q = vec![0; k::motion_runtime_capacity().unwrap() as usize];
        let node = self.words[r as usize + 5];
        let status = |s: u32| {
            if s == 0 {
                Ok(())
            } else {
                Err(GestureError::UnobservedSlot {
                    node,
                    property: property((s - 400) as u64),
                })
            }
        };
        status(k::motion_runtime_event(&mut self.words, r, &raw, &env, &mut q).unwrap())?;
        self.commands(r as usize, Some(ev), &q, 4, &mut env, e, out)?;
        if q[3] != 0 {
            let at = q[0] as usize;
            self.companions(r as usize, e, &mut env);
            status(k::motion_runtime_acquire(&mut self.words, r, &raw, &env, &mut q).unwrap())?;
            self.commands(r as usize, Some(ev), &q, at, &mut env, e, out)?;
        }
        Ok(())
    }
    /// Unregister a program and release its holds.
    pub fn unregister(&mut self, id: ProgramId, engine: &mut Engine) -> Vec<GestureProgramEvent> {
        let mut out = vec![];
        let r = k::motion_runtime_find(&self.words, id.0).unwrap();
        if r != 0 {
            let mut q = vec![0; k::motion_runtime_capacity().unwrap() as usize];
            let mut env = self.env(r as usize, engine, self.arena.now());
            k::motion_gesture_runtime_unregister(
                &mut self.words,
                r,
                self.arena.now(),
                &env,
                &mut q,
            )
            .unwrap();
            self.words.truncate(self.words[0] as usize);
            self.commands(r as usize, None, &q, 4, &mut env, engine, &mut out)
                .unwrap();
        }
        out
    }
    /// Remove bindings on a detached node.
    pub fn detach_node(&mut self, node: u64, engine: &mut Engine) -> Vec<GestureProgramEvent> {
        let mut ids = vec![0; self.words[1] as usize];
        let n = k::motion_gesture_runtime_detach_node(&self.words, node, &mut ids).unwrap();
        let mut out = vec![];
        for &id in &ids[..n as usize] {
            out.extend(self.unregister(ProgramId(id as u32), engine));
        }
        let _ = self.arena.detach_node(node);
        out
    }
    fn route(
        &mut self,
        mut sequence: u32,
        s: Option<PointerSample>,
        chain: &[u64],
        node: u64,
        now: f64,
        e: &mut Engine,
    ) -> Result<Vec<GestureProgramEvent>, GestureError> {
        let mut out = vec![];
        let mut events = vec![];
        while sequence != 0 {
            match sequence & 255 {
                1 => events = self.arena.step_down(s.unwrap(), chain)?,
                2 => events = self.arena.step(s.unwrap())?,
                3 => events = self.arena.advance(now)?,
                4 => events = self.arena.set_node_enabled(node, false),
                5 => {
                    let _ = self.arena.set_node_enabled(node, true);
                }
                6 => {
                    for ev in events.drain(..) {
                        self.dispatch(ev, e, &mut out)?;
                    }
                }
                7 => {
                    for ev in events.drain(..) {
                        let _ = self.dispatch(ev, e, &mut out);
                    }
                }
                8 => out.extend(self.reorder.advance(now, e)),
                _ => unreachable!(),
            }
            sequence >>= 8;
        }
        Ok(out)
    }
    /// Interrupt recognizers for a node.
    pub fn cancel_node(&mut self, node: u64, engine: &mut Engine) -> Vec<GestureProgramEvent> {
        self.route(
            k::motion_gesture_runtime_cancel_node().unwrap(),
            None,
            &[],
            node,
            0.,
            engine,
        )
        .unwrap()
    }
    /// Send the initial contact and hit chain.
    pub fn step_down(
        &mut self,
        sample: PointerSample,
        hit_chain: &[u64],
        engine: &mut Engine,
    ) -> Result<Vec<GestureProgramEvent>, GestureError> {
        self.route(
            k::motion_gesture_runtime_step_down().unwrap(),
            Some(sample),
            hit_chain,
            0,
            0.,
            engine,
        )
    }
    /// Send a contact change.
    pub fn step(
        &mut self,
        sample: PointerSample,
        engine: &mut Engine,
    ) -> Result<Vec<GestureProgramEvent>, GestureError> {
        self.route(
            k::motion_gesture_runtime_step().unwrap(),
            Some(sample),
            &[],
            0,
            0.,
            engine,
        )
    }
    /// Advance the arena and reorder clocks.
    pub fn advance(
        &mut self,
        now_s: f64,
        engine: &mut Engine,
    ) -> Result<Vec<GestureProgramEvent>, GestureError> {
        self.route(
            k::motion_gesture_runtime_advance().unwrap(),
            None,
            &[],
            0,
            now_s,
            engine,
        )
    }
}
