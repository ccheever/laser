use exact_engine_api::{ArmedDeadline, Cause, ClockFiring, Deadline, Event, Turn, Verdict};
use exact_op::Request;
use exact_session::cli;
use serde_json::json;

fn conflicting(message: &str) -> Result<Option<f64>, String> {
    Err(message.to_owned())
}
include!("private/clock.rs");

fn word(target: Option<&str>) {
    let request = Request {
        verb: "clock",
        host: None,
        target: target.map(str::to_owned),
        flags: Default::default(),
        args: Default::default(),
        argv: vec![],
        cwd: "app-does-not-exist".into(),
    };
    let answer = parse(&request);
    let actual = cli::clock(&request);
    let [finding] = &actual.findings[..] else {
        panic!("unexpected clock outcome")
    };
    let value = match answer {
        Err(why) => {
            assert_eq!(
                finding.id,
                exact_diag::ids::SESSION_CONFLICTING_ARGUMENTS.name
            );
            assert_eq!(finding.message, why);
            -2
        }
        Ok(ms) => {
            assert_eq!(finding.id, exact_diag::ids::SESSION_NO_APP.name);
            ms.map_or(-1, |v| v as i64)
        }
    };
    println!("{}", json!(["clock", target, value]));
}

include!("private/turns.rs");
fn history(events: &[(u8, bool, f64)]) {
    let turns = turns(events);
    let rows = events
        .iter()
        .map(|(code, ok, ms)| (*code, *ok, ms.to_bits()))
        .collect::<Vec<_>>();
    println!(
        "{}",
        json!(["time", rows, cli::clock_time(&turns).to_bits()])
    );
}

fn main() {
    for s in include!("private/targets.rs") {
        word(Some(s));
    }
    word(None);
    for s in [
        "",
        "sett",
        "settled",
        " settle",
        "SETTLE",
        "++1",
        "++",
        "-1",
        "+-1",
        "+-0",
        "100",
        "+",
        "+ ",
        "+1 ",
        "+1.5",
        "+1e3",
        "+1_0",
        "+000007",
        "+0000000000000000000000000000000000000000000000002",
        "+２",
        "+0\0",
        "+9007199254740991",
        "+9007199254740992",
        "+18446744073709551615",
        "+18446744073709551616",
    ] {
        word(Some(s));
    }
    history(&[]);
    history(&[(0, true, 9.), (2, true, 33.), (3, false, 19.)]);
    history(&[(1, false, -0.)]);
    history(&[(3, true, 299.), (3, true, 1.)]);
    history(&[
        (1, true, 10.),
        (2, true, 0.),
        (1, true, 20.),
        (2, true, 0.),
        (3, true, 30.),
        (3, true, 0.),
    ]);
    history(&[
        (3, true, 1.5),
        (1, false, 10.5),
        (3, false, 1.),
        (3, true, 0.25),
        (0, true, 400.),
    ]);
    history(&[(1, true, 9007199254740992.), (3, true, 1.), (3, true, 1.)]);
    history(&[(1, true, f64::from_bits(1)), (3, true, f64::from_bits(1))]);
    let mut seed = 0x638d7cc4_u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed >> 32
    };
    for n in 1..=16 {
        let trace: Vec<_> = (0..n)
            .map(|_| ((next() % 4) as u8, next() % 3 > 0, next() as f64 / 31.))
            .collect();
        history(&trace)
    }
}
