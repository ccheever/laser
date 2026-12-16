// The Pilot arm of laser test, stopping at the first mismatch. This is
// only the mutation probe. Unchanged K also runs on both native arms.
use laser_pilot::{ExecOutcome, PilotState, PilotTrap, Val};
use std::path::Path;
fn reject(message: impl std::fmt::Debug) -> ! {
    eprintln!("{message:?}");
    std::process::exit(2)
}
fn main() {
    let filename = std::env::args().nth(1).unwrap();
    let path = Path::new(&filename);
    let source = std::fs::read_to_string(path).unwrap();
    let mut modules = if source.starts_with("from ") {
        let p = laser_ir::load_program_from_disk(path).unwrap_or_else(|e| reject(e));
        if p.has_errors() {
            reject(p.diagnostics)
        }
        p.modules
    } else {
        let source = laser_syntax::compact::lower(&source).unwrap_or_else(|e| reject(e));
        vec![laser_ir::elaborate_k("probe", &source, &[], None).0]
    };
    for m in &mut modules {
        laser_verify::verify_module(m);
        if m.has_errors() {
            reject(&m.diagnostics)
        }
    }
    let root = modules.iter().find(|m| m.name == "probe").unwrap();
    let mut passed = 0usize;
    for f in root
        .functions
        .iter()
        .filter(|f| f.name.starts_with("test_"))
    {
        assert!(f.params.is_empty());
        let mut pilot = PilotState::new_program(root, &modules, 200_000_000);
        match pilot.eval_fn(&f.name, &mut []) {
            ExecOutcome::Return(Val::Bool(true)) => passed += 1,
            ExecOutcome::Trap(PilotTrap::FuelExhausted) => panic!("{} exhausted Pilot", f.name),
            other => {
                eprintln!("{}: {other:?}", f.name);
                std::process::exit(1)
            }
        }
    }
    assert!(passed > 0);
    println!("{passed}");
}
