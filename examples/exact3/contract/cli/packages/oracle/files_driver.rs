extern crate contract;
mod files;

// The trace supplies its own read closure. The containment case must
// reject the canonical key before calling the workspace reader.
mod resolve {
    use std::path::{Path,PathBuf};
    pub struct Resolved { pub key: PathBuf }
    impl Resolved {
        pub fn read(&self, _: &Path) -> std::io::Result<String> { unreachable!() }
    }
    pub fn read_under(_: &Path,_: &Path) -> std::io::Result<String> { unreachable!() }
}
fn main() {
    let mut store=files::DeclarationFiles::default();
    let why=store.read_at(std::path::Path::new("/not-the-root"),std::path::Path::new(".")).unwrap_err();
    println!("{why}");
    files::cases();
}
