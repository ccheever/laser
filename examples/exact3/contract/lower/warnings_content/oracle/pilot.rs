// Run the same K tests as laser test, stopping at the first wrong answer.
use laser_pilot::{ExecOutcome, PilotState, Val};

fn main() {
    let program = laser_ir::load_program_from_disk(std::path::Path::new("probe.lsrk")).unwrap();
    assert!(!program.has_errors(), "{:?}", program.diagnostics);
    let module = program.modules.iter().find(|m| m.name == "probe").unwrap();
    let mut count = 0;
    for f in &module.functions {
        if !f.name.starts_with("test_cl_wc_") { continue; }
        let mut pilot = PilotState::new_program(module, &program.modules, 200_000_000);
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
