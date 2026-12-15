use crate::host;
use serde_json::{from_value, json};
use std::path::Path;
impl Copy {
    pub fn touches(&self, path: &str) -> bool {
        host::gv_matches(self.path.as_bytes(), path.as_bytes(), 3).unwrap()
    }
}
pub fn read_copies(root: &Path) -> (Vec<Copy>, Vec<Malformed>) {
    from_value(host::call(root, 9, json!(null))).unwrap()
}
pub fn owner(root: &Path, path: &str) -> Owner {
    let mut v = host::call(root, 10, json!(path));
    match v["map"].as_str().unwrap() {
        "absent" => Owner::Absent,
        "malformed" => Owner::Malformed(from_value(v["error"].take()).unwrap()),
        _ => Owner::Entry(from_value(v["entry"].take()).unwrap()),
    }
}
