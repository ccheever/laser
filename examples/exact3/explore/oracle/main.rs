use exact_model::{fixtures::Fixture, *};
#[path = "adapter/pack.rs"]
mod pack;
fn encoded(v: &[u64]) -> String {
    let mut out = String::new();
    for &n in v {
        let mut x = n;
        while x >= 128 {
            out += &format!("\\x{:02x}", (x as u8) | 128);
            x >>= 7;
        }
        out += &format!("\\x{x:02x}");
    }
    out
}
mod perturb;
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(|a| a == "rust") == Some(true) {
        return perturb::rust_child(&args[1..]);
    }
    suite();
    diagnostics();
    cli_cases();
    let mut seed = 11u64;
    for app in Fixture::ALL {
        let mut m = app.model();
        for c in app.setup() {
            m.step(c);
        }
        for i in 0..3 {
            let mut o = m.observe();
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            if i == 1 {
                o.session = u64::MAX;
                o.owners.reverse();
            }
            if i == 2 {
                o.owners.push(Owner {
                    id: seed,
                    parent: Some(2),
                    kind: OwnerKind::Argument,
                    key: 99,
                    life: Life::Active,
                });
            }
            let words: Vec<_> = exact_explore::alphabet(&o, app)
                .iter()
                .flat_map(pack::pack)
                .collect();
            println!("pub fn test_explore_alpha_{}_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn explore_vector(app: {}, data: b\"{}\", expected: b\"{}\")",app as u16,app as u16,encoded(&pack::observation(&o)),encoded(&words));
        }
    }    perturb::perturbed();
}

#[allow(unused_imports)]
mod k {
    include!(env!("K_BINDINGS"));
}
include!("adapter/serve.rs");
include!(env!("WIRE_DOOR"));

struct Broken(Model<Fixture>);
impl DoorSubject for Broken {
    fn observe(&self) -> Observation {
        self.0.observe()
    }
    fn records(&self) -> Vec<Record> {
        self.0.records()
    }
    fn state_key(&self) -> Vec<u8> {
        self.0.state_key()
    }
    fn step(&mut self, c: Command) -> Response {
        let mut r = self.0.step(c.clone());
        if c == Command::Delay {
            r.records.clear();
        }
        r
    }
}
fn record<S: DoorSubject>(
    label: &str,
    factory: &impl Fn(PressMode) -> S,
    mode: u64,
    app: Fixture,
    seed: u64,
    limit: usize,
    input: Vec<Command>,
) {
    let schedule = Schedule {
        scenario: app as u16,
        commands: input,
        seed,
    };
    let mut images = vec![];
    let mut expected = (0, 0, 0);
    let failure = match mode {
        0 => exact_explore::replay(factory, &schedule),
        1 | 2 => {
            let e = if mode == 1 {
                exact_explore::exhaustive(factory, app, limit)
            } else {
                exact_explore::random(factory, app, seed, limit)
            };
            expected = (e.states, e.transitions, e.bound);
            e.failure
        }
        _ => unreachable!(),
    };
    let mut v = vec![
        mode,
        app as u64,
        seed,
        limit as _,
        schedule.commands.len() as _,
    ];
    for c in &schedule.commands {
        v.extend(encode(c, &mut images))
    }
    let mut m = vec![0u64; 4096];
    m[0] = 128 + (v.len() as u64 - 5);
    m[2] = app as _;
    m[3] = seed;
    m[4] = limit as _;
    m[9] = mode;
    m[10] = 128;
    m[11] = v[4];
    m[128..128 + v.len() - 5].copy_from_slice(&v[5..]);
    let mut scratch = vec![0; 16384];
    let mut words = vec![0; 1024];
    let mut slots = [None, None, None];
    let mut len = 0;
    let mut steps = 0;
    loop {
        steps += 1;
        assert!(steps < 1000000);
        let request = k::explore_next(&mut m, &mut words, &mut scratch, len)
            .unwrap_or_else(|e| panic!("{label} {e:?} {:?}", &m[..46]));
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
    assert_eq!(
        (m[5] as usize, m[6] as usize, m[7] as usize),
        expected,
        "{label} issue {} n {}",
        m[8],
        m[11]
    );
    let issue = if let Some(f) = failure {
        let n = f.schedule.commands.len();
        assert_eq!(n, m[11] as _);
        for (i, c) in f.schedule.commands.iter().enumerate() {
            let p = m[10] as usize + 6 * i;
            assert_eq!(c, &unpack(&m[p..p + 6], &images));
        }
        assert_eq!(f.detail, "The wait chain differs from the turn record.");
        (f.law as u64 + 1) * 100 + 2
    } else {
        0
    };
    assert_eq!(m[8], issue, "{label} n {}", m[11]);
    if label.is_empty() {
        return;
    }
    v.extend([
        0,
        expected.0 as _,
        expected.1 as _,
        expected.2 as _,
        issue,
        m[11],
    ]);
    let a = m[10] as usize;
    v.extend(&m[a..a + 6 * m[11] as usize]);
    println!("pub fn test_explore_{label}() -> bool:\n\tfacets no_gc, fuel\n\treturn explore_transcript(b\"{}\")",encoded(&v));
}
fn suite() {
    let golden = Schedule::from_text(include_str!(env!("GOLDEN"))).unwrap();
    record(
        "golden",
        &|mode| WireDoor(Model::new(Fixture::MutationRefetch, 100, mode)),
        0,
        Fixture::MutationRefetch,
        golden.seed,
        0,
        golden.commands,
    );
    let app = Fixture::Overlap;
    record(
        "overlap",
        &|mode| Model::new(app, 100, mode),
        1,
        app,
        0,
        1,
        vec![],
    );
    let app = Fixture::Counter;
    record(
        "fault",
        &|mode| Broken(Model::new(app, 100, mode)),
        1,
        app,
        0,
        1,
        vec![],
    );
    let mut cmds = app.setup();
    cmds.extend([
        Command::Call {
            call: Call::Posted,
            owner: 3,
            action: 0,
        },
        Command::Call {
            call: Call::Sync(SyncCall::Press),
            owner: 3,
            action: 0,
        },
    ]);
    record(
        "press",
        &|mode| Model::new(app, 100, mode),
        0,
        app,
        0,
        0,
        cmds,
    );
    let app = Fixture::Subscription;
    record(
        "random",
        &|mode| Model::new(app, 100, mode),
        2,
        app,
        0,
        6,
        vec![],
    );
    for app in Fixture::ALL {
        let factory = |mode| Model::new(app, 100, mode);
        record("", &factory, 1, app, 0, 1, vec![]);
        record("", &factory, 2, app, 4660, 80, vec![]);
    }
}

mod cli {
    include!(env!("ORIGINAL_CLI"));
    pub fn verdict(args: Vec<String>) -> (String, u8) {
        run(args).unwrap_or_else(|e| {
            (
                format!("{{\"verdict\":\"error\",\"fix\":{}}}", quote(&e)),
                2,
            )
        })
    }
}
fn byte_literal(input: &[u8]) -> String {
    input.iter().map(|x| format!("\\x{x:02x}")).collect()
}
fn cli_cases() {
    let cases = &[
        "",
        "replay",
        "model --steps",
        "model --bound -1",
        "model --seed 18446744073709551616",
        "model --bad",
        "model --bound 0 --seed +9 --steps 0",
        "replay file",
        "replay malformed",
        "replay unknown",
        "replay invalid-number",
        "replay missing",
        "replay invalid-utf8",
    ];
    for (i, case) in cases.iter().enumerate() {
        let args: Vec<_> = case.split_whitespace().map(str::to_owned).collect();
        let mut command = args.clone();
        let raw: Vec<_> = args
            .into_iter()
            .flat_map(|s| s.into_bytes().into_iter().chain([0]))
            .collect();
        if *case == "replay file" {
            command[1] = env!("GOLDEN").into()
        }
        let bad: Option<&[u8]> = match *case {
            "replay malformed" => Some(b"not a schedule\n"),
            "replay unknown" => Some(b"exact-schedule 2 10 1\n"),
            "replay invalid-number" => Some(b"exact-schedule 2 0 0\ndrop -1\n"),
            "replay invalid-utf8" => Some(b"\xff"),
            _ => None,
        };
        let path = std::path::Path::new(env!("TMPDIR")).join(format!("case-{i}.schedule"));
        if bad.is_some() || *case == "replay missing" {
            if let Some(bytes) = bad {
                std::fs::write(&path, bytes).unwrap();
            }
            command[1] = path.display().to_string();
        }
        let (json, status) = cli::verdict(command);
        println!("pub fn test_explore_cli_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar m: FixedArray[u64, 2048]=fixed_new()\n\tvar q: FixedArray[u64, 14]=fixed_new()");
        let call = |data: &[u8], code| {
            println!("\tif explore_cli(edit m: m.as_mut_slice(), edit q: q.as_mut_slice(), input: b\"{}\")!={code}: return false",byte_literal(data))
        };
        if *case == "replay file" {
            call(&raw, 3);
            call(include_bytes!(env!("GOLDEN")), 4);
            call(&[], 0);
        } else if bad.is_some() || *case == "replay missing" {
            call(&raw, 3);
            match std::fs::read_to_string(path) {
                Ok(s) => call(s.as_bytes(), 0),
                Err(e) => {
                    println!("\tq[8]=1");
                    call(e.to_string().as_bytes(), 0)
                }
            }
        } else if status == 0 {
            call(&raw, 1);
            for app in Fixture::ALL {
                for mode in [1, 2] {
                    let factory = |press| Model::new(app, 100, press);
                    let r = if mode == 1 {
                        exact_explore::exhaustive(&factory, app, 0)
                    } else {
                        exact_explore::random(&factory, app, 9, 0)
                    };
                    println!("\tif q[4]!={} or q[2]!=9 or q[1]!=0 or q[3]!=0: return false\n\tq[12]={}\n\tq[13]={}",app as u32,r.states,r.transitions);
                    call(
                        &[],
                        if mode == 1 {
                            2
                        } else if app == Fixture::DurableOrdered {
                            0
                        } else {
                            1
                        },
                    );
                }
            }
        } else {
            call(&raw, 0);
        }
        println!("\treturn q[8]=={status} and model_eq(m: m.as_slice(), s: model_span(a: as_u32(q[9]), b: as_u32(q[9]+q[10])), t: b\"{}\")",byte_literal(json.as_bytes()));
    }
}

// Differential data only. The K library has its own committed diagnostic table.
fn diagnostics() {
    let source = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/search.rs"));
    let mut messages: Vec<_> = source
        .lines()
        .filter_map(|line| {
            let (_, tail) = line.split_once('"')?;
            let (prefix, _) = tail.split_once(".\"")?;
            Some(format!("{prefix}."))
        })
        .collect();
    messages.push("The fixture's declared state slots must remain present.".into());
    messages.push(Fixture::from_id(10).unwrap_err());
    assert_eq!(messages.len(), 52);
    println!("pub fn test_explore_diagnostics() -> bool:\n\tfacets no_gc, fuel\n\tvar dst: FixedArray[u8, 256]=fixed_new()");
    for (i, item) in messages.iter().enumerate() {
        println!("\tif not ex_compare_error(edit dst: dst.as_mut_slice(), issue: {}, expected: b\"{}\"): return false",1701+i,byte_literal(item.as_bytes()));
    }
    println!("\treturn true");
}
