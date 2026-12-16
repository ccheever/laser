// The generator appends the pinned and adapter branches in this module.
// These macros collect the streams in order, including empty lines.
use std::cell::RefCell;
type Output = (Vec<(bool, String)>, i32);
thread_local! {
    static WRITTEN: RefCell<Output> = RefCell::new(Output::default());
}
macro_rules! publish {
    ($err:expr, $($arg:tt)*) => {{
        let text = format!($($arg)*);
        WRITTEN.with(|w| w.borrow_mut().0.push(($err, text)));
    }}
}
macro_rules! eprint {
    ($($arg:tt)*) => {{
        let s=format!($($arg)*);
        if !s.is_empty() {
            let line=s.strip_suffix('\n').unwrap();
            WRITTEN.with(|w| w.borrow_mut().0.push((true,line.to_owned())));
        }
    }}
}
macro_rules! println {
    ($($arg:tt)*) => { publish!(false, $($arg)*) }
}
macro_rules! eprintln {
    ($($arg:tt)*) => { publish!(true, $($arg)*) }
}
fn capture_exit(code: i32) {
    WRITTEN.with(|w| w.borrow_mut().1 = code);
}
fn emitted(f: impl FnOnce()) -> Output {
    f();
    let (lines, code) = WRITTEN.with(|w| w.take());
    let mut streams: Vec<(bool, String)> = Vec::new();
    for (err, s) in lines {
        if streams.last().map(|l| l.0) != Some(err) {
            streams.push((err, String::new()));
        }
        let stream = &mut streams.last_mut().unwrap().1;
        stream.push_str(&s);
        stream.push('\n');
    }
    (streams, code)
}

pub fn compare() -> Value {
    let mut timings = 0;
    let special = [
        -0.0,
        0.0,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NAN,
        f64::from_bits(1),
        f64::from_bits(0x8000000000000001),
        0.0005,
        0.125,
        1e17,
    ];
    for a in special {
        for b in special {
            let ms = (a + b) * 1000.0;
            for round in [false, true] {
                let expected = if round { ms.round() } else { ms } as u64;
                let result = k::lo_cli_millis(a.to_bits(), b.to_bits(), round).unwrap();
                assert_eq!(result, expected, "{:x} {:x}", a.to_bits(), b.to_bits());
                timings += 1;
            }
        }
        let mut v = QueueVerdict::default();
        v.wall_ms = u64::MAX;
        v.landed = Some(String::new());
        v.phase_seconds.insert("ref_update".into(), a);
        assert_eq!(emitted(|| stock_queue(&v)), emitted(|| serving::queue(&v)));
        timings += 1;
    }
    let mut empty = 0;
    for pruning in [Pruning::BeforeRun, Pruning::Skip, Pruning::Only] {
        for tier in Tier::EVERY {
            let mut bytes = [0; 256];
            let n = k::lo_cli_empty(pruning as u32, tier as u32, &mut bytes).unwrap();
            let message = std::str::from_utf8(&bytes[..n as usize]).unwrap();
            let port = if message.is_empty() {
                Value::Null
            } else {
                json!(message)
            };
            assert_eq!(port, stock_empty(pruning, tier).unwrap());
            empty += 1;
        }
    }
    let mut finishes = 0;
    let mut check = |v: Value| {
        assert_eq!(
            emitted(|| stock_finish(&v)),
            emitted(|| serving::finish(&v)),
            "{v}"
        );
        finishes += 1;
    };
    check(Value::Null);
    check(json!("message"));
    for passed in [json!(false), json!(true), json!(null), json!(1)] {
        for direct in [json!(null), json!(""), json!("a\nb")] {
            for nested in [json!(null), json!("x")] {
                for code in [
                    json!(null),
                    json!(-1),
                    json!(0),
                    json!(1),
                    json!(i64::MAX),
                    json!(u64::MAX),
                ] {
                    check(
                        json!({"passed":passed,"record":direct,"gate":{"record":nested},"unavailable_exit":code}),
                    );
                }
            }
        }
    }
    let names = ["a b", "default:x", "unit", "q'v", "δ", "a\0b", "a-b"];
    let mut queues = 0;
    for index in 0..4096u64 {
        let mut v = QueueVerdict::default();
        v.landed = (index & 1 != 0).then(String::new);
        v.phase_seconds
            .insert("ref_update".into(), (index % 31) as f64 / 1000.0);
        v.wall_ms = index + 31;
        v.cost.units_run = (index / 2 % 8) as usize;
        v.cost.units_reused = index as usize / 13;
        let mut gate = exact_loop::GateReport::default();
        for j in 0..v.cost.units_run {
            let name = names[(index as usize + j * j) % names.len()];
            gate.verdict.unit_times.push(
                serde_json::from_value(json!({
                    "unit":name, "build_seconds":(index % 97) as f64 / 2000.0,
                    "test_seconds":(j % 3) as f64 / 1000.0, "prerequisite_steps_ms":index,
                    "estimated_waiting_ms":j
                }))
                .unwrap(),
            );
        }
        v.gate = Some(gate);
        let measured = if index % 13 == 0 { u64::MAX } else { index / 4 };
        v.budget_misses.push(
            serde_json::from_value(json!({
                "unit":names[index as usize % names.len()], "measured_ms":measured,
                "observed_ms":index, "budget_ms":index
            }))
            .unwrap(),
        );
        assert_eq!(
            emitted(|| stock_queue(&v)),
            emitted(|| serving::queue(&v)),
            "{v:?}"
        );
        queues += 1;
    }
    json!({"timings":timings,"hourly":empty, "finish":finishes, "queue":queues})
}
