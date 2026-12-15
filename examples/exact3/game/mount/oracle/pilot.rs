// Fast mutation probe. Run the same K test entries as laser test.
// The clean suite still runs through Lean, all three native arms and wasm.
use laser_ir::{PointerWidth, elaborate_for_width};
use laser_pilot::{ExecOutcome, PilotState, Val};

fn main() {
    // Paths to implementations are relative to kmutate's private copy.
    // The last path supplies the tests generated once from stock answers.
    let input = std::env::args_os()
        .skip(1)
        .map(|arg| std::fs::read_to_string(arg).unwrap())
        .collect::<Vec<_>>()
        .join("\n");
    let (program, asm) = laser_syntax::compact::lower_with_asm(&input).unwrap();
    assert!(asm.is_empty());
    let module = elaborate_for_width("suite", &program, Some(PointerWidth::W64));
    assert!(!module.has_errors(), "{:?}", module.diagnostics);
    let mut total = 0;
    for test in module
        .functions
        .iter()
        .filter(|f| f.name.starts_with("test_gm_"))
    {
        // Long histories keep the standard test budget. A request should
        // suspend quickly, even when the driver is running continuously.
        let fuel = if test.name.starts_with("test_gm_seed") {
            5_000_000
        } else {
            20_000
        };
        let result = PilotState::new(&module, fuel).eval_fn(&test.name, &mut []);
        if !matches!(result, ExecOutcome::Return(Val::Bool(true))) {
            eprintln!("{} {result:?}", test.name);
            std::process::exit(1);
        }
        total += 1;
    }
    assert!(total > 0);
    println!("{total} passed in Pilot");
}
