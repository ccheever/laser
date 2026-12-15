// Fast mutation loop. Use the same checked interpreter and fuel as laser test.
// The default check independently runs all three arms and the Wasm replay.
use laser_pilot::{ExecOutcome, PilotState, Val};
use std::io::Read;

fn main() {
    let mut k = String::new();
    std::io::stdin().read_to_string(&mut k).unwrap();
    let beam = laser_syntax::compact::lower(&k).unwrap();
    let module = laser_ir::elaborate_k("history", &beam, &[], None).0;
    assert!(!module.has_errors(), "{:?}", module.diagnostics);
    let mut count = 0;
    for test in module.functions.iter().filter(|f| f.name.starts_with("test_gc_")) {
        let mut pilot = PilotState::new(&module, 5_000_000);
        match pilot.eval_fn(&test.name, &mut []) {
            ExecOutcome::Return(Val::Bool(true)) => count += 1,
            other => {
                eprintln!("FAIL {} {other:?}", test.name);
                std::process::exit(1);
            }
        }
    }
    assert!(count > 0);
    println!("Pilot passed {count}");
}
