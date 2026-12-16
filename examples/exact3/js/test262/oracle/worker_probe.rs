// Exercise the public driver with a real child. The reference and the
// integrated crate each build this example after running the stock tests.
use exact_js_test262::{cli::run_workers, run::State};
use std::io::{self, BufRead, Write};
use std::path::Path;
use std::time::Duration;

fn main() {
    if std::env::args().nth(1).as_deref() == Some("worker") {
        for line in io::stdin().lock().lines() {
            match line.unwrap().as_str() {
                "crash" => std::process::exit(17),
                "wrong" => println!("elsewhere\tpassed"),
                "bad" => println!("bad\tunexpected"),
                "refused" => println!("refused\trefused\tX\twhy"),
                "wait" => continue,
                path => println!("{path}\tpassed"),
            }
            io::stdout().flush().unwrap();
        }
        return;
    }
    let exe = std::env::current_exe().unwrap();
    let run = |names: &[&str], jobs, timeout| {
        let paths = names.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        run_workers(&exe, Path::new("."), &paths, jobs, timeout).unwrap()
    };
    let limit = Duration::from_secs(20);
    assert!(run(&[], 0, limit).is_empty());
    for jobs in [1, 2] {
        let states = run(
            &["ok", "wrong", "after", "bad", "crash", "refused", "last"],
            jobs,
            limit,
        );
        assert!(matches!(states.as_slice(), [
            State::Passed, State::Trapped(wrong), State::Passed,
            State::Trapped(bad), State::Trapped(crash),
            State::Refused(code, detail), State::Passed
        ] if wrong.contains("elsewhere") && bad.contains("unexpected")
            && crash.starts_with("crash: ") && code == "X" && detail == "why"));
        println!("{jobs} {states:?}");
    }
    let timeout = run(&["wait"], 1, Duration::from_millis(50));
    assert_eq!(timeout, [State::TimedOut]);
    println!("{timeout:?}");
}
