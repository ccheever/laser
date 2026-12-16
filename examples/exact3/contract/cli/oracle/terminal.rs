// Inputs are the two authored examples from tests/it/plan_surface.rs.
include!("terminal_sources.rs");

fn main() {
    let path = std::env::current_dir().unwrap().join("app.contract");
    std::fs::write(&path, SOURCE).unwrap();
    let plan = contract::compile_path_terminal(&path).unwrap();
    assert_eq!(plan.surface, "terminal");
    for byte in plan.encode() {
        print!("\\x{byte:02x}");
    }
    println!();
    std::fs::write(&path, REFUSED).unwrap();
    let errors = contract::compile_path_terminal(&path).err().unwrap();
    for error in errors {
        assert_eq!(error.file.as_deref(), Some(path.as_path()));
        let span = error.span;
        println!(
            "{} {} {} {} {} {}",
            error.pass, error.id, span.source_id, span.line, span.col, span.end_col
        );
    }
    std::fs::remove_file(path).unwrap();
}
