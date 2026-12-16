// Capture the CLI's private module without changing its text, stdout, stderr or exit choice.
use std::cell::RefCell;
use std::process::ExitCode;
thread_local! {
    static ORDER: RefCell<String> = RefCell::default();
    static OUT: RefCell<String> = RefCell::default();
    static ERR: RefCell<String> = RefCell::default();
}
fn record(d: &RefCell<String>, args: std::fmt::Arguments, newline: bool) {
    let mut s = d.borrow_mut();
    let start = s.len();
    std::fmt::Write::write_fmt(&mut *s, args).unwrap();
    if newline {
        s.push('\n');
    }
    if !cfg!(bench) {
        ORDER.with(|o| o.borrow_mut().push_str(&s[start..]));
    }
}

macro_rules! print { ($($a:tt)*) => { crate::OUT.with(|d|crate::record(d,format_args!($($a)*),false)) }; }
macro_rules! println {
    () => { print!("\n") };
    ($($a:tt)*) => { crate::OUT.with(|d|crate::record(d,format_args!($($a)*),true)) };
}
macro_rules! eprint { ($($a:tt)*) => { crate::ERR.with(|d|crate::record(d,format_args!($($a)*),false)) }; }
macro_rules! eprintln { ($($a:tt)*) => { crate::ERR.with(|d|crate::record(d,format_args!($($a)*),true)) }; }
#[cfg(trace_k)]
mod trace;
mod vocab;
#[cfg(k)]
#[allow(unused_imports)]
mod vocab_k {
    #[cfg(not(trace_k))]
    include!("tryabi/tryout.rs");
    #[cfg(trace_k)]
    include!("bindings.rs");
}
#[cfg(k)]
mod port {
    include!("adapter/vocab.rs");
}
fn capture(f: fn(&[String]) -> ExitCode, args: &[String]) -> (u8, String, String) {
    let code = f(args);
    let value = (0..=2).find(|&i| code == ExitCode::from(i)).unwrap();
    (value, OUT.take(), ERR.take())
}
fn main() {
    #[cfg(generated)]
    {
        generated::run();
        return;
    }
    #[cfg(bench)]
    {
        measure();
        return;
    }
    let input = std::fs::read_to_string("inputs.json").unwrap();
    let keys: Vec<Vec<String>> = serde_json::from_str(&input).unwrap();
    let mut bad = 0usize;
    for args in keys {
        let expected = capture(vocab::run, &args);
        #[cfg(k)]
        {
            let order = ORDER.take();
            #[cfg(trace_k)]
            let calls = trace::Trace::start();
            let got = capture(port::run, &args);
            #[cfg(trace_k)]
            let missing = calls.skipped();
            #[cfg(trace_k)]
            let discarded = {
                let before = ORDER.take();
                trace::mark(true);
                let altered = capture(port::run, &args);
                trace::mark(false);
                let altered_order = ORDER.take();
                ORDER.set(before);
                altered != (2, "K".into(), "!".into()) || altered_order != "K!"
            };
            #[cfg(trace_k)]
            if (missing || discarded)
                && got == expected
                && order == ORDER.with(|o| o.borrow().clone())
            {
                bad += 1;
                std::eprintln!("mismatch {args:?} missing or discarded K answer");
            }
            let actual_order = ORDER.take();
            if got != expected || order != actual_order {
                bad += 1;
                std::eprintln!("mismatch {args:?} expected {expected:?} got {got:?}");
            }
        }
        std::println!("{}", serde_json::to_string(&(args, expected)).unwrap());
    }
    if bad != 0 {
        std::process::exit(7);
    }
}

#[cfg(bench)]
fn measure() {
    use std::{hint::black_box, time::Instant};
    for (label, args, n) in [
        ("card", vec![], 30),
        (
            "lookup",
            vec!["--json", "slice", "paddin", "every", "text"],
            30,
        ),
        ("catalog", vec!["--json"], 3),
    ] {
        let keys: Vec<String> = args.into_iter().map(String::from).collect();
        let expected = capture(vocab::run, &keys);
        let got = capture(port::run, &keys);
        assert_eq!(expected, got);
        std::eprintln!("{label} repetitions={n} stdout={} stderr={} rust_capture_capacity={} k_capture_capacity={} k_initial_loans=17408",expected.1.len(),expected.2.len(),expected.1.capacity()+expected.2.capacity(),got.1.capacity()+got.2.capacity());
        for pair in 0..8 {
            for arm in 0..2 {
                let k = (pair + arm) % 2 == 1;
                let f = if k { port::run } else { vocab::run };
                let start = Instant::now();
                for _ in 0..n {
                    black_box(capture(f, black_box(&keys)));
                }
                std::eprintln!(
                    "{label} pair={pair} k={k} ns={}",
                    start.elapsed().as_nanos()
                );
            }
        }
    }
}

#[cfg(generated)]
mod generated;
#[cfg(generated)]
#[path = "vocab/concepts.rs"]
mod raw_concepts;
#[cfg(generated)]
#[path = "vocab/frames.rs"]
mod raw_frames;
#[cfg(generated)]
mod raw_functions;
#[cfg(generated)]
#[path = "vocab/recipes.rs"]
mod raw_recipes;
