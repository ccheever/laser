use crate::host::call;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::Command;
pub fn find_root(cwd: &Path) -> Option<PathBuf> {
    FromK::from_k(call(Path::new(""), 4, cwd.to_k()))
}
pub fn relative(root: &Path, cwd: &Path, target: &str) -> Option<String> {
    FromK::from_k(call(Path::new(""), 3, json!([root.to_k(), cwd.to_k(), target])))
}
impl Ignore {
    pub fn read(root: &Path) -> Self {
        FromK::from_k(call(root, 6, Value::Null))
    }
    fn skips(&self, name: &str) -> bool {
        call(Path::new(""), 7, json!([self.to_k(), name]))
            .as_bool()
            .unwrap()
    }
}
impl Kind {
    pub fn of(root: &Path, rel: &str) -> Self {
        FromK::from_k(call(root, 8, json!(rel)))
    }
    pub fn word(self) -> &'static str {
        crate::host::word(self as u32 + 3)
    }
}
impl Source {
    pub fn word(self) -> &'static str {
        crate::host::word(self as u32 + 6)
    }
}
pub fn files(root: &Path, rel: &str) -> Listing {
    FromK::from_k(call(root, 5, json!(rel)))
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
