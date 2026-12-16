// Mutation prefilter. Use the same IR loader, interpreter and per-case
// fuel as laser test. The regular replay still runs all compiler arms.
use laser_ir::load_program_from_disk_with_std;
use laser_pilot::{ExecOutcome, PilotState, PilotTrap, Val};
use std::path::Path;

fn main() {
    let program = load_program_from_disk_with_std(Path::new("mutant.lsrk"), None).unwrap();
    assert!(!program.has_errors(), "{:?}", program.diagnostics);
    let m = program.modules.iter().find(|m| m.name == "mutant").unwrap();
    let selected: Vec<_> = std::env::args().skip(1).collect();
    let mut count = 0;
    for f in m.functions.iter().filter(|f| f.name.starts_with("test_")) {
        if !selected.is_empty() && !selected.contains(&f.name) {
            continue;
        }
        let mut vm = PilotState::new_program(m, &program.modules, 5_000_000);
        let answer = vm.eval_fn(&f.name, &mut []);
        if f.name.starts_with("test_cli_short_") {
            assert!(
                matches!(
                    answer,
                    ExecOutcome::Trap(PilotTrap::ContractViolation { .. })
                ),
                "{}",
                f.name
            );
        } else {
            assert!(
                matches!(answer, ExecOutcome::Return(Val::Bool(true))),
                "{}: {:?}",
                f.name,
                answer
            );
        }
        count += 1;
    }
    assert!(count > 0 && (selected.is_empty() || selected.len() == count));
    println!("passed {count}");
}
