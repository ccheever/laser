use exact_model::{fixtures::Fixture, *};

fn call(m: &mut Vec<u64>, q: &mut [u64; 14], bytes: &[u8]) -> (u32, String) {
    let start = *q;
    loop {
        *q = start;
        let code = port::explore_cli(m, q, bytes).unwrap_or_else(|e| panic!("{e:?} {bytes:?}"));
        if code == 99 {
            m.resize(m.len() * 2, 0);
            continue;
        }
        let output = if code == 0 || code == 4 {
            let p = q[9] as usize;
            String::from_utf8(m[p..p + q[10] as usize].iter().map(|&x| x as u8).collect()).unwrap()
        } else {
            String::new()
        };
        return (code, output);
    }
}
fn err(s: String) -> (u32, String) {
    (
        0,
        format!("{{\"verdict\":\"error\",\"fix\":{}}}", quote(&s)),
    )
}
fn main() {
    let stock = std::env::args().nth(2).as_deref() == Some("stock");
    match std::env::args().nth(1).as_deref() {
        Some("end") => return incomplete("end", stock),
        Some("restore") => return incomplete("restore", stock),
        Some("request") => return incomplete("request", stock),
        _ => {}
    }
    let app = Fixture::Overlap;
    let factory = |mode| Model::new(app, 100, mode);
    let mut model = app.model();
    for c in app.setup() {
        model.step(c);
    }
    let o = model.observe();
    assert_eq!(port::alphabet(&o, app), exact_explore::alphabet(&o, app));
    let bad = Schedule {
        scenario: 10,
        seed: 1,
        commands: vec![],
    };
    assert_eq!(
        format!("{:?}", port::replay(&factory, &bad)),
        format!("{:?}", exact_explore::replay(&factory, &bad))
    );
    let mut deletions = bad.clone();
    deletions.commands = vec![Command::Delay, Command::Drain];
    let left = exact_explore::replay(&factory, &deletions).unwrap();
    let right = port::replay(&factory, &deletions).unwrap();
    assert_eq!(format!("{:?}", exact_explore::shrink(&factory, left)),
               format!("{:?}", port::shrink(&factory, right)));
    let mut m = vec![0; 512];
    let mut q = [0; 14];
    assert_eq!(call(&mut m, &mut q, b"model\0").0, 1);
    if std::env::args().nth(1).unwrap() == "smoke" {
        return;
    }
    let mut state = 731u64;
    let mut memory = vec![0; 8192];
    let mut scratch = vec![0; 8192];
    let mut count = 0;
    let mut rejects = [0usize; 3];
    let commands = [
        "drain",
        "delay",
        "restore",
        "foreign 1 1 0 failed 65535",
        "suspend",
        "end",
        "call Press 3 1",
        "life 1 Retired",
        "drop 1",
        "create 0 Visit 1",
        "resume",
        "reload",
        "refuse",
        "retire 0",
        "call bad 0 0",
        "deliver 1 2 value -9223372036854775808",
        "restore-from bad",
        "restore-from ff",
        "deliver 1 0 failed 65536",
        "drop 18446744073709551616",
        "call post 2",
        "\n",
        "\u{1f}",
        "life 2 Active extra",
        "call\u{2003}post 3 0",
        "restore-from 65786163742d64757261626c652032",
        "drain\r\nend",
    ];
    for i in 0..1_000_000usize {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let byte = (i % 256) as u8;
        let pick = |n: usize| ((state >> 32) as usize) % n;
        let number = match i % 19 {
            0 => String::new(),
            1 => "+".into(),
            2 => "000".into(),
            3 => "18446744073709551615".into(),
            4 => "18446744073709551616".into(),
            5 => "-1".into(),
            6 => format!("+{state}"),
            7 => format!("{state}\r"),
            8 => format!("{}x", state),
            9 => "0".repeat(1024),
            10 => "\u{a0}0".into(),
            _ => state.to_string(),
        };
        let mut opts = vec![
            ["--steps", "--bound", "--seed", "--bad"][pick(4)].to_owned(),
            number.clone(),
        ];
        if i % 7 == 0 {
            opts.pop();
        }
        if i % 3 == 0 {
            opts.extend(["--bound".to_owned(), (state % 99).to_string()]);
        }
        let argv = format!("model\0{}\0", opts.join("\0"));
        q = [0; 14];
        let got = call(&mut m, &mut q, argv.as_bytes());
        match options(&opts) {
            Ok((b, s, n)) => assert_eq!(
                (got.0, q[1], q[2], q[3]),
                (1, b as u64, s, n as u64),
                "{i} {opts:?}"
            ),
            Err(e) => {
                rejects[0] += 1;
                assert_eq!(got, err(e), "{i} {opts:?}");
                assert_eq!(q[8], 2);
            }
        }
        let scenario = if i % 13 == 0 {
            65536
        } else {
            (state % 12) as u32
        };
        let mut text = format!("exact-schedule 2 {scenario} {state}\n");
        for k in 0..(i % 5) {
            text.push_str(commands[(pick(commands.len()) + k) % commands.len()]);
            text.push_str(if k % 2 == 0 { "\r\n" } else { "\n" });
        }
        if i % 11 == 0 {
            text = format!("exact-schedule 2 0 {number}\ndrop 1\n");
        }
        if i % 23 == 0 {
            text.truncate(text.floor_char_boundary(pick(text.len())));
        }
        let mut bytes = text.into_bytes();
        if i % 7 == 0 {
            bytes.push(byte);
        }
        q = [0; 14];
        q[0] = 3;
        let got = call(&mut m, &mut q, &bytes);
        if let Ok(text) = std::str::from_utf8(&bytes) {
            match Schedule::from_text(text).and_then(|s| Fixture::from_id(s.scenario).map(|_| s)) {
                Ok(s) => {
                    assert_eq!(got, (4, s.to_text()), "{i} {text:?}");
                    assert_eq!(
                        (q[2], q[4], q[6]),
                        (s.seed, s.scenario as u64, s.commands.len() as u64)
                    );
                }
                Err(e) => {
                    rejects[1] += 1;
                    assert_eq!(got, err(e), "{i} {text:?}");
                    assert_eq!(q[8], 2);
                }
            }
        } else {
            assert_eq!(got.0, 98, "{i} {bytes:?}");
        }
        let mut text = format!(
            "prefix\nMUTANT {state}\n\"\\\t\r{}\nMUTANTS_FOUND {number}",
            char::from(byte)
        );
        if i % 2 == 0 {
            text.push_str("\r\nignored");
        }
        if i % 5 == 0 {
            text.truncate(text.floor_char_boundary(pick(text.len())));
        }
        q = [0; 14];
        q[0] = 5;
        let got = call(&mut m, &mut q, text.as_bytes());
        match mutants(&text) {
            Ok((v, c)) => {
                assert_eq!(got, (0, v), "{i} {text:?}");
                assert_eq!(q[8], c as u64);
            }
            Err(e) => {
                rejects[2] += 1;
                assert_eq!(got, err(e), "{i} {text:?}");
                assert_eq!(q[8], 2);
            }
        }
        let wait = match i % 23 {
            0 => "65786163742d747261636520320a302e",
            1 => "65786163742d747261636520320a",
            2 => "ff",
            3 => "f",
            4 => "gg",
            _ => "-",
        };
        let release = match i % 13 {
            0 => "0 1",
            1 => "x",
            2 => "",
            _ => "1 3",
        };
        let mut trace =
            format!("exact-trace 2\n0\tdrop {state}\t\t0 0\tAccepted\t{release}\t{wait}\t0\n");
        if i % 7 == 0 {
            trace.push_str("1\tdrain\t\t0 0\tIdle\t0\t-\t0\n");
        }
        if i % 11 == 0 {
            trace.truncate(pick(trace.len()));
        }
        codec(&mut memory, &mut scratch, true, &trace);
        let outcome = match i % 9 {
            0 => "unknown",
            1 => "landed 0 value -1",
            2 => "refused Busy",
            3 => "bad",
            4 => "refused Delayed",
            _ => "pending",
        };
        let mut req = format!("exact-requests 2\n{state} 4 1 0 1 1 1 1 0 value 1 {outcome}\n");
        if i % 17 == 0 {
            req.push_str("2 5 1 0 1 1 2 1 0 value 1 landed 0 value 1\n");
        }
        if i % 13 == 0 {
            req.truncate(pick(req.len()));
        }
        codec(&mut memory, &mut scratch, false, &req);
        count += 1;
    }
    assert!(rejects.iter().all(|&n| n > 0 && n < count));
    println!("{{\"options\":{count},\"schedules\":{count},\"traces\":{count},\"requests\":{count},\"mutant_output\":{count}}}");
}

// Resume the actual replay controller at its two host text completions.
// Build the result from Rust's parser and canonical writer independently.
fn codec(m: &mut [u64], scratch: &mut [u64], trace: bool, text: &str) {
    let mut words = [0; 8];
    m[..160].fill(0);
    m[30] = 99;
    m[15] = 128;
    let begin = if trace {
        m[1] = 41;
        129
    } else {
        m[1] = 45;
        m[35] = 128;
        m[141] = 14;
        m[36] = (142 + text.len()) as u64;
        142
    };
    m[0] = (begin + text.len()) as u64;
    for (word, b) in m[begin..].iter_mut().zip(text.bytes()) {
        *word = b as u64;
    }
    let request =
        port::explore_next(m, &mut words, scratch, 0).unwrap_or_else(|e| panic!("{e:?} {text:?}"));
    let parsed = if trace {
        parse_trace(text).map(|r| trace_text(&r))
    } else {
        parse_requests(text).map(|r| request_text(&r))
    };
    match parsed {
        Ok(s) if s == text => {
            assert_eq!((request, m[8]), (if trace { 8 } else { 0 }, 0), "{text:?}")
        }
        Ok(_) => assert_eq!(
            (request, m[8]),
            (0, if trace { 1244 } else { 1246 }),
            "{text:?}"
        ),
        Err(e) if trace => {
            let mut msg = [0; 256];
            let n = port::explore_detail(&mut msg, u32::try_from(m[8]).unwrap()).unwrap() as usize;
            assert_eq!((request, &msg[..n]), (0, e.as_bytes()), "{text:?}");
        }
        Err(_) => assert_eq!((request, m[8]), (0, 1246), "{text:?}"),
    }
}

// A custom subject can return an incomplete observation even when its
// underlying model accepts the command. Rust deliberately panics here.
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
    fn records(&self) -> Vec<Record> { self.0.records() }
    fn state_key(&self) -> Vec<u8> { self.0.state_key() }
    fn step(&mut self, c: Command) -> Response { self.0.step(c) }
}
fn incomplete(case: &'static str, stock: bool) {
    let app = Fixture::Durable;
    let factory = |mode| {
        let mut m = Model::new(app, 100, mode);
        for c in app.setup() { m.step(c); }
        if case != "end" { m.step(Command::End); }
        Incomplete(m, case)
    };
    let schedule = Schedule {
        scenario: app as u16, seed: 0,
        commands: vec![if case == "end" { Command::End } else { Command::Restore }],
    };
    if stock {
        eprintln!("{:?}", exact_explore::replay(&factory, &schedule));
    } else {
        eprintln!("{:?}", port::replay(&factory, &schedule));
    }
}
