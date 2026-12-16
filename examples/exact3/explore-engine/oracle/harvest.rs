// Compiled in a child of the unmodified reference comparison module.
// Serialize observations and model replies, never a decision from K.
use super::*;
use crate::pack;
use std::fmt::Write as _;

const NAMES: [&str; 13] = [
    "p0",
    "p1",
    "p2",
    "visible",
    "divisor",
    "primary",
    "secondary",
    "again",
    "serial",
    "armed",
    "timerValue",
    "timerFailed",
    "timerRefuse",
];

fn put(buf: &mut Vec<u8>, words: &[u64]) {
    buf.extend((words.len() as u16).to_le_bytes());
    for &v in words {
        if v < 255 {
            buf.push(v as u8)
        } else {
            buf.push(255);
            buf.extend(v.to_le_bytes());
        }
    }
}
fn string(buf: &mut Vec<u8>, s: &str) {
    buf.extend((s.len() as u16).to_le_bytes());
    buf.extend(s.bytes());
}
fn literal(bytes: &[u8]) -> String {
    let mut s = String::new();
    for b in bytes {
        write!(s, "\\x{b:02x}").unwrap()
    }
    format!("b\"{s}\"")
}

fn expectations(app: Fixture, commands: &[Command], host: HostPolicy) -> Vec<u8> {
    let mut buf = vec![];
    let mut reference = FixtureOracle::new(app, host);
    for command in commands {
        let before = pack::observation(&reference.observed);
        let preview = reference.model.clone().step(command.clone());
        let verdicts: Vec<_> = preview
            .waited
            .iter()
            .map(|w| w.verdict as u64)
            .chain([preview.verdict as u64])
            .collect();
        put(&mut buf, &before);
        put(&mut buf, &pack::pack(command));
        put(&mut buf, &verdicts);
        match reference.try_step(command.clone()) {
            Err(reason) => {
                let tag = [
                    "the native task",
                    "oracle models",
                    "the fixture has no owner-pause",
                    "the posted comparison",
                    "the fixture has no reload",
                    "the fixture has no durable",
                    "Contract work",
                    "the fixture has one mounted",
                ]
                .iter()
                .position(|s| reason.lacks.starts_with(s))
                .unwrap();
                buf.push(1 + tag as u8);
                break;
            }
            Ok((response, expected)) => {
                buf.push(0);
                put(&mut buf, &pack::observation(&response.observation));
                put(&mut buf, &response.records.last().unwrap().released);
                buf.push(expected.verdict as u8);
                put(&mut buf, &[expected.deadline.unwrap_or_default()]);
                buf.push(expected.calls.len() as u8);
                for (target, source, args) in &expected.calls {
                    assert_eq!(*args, exact_plan::Value::list(vec![]).to_bytes());
                    let i = NAMES.iter().position(|&n| n == target).unwrap();
                    buf.push(
                        i as u8
                            + match source.as_str() {
                                "reply" => 0,
                                "mutate" => 16,
                                _ => unreachable!(),
                            },
                    );
                }
                let mut writes = expected.writes;
                for name in NAMES {
                    let values = writes.remove(name).unwrap_or_default();
                    assert!(values.len() <= 1);
                    string(&mut buf, values.first().map(String::as_str).unwrap_or(""));
                }
                assert!(writes.is_empty());
                string(&mut buf, &expected.content);
            }
        }
    }
    buf
}

fn gates(app: Fixture, h: &Harness, prefix: &[Command], i: usize, lifecycle: bool) {
    let mut e = if lifecycle {
        h.subject(PressMode::Posted)
    } else {
        h.subject_with(PressMode::Posted, crate::open)
    };
    for c in prefix {
        if e.try_step(c.clone()).is_err() {
            break;
        }
    }
    let before = e.observe();
    let mut data = vec![];
    put(&mut data, &pack::observation(&before));
    put(&mut data, &e.senders);
    data.push(e.queue.len() as u8);
    data.push(e.queue.iter().any(|x| x.2) as u8);
    let mut cmds = exact_explore::alphabet(&before, app);
    for s in [
        "life 3 HiddenPaused",
        "life 3 Inactive",
        "life 4 Inactive",
        "life 4 Active",
        "life 3 Active",
        "retire 3",
        "retire 4",
        "retire 2",
        "deliver 1 0 value 1",
        "drop 1",
        "refuse",
        "call Boot 3 0",
        "call Press 3 0",
        "call post 4 0",
        "foreign 101 1 0 value 1",
    ] {
        cmds.push(Command::from_text(s).unwrap());
    }
    cmds.push(Command::RestoreFrom(Box::new(
        Model::new(app, 100, PressMode::Posted).into_durable(),
    )));
    for cmd in cmds {
        put(&mut data, &pack::pack(&cmd));
        if matches!(cmd, Command::Life { .. } | Command::Retire(_)) && !e.senders.is_empty() {
            put(
                &mut data,
                &pack::observation(&e.model.clone().step(cmd.clone()).observation),
            );
        } else {
            put(&mut data, &[])
        }
        let expected = e.can_step(&cmd).err().map(|e| e.lacks).unwrap_or_default();
        string(&mut data, &expected);
    }
    println!(
        "pub fn test_ee_gate_{i}() -> bool:\n\treturn ee_gate_cases(app: {}, lifecycle: {lifecycle}, data: {})",
        app as u32,
        literal(&data)
    );
}
pub fn run() {
    let mut counter = FixtureOracle::new(Fixture::Counter, HostPolicy::Discard);
    for _ in 0..19 {
        counter.apply_action(4, &mut Default::default(), &mut vec![], &mut vec![]);
    }
    assert_eq!(counter.slot_i64("p0"), 2222222222222222222);
    if std::env::args().nth(1).as_deref() == Some("checked") {
        let mut writes = Default::default();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            counter.apply_action(4, &mut writes, &mut vec![], &mut vec![]);
        }));
        assert!(result.is_err());
        assert!(writes.is_empty());
        assert_eq!(counter.slot_i64("p0"), 2222222222222222222);
        println!("checked multiplication panicked before publication");
        return;
    }
    counter.apply_action(4, &mut Default::default(), &mut vec![], &mut vec![]);
    assert_eq!(counter.slot_i64("p0"), 3775478148512670606);
    let mut timer = FixtureOracle::new(Fixture::Timer, HostPolicy::Discard);
    for (serial, expected) in [(i64::MAX, i64::MIN), (-2, -1), (-1, 0)] {
        timer.serial = serial;
        timer.apply_action(0, &mut Default::default(), &mut vec![], &mut vec![]);
        assert_eq!(timer.slot_i64("serial"), expected);
    }
    channels();
    let mut rows = vec![];
    for app in Fixture::ALL {
        let p = Prepared::compile(app).unwrap();
        let h = Harness::new(&p).unwrap();
        let setup = app.setup();
        gates(app, &h, &setup, app as usize, true);
        for tail in [
            "call post 3 0\ndrain\ndeliver 1 0 value 4\ndeliver 2 1 value 3",
            "deliver 1 0 failed 503\ncall post 3 1\ndrain\ndrop 2",
            "refuse\ndeliver 1 0 value 1",
            "drop 1\nretire 3",
            "end\nrestore\ndeliver 1 0 value 1",
        ] {
            let mut commands = setup.clone();
            commands.extend(tail.lines().map(|s| Command::from_text(s).unwrap()));
            rows.push((
                app,
                commands,
                if tail.starts_with("end") {
                    HostPolicy::Keep
                } else {
                    HostPolicy::Discard
                },
            ));
        }
        let tails: &[(usize, &str)] = match app {
            Fixture::Counter => &[
                (10, "suspend"),
                (11, "refuse\ncall post 3 0"),
                (12, "call post 3 0"),
                (13, "end"),
                (14, ""),
            ],
            Fixture::RetiredReply => &[
                (15, "create 2 Argument 4"),
                (16, "suspend"),
                (17, "call post 3 0"),
                (18, "deliver 1 0 value 1\ncreate 2 Argument 4"),
            ],
            Fixture::Timer => &[(19, "call post 3 1"), (20, "suspend")],
            _ => &[],
        };
        for &(i, tail) in tails {
            let mut commands = setup.clone();
            commands.extend(tail.lines().map(|s| Command::from_text(s).unwrap()));
            gates(app, &h, &commands, i, i != 14);
        }
    }
    for (a, tail) in [
        (0, "call post 3 3\ncall post 3 4\ndrain\ndrain"),
        (0, "suspend"),
        (1, "life 3 HiddenPaused"),
        (1, "call Press 3 0"),
        (0, "reload"),
        (1, "create 2 Argument 4\ncall post 4 0"),
        (1, "retire 2"),
        (5, "life 3 Inactive\nlife 3 Active"),
        (5, "deliver 1 0 value -7"),
        (2, "deliver 1 0 value 11\ndeliver 2 0 value 7"),
        (4, "deliver 1 0 value 5"),
        (0, "call post 3 0\ncall Press 3 0"),
    ] {
        let app = Fixture::ALL[a];
        let mut v = app.setup();
        v.extend(tail.lines().map(|s| Command::from_text(s).unwrap()));
        rows.push((app, v, HostPolicy::Discard));
    }
    let app = Fixture::Counter;
    rows.push((
        app,
        vec![Command::RestoreFrom(Box::new(
            Model::new(app, 100, PressMode::Posted).into_durable(),
        ))],
        HostPolicy::Discard,
    ));
    let mut paths = vec![];
    for sub in ["regression", "streams"] {
        for file in std::fs::read_dir(
            std::path::Path::new(env!("RUST_TREE"))
                .join("explore-engine/tests")
                .join(sub),
        )
        .unwrap()
        {
            paths.push(file.unwrap().path());
        }
    }
    paths.sort();
    for path in paths {
        let schedule = Schedule::from_text(&std::fs::read_to_string(path).unwrap()).unwrap();
        rows.push((
            Fixture::ALL[schedule.scenario as usize],
            schedule.commands,
            HostPolicy::Keep,
        ));
    }
    for (i, (app, commands, policy)) in rows.iter().enumerate() {
        let data = expectations(*app, commands, *policy);
        println!(
            "pub fn test_ee_expect_{i}() -> bool:\n\treturn ee_check_cases(app: {}, policy: {}, data: {})",
            *app as u32,
            *policy as u32,
            literal(&data)
        );
    }
}

fn channels() {
    for app in Fixture::ALL {
        let (names, controls) = crate::control_text(app);
        println!(
            "pub fn test_ee_controls_{}() -> bool:\n\tvar dst: FixedArray[u8, 4096]=fixed_new()\n\tlet n=ee_controls(app: {}, names: {}, edit dst: dst.as_mut_slice())\n\treturn n=={} and base_compare(a: dst.as_slice().take(n), b: {})==0",
            app as u32,
            app as u32,
            literal(&names),
            controls.len(),
            literal(controls.as_bytes())
        );
    }
    for action in [0, 1, 2, 3, 4, u16::MAX] {
        for refuse in [false, true] {
            for second in [false, true] {
                let s = crate::action_name(action, refuse, second);
                println!(
                    "pub fn test_ee_action_{action}_{refuse}_{second}() -> bool:\n\tvar dst: FixedArray[u8, 32]=fixed_new()\n\tlet n=ee_action(action: {action}, refuse: {refuse}, second: {second}, edit dst: dst.as_mut_slice())\n\treturn base_compare(a: dst.as_slice().take(n), b: {})==0",
                    literal(s.as_bytes())
                );
            }
        }
    }
    for (i, (v, seq)) in [
        (1i64, 0u64),
        (-1, 1),
        (i64::MIN, 1 << 63),
        (i64::MAX, u64::MAX),
        (100, 0x8000000000000401),
    ]
    .into_iter()
    .enumerate()
    {
        for failed in [false, true] {
            for refuse in [false, true] {
                use exact_plan::Value::*;
                let bytes = Value::record(vec![
                    Number(if failed { 0.0 } else { v as f64 }),
                    Number(seq as f64),
                    Bool(failed),
                    Bool(refuse),
                ])
                .to_bytes();
                println!(
                    "pub fn test_ee_reply_{i}_{failed}_{refuse}() -> bool:\n\tvar dst: FixedArray[u8, 27]=fixed_new()\n\tlet bits: u64={}\n\tlet n=ee_reply(value: as_i64(bits), sequence: {seq}, failed: {failed}, refuse: {refuse}, edit dst: dst.as_mut_slice())\n\treturn base_compare(a: dst.as_slice().take(n), b: {})==0",
                    v as u64,
                    literal(&bytes)
                );
            }
        }
    }
    let mut p = Prepared::compile(Fixture::Counter).unwrap();
    let h = Harness::new(&p).unwrap();
    let mut host = crate::Host::new(crate::open(&h.plan, 100), false);
    for (i, content) in [
        "0/0/0/1",
        "1/-2/3/1",
        "1e3/+5.0/-0/4",
        "-9223372036854775808/9007199254740993/42/3",
    ]
    .into_iter()
    .enumerate()
    {
        host.content = content.to_string();
        let state = host.state();
        println!(
            "pub fn test_ee_slots_{i}() -> bool:\n\tvar dst: FixedArray[u64, 3]=fixed_new()\n\tif not ee_state(s: {}, edit values: dst.as_mut_slice()): return false\n\treturn dst[0]=={} and dst[1]=={} and dst[2]=={}",
            literal(content.as_bytes()),
            state[&0] as u64,
            state[&1] as u64,
            state[&2] as u64
        );
    }
    for policy in [HostPolicy::Discard, HostPolicy::Keep] {
        p = p.with_host(policy);
        println!(
            "pub fn test_ee_config_{}() -> bool:\n\treturn ee_config(app: {}, policy: {})=={}",
            policy as u32,
            p.subject_id(),
            policy as u32,
            p.subject_id() as u32 + 16 * (p.host() as u32)
        );
    }
    let err = CannotTake {
        transition: "life 3 Inactive".into(),
        lacks: "one 🧭".into(),
    };
    println!(
        "pub fn test_ee_cannot() -> bool:\n\tvar dst: FixedArray[u8, 96]=fixed_new()\n\tlet n=ee_cannot_take(transition: {}, lacks: {}, edit dst: dst.as_mut_slice())\n\treturn base_compare(a: dst.as_slice().take(n), b: {})==0",
        literal(err.transition.as_bytes()),
        literal(err.lacks.as_bytes()),
        literal(err.to_string().as_bytes())
    );
}
