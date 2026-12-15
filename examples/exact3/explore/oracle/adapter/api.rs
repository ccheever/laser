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
    let mut m = vec![0; 4096 + input.len() * 6];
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
    loop {
        let request = k::explore_next(&mut m, &mut words, &mut scratch, len)
            .unwrap_or_else(|e| panic!("K {e:?} at {:?}", &m[..46]));
        len = 0;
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
        let reply = serve(factory, &mut slots, &mut images, &m, request);
        let p = m[0] as usize;
        len = u32::try_from(reply.len()).unwrap();
        if p + reply.len() > m.len() {
            m.resize((p + reply.len()) * 2, 0)
        }
        m[p..p + reply.len()].copy_from_slice(&reply);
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
        let n = k::explore_detail(&mut bytes, m[8] as u32).unwrap() as usize;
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
