// The same checked interpreter and per-test fuel as laser test. This
// driver runs only the Pilot arm during the exploratory mutation sweep.
use laser_pilot::{ExecOutcome, PilotState, Val};
use std::io::{self, Read};

fn main() {
    let mut k = String::new();
    io::stdin().read_to_string(&mut k).unwrap();
    let (beam, asm) = laser_syntax::compact::lower_with_asm(&k).unwrap();
    assert!(asm.is_empty());
    let module = laser_ir::elaborate_k("replay", &beam, &[], None).0;
    assert!(!module.has_errors(), "{:?}", module.diagnostics);
    let mut passed = 0;
    for f in &module.functions {
        if !f.name.starts_with("test_") {
            continue;
        }
        let mut pilot = PilotState::new(&module, 5_000_000);
        match pilot.eval_fn(&f.name, &mut []) {
            ExecOutcome::Return(Val::Bool(true)) => passed += 1,
            failure => {
                eprintln!("{} {failure:?}", f.name);
                std::process::exit(1)
            }
        }
    }
    assert!(passed > 0);
    println!("{passed}");
}
