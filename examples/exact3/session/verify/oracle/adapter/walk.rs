use crate::canonical::{CanonicalState, ExactStateIndex};
use crate::child::Journal;
use crate::key::{self, Observed};
use crate::scene_checks::{check_pointer_reachability, OccludedControl};
use crate::symmetry::{canonicalize_orbit, OrbitState, OrbitValue, SymmetryReport};
use crate::world::{CallReleases, Released, World};
use crate::{requests, results, urls, Options};
use exact_core_engine::{CanonicalCore, CanonicalCoreOptions, CoreEngine};
use exact_engine_api::{Deadline, Deadlines, Engine, Event, ScrollMotion, Verdict};
use exact_session::{Carries, Provenance, Resolved};
use exact_session_verify_api::{Merge, Walked};
use std::collections::BTreeMap;
#[cfg(test)]
use std::collections::BTreeSet;
use std::fmt::{self, Display, Formatter};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::time::Instant;
type Job = [u64; 12];
fn decide(op: u32, a: bool, b: bool, c: bool, n: u64, m: u64) -> u64 {
    vfy::vfy_walk(&mut [0; 12], op, a, b, c, n, m, &[], &[]).unwrap()
}
fn flag(op: u32, a: bool, b: bool, c: bool) -> u64 {
    decide(op, a, b, c, 0, 0)
}
fn count(op: u32, n: u64, m: u64) -> u64 {
    decide(op, false, false, false, n, m)
}
fn yes(b: bool) -> bool {
    flag(19, b, false, false) == 1
}
fn render(op: u32, x: &str, y: &str, z: &str, n: u64, m: u64) -> String {
    let mut dst = vec![0; 512 + x.len() + y.len() + z.len()];
    let size = vfy::vfy_walk_text(
        op,
        &[],
        x.as_bytes(),
        y.as_bytes(),
        z.as_bytes(),
        &[],
        n,
        m,
        &mut dst,
    )
    .unwrap();
    assert!(size > 0 && size <= dst.len() as u64);
    dst.truncate(size as usize);
    String::from_utf8(dst).unwrap()
}
fn line(op: u32, x: &str, y: &str) -> String {
    render(op, x, y, "", 0, 0)
}
fn msg(op: u32) -> String {
    line(op, "", "")
}
fn input_tag(input: &Input) -> (u32, &str, u64) {
    let (tag, s, n) = match input {
        Input::Open(s) => (1, s.as_str(), 0),
        Input::Press(n) => (2, "", u64::from(*n)),
        Input::Scroll(n) => (3, "", u64::from(*n)),
        Input::Back => (4, "", 0),
        Input::Timer(t) => (5, "", t.to_bits()),
    };
    (count(0, tag, 0) as u32, s, n)
}
pub(super) fn label(input: &Input) -> String {
    let (tag, s, n) = input_tag(input);
    render(tag, s, "", "", n, 0)
}
fn event(input: &Input) -> Option<Event> {
    let (tag, _, n) = input_tag(input);
    Some(match tag {
        1 => return None,
        2 => Event::Press { node: n as u32 },
        3 => Event::Scroll {
            node: n as u32,
            motion: ScrollMotion::End,
            position: None,
        },
        4 => Event::Back,
        5 => Event::Clock {
            by_ms: Some(f64::from_bits(n)),
        },
        _ => unreachable!(),
    })
}
fn timer(d: Deadline) -> Input {
    Input::Timer(f64::from_bits(count(
        3,
        d.at_ms.to_bits(),
        d.now_ms.to_bits(),
    )))
}
fn add(values: &mut Vec<String>, s: String) {
    for i in 0..values.len() {
        match vfy::vfy_reason_order(s.as_bytes(), values[i].as_bytes()).unwrap() {
            0 => {
                values.insert(i, s);
                return;
            }
            1 => return,
            2 => (),
            _ => unreachable!(),
        }
    }
    values.push(s);
}
// Public loans
/// Facts this verifier reads from the engine, including inputs that a scene cannot offer.
pub trait Inspect {
    fn pending_more(&self, name: &str) -> bool;
    fn scrollable(&self) -> Vec<u32>;
    fn deadline(&self) -> Option<Deadline>;
    fn scene(&mut self, schema: key::Schema) -> Result<key::Snapshot, String>;
    fn failure_read(
        &mut self,
        target: requests::Target,
        schema: key::Schema,
    ) -> Result<bool, String>;
    fn canonical(&self, options: CanonicalCoreOptions) -> CanonicalCore;
}

impl Inspect for CoreEngine {
    fn pending_more(&self, name: &str) -> bool {
        CoreEngine::pending_more(self, name)
    }
    fn scrollable(&self) -> Vec<u32> {
        CoreEngine::scrollable(self)
    }
    fn deadline(&self) -> Option<Deadline> {
        Deadlines::deadline(self)
    }
    fn scene(&mut self, schema: key::Schema) -> Result<key::Snapshot, String> {
        schema.read(self)
    }
    fn failure_read(
        &mut self,
        target: requests::Target,
        schema: key::Schema,
    ) -> Result<bool, String> {
        requests::failure_read(self, target, schema)
    }
    fn canonical(&self, options: CanonicalCoreOptions) -> CanonicalCore {
        CoreEngine::canonical(self, options)
    }
}

/// One input the walk issues, as the record names a target by node.
#[derive(Clone, Debug, PartialEq)]
pub enum Input {
    Open(String),
    Press(u32),
    /// A scroll to the end of a list or scroll view, which runs its edge actions.
    Scroll(u32),
    Back,
    Timer(f64),
}
impl Input {
    pub fn event(&self) -> Option<Event> {
        event(self)
    }
}
impl Display for Input {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(&label(self))
    }
}
/// A state the walk visited: the inputs that first reached it, and what it showed.
pub struct Seen {
    pub path: Vec<Input>,
    pub observed: Observed,
    pub writes: BTreeMap<String, String>,
    pub parent: Option<usize>,
    pub action: Option<String>,
    pub occluded: Vec<OccludedControl>,
    deadline: Option<Deadline>,
}

/// Static symmetry context attached when an app declares opaque `Id<T>` slots (`LLP 1196` D2a).
#[derive(Clone, Debug)]
pub struct SymmetryContext {
    pub report: SymmetryReport,
    /// Map from state slot name -> opaque `Id<Entity>` tag.
    pub id_slots: BTreeMap<String, String>,
}

pub struct Walk {
    pub states: Vec<Seen>,
    /// Each root URL whose open was refused, with why.
    pub refused: Vec<(String, String)>,
    /// Each input sequence on which the engine panicked, with its message.
    pub panicked: Vec<(Vec<Input>, String)>,
    /// Each input sequence whose last input the engine refused, with why.
    pub declined: Vec<(Vec<Input>, String)>,
    pub walked: Walked,
    pub scene_limits: Vec<String>,
    /// V13 orbit symmetry scope when `Merge::ExactState` ran with eligible `Id<T>` symmetry.
    pub orbit_scope: Option<String>,
    pub urls: urls::Checks,
    pub requests: requests::Checks,
    pub results: results::Checks,
    #[cfg(test)]
    timer_steps: u64,
}
pub struct Context<'a> {
    pub router: &'a str,
    pub journal: &'a Journal,
    pub urls: &'a urls::Projection<'a>,
    pub plan: &'a exact_plan::Plan,
    pub schema: key::Schema,
    pub symmetry: Option<SymmetryContext>,
}

impl<'a> Context<'a> {
    pub fn new(
        router: &'a str,
        journal: &'a Journal,
        urls: &'a urls::Projection<'a>,
        plan: &'a exact_plan::Plan,
    ) -> Self {
        Self {
            router,
            journal,
            urls,
            plan,
            schema: key::Schema::of(plan),
            symmetry: None,
        }
    }

    pub fn with_symmetry(mut self, sym: SymmetryContext) -> Self {
        self.symmetry = Some(sym);
        self
    }

    pub fn probe<T>(&self, name: &str, run: impl FnOnce() -> T) -> Result<T, String> {
        if let Some(why) = self.journal.panicked(name) {
            return Err(line(6, &why, ""));
        }
        self.journal.fork(name);
        let value = catch_unwind(AssertUnwindSafe(run));
        self.journal.done();
        value.map_err(|_| msg(7))
    }
}
// Private job
#[derive(Default)]
struct Found {
    job: Job,
    keys: Vec<u64>,
    states: Vec<Seen>,
    refused: Vec<(String, String)>,
    panicked: Vec<(Vec<Input>, String)>,
    declined: Vec<(Vec<Input>, String)>,
    exact: ExactStateIndex,
    degraded: Vec<String>,
    urls: urls::Checks,
    requests: requests::Checks,
    results: results::Checks,
}
fn canonical_options(seed: Option<crate::Seed>) -> CanonicalCoreOptions {
    CanonicalCoreOptions {
        include_raw_epoch_seed: decide(
            22,
            seed == Some(crate::Seed::ExactRawEpoch),
            false,
            false,
            1,
            0,
        ) == 1,
        omit_stamp_relation_seed: decide(
            22,
            seed == Some(crate::Seed::ExactOmitStampRelation),
            false,
            false,
            1,
            0,
        ) == 1,
        omit_first_slot_seed: decide(
            22,
            seed == Some(crate::Seed::ExactLossySlot),
            false,
            false,
            1,
            0,
        ) == 1,
        omit_cached_resources_seed: decide(
            22,
            seed == Some(crate::Seed::ExactOmitCachedResources),
            false,
            false,
            1,
            0,
        ) == 1,
        force_opaque_seed: decide(
            22,
            seed == Some(crate::Seed::ExactForceOpaque),
            false,
            false,
            1,
            0,
        ) == 1,
        quadratic_rescan_seed: decide(
            22,
            seed == Some(crate::Seed::ExactQuadraticRescan),
            false,
            false,
            1,
            0,
        ) == 1,
    }
}

/// What one replay gave: the state with its path, why it reached none, or nothing when the
/// engine panicked (kept apart).
struct Fork<E: Engine> {
    observed: Observed,
    writes: BTreeMap<String, String>,
    action: Option<String>,
    occluded: Vec<OccludedControl>,
    engine: E,
    released: Released<E::Capability>,
    declined_last: Option<String>,
}

type Ran<E> = Option<Result<(Vec<Input>, Fork<E>), String>>;

fn merge(o: &Options) -> u64 {
    flag(
        5,
        o.merge == Merge::Key,
        o.merge == Merge::ExactState,
        false,
    )
}
fn depth(path: &[Input]) -> u32 {
    count(11, path.len() as u64, 0)
        .try_into()
        .expect("attempt to subtract with overflow")
}
fn orbit(writes: &BTreeMap<String, String>, s: &SymmetryContext) -> OrbitState {
    let slots = writes
        .iter()
        .map(|(key, v)| {
            let at = vfy::vfy_walk(
                &mut [0; 12],
                10,
                false,
                false,
                false,
                0,
                0,
                key.as_bytes(),
                &[],
            )
            .unwrap() as usize;
            let short = s.id_slots.get(&key[at..]);
            let full = s.id_slots.get(key);
            match flag(1, short.is_some(), full.is_some(), false) {
                t @ (1 | 2) => OrbitValue::Id {
                    entity: if t == 1 { short } else { full }.unwrap().clone(),
                    spelling: v.clone(),
                },
                _ => OrbitValue::Plain(exact_plan::Value::from(v.as_str())),
            }
        })
        .collect();
    OrbitState {
        slots,
        url_params: vec![],
        requests: vec![],
        world_events: vec![],
    }
}
impl Found {
    fn new_key(&mut self, key: u64, d: Option<Deadline>) -> bool {
        let (at, now) = d
            .map(|d| (d.at_ms.to_bits(), d.now_ms.to_bits()))
            .unwrap_or_default();
        loop {
            match vfy::vfy_walk_key(&mut self.job, &mut self.keys, key, d.is_some(), at, now)
                .unwrap()
            {
                1 => return false,
                2 => self.keys.resize(self.keys.len() * 2 + 4, 0),
                3 => return true,
                _ => unreachable!(),
            }
        }
    }
    fn run<E, M>(
        &mut self,
        make: &M,
        world: &mut World,
        path: Vec<Input>,
        ctx: &Context<'_>,
        allow_refused: bool,
    ) -> Result<Ran<E>, String>
    where
        E: Engine + Carries + Resolved + Provenance + Inspect,
        M: Fn() -> Result<E, String>,
    {
        let name = crate::facts::joined(&path);
        let prior = ctx.journal.panicked(&name);
        if flag(1, prior.is_some(), false, false) == 1 {
            self.panicked.push((path, prior.unwrap().clone()));
            return Ok(None);
        }
        ctx.journal.fork(&name);
        let ran = catch_unwind(AssertUnwindSafe(|| {
            run(make, world, &path, ctx, allow_refused)
        }));
        ctx.journal.done();
        match (flag(19, ran.is_ok(), false, false), ran) {
            (1, Ok(r)) => Ok(Some(r?.map(|fork| (path, fork)))),
            (2, Err(p)) => {
                let s = p.downcast_ref::<String>();
                let raw = p.downcast_ref::<&str>();
                let why = match flag(1, s.is_some(), raw.is_some(), false) {
                    1 => s.unwrap().clone(),
                    2 => (*raw.unwrap()).to_owned(),
                    _ => msg(8),
                };
                self.panicked.push((path, why));
                Ok(None)
            }
            _ => unreachable!(),
        }
    }
    fn check_merge_falsification<E, M>(
        &mut self,
        existing_idx: usize,
        merged_path: &[Input],
        (make, world, ctx): (&M, &mut World, &Context<'_>),
        options: &Options,
    ) where
        E: Engine + Carries + Resolved + Provenance + Inspect,
        M: Fn() -> Result<E, String>,
    {
        let base = &self.states[existing_idx];
        let press = base.observed.presses.first();
        let scroll = base.observed.scrolls.first();
        let probe = match flag(
            2,
            press.is_some(),
            scroll.is_some(),
            base.deadline.is_some(),
        ) {
            2 => Input::Press(*press.unwrap()),
            3 => Input::Scroll(*scroll.unwrap()),
            4 => Input::Back,
            5 => timer(base.deadline.unwrap()),
            _ => unreachable!(),
        };
        let mut replay = |p: &[Input]| -> Result<(Option<String>, u64, Vec<u8>), String> {
            let mut path = p.to_vec();
            path.push(probe.clone());
            match run(make, world, &path, ctx, true)? {
                Err(e) => Ok((Some(e), 0, vec![])),
                Ok(f) => {
                    let core = f.engine.canonical(canonical_options(options.seed));
                    let c = CanonicalState::from_core(core, world.state_key().as_deref(), false);
                    Ok((f.declined_last, f.observed.key, c.bytes))
                }
            }
        };
        let valid = match (replay(&base.path), replay(merged_path)) {
            (Ok((a, n, x)), Ok((b, m, y))) => {
                let same = vfy::vfy_walk(
                    &mut [0; 12],
                    4,
                    a.is_some() == b.is_some(),
                    true,
                    false,
                    n,
                    m,
                    a.as_deref().unwrap_or_default().as_bytes(),
                    b.as_deref().unwrap_or_default().as_bytes(),
                )
                .unwrap();
                vfy::vfy_walk(&mut [0; 12], 4, same == 1, true, false, n, m, &x, &y).unwrap() == 1
            }
            _ => false,
        };
        if !yes(valid) {
            add(
                &mut self.degraded,
                render(
                    9,
                    &crate::facts::joined(&base.path),
                    &crate::facts::joined(merged_path),
                    &label(&probe),
                    0,
                    0,
                ),
            );
        }
    }
    fn visit<E, M>(
        &mut self,
        (
            path,
            Fork {
                mut observed,
                writes,
                action,
                occluded,
                engine,
                released,
                declined_last,
            },
        ): (Vec<Input>, Fork<E>),
        parent: Option<usize>,
        (make, world, ctx): (&M, &mut World, &Context<'_>),
        options: &Options,
    ) where
        E: Engine + Carries + Resolved + Provenance + Inspect,
        M: Fn() -> Result<E, String>,
    {
        use crate::Seed::*;
        let seed = options.seed;
        if let Some(why) = declined_last {
            self.declined.push((path.clone(), why))
        }
        let deadline = if yes(ctx.plan.timers.is_empty()) {
            None
        } else {
            engine.deadline()
        };
        match merge(options) {
            6 if !self.new_key(observed.key, deadline) => return,
            7 => {
                let core = engine.canonical(canonical_options(seed));
                let mut canon = CanonicalState::from_core(
                    core,
                    world.state_key().as_deref(),
                    yes(seed == Some(ExactForceHashCollision)),
                );
                if let Some(sym) = ctx.symmetry.as_ref().filter(|s| yes(s.report.eligible())) {
                    let rep = canonicalize_orbit(&orbit(&writes, sym));
                    for k in rep.distinct_ids.values() {
                        vfy::vfy_walk(&mut self.job, 7, true, false, false, *k as u64, 0, &[], &[])
                            .unwrap();
                    }
                    if vfy::vfy_walk(
                        &mut self.job,
                        7,
                        !rep.distinct_ids.is_empty(),
                        false,
                        false,
                        0,
                        rep.stored_ids as u64,
                        &[],
                        &[],
                    )
                    .unwrap()
                        == 1
                    {
                        canon.bytes.extend_from_slice(&rep.bytes)
                    }
                }
                for (code, names) in [(10, &canon.opaque), (11, &canon.boundary_violations)] {
                    for s in names {
                        add(&mut self.degraded, line(code, s, ""))
                    }
                }
                if let Some(i) = self.exact.lookup_or_insert(canon, self.states.len()) {
                    if decide(
                        8,
                        seed == Some(ExactForceFalsificationSample),
                        seed == Some(ExactLossySlot),
                        false,
                        self.exact.merges(),
                        0,
                    ) == 9
                    {
                        self.check_merge_falsification(i, &path, (make, world, ctx), options)
                    }
                    return;
                }
            }
            _ => (),
        }
        match vfy::vfy_walk(
            &mut self.job,
            9,
            seed == Some(SceneSkipsUnread),
            false,
            false,
            options.budget,
            depth(&path).into(),
            &[],
            &[],
        )
        .unwrap()
        {
            11 => return,
            12 => observed.unread = None,
            13 => (),
            _ => unreachable!(),
        }
        let state = Seen {
            path,
            observed,
            writes,
            parent,
            action,
            occluded,
            deadline,
        };
        for i in 0.. {
            match count(20, i, 0) {
                0 => break,
                1 => self.urls.check(&engine, &state, make, world, ctx, seed),
                2 => self
                    .requests
                    .check::<E, M>(&state, &released, make, world, ctx, seed),
                3 => self
                    .results
                    .check::<E, M>(&state, &released, make, world, ctx, options),
                _ => unreachable!(),
            }
        }
        self.states.push(state);
    }
}
pub fn walk<E, M>(
    make: &M,
    world: &mut World,
    roots: &[String],
    ctx: &Context<'_>,
    options: &Options,
) -> Result<Walk, String>
where
    E: Engine + Carries + Resolved + Provenance + Inspect,
    M: Fn() -> Result<E, String>,
{
    use crate::Seed::*;
    let start = Instant::now();
    let mut f = Found::default();
    let exact = merge(options) == 7;
    let seed = options.seed;
    #[cfg(test)]
    let extra = seed == Some(TimerExtraInput);
    #[cfg(not(test))]
    let extra = false;
    loop {
        let at = f.job[1] as usize;
        let state = f.states.get(at);
        let (d, p, s, t) = state.map_or((0, 0, 0, false), |v| {
            (
                depth(&v.path),
                v.observed.presses.len(),
                v.observed.scrolls.len(),
                v.deadline.is_some(),
            )
        });
        let next = vfy::vfy_next(
            &mut f.job,
            roots.len() as u64,
            d.into(),
            options.depth.into(),
            p as u64,
            s as u64,
            t,
            seed == Some(TimerSkipsDeadline),
            extra,
        )
        .unwrap();
        let k = f.job[10] as usize;
        let (path, parent) = match next {
            1 => (vec![Input::Open(roots[k].clone())], None),
            2..=5 => {
                let state = state.unwrap();
                let mut path = state.path.clone();
                path.push(match next {
                    2 => Input::Press(state.observed.presses[k]),
                    3 => Input::Scroll(state.observed.scrolls[k]),
                    4 => Input::Back,
                    _ => timer(state.deadline.unwrap()),
                });
                (path, Some(at))
            }
            6 => break,
            7 => continue,
            _ => unreachable!(),
        };
        let allow = flag(6, exact, parent.is_some(), false) == 1;
        if let Some(run) = f.run(make, world, path.clone(), ctx, allow)? {
            match (flag(23, run.is_err(), parent.is_some(), false), run) {
                (1, Err(why)) => f.declined.push((path, why)),
                (2, Err(why)) => f.refused.push((roots[k].clone(), why)),
                (3, Ok(ok)) => f.visit(ok, parent, (make, world, ctx), options),
                _ => unreachable!(),
            }
        }
    }
    assert_eq!(
        vfy::vfy_walk(
            &mut f.job,
            12,
            seed == Some(CutClaimsWhole),
            false,
            false,
            0,
            0,
            &[],
            &[]
        )
        .unwrap(),
        1
    );
    let j = f.job;
    assert_eq!(f.states.len() as u64, j[9]);
    let mut varied = vec![];
    for i in 0.. {
        let op = count(21, i, 0);
        if op == 0 {
            break;
        }
        varied.push(msg(op as u32));
    }
    let mut fixed = world.fixed();
    let elapsed_ms = start.elapsed().as_millis() as u64;
    let mut orbit_scope = None;
    if exact {
        fixed.push(msg(17));
        if let Some(sym) = ctx.symmetry.as_ref().filter(|s| yes(s.report.eligible())) {
            let entities = sym
                .report
                .entities
                .iter()
                .map(|e| line(18, e, ""))
                .reduce(|a, b| line(19, &a, &b))
                .unwrap_or_default();
            let scope = render(20, &entities, "", "", j[7], j[8]);
            fixed.push(scope.clone());
            orbit_scope = Some(scope);
        }
    }
    if !yes(ctx.plan.timers.is_empty()) {
        fixed.retain(|s| {
            vfy::vfy_walk(
                &mut [0; 12],
                13,
                false,
                false,
                false,
                0,
                0,
                s.as_bytes(),
                &[],
            )
            .unwrap()
                == 1
        });
        fixed.push(msg(21));
        varied.push(msg(22));
    }
    let mut limits = vec![];
    for state in &f.states {
        if let Some(s) = &state.observed.unread {
            add(&mut limits, s.clone())
        }
    }
    let scene_limits = limits.iter().map(|s| line(12, s, "")).collect();
    let walked = Walked {
        roots: roots.to_vec(),
        depth: options.depth,
        budget: options.budget,
        states: j[9],
        deepest: j[6] as u32,
        events: j[3],
        cut: j[5],
        merge: options.merge,
        exact_degraded: f.degraded,
        varied,
        fixed,
        elapsed_ms,
    };
    Ok(Walk {
        walked,
        states: f.states,
        refused: f.refused,
        panicked: f.panicked,
        declined: f.declined,
        scene_limits,
        orbit_scope,
        urls: f.urls,
        requests: f.requests,
        results: f.results,
        #[cfg(test)]
        timer_steps: j[4],
    })
}
fn run<E, M>(
    make: &M,
    world: &mut World,
    path: &[Input],
    ctx: &Context<'_>,
    allow_refused: bool,
) -> Result<Result<Fork<E>, String>, String>
where
    E: Engine + Carries + Resolved + Provenance + Inspect,
    M: Fn() -> Result<E, String>,
{
    let mut engine = make()?;
    let (released, declined_last) = match drive_calls_inner(
        &mut engine,
        world,
        path,
        CallReleases::default(),
        allow_refused,
    )? {
        Ok(done) => done,
        Err(why) => return Ok(Err(why)),
    };
    let _ = engine.resize(exact_engine_api::DEFAULT_VIEWPORT);
    let (observed, writes, action, occluded) = observe_full(
        &mut engine,
        released.key(),
        world.state_key().as_deref(),
        ctx,
    )?;
    Ok(Ok(Fork {
        observed,
        writes,
        action,
        occluded,
        engine,
        released,
        declined_last,
    }))
}

pub fn observe<E>(engine: &mut E, work: key::Work, ctx: &Context<'_>) -> Result<Observed, String>
where
    E: Engine + Resolved + Provenance + Inspect,
{
    observe_full(engine, work, None, ctx).map(|(obs, ..)| obs)
}

fn observe_full<E>(
    engine: &mut E,
    work: key::Work,
    provider: Option<&[u8]>,
    ctx: &Context<'_>,
) -> Result<
    (
        Observed,
        BTreeMap<String, String>,
        Option<String>,
        Vec<OccludedControl>,
    ),
    String,
>
where
    E: Engine + Resolved + Provenance + Inspect,
{
    let shown = engine.scene(ctx.schema);
    let occluded = match &shown {
        Ok(key::Snapshot::Core(snap)) => check_pointer_reachability(snap, &|_| (0.0, 0.0))
            .occluded
            .into_iter()
            .filter(|o| o.hits_observed.iter().any(|h| yes(h.is_some())))
            .collect(),
        _ => vec![],
    };
    let turns = engine.turns(0);
    let action = turns
        .last()
        .and_then(|t| engine.detail(t.index))
        .and_then(|d| d.handler);
    let mut writes = BTreeMap::new();
    let mut pairs = vec![];
    for w in turns.into_iter().flat_map(|t| t.writes) {
        writes.insert(w.slot.clone(), w.value.clone());
        pairs.push((w.slot, w.value))
    }
    let observed = key::observe_with_provider(
        engine.url(),
        shown,
        pairs.into_iter(),
        work,
        provider,
        ctx.router,
        engine.scrollable(),
    )?;
    Ok((observed, writes, action, occluded))
}
pub fn drive<E>(
    engine: &mut E,
    world: &mut World,
    path: &[Input],
) -> Result<Result<Released<E::Capability>, String>, String>
where
    E: Engine + Carries + Provenance,
{
    drive_calls(engine, world, path, CallReleases::default())
}

pub fn drive_calls<E>(
    engine: &mut E,
    world: &mut World,
    path: &[Input],
    calls: CallReleases<E::Capability>,
) -> Result<Result<Released<E::Capability>, String>, String>
where
    E: Engine + Carries + Provenance,
{
    Ok(drive_calls_inner(engine, world, path, calls, false)?.map(|(work, _)| work))
}

fn drive_calls_inner<E>(
    engine: &mut E,
    world: &mut World,
    path: &[Input],
    calls: CallReleases<E::Capability>,
    allow_refused: bool,
) -> Result<Result<(Released<E::Capability>, Option<String>), String>, String>
where
    E: Engine + Carries + Provenance,
{
    world.reset();
    let mut work = Released::default();
    work.calls = calls;
    let mut next = 0;
    let mut last = None;
    let end = path.len() as u64;
    for (i, input) in path.iter().enumerate() {
        let (tag, s, _) = input_tag(input);
        let verdict = if tag == 1 {
            match engine.open(s) {
                Ok(_) => Verdict::Accepted,
                Err(r) => return Ok(Err(line(23, &r.detail, &r.fix))),
            }
        } else {
            post(engine, event(input).ok_or_else(|| msg(24))?)
        };
        let turns = engine.turns(next);
        let first = turns.first().map(|t| (t.index, t.verdict));
        let turned = first.map(|t| t.1);
        next = count(17, next, turns.len() as u64);
        work.latest.clear();
        work.calls.latest.clear();
        world.settle(engine, &mut work)?;
        let pos = i as u64 + 1;
        if count(18, pos, end) == 1 {
            next = count(17, next, engine.turns(next).len() as u64)
        }
        if flag(
            14,
            verdict == Verdict::Accepted,
            turned == Some(Verdict::Accepted),
            false,
        ) == 14
        {
            continue;
        }
        let reason = first.and_then(|t| engine.detail(t.0)?.refusal);
        let why = match (flag(14, false, false, reason.is_some()), reason) {
            (15, Some(r)) => line(26, &format!("{turned:?}"), &r.to_string()),
            (16, None) => line(25, &format!("{verdict:?}"), &format!("{turned:?}")),
            _ => unreachable!(),
        };
        let why = line(27, &label(input), &why);
        match decide(15, allow_refused, tag == 1, false, pos, end) {
            17 => last = Some(why),
            18 => (),
            19 => return Ok(Err(why)),
            20 => return Err(line(28, &why, "")),
            _ => unreachable!(),
        }
    }
    Ok(Ok((work, last)))
}
pub fn post<E: Engine>(engine: &mut E, event: Event) -> Verdict {
    let v = engine.post(event);
    match flag(16, v == Verdict::Queued, false, false) {
        21 => engine.run(),
        22 => v,
        _ => unreachable!(),
    }
}

#[cfg(test)]
#[path = "walk_tests.rs"]
mod tests;
