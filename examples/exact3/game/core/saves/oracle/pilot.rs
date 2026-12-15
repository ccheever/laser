// Fast fault screening with the checked interpreter used by laser test.
// The full check separately runs the native and sanitizer arms.
use laser_pilot::{ExecOutcome, PilotState, Val};

fn main() {
    let source = std::fs::read_to_string(std::env::args_os().nth(1).unwrap()).unwrap();
    let (beam, asm) = laser_syntax::compact::lower_with_asm(&source).unwrap();
    assert!(asm.is_empty());
    let module = laser_ir::elaborate_k("trial", &beam, &[], None).0;
    assert!(!module.has_errors(), "{:?}", module.diagnostics);
    let mut count = 0;
    for test in module
        .functions
        .iter()
        .filter(|f| f.name.starts_with("test_") && f.params.is_empty())
    {
        let result = PilotState::new(&module, 5_000_000).eval_fn(&test.name, &mut []);
        if !matches!(result, ExecOutcome::Return(Val::Bool(true))) {
            eprintln!("{} failed: {:?}", test.name, result);
            std::process::exit(1)
        }
        count += 1;
    }
    assert!(count > 0);
    println!("Pilot passed {count} tests");
}
