// Diagnose the stock assertions. No fixture bytes are ever rewritten.
fn main() {
    let input = std::fs::read(std::env::args_os().nth(1).unwrap()).unwrap();
    let compacted = exact_game_core::compact_save(&input).unwrap();
    use std::io::Write;
    std::io::stdout().write_all(&compacted).unwrap();
}
