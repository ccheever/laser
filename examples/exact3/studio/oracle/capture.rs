// Attach the original board test module to this observer. All calls go
// straight to the actual Board, including test-only fault assignments.
use super::*;
use std::io::Write;
struct Board(super::Board);
impl std::ops::Deref for Board {
    type Target = super::Board;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl std::ops::DerefMut for Board {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
impl Board {
    fn new(
        app: &Path,
        scratch: &Path,
        launcher: Arc<Hosts>,
        bounds: Bounds,
    ) -> Result<Self, Refused> {
        super::Board::new(app, scratch, launcher, bounds).map(Self)
    }
}
impl Studio for Board {
    fn call(&mut self, op: Op) -> Result<Said, Refused> {
        let input = format!("{op:?}");
        let answer = self.0.call(op);
        let thread = std::thread::current();
        let test = thread.name().unwrap();
        let mut log = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(std::env::var_os("STUDIO_PUBLIC").unwrap())
            .unwrap();
        writeln!(log, "{test}\t{input}\t{answer:?}").unwrap();
        answer
    }
}

#[path = "../tests/board.rs"]
mod tests;
