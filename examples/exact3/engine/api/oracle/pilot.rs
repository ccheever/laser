// Extra fault sweep. Interpret each changed K program with the same checked
// Pilot library and per-test fuel as laser test. The main gate runs all arms.
use laser_ir::{elaborate_k, PointerWidth};
use laser_pilot::{ExecOutcome, PilotState, Val};
use std::io::Read;
fn main() {
    let mut text=String::new();
    std::io::stdin().read_to_string(&mut text).unwrap();
    let m=elaborate_k("scan",&text,&[],Some(PointerWidth::W64)).0;
    if m.has_errors() {
        for d in &m.diagnostics {eprintln!("{}",d.message);}
        std::process::exit(2)
    }
    let mut count=0;
    for f in &m.functions {
        if !f.name.starts_with("test_") || !f.params.is_empty() {continue}
        let result=PilotState::new(&m,5_000_000).eval_fn(&f.name,&mut []);
        if !matches!(result,ExecOutcome::Return(Val::Bool(true))) {
            eprintln!("FAIL {} {result:?}",f.name);
            std::process::exit(1)
        }
        count+=1;
    }
    assert!(count>0);
    println!("{count} Pilot tests passed");
}
