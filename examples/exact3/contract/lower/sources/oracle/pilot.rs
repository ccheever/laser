// Fast fault campaigns use the checked interpreter from this checkout.
// The normal check runs the same tests under all three CLI arms.
use laser_pilot::{ExecOutcome, PilotState, Val};
fn main() {
    let source = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let (beam, asm) = laser_syntax::compact::lower_with_asm(&source).unwrap();
    assert!(asm.is_empty());
    let module = laser_ir::elaborate_k("mutant", &beam, &[], None).0;
    for diag in &module.diagnostics {
        eprintln!("{} {}", diag.code, diag.message);
    }
    assert!(!module.has_errors());
    let mut count = 0;
    for f in &module.functions {
        if !f.name.starts_with("test_cl_") {
            continue;
        }
        let mut pilot = PilotState::new(&module, 5_000_000);
        match pilot.eval_fn(&f.name, &mut []) {
            ExecOutcome::Return(Val::Bool(true)) => count += 1,
            other => {
                eprintln!("FAIL {} {other:?}", f.name);
                std::process::exit(1);
            }
        }
    }
    assert!(count > 0);
    println!("Passed {count} Pilot tests");
}
