// Append the original Rust source-contract test body in scratch. The
// wrappers retain Rust's decisions and record each source observation.
use std::path::{Path, PathBuf};

struct Source {
    name: String,
    text: String,
}
fn read_source(path: PathBuf) -> std::io::Result<Source> {
    let name = path
        .strip_prefix(env!("CARGO_MANIFEST_DIR"))
        .unwrap()
        .display()
        .to_string();
    Ok(Source {
        name,
        text: std::fs::read_to_string(path)?,
    })
}
impl Source {
    fn line_count(&self) -> usize {
        let n = self.text.lines().count();
        println!("lines\t{}\t{n}\t-", self.name);
        n
    }
    fn find(&self, needle: &str) -> Option<usize> {
        let pos = self.text.find(needle);
        let offset = pos.map(|v| u32::try_from(v).unwrap()).unwrap_or(u32::MAX);
        println!("find\t{}\t{offset}\t{needle}", self.name);
        pos
    }
    fn contains(&self, needle: &str) -> bool {
        let yes = self.text.contains(needle);
        assert_eq!(self.find(needle).is_some(), yes);
        yes
    }
}
fn regular(path: &Path) -> bool {
    let name = path.strip_prefix(env!("CARGO_MANIFEST_DIR")).unwrap();
    let found = path.is_file();
    println!("file\t{}\t{}\t-", name.display(), found as u32);
    found
}
