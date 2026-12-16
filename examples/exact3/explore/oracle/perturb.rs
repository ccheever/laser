// Law-clause vectors from subjects that break one reply on purpose.
//
// Bent wraps a model and changes the response of its `at`-th step in one of
// KINDS ways, in every subject the explorer makes or in only some of them
// (WHICH): only those pressing synchronously, every subject but the first
// made, the first alone, or only those pressing posted. A bend in one subject alone is what the cross-subject laws
// (press modes, record replay, restore) exist to see. The stock Rust explorer and the K explorer replay the same
// schedule against fresh Bent subjects; their verdicts (law, detail and
// failing schedule, or a panic message) must be equal. The smallest K
// transcript for each distinct outcome is printed as a K vector, so the
// replay holds each law clause that the perturbations reach.
use super::*;
use std::collections::BTreeMap;

// Kinds 40 to 42 bend what the subject shows (observe) once its `at`-th
// step is past: one more queued input, its last owner shown hidden
// and paused, or the door shown suspended. Kind 43 answers the `at`-th
// step with QueueFull. Bent in one press mode only, these reach the
// settling steps of the press law (search.rs press_differs).
const KINDS: u32 = 44;
const WHICH: [u32; 5] = [0, 1, 2, 3, 4];

struct Bent {
    inner: Model<Fixture>,
    at: usize,
    kind: u32,
    steps: usize,
    live: bool,
}

// which: 0 bends every subject, 1 only synchronous ones, 2 all but the
// first made, 3 the first alone, 4 only posted ones.
fn bent(app: Fixture, at: usize, kind: u32, which: u32) -> impl Fn(PressMode) -> Bent {
    let made = std::cell::Cell::new(0u32);
    move |press| {
        let n = made.get();
        made.set(n + 1);
        let live = match which {
            0 => true,
            1 => matches!(press, PressMode::Synchronous),
            2 => n > 0,
            3 => n == 0,
            _ => matches!(press, PressMode::Posted),
        };
        Bent { inner: Model::new(app, 100, press), at, kind, steps: 0, live }
    }
}

fn bend_observation(o: &mut Observation, kind: u32) {
    match kind {
        0 => o.session = o.session.wrapping_add(1),
        1 => o.generation = o.generation.wrapping_add(1),
        2 => o.ended = !o.ended,
        3 => o.suspended = !o.suspended,
        4 => o.revision = o.revision.wrapping_add(1),
        5 => {
            o.owners.pop();
        }
        6 => o.owners.reverse(),
        7 => {
            if let Some(w) = o.owners.last_mut() {
                w.life = match w.life {
                    Life::Active => Life::Retired,
                    _ => Life::Active,
                }
            }
        }
        8 => {
            if let Some(w) = o.owners.last_mut() {
                w.key = w.key.wrapping_add(1)
            }
        }
        9 => {
            if let Some(w) = o.owners.last_mut() {
                w.parent = None
            }
        }
        10 => {
            o.capabilities.pop();
        }
        11 => o.capabilities.reverse(),
        12 => {
            if let Some(c) = o.capabilities.first_mut() {
                c.transport_pending = !c.transport_pending
            }
        }
        13 => {
            if let Some(c) = o.capabilities.first_mut() {
                c.work.operation = c.work.operation.wrapping_add(1)
            }
        }
        14 => {
            o.outbox.pop();
        }
        15 => {
            if let Some(w) = o.outbox.first().cloned() {
                o.outbox.push(w)
            }
        }
        16 => {
            o.requests.pop();
        }
        17 => {
            if let Some(r) = o.requests.first_mut() {
                r.tickets.pop();
            }
        }
        18 => {
            if let Some(r) = o.requests.first_mut() {
                r.outcome = Outcome::Unknown
            }
        }
        19 => {
            if let Some(r) = o.requests.first_mut() {
                r.issued_turn = r.issued_turn.wrapping_add(1)
            }
        }
        20 => {
            o.held.pop();
        }
        21 => {
            o.queued.pop();
        }
        22 => {
            if let Some(q) = o.queued.first().cloned() {
                o.queued.push(q)
            }
        }
        23 => o.refuse_next = !o.refuse_next,
        _ => {}
    }
}

fn bend(r: &mut Response, kind: u32) {
    let next = |v: Verdict| {
        let i = Verdict::ALL.iter().position(|x| *x == v).unwrap();
        Verdict::ALL[(i + 1) % Verdict::ALL.len()]
    };
    match kind {
        0..=23 => bend_observation(&mut r.observation, kind),
        24 => r.verdict = next(r.verdict),
        25 => r.verdict = Verdict::Accepted,
        26 => r.verdict = Verdict::Idle,
        27 => r.records.clear(),
        28 => {
            r.records.pop();
        }
        29 => {
            if let Some(x) = r.records.last().cloned() {
                r.records.push(x)
            }
        }
        30 => {
            if let Some(x) = r.records.first_mut() {
                x.verdict = next(x.verdict)
            }
        }
        31 => {
            if let Some(x) = r.records.first_mut() {
                x.index = x.index.wrapping_add(1)
            }
        }
        32 => {
            if let Some(x) = r.records.first_mut() {
                x.released.clear()
            }
        }
        33 => {
            if let Some(x) = r.records.first_mut() {
                x.cancelled.push(7)
            }
        }
        34 => {
            if let Some(x) = r.records.first_mut() {
                x.waited.clear()
            }
        }
        35 => r.waited.clear(),
        36 => {
            if let Some(x) = r.waited.first().cloned() {
                r.waited.push(x)
            }
        }
        37 => {
            if let Some(x) = r.records.first_mut() {
                x.input = Command::Delay
            }
        }
        38 => r.records.reverse(),
        39 => {
            if let Some(w) = r.waited.first_mut() {
                w.verdict = next(w.verdict)
            }
        }
        43 => r.verdict = Verdict::QueueFull,
        _ => {}
    }
}

impl DoorSubject for Bent {
    fn observe(&self) -> Observation {
        let mut o = self.inner.observe();
        if self.live && self.steps > self.at {
            match self.kind {
                40 => {
                    let q = o.queued.first().cloned().unwrap_or((1, 0));
                    o.queued.push(q)
                }
                41 => {
                    if let Some(w) = o.owners.last_mut() {
                        w.life = Life::HiddenPaused
                    }
                }
                42 => o.suspended = true,
                _ => {}
            }
        }
        o
    }
    fn records(&self) -> Vec<Record> {
        self.inner.records()
    }
    fn state_key(&self) -> Vec<u8> {
        self.inner.state_key()
    }
    fn step(&mut self, c: Command) -> Response {
        let mut r = self.inner.step(c);
        if self.live && self.steps == self.at {
            bend(&mut r, self.kind);
        }
        self.steps += 1;
        r
    }
}

// K's verdict on a replay (mode 0) or a bounded exhaustive search (mode 1):
// counts, issue code and failing commands, the transcript in the form
// explore_transcript reads, and whether it fits the replay's fixed regions.
type KOutcome = Result<(u64, u64, u64, u64, Vec<Command>), String>;
fn k_run(app: Fixture, mode: u64, limit: usize, at: usize, kind: u32, which: u32, commands: &[Command]) -> (KOutcome, Vec<u64>, bool) {
    k_drive(&bent(app, at, kind, which), app, mode, limit, commands)
}

// A panic code (93 to 95) ends the transcript after the request word.
fn k_drive<S: DoorSubject>(factory: &impl Fn(PressMode) -> S, app: Fixture, mode: u64, limit: usize, commands: &[Command]) -> (KOutcome, Vec<u64>, bool) {
    let mut images = vec![];
    let mut v = vec![mode, app as u64, 0, limit as u64, commands.len() as u64];
    for c in commands {
        v.extend(encode(c, &mut images))
    }
    let mut m = vec![0u64; 4096 + 6 * commands.len()];
    m[0] = 128 + 6 * commands.len() as u64;
    m[2] = app as _;
    m[4] = limit as _;
    m[9] = mode;
    m[10] = 128;
    m[11] = commands.len() as _;
    m[128..128 + v.len() - 5].copy_from_slice(&v[5..]);
    let mut scratch = vec![0; 16384];
    let mut words = vec![0; 1024];
    let mut slots = [None, None, None];
    let mut len = 0;
    let fits = |m: &Vec<u64>, s: &Vec<u64>, w: &Vec<u64>, v: &Vec<u64>| {
        m.len() <= 65536 && s.len() <= 16384 && w.len() <= 1024 && v.len() <= 40000
    };
    loop {
        let request = k::explore_next(&mut m, &mut words, &mut scratch, len).unwrap();
        len = 0;
        let panic = match request {
            93 => Some("explorer region exceeds K slice limit"),
            94 => Some("no entry found for key"),
            95 => Some("restored request"),
            _ => None,
        };
        if let Some(text) = panic {
            v.push(request as u64);
            let ok = fits(&m, &scratch, &words, &v);
            return (Err(text.into()), v, ok);
        }
        match request {
            0 => break,
            98 => {
                m.resize(m.len() * 2, 0);
                continue;
            }
            97 => {
                scratch.resize(scratch.len() * 2, 0);
                continue;
            }
            96 => {
                words.resize(words.len() * 2, 0);
                continue;
            }
            _ => {}
        }
        let reply = serve(&factory, &mut slots, &mut images, &m, request);
        let p = m[0] as usize;
        let a = m[13] as usize;
        v.extend([request as u64, m[12], m[14]]);
        v.extend(&m[a..a + 6 * m[14] as usize]);
        v.push(reply.len() as _);
        v.extend(&reply);
        len = reply.len() as _;
        if p + reply.len() > m.len() {
            m.resize((p + reply.len()) * 2, 0)
        }
        m[p..p + reply.len()].copy_from_slice(&reply);
    }
    v.extend([0, m[5], m[6], m[7], m[8], m[11]]);
    let a = m[10] as usize;
    v.extend(&m[a..a + 6 * m[11] as usize]);
    let failed: Vec<Command> = m[a..a + 6 * m[11] as usize].chunks_exact(6).map(|w| unpack(w, &images)).collect();
    let ok = fits(&m, &scratch, &words, &v);
    (Ok((m[5], m[6], m[7], m[8], failed)), v, ok)
}

fn verdict(counts: (usize, usize, usize), failure: Option<exact_explore::Failure>) -> String {
    let mut out = format!("explored {} {} {}\n", counts.0, counts.1, counts.2);
    if let Some(f) = failure {
        let rows: Vec<u64> = f.schedule.commands.iter().flat_map(|c| encode(c, &mut vec![])).collect();
        out += &format!("fail {}\n{}\n{:?}\n", f.law as u64, f.detail, rows);
    }
    out
}

// The workspace builds Rust with panic=abort, so each Rust run happens in a
// child process of this oracle (`oracle rust APP MODE AT KIND WHICH`), and a panic
// is read back from its stderr.
pub fn rust_child(args: &[String]) {
    let app = Fixture::ALL[args[0].parse::<usize>().unwrap()];
    let mode: u64 = args[1].parse().unwrap();
    let (at, kind) = (args[2].parse().unwrap(), args[3].parse().unwrap());
    let factory = bent(app, at, kind, args[4].parse().unwrap());
    if mode == 0 {
        let s = Schedule { scenario: app as u16, commands: schedule(app), seed: 0 };
        print!("{}", verdict((0, 0, 0), exact_explore::replay(&factory, &s)));
    } else {
        let e = exact_explore::exhaustive(&factory, app, 1);
        print!("{}", verdict((e.states, e.transitions, e.bound), e.failure));
    }
}

fn rust_run(app: Fixture, mode: u64, at: usize, kind: u32, which: u32) -> Result<String, String> {
    let index = Fixture::ALL.iter().position(|a| *a == app).unwrap();
    child(&["rust".into(), index.to_string(), mode.to_string(), at.to_string(), kind.to_string(), which.to_string()])
}

fn child(args: &[String]) -> Result<String, String> {
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(args)
        .output()
        .unwrap();
    if out.status.success() {
        return Ok(String::from_utf8(out.stdout).unwrap());
    }
    let err = String::from_utf8_lossy(&out.stderr);
    let message = err.lines().skip_while(|l| !l.contains("panicked at")).nth(1).unwrap_or("").to_string();
    Err(message)
}

// A subject whose observation lacks what its model holds: the state entry
// a durable app keeps under key 2, or its requests after a restore. Rust's
// replay panics on these (probes.rs `incomplete`); K must ask the same.
struct Incomplete(Model<Fixture>, &'static str);
impl DoorSubject for Incomplete {
    fn observe(&self) -> Observation {
        let mut o = self.0.observe();
        if self.1 == "request" {
            o.requests.clear();
        } else {
            o.state.remove(&2);
        }
        o
    }
    fn records(&self) -> Vec<Record> {
        self.0.records()
    }
    fn state_key(&self) -> Vec<u8> {
        self.0.state_key()
    }
    fn step(&mut self, c: Command) -> Response {
        self.0.step(c)
    }
}

const CASES: [&str; 3] = ["end", "restore", "request"];

fn incomplete(case: &'static str) -> impl Fn(PressMode) -> Incomplete {
    move |mode| {
        let mut m = Model::new(Fixture::Durable, 100, mode);
        for c in Fixture::Durable.setup() {
            m.step(c);
        }
        if case != "end" {
            m.step(Command::End);
        }
        Incomplete(m, case)
    }
}

fn incomplete_commands(case: &str) -> Vec<Command> {
    vec![if case == "end" { Command::End } else { Command::Restore }]
}

pub fn incomplete_child(case: &str) {
    let case = CASES.into_iter().find(|c| *c == case).unwrap();
    let s = Schedule { scenario: Fixture::Durable as u16, commands: incomplete_commands(case), seed: 0 };
    print!("{}", verdict((0, 0, 0), exact_explore::replay(&incomplete(case), &s)));
}

fn schedule(app: Fixture) -> Vec<Command> {
    let mut m = app.model();
    let mut commands = app.setup();
    for c in app.setup() {
        m.step(c);
    }
    commands.extend(exact_explore::alphabet(&m.observe(), app).into_iter().take(6));
    commands
}

pub fn perturbed() {
    let mut best: BTreeMap<String, Vec<u64>> = BTreeMap::new();
    let mut runs = 0;
    for app in Fixture::ALL {
        for mode in [0u64, 1] {
            let commands = if mode == 0 { schedule(app) } else { vec![] };
            let steps = if mode == 0 { commands.len() } else { 8 };
            for at in 0..steps {
                for kind in 0..KINDS {
                for which in WHICH {
                    runs += 1;
                    let rust = rust_run(app, mode, at, kind, which);
                    let (k, v, fits) = k_run(app, mode, mode as usize, at, kind, which, &commands);
                    let key = match (&rust, &k) {
                        (Err(a), Err(b)) if a == b => format!("panic {a}"),
                        (Ok(r), Ok((s, t, b, issue, failed))) => {
                            let mut mine = format!("explored {s} {t} {b}\n");
                            if *issue != 0 {
                                let mut bytes = [0u8; 256];
                                let n = k::explore_detail(&mut bytes, *issue as u32).unwrap() as usize;
                                let text = std::str::from_utf8(&bytes[..n]).unwrap();
                                let rows: Vec<u64> = failed.iter().flat_map(|c| encode(c, &mut vec![])).collect();
                                mine += &format!("fail {}\n{}\n{:?}\n", issue / 100 - 1, text, rows);
                            }
                            assert_eq!(&mine, r, "{app:?} mode {mode} at {at} kind {kind} which {which}");
                            // A bend in some subjects only reaches other clauses
                            // under the same issue code; keep one of each.
                            if kind >= 40 {
                                format!("bend {kind} which {which} issue {issue}")
                            } else if *issue != 0 {
                                format!("issue {issue} which {}", which.min(1))
                            } else {
                                format!("pass {mode} {}", app as u16)
                            }
                        }
                        _ => panic!("{app:?} mode {mode} at {at} kind {kind} which {which}: Rust {rust:?}, K {k:?}"),
                    };
                    if fits && best.get(&key).map_or(true, |b| v.len() < b.len()) {
                        best.insert(key, v);
                    }
                }
                }
            }
        }
    }
    for case in CASES {
        runs += 1;
        let rust = child(&["incomplete".into(), case.into()]);
        let (k, v, fits) = k_drive(&incomplete(case), Fixture::Durable, 0, 0, &incomplete_commands(case));
        match (&rust, &k) {
            (Err(a), Err(b)) if a == b && fits => {
                best.insert(format!("panic {a} {case}"), v);
            }
            _ => panic!("incomplete {case}: Rust {rust:?}, K {k:?}"),
        }
    }
    println!("// {runs} perturbed runs gave {} outcomes", best.len());
    for (i, (key, v)) in best.iter().enumerate() {
        println!("// {key}\npub fn test_explore_p{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn explore_transcript(b\"{}\")", encoded(v));
    }
}
