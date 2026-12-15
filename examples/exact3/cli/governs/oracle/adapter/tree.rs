use crate::host::call;
use serde_json::{from_value, json};
use std::path::{Path, PathBuf};
use std::process::Command;
pub fn find_root(cwd: &Path) -> Option<PathBuf> {
    from_value(call(Path::new(""), 4, json!(cwd))).unwrap()
}
pub fn relative(root: &Path, cwd: &Path, target: &str) -> Option<String> {
    from_value(call(Path::new(""), 3, json!([root, cwd, target]))).unwrap()
}
impl Ignore {
    pub fn read(root: &Path) -> Self {
        from_value(call(root, 6, json!(null))).unwrap()
    }
    fn skips(&self, name: &str) -> bool {
        call(Path::new(""), 7, json!([self, name]))
            .as_bool()
            .unwrap()
    }
}
impl Kind {
    pub fn of(root: &Path, rel: &str) -> Self {
        from_value(call(root, 8, json!(rel))).unwrap()
    }
    pub fn word(self) -> &'static str {
        match self {
            Self::File => "file",
            Self::Directory => "directory",
            Self::Absent => "absent",
        }
    }
}
impl Source {
    pub fn word(self) -> &'static str {
        match self {
            Self::Git => "git",
            Self::Walk => "walk",
        }
    }
}
pub fn files(root: &Path, rel: &str) -> Listing {
    from_value(call(root, 5, json!(rel))).unwrap()
}
#[cfg(test)]
fn git(root: &Path, args: &[&str]) -> Option<std::process::Output> {
    Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .ok()
}
