use exact_lexer::dump;

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("usage: exact_lexer <input-file>")?;
    let src = std::fs::read_to_string(path)?;
    println!("{}", dump(&src));
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
