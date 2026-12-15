mod host;
use std::io::{self, BufRead, Write};

fn main() -> io::Result<()> {
    let arg = std::env::args().nth(1).unwrap_or_default();
    let reads = host::ffi::fs_resident(arg.as_bytes()).expect("K mode");
    let mut session = host::Session::default();
    for line in io::stdin().lock().lines() {
        io::stdout().write_all(session.step(line?.as_bytes(), reads, false)?)?;
        io::stdout().flush()?;
        if !session.state.again {
            return Ok(());
        }
    }
    session.step(&[], reads, true)?;
    Ok(())
}
