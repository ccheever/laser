#[path = "pack.rs"]
mod pack;
#[allow(unused_imports)]
mod k {
    include!(env!("K_BINDINGS"));
}
include!("serve.rs");
pub fn alphabet(o: &Observation, app: Fixture) -> Vec<Command> {
    let obs = pack::observation(o);
    let mut dst = vec![0; 256];
    loop {
        let n = k::explore_alphabet(&obs, 0, app as u32, &mut dst).unwrap() as usize;
        if n <= dst.len() {
            return dst[..n].chunks_exact(6).map(|w| unpack(w, &[])).collect();
        }
        dst.resize(n, 0)
    }
}
fn grow(current: usize, needed: usize) -> usize {
    let n = u32::try_from(needed).expect("explorer region exceeds K slice limit");
    (current * 2).min(u32::MAX as usize).max(n as usize)
}
fn drive<S: DoorSubject>(
    factory: &impl Fn(PressMode) -> S,
    mode: u64,
    scenario: u16,
    seed: u64,
    limit: usize,
    input: &[Command],
    failure: Option<Failure>,
) -> Exploration {
    let mut images = vec![];
    let initial = input.len().checked_mul(6).and_then(|n| n.checked_add(4096))
        .and_then(|n| u32::try_from(n).ok()).expect("schedule exceeds K slice limit");
    let mut m = vec![0; initial as usize];
    m[2] = scenario as u64;
    m[3] = seed;
    m[4] = limit as u64;
    m[9] = mode;
    m[10] = 128;
    m[11] = input.len() as _;
    m[0] = 128 + m[11] * 6;
    if let Some(f) = &failure {
        m[8] = (f.law as u64 + 1) * 100;
    }
    for (row, c) in m[128..].chunks_exact_mut(6).zip(input) {
        row.copy_from_slice(&encode(c, &mut images));
    }
    let mut slots = [None, None, None];
    let mut scratch = vec![0; 8192];
    let mut words = vec![0; 512];
    let mut len = 0;
    // Optional transcript of the K/subject dialogue for the K replay
    // vectors (oracle/faults.py). It only records; no decision reads it.
    let log = std::env::var_os("EXPLORE_TRANSCRIPTS");
    let mut v: Vec<u64> = vec![mode, scenario as u64, seed, limit as u64, input.len() as u64];
    if log.is_some() {
        v.extend(&m[128..128 + 6 * input.len()]);
    }
    loop {
        let request = k::explore_next(&mut m, &mut words, &mut scratch, len)
            .unwrap_or_else(|e| panic!("K {e:?} at {:?}", &m[..46]));
        len = 0;
        match request {
            0 => break,
            93 => panic!("explorer region exceeds K slice limit"),
            94 => panic!("no entry found for key"),
            95 => panic!("restored request"),
            98 => {
                m.resize(grow(m.len(), m.len() + 1), 0);
                continue;
            }
            97 => {
                scratch.resize(grow(scratch.len(), scratch.len() + 1), 0);
                continue;
            }
            96 => {
                words.resize(grow(words.len(), words.len() + 1), 0);
                continue;
            }
            _ => {}
        }
        let reply = serve(factory, &mut slots, &mut images, &m, request);
        let p = m[0] as usize;
        if log.is_some() {
            let a = m[13] as usize;
            v.extend([request as u64, m[12], m[14]]);
            v.extend(&m[a..a + 6 * m[14] as usize]);
            v.push(reply.len() as u64);
            v.extend(&reply);
        }
        len = u32::try_from(reply.len()).unwrap();
        if p + reply.len() > m.len() {
            m.resize(grow(m.len(), p + reply.len()), 0)
        }
        m[p..p + reply.len()].copy_from_slice(&reply);
    }
    if let Some(path) = &log {
        // The K replay uses fixed regions of 65,536, 16,384 and 1,024 words
        // and starts with no preset issue.
        if failure.is_none() && m.len() <= 65536 && scratch.len() <= 16384 && words.len() <= 1024 {
            v.extend([0, m[5], m[6], m[7], m[8], m[11]]);
            let a = m[10] as usize;
            v.extend(&m[a..a + 6 * m[11] as usize]);
            let line: Vec<String> = v.iter().map(|x| x.to_string()).collect();
            use std::io::Write;
            let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
            writeln!(f, "{}", line.join(" ")).unwrap();
        }
    }
    let detail = (m[8] % 100) as usize;
    let failure = if m[8] == 0 {
        None
    } else if detail == 0 {
        failure
    } else {
        let start = m[10] as usize;
        let commands = m[start..start + 6 * m[11] as usize]
            .chunks_exact(6)
            .map(|row| unpack(row, &images))
            .collect();
        let mut bytes = [0; 256];
        let n = k::explore_detail(&mut bytes, u32::try_from(m[8]).unwrap()).unwrap() as usize;
        assert!(n > 0 && n <= bytes.len(), "missing K diagnostic {}", m[8]);
        let text = std::str::from_utf8(&bytes[..n]).unwrap();
        Some(Failure {
            law: LAWS[m[8] as usize / 100 - 1],
            detail: text.into(),
            schedule: Schedule {
                scenario,
                seed,
                commands,
            },
        })
    };
    Exploration {
        states: m[5] as _,
        transitions: m[6] as _,
        bound: m[7] as _,
        failure,
    }
}
pub fn replay<S: DoorSubject>(
    factory: &impl Fn(PressMode) -> S,
    schedule: &Schedule,
) -> Option<Failure> {
    drive(
        factory,
        0,
        schedule.scenario,
        schedule.seed,
        0,
        &schedule.commands,
        None,
    )
    .failure
}
pub fn shrink<S: DoorSubject>(factory: &impl Fn(PressMode) -> S, failure: Failure) -> Failure {
    let s = &failure.schedule;
    drive(
        factory,
        3,
        s.scenario,
        s.seed,
        0,
        &s.commands,
        Some(failure.clone()),
    )
    .failure
    .unwrap()
}
pub fn exhaustive<S: DoorSubject>(
    factory: &impl Fn(PressMode) -> S,
    app: Fixture,
    bound: usize,
) -> Exploration {
    drive(factory, 1, app as u16, 0, bound, &[], None)
}
pub fn random<S: DoorSubject>(
    factory: &impl Fn(PressMode) -> S,
    app: Fixture,
    seed: u64,
    steps: usize,
) -> Exploration {
    drive(factory, 2, app as u16, seed, steps, &[], None)
}
