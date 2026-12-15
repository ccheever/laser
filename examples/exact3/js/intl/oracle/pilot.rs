// Mutation sweeps use the same checked interpreter and per-test fuel as
// laser test. The release gate independently runs every native arm and Wasm.
use laser_pilot::{ExecOutcome, PilotState, Val};
use std::{io, process};

fn main() {
    let input = io::read_to_string(io::stdin()).unwrap();
    let (input, _) = laser_syntax::compact::lower_with_asm(&input).unwrap();
    let (module, _) = laser_ir::elaborate_k("intl", &input, &[], None);
    if module.has_errors() {
        for diagnostic in module.diagnostics.into_iter().take(8) {
            eprintln!("{} {}", diagnostic.code, diagnostic.message);
        }
        process::exit(2);
    }
    let mut count = 0;
    for f in &module.functions {
        if !f.name.starts_with("test_intl_") || !f.params.is_empty() {
            continue;
        }
        let mut pilot = PilotState::new(&module, 5_000_000);
        match pilot.eval_fn(&f.name, &mut []) {
            ExecOutcome::Return(Val::Bool(true)) => count += 1,
            outcome => {
                eprintln!("{} {outcome:?}", f.name);
                process::exit(1);
            }
        }
    }
    assert!(count > 0);
    println!("{count} Pilot groups passed");
}
