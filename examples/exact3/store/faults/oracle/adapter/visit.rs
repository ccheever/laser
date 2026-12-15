// Subject objects and public Crash values stay on the Rust side. Handles
// are indexed by the level requested by sf_advance. No Rust traversal.
use crate::*;

struct Prefixes {
    prefixes: Vec<Rows>,
    flushed: Vec<usize>,
}
type Trace = Vec<(usize, Option<Call>, Crash)>;

// With ADVANCE_LOG set, each drive appends its sf_advance transcript there
// (oracle/advance.sh): the frame words the host sets, every answer with the
// request K made of it, and the final frame. oracle/advance_replay.rs replays
// them against K with no Rust tree. Nothing here decides anything.
struct AdvanceLog(Option<Vec<u8>>, u32);
static ADVANCE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
impl AdvanceLog {
    fn new(r: &[u64; 55]) -> Self {
        let on = std::env::var_os("ADVANCE_LOG").is_some();
        AdvanceLog(on.then(|| [r[37], r[54]].iter().flat_map(|x| x.to_le_bytes()).collect()), 0)
    }
    fn call(&mut self, a: &[u64; 8], op: u32) {
        if let Some(b) = &mut self.0 {
            b.extend(a.iter().flat_map(|x| x.to_le_bytes()));
            b.extend(op.to_le_bytes());
            self.1 += 1;
        }
    }
    fn finish(&mut self, r: &[u64; 55]) {
        use std::io::Write;
        if let Some(b) = self.0.take() {
            let mut record = self.1.to_le_bytes().to_vec();
            record.extend(b);
            record.extend(r.iter().flat_map(|x| x.to_le_bytes()));
            let _guard = ADVANCE_LOCK.lock().unwrap();
            let path = std::env::var_os("ADVANCE_LOG").unwrap();
            let mut f = std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap();
            f.write_all(&record).unwrap();
        }
    }
}
type Images = Vec<(Image, String)>;

fn call_id(c: Call) -> u64 {
    match c {
        Call::Write => 3,
        Call::Truncate => 4,
        Call::Flush => 5,
        Call::InsideFlush => 6,
    }
}
fn payload(step: &Step) -> [u64; 8] {
    let mut v = [0; 8];
    let strict = |d: &Durability| matches!(d, Durability::Strict) as u64;
    match step {
        Step::Commit(d, _) => v[1] = strict(d),
        Step::Refuse(c, d, _) => {
            v[0] = 1;
            v[1] = strict(d);
            v[2] = call_id(*c);
        }
        Step::Takeover(epoch) => {
            v[0] = 2;
            v[3] = *epoch;
        }
        Step::Stale(d, _) => {
            v[0] = 3;
            v[1] = strict(d);
        }
        Step::Corrupt {
            commit,
            offset,
            must_refuse,
            ..
        } => {
            v[0] = 4;
            v[1] = *must_refuse as u64;
            v[4] = *commit as u64;
            v[5] = *offset;
        }
        Step::CorruptAfterFlush {
            commit,
            offset,
            witness,
            ..
        } => {
            v[0] = 5;
            v[4] = *commit as u64;
            v[5] = *offset;
            v[6] = witness.start as u64;
            v[7] = witness.end as u64;
        }
    }
    v
}
fn open_code<S>(s: &Result<S, OpenError>) -> u64 {
    match s {
        Ok(_) => 0,
        Err(OpenError::CannotRecover) => 1,
        Err(OpenError::File(Refusal::NoSpace) | OpenError::Repair(Refusal::NoSpace)) => 2,
        _ => 3,
    }
}
fn text(cap: usize, emit: impl FnOnce(&mut [u8]) -> u32) -> String {
    let mut b = vec![0; cap];
    let n = emit(&mut b) as usize;
    assert!(n <= b.len());
    b.truncate(n);
    String::from_utf8(b).unwrap()
}
fn route(r: &[u64], l: usize, paths: &[String], points: &[String], kind: u32) -> String {
    let d = if l == 3 { r[49] as usize } else { l };
    text(128 + points[1].len() + paths[1].len(), |b| {
        kcuts::sf_route(
            u32::try_from(d).unwrap(),
            r[1],
            r[19 + d],
            kind,
            l == 3,
            points[1].as_bytes(),
            paths[1].as_bytes(),
            b,
        )
        .unwrap()
    })
}
fn remember(storage: &mut Vec<u8>, img: &Image) -> bool {
    let mut v = Vec::new();
    for (id, b) in img {
        v.extend(id.to_le_bytes());
        v.extend((u32::try_from(b.len()).unwrap()).to_le_bytes());
        v.extend_from_slice(b);
    }
    let used = storage.len();
    storage.resize(used + 4 + v.len(), 0);
    let end = kcuts::sf_remember(&v, used.try_into().unwrap(), storage).unwrap() as usize;
    assert!(end <= storage.len());
    storage.truncate(end);
    end != used
}
fn reset<T: Default, const N: usize>() -> [T; N] {
    std::array::from_fn(|_| T::default())
}
fn tail_call(files: &Files) -> u64 {
    files
        .take_trace(false)
        .last()
        .map_or(u64::MAX, |p| p.0 as u64)
}
fn drive<S: Subject>(
    seed: u64,
    script: &[Step],
    limits: Limits,
    replay: Option<(&str, &str, &str)>,
) -> Result<Report, Finding> {
    let mut r = [0u64; 55];
    r[37] = replay.is_some() as u64;
    r[54] = script.len() as u64;
    let mut a = [0; 8];
    let mut log = AdvanceLog::new(&r);
    let mut first = None::<S>;
    let mut next = None::<S>;
    let mut opened = None::<S>;
    let mut repaired = None::<S>;
    let mut attempt = None::<S>;
    let mut stores: [Files; 4] = reset();
    let mut trace: [Trace; 3] = reset();
    let mut crashes: [Option<Crash>; 4] = reset();
    let mut images: [Images; 4] = reset();
    let mut points: [String; 4] = reset();
    let mut paths: [String; 4] = reset();
    let mut current: [Image; 4] = reset();
    let mut seen: [Vec<u8>; 2] = reset();
    let mut oracle = Prefixes {
        prefixes: vec![vec![]],
        flushed: vec![0],
    };
    let mut rows = Rows::new();
    let mut committed = Rows::new();
    let mut probe = Vec::new();
    let mut proof = Vec::new();
    loop {
        let op = kcuts::sf_advance(&mut r, &a).unwrap();
        log.call(&a, op);
        a = [0; 8];
        let args = kcuts::sf_subject_args(op, &r).unwrap();
        let l = r[12] as usize;
        let index = r[1] as usize;
        let step = || &script[index - 1];
        let epoch = r[50];
        match op {
            0 => break,
            1 => {
                stores[0].take_trace(true);
                let res = S::open(stores[0].clone(), r[2]);
                a[0] = open_code(&res);
                first = res.ok();
            }
            2 => a = payload(step()),
            3 => {
                let initial = first.as_mut().unwrap();
                let writer = if args & 1 != 0 {
                    initial
                } else {
                    next.as_mut().unwrap_or(initial)
                };
                let (d, e) = match step() {
                    Step::Commit(d, e) | Step::Stale(d, e) | Step::Refuse(_, d, e) => (*d, e),
                    _ => unreachable!(),
                };
                let edits = stores[0].edits();
                let before = (args & 2 != 0).then(|| writer.entries());
                if args & 4 != 0 {
                    let Step::Refuse(c, _, _) = step() else {
                        unreachable!()
                    };
                    stores[0].refuse_next(*c);
                }
                a[0] = writer.commit(d, e).is_ok() as u64;
                a[1] = stores[0].refusal_pending() as u64;
                a[2] = before.is_some_and(|b| writer.entries() != b) as u64;
                a[3] = (stores[0].edits() != edits) as u64;
            }
            4 => {
                let res = S::open(stores[0].clone(), r[51]);
                a[0] = open_code(&res);
                next = res.ok();
            }
            5 => match step() {
                Step::Commit(_, e) | Step::Refuse(_, _, e) => oracle.include(e),
                _ => unreachable!(),
            },
            6 | 15 => {
                let select = op == 6;
                rows = if select {
                    next.as_ref().unwrap().entries()
                } else {
                    opened.take().unwrap().entries()
                };
                let end = r[if select { 7 } else { 9 }] as usize;
                match oracle.select(&rows, end, select) {
                    Ok(i) => a[1] = i as u64,
                    Err(rule) => a[0] = rule as u64 + 1,
                }
            }
            7 => {
                let Step::CorruptAfterFlush { file, witness, .. } = step() else {
                    unreachable!()
                };
                if let Some(v) = stores[0].bytes(*file, witness.clone()) {
                    proof = v;
                    a[0] = 1;
                }
            }
            8 => {
                let (file, offset, bit) = match step() {
                    Step::Corrupt {
                        file, offset, bit, ..
                    }
                    | Step::CorruptAfterFlush {
                        file, offset, bit, ..
                    } => (*file, *offset, *bit),
                    _ => unreachable!(),
                };
                crashes[0] = stores[0].crash().flipped(file, offset, bit);
                a[0] = crashes[0].is_some() as u64;
            }
            9 => {
                trace[l] = stores[l].take_trace(false);
                a[0] = trace[l].len() as u64;
            }
            10 => {
                let (call, kind, c) = &trace[l][r[13 + l] as usize];
                crashes[l] = Some(c.clone());
                a[0] = *call as u64;
                a[1] = kind.map_or(0, call_id);
            }
            12 => {
                let d = if l == 3 { r[49] as usize } else { l };
                points[l] = route(&r, l, &paths, &points, u32::try_from(r[22 + d]).unwrap());
                if l == 0 && r[52] != 0 {
                    seen[0].clear();
                }
                let crash = crashes[l].as_ref().unwrap();
                images[l] = if let Some((site, outer, inner)) = replay {
                    let choice = if l == 0 {
                        kcuts::sf_bytes_equal(points[0].as_bytes(), site.as_bytes())
                            .unwrap()
                            .then_some(outer)
                    } else {
                        let end = kcuts::sf_branch(inner.as_bytes(), points[l].as_bytes()).unwrap();
                        (end != u32::MAX).then(|| &inner[points[l].len() + 1..end as usize])
                    };
                    choice
                        .and_then(|p| crash.resolve(p).map(|img| (img, p.to_owned())))
                        .into_iter()
                        .collect()
                } else {
                    let base = kcuts::sf_seed(seed, points[0].as_bytes()).unwrap();
                    let key = if l == 0 {
                        base
                    } else {
                        kcuts::sf_seed(base, points[l].as_bytes()).unwrap()
                    };
                    let states = crash.states(key, limits.exhaustive, limits.samples);
                    a[1] = states.exhaustive as u64;
                    states.images.into_iter().collect()
                };
                a[0] = images[l].len() as u64;
            }
            13 => {
                let (img, path) = &images[l][r[25 + l] as usize];
                paths[l] = path.clone();
                current[l] = img.clone();
                a[0] = (args & 8 == 0 || remember(&mut seen[l], img)) as u64;
            }
            14 => {
                stores[1] = Files::from_image(current[0].clone());
                stores[1].take_trace(false);
                if args & 16 != 0 {
                    let Step::CorruptAfterFlush { file, witness, .. } = step() else {
                        unreachable!()
                    };
                    if let Some(v) = current[0].get(file).and_then(|b| b.get(witness.clone())) {
                        a[2] = kcuts::sf_bytes_equal(v, &proof).unwrap() as u64;
                    }
                }
                let res = S::open(stores[1].clone(), epoch);
                a[0] = open_code(&res);
                opened = res.ok();
                if opened.is_none() {
                    a[1] = stores[1].edits() as u64;
                }
            }
            16 => {
                let mut keys = Vec::new();
                for (k, _) in &rows {
                    keys.extend((u32::try_from(k.len()).unwrap()).to_le_bytes());
                    keys.extend_from_slice(k);
                }
                let key = kcuts::sf_probe_key(&keys).unwrap().to_le_bytes().to_vec();
                probe = vec![Edit::Put(key, vec![1])];
                let mut p = Prefixes {
                    prefixes: vec![rows.clone()],
                    flushed: vec![],
                };
                p.include(&probe);
                committed = p.prefixes.pop().unwrap();
                seen[1].clear();
            }
            17 => {
                stores[3] = Files::from_image(current[0].clone());
                stores[3].take_trace(false);
                stores[3].fail_at(r[20] as usize, Refusal::NoSpace);
                a[0] = open_code(&S::open(stores[3].clone(), epoch));
                a[1] = tail_call(&stores[3]);
            }
            18 => {
                stores[3] = Files::from_image(current[1].clone());
                let res = S::open(stores[3].clone(), epoch);
                a[0] = open_code(&res);
                attempt = res.ok();
            }
            19 => {
                stores[2] = Files::from_image(current[1].clone());
                let res = S::open(stores[2].clone(), epoch);
                a[0] = open_code(&res);
                repaired = res.ok();
                a[1] = repaired.as_ref().is_some_and(|s| s.entries() == rows) as u64;
            }
            20 => {
                stores[2].take_trace(false);
                let store = repaired.as_mut().unwrap();
                a[0] = store.commit(Durability::Strict, &probe).is_ok() as u64;
                if a[0] != 0 {
                    a[1] = (store.entries() == committed) as u64;
                }
            }
            21 => {
                if let Ok(s) = S::open(Files::from_image(current[l].clone()), epoch) {
                    let actual = s.entries();
                    a[0] = 1;
                    a[1] = (actual == rows) as u64;
                    a[2] = (actual == committed) as u64;
                }
            }
            22 => crashes[l] = Some(stores[l].crash()),
            23 => {
                oracle.prefixes.truncate(r[7] as usize);
                oracle.flushed.push(r[8] as usize);
            }
            24 => {
                let writer = attempt.as_mut().unwrap();
                stores[3].take_trace(false);
                stores[3].fail_at(r[21] as usize, Refusal::NoSpace);
                a[0] = match writer.commit(Durability::Strict, &probe) {
                    Err(Refusal::NoSpace) => 2,
                    Err(_) => 3,
                    Ok(()) => 0,
                };
                if a[0] == 2 {
                    a[2] = (writer.entries() == rows) as u64;
                }
                a[1] = tail_call(&stores[3]);
            }
            _ => panic!("invalid request {op} at {r:?}"),
        }
    }
    log.finish(&r);
    let coverage = |i: usize| Coverage {
        exhaustive: (r[i] as usize, r[i + 1] as usize),
        sampled: (r[i + 2] as usize, r[i + 3] as usize),
    };
    let report = Report {
        script: coverage(38),
        recovery: coverage(42),
        ..Report::default()
    }
    .totals();
    let rule = match r[46] {
        0 => return Ok(report),
        1 => Rule::Strict,
        2 => Rule::WholePrefix,
        3 => Rule::Refusal,
        4 => Rule::Fence,
        5 => Rule::Input,
        _ => unreachable!(),
    };
    let l = r[12] as usize;
    let point = match r[53] {
        0 => points[0].clone(),
        1 => "setup".into(),
        k => route(&r, 0, &paths, &points, u32::try_from(k).unwrap() + 5),
    };
    let choices = if r[53] != 0 {
        "-".to_owned()
    } else {
        if r[47] == 1 {
            points[3] = route(&r, 3, &paths, &points, u32::try_from(r[22 + r[49] as usize]).unwrap());
        }
        text(paths[0].len() + points[l].len() + paths[l].len() + 2, |b| {
            kcuts::sf_choices(
                paths[0].as_bytes(),
                points[l].as_bytes(),
                paths[l].as_bytes(),
                r[47] != 0,
                r[47] == 2,
                b,
            )
            .unwrap()
        })
    };
    let line = text(96 + point.len() + choices.len(), |b| {
        kcuts::sf_finding(seed, point.as_bytes(), choices.as_bytes(), rule as u32, b).unwrap()
    });
    Err(Finding { line, rule, report })
}

pub fn explore<S: Subject>(seed: u64, script: &[Step], limits: Limits) -> Result<Report, Finding> {
    drive::<S>(seed, script, limits, None)
}
pub fn replay<S: Subject>(script: &[Step], line: &str) -> Option<Finding> {
    let mut fields = [0; 6];
    let mut seed = [0];
    if !kcuts::sf_replay(line.as_bytes(), &mut fields, &mut seed).unwrap() {
        return None;
    }
    let [a, b, c, d, e, f] = fields.map(|x| x as usize);
    drive::<S>(
        seed[0],
        script,
        Limits {
            exhaustive: 0,
            samples: 0,
        },
        Some((&line[a..b], &line[c..d], &line[e..f])),
    )
    .err()
    .filter(|failure| kcuts::sf_bytes_equal(failure.line.as_bytes(), line.as_bytes()).unwrap())
}
