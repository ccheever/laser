// A mutation probe uses the pinned compiler's checked Pilot interpreter.
// The full gate still runs all three arms and Lean independently.
use laser_pilot::{ExecOutcome, PilotState, Val};
fn main() {
    let source = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let beam = laser_syntax::compact::lower(&source).unwrap();
    let m = laser_ir::elaborate_k("test", &beam, &[], Some(laser_ir::PointerWidth::W64)).0;
    if m.has_errors() {
        panic!("{:?}", m.diagnostics);
    }
    let mut n = 0;
    for f in &m.functions {
        if !f.name.starts_with("test_gr_") {
            continue;
        }
        let mut pilot = PilotState::new(&m, 5_000_000);
        match pilot.eval_fn(&f.name, &mut []) {
            ExecOutcome::Return(Val::Int(0)) => n += 1,
            other => {
                eprintln!("{} {other:?}", f.name);
                std::process::exit(1);
            }
        }
    }
    assert!(n > 0);
    println!("{n} passed");
}
