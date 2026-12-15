// laser test gives each entry 5M units. Replay the long FIPS test with
// the same Pilot and a larger per-entry budget.
use laser_pilot::{ExecOutcome, PilotState, Val};
fn main() {
    let source = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let beam = laser_syntax::compact::lower(&source).unwrap();
    let module = laser_ir::elaborate_source("gm", &beam);
    assert!(!module.has_errors(), "{:?}", module.diagnostics);
    let mut vm = PilotState::new(&module, 2_000_000_000);
    assert_eq!(
        vm.eval_fn("gm_million", &mut []),
        ExecOutcome::Return(Val::Bool(true))
    );
    println!("Pilot million-byte FIPS passed");
}
