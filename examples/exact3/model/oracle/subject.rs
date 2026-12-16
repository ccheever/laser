// Test-only decoder of the K observation envelope. No transition logic.
use exact_model::fixtures::Fixture;
use exact_model::*;
use std::str::FromStr;
include!(concat!(env!("S"), "/abi/model.rs"));
mod search {
    include!(concat!(env!("S"), "/ref/explore/src/search.rs"));
}
fn read<T: FromStr>(t: &mut std::str::SplitWhitespace<'_>) -> T {
    t.next().unwrap().parse().ok().unwrap()
}
fn intent(t: &mut std::str::SplitWhitespace<'_>) -> Intent {
    let owner = read(t);
    let kind = match t.next().unwrap() {
        "one" => Kind::OneShot,
        "stream" => Kind::Subscription,
        "recover" => Kind::Durable(Recovery::Idempotent),
        "unknown" => Kind::Durable(Recovery::Unknown),
        _ => panic!(),
    };
    let handler = read(t);
    let order = t.next().unwrap();
    let k = read(t);
    let ordering = match order {
        "independent" if k == 0 => Ordering::Independent,
        "read" => Ordering::Read(k),
        "send" => Ordering::Send(k),
        _ => panic!(),
    };
    let source = Source {
        file: read(t),
        start: read(t),
        end: read(t),
    };
    Intent {
        owner,
        kind,
        handler,
        ordering,
        source,
    }
}
fn work(t: &mut std::str::SplitWhitespace<'_>) -> Work {
    let ticket = read(t);
    let session = read(t);
    let generation = read(t);
    let operation = read(t);
    let intent = intent(t);
    let identity = CapabilityInfo {
        ticket,
        session,
        generation,
        owner: intent.owner,
        kind: intent.kind,
    };
    Work {
        identity,
        intent,
        operation,
    }
}
fn flag(t: &mut std::str::SplitWhitespace<'_>) -> bool {
    match read::<u32>(t) {
        0 => false,
        1 => true,
        _ => panic!(),
    }
}
fn observation(s: &str) -> Observation {
    let (header, s) = s.split_once('\n').unwrap();
    let mut t = header.split_whitespace();
    let session = read(&mut t);
    let generation = read(&mut t);
    let ended = flag(&mut t);
    let suspended = flag(&mut t);
    let revision = read(&mut t);
    let refuse_next = flag(&mut t);
    assert!(t.next().is_none());
    let (pairs, s) = s.split_once('\n').unwrap();
    let mut state = State::new();
    let mut t = pairs.split_whitespace();
    while let Some(k) = t.next() {
        assert!(state.insert(k.parse().unwrap(), read(&mut t)).is_none());
    }
    let (data, s) = s.split_once("exact-requests 2").unwrap();
    let mut t = data.split_whitespace();
    let owners = (0..read::<usize>(&mut t))
        .map(|_| {
            let id = read(&mut t);
            let parent = read(&mut t);
            let kind = [
                OwnerKind::Session,
                OwnerKind::Visit,
                OwnerKind::Component,
                OwnerKind::Argument,
            ][read::<usize>(&mut t)];
            let key = read(&mut t);
            let life = [
                Life::Active,
                Life::HiddenKept,
                Life::HiddenPaused,
                Life::Inactive,
                Life::Retired,
            ][read::<usize>(&mut t)];
            Owner {
                id,
                parent: (id != 0).then_some(parent),
                kind,
                key,
                life,
            }
        })
        .collect();
    let capabilities = (0..read::<usize>(&mut t))
        .map(|_| {
            let work = work(&mut t);
            let k = read::<u32>(&mut t);
            let next = read(&mut t);
            let status = match k {
                0 => Status::Pending { next },
                1 if next == 0 => Status::Consumed,
                2 if next == 0 => Status::Cancelled,
                _ => panic!(),
            };
            CapabilityView {
                work,
                status,
                transport_pending: flag(&mut t),
            }
        })
        .collect();
    let outbox = (0..read::<usize>(&mut t)).map(|_| work(&mut t)).collect();
    let held = (0..read::<usize>(&mut t))
        .map(|_| HeldWork {
            operation: read(&mut t),
            intent: intent(&mut t),
        })
        .collect();
    let queued = (0..read::<usize>(&mut t))
        .map(|_| (read(&mut t), read(&mut t)))
        .collect();
    assert!(t.next().is_none());
    let requests = parse_requests(&format!("exact-requests 2\n{}", s.trim())).unwrap();
    Observation {
        session,
        generation,
        ended,
        suspended,
        state,
        revision,
        owners,
        capabilities,
        outbox,
        requests,
        held,
        queued,
        refuse_next,
    }
}
// Clamp the final doubling to the largest representable ABI slice.
// The caller only requests a retry after K reports insufficient space.
pub(crate) fn grow_loan(n: usize) -> usize {
    let next = n.saturating_mul(2).min(u32::MAX as usize);
    assert!(next > n, "loan exceeds the u32 slice ABI");
    next
}
fn run(data: &str, mode: u32, press: u32, session: u64) -> String {
    let mut mem = vec![0; 16384];
    let mut dst = vec![0; 8192];
    loop {
        let r = model_run(&mut mem, data.as_bytes(), &mut dst, mode, session, press)
            .unwrap_or_else(|e| panic!("{e:?} {data}"));
        if r >> 32 == 1 {
            let next = grow_loan(mem.len());
            mem.resize(next, 0);
            dst.resize(next, 0);
            continue;
        }
        let bytes = &dst[..r as u32 as usize];
        let s = std::str::from_utf8(bytes).unwrap();
        assert_eq!(r >> 32, 0, "{s} {data}");
        return s.to_owned();
    }
}
struct Subject {
    schedule: Schedule,
    session: u64,
    mode: u32,
    observation: Observation,
    records: Vec<Record>,
    reference: Option<Model<Fixture>>,
}
impl Subject {
    fn new(app: Fixture, press: PressMode, session: u64, fault: u32) -> Self {
        let schedule = Schedule {
            scenario: app as u16,
            seed: 7,
            commands: vec![],
        };
        let reference = Model::new(app, session, press);
        let initial = observation(&run(&schedule.to_text(), 11, press as u32, session));
        assert_eq!(initial, reference.observe());
        Self {
            schedule,
            session,
            mode: press as u32 + 2 * fault,
            observation: initial,
            records: Vec::new(),
            reference: (fault == 0).then_some(reference),
        }
    }
    fn run(&self, mode: u32) -> String {
        run(&self.schedule.to_text(), mode, self.mode, self.session)
    }
}
impl DoorSubject for Subject {
    fn step(&mut self, c: Command) -> Response {
        self.schedule.commands.push(c.clone());
        let output = self.run(7);
        let (snapshots, trace) = output.split_once("---\n").unwrap();
        let mut obs = snapshots.trim_end().rsplit("\n\n");
        self.observation = observation(obs.next().unwrap());
        self.records = parse_trace(trace).unwrap_or_else(|e| panic!("{e} {trace}"));
        let r = self.records.last().unwrap().clone();
        let mut waited = r
            .waited
            .iter()
            .rev()
            .map(|w| Response {
                verdict: w.verdict,
                records: vec![w.clone()],
                observation: observation(obs.next().unwrap()),
                waited: vec![],
            })
            .collect::<Vec<_>>();
        waited.reverse();
        let result = Response {
            verdict: r.verdict,
            records: vec![r],
            observation: self.observe(),
            waited,
        };
        if let Some(reference) = &mut self.reference {
            let expected = reference.step(c);
            assert_eq!(result, expected, "{}", self.schedule.to_text());
            assert_eq!(trace, trace_text(&reference.records()));
        }
        result
    }
    fn observe(&self) -> Observation {
        self.observation.clone()
    }
    fn records(&self) -> Vec<Record> {
        self.records.clone()
    }
    fn state_key(&self) -> Vec<u8> {
        self.run(9).into_bytes()
    }
}
