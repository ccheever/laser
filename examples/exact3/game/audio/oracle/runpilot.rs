use laser_pilot::{ExecOutcome, PilotState, Val};
fn main() {
    let raw = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let (src, _) = laser_syntax::compact::lower_with_asm(&raw).unwrap();
    let m = laser_ir::elaborate_source("audio", &src);
    for d in &m.diagnostics {
        eprintln!("[{}] {}", d.code, d.message);
    }
    assert!(!m.has_errors());
    let mut count = 0;
    for f in &m.functions {
        if f.name.starts_with("test_ga_") {
            count += 1;
            let result = PilotState::new(&m, 5_000_000).eval_fn(&f.name, &mut []);
            if !matches!(result, ExecOutcome::Return(Val::Bool(true))) {
                eprintln!("{} {:?}", f.name, result);
                std::process::exit(1);
            }
        }
    }
    assert!(count > 0);
    println!("{count} passed");
}
