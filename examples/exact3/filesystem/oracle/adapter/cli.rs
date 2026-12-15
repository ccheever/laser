mod host;
use std::io::{self, BufRead, Write};

fn main() -> io::Result<()> {
    let reads = std::env::args().nth(1).as_deref() == Some("--serve-reads");
    let mut session = host::Session::default();
    let mut first = true;
    for line in io::stdin().lock().lines() {
        first = false;
        io::stdout().write_all(session.step(line?.as_bytes(), reads, false)?)?;
        io::stdout().flush()?;
        if !session.state.again {
            return Ok(());
        }
    }
    if first && !reads {
        return Err(io::Error::other("missing request"));
    }
    session.step(&[], reads, true)?;
    Ok(())
}
