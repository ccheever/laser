// For kmutate's disposable copies. Use the same checked interpreter as
// laser test. The release, sanitizer and wasm gates run in check.sh.
use laser_pilot::{ExecOutcome, PilotState, Val};
use std::fs::read_to_string;

fn main() {
    let mut src = String::new();
    for path in read_to_string("oracle/order").unwrap().lines().chain(["oracle/vectors.txt"]) {
        src.push_str(&read_to_string(path).unwrap());
        src.push('\n');
    }
    // Rust-answered transcripts of the model's seeded faults (explore only).
    if let Ok(more) = read_to_string("oracle/faults.txt") {
        src.push_str(&more);
    }
    let (beam, _) = laser_syntax::compact::lower_with_asm(&src).unwrap();
    let m = laser_ir::elaborate_k("vectors", &beam, &[], None).0;
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    let mut count = 0;
    for f in &m.functions {
        if f.name.starts_with("test_") && f.params.is_empty() {
            let mut pilot = PilotState::new(&m, 5_000_000);
            let result = pilot.eval_fn(&f.name, &mut []);
            if result != ExecOutcome::Return(Val::Bool(true)) {
                eprintln!("{} {result:?}", f.name);
                std::process::exit(1);
            }
            count += 1;
        }
    }
    assert!(count > 0);
    println!("{count} passed");
}
