use exact_lexer::dump_to;
use std::io::Write;

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("usage: exact_lexer <input-file>")?;
    let src = std::fs::read_to_string(path)?;
    // Stream the JSON out rather than building all of it first.
    let mut stdout = std::io::stdout().lock();
    dump_to(&src, &mut stdout)?;
    stdout.write_all(b"\n")?;
    stdout.flush()?;
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
