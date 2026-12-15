use crate::host;
use serde_json::json;
use std::path::Path;
impl Copy {
    pub fn touches(&self, path: &str) -> bool {
        host::gv_matches(self.path.as_bytes(), path.as_bytes(), 3).unwrap()
    }
}
pub fn read_copies(root: &Path) -> (Vec<Copy>, Vec<Malformed>) {
    FromK::from_k(host::call(root, 9, Value::Null))
}
pub fn owner(root: &Path, path: &str) -> Owner {
    let mut v = host::call(root, 10, json!(path));
    match v["map"].as_str().unwrap() {
        "absent" => Owner::Absent,
        "malformed" => Owner::Malformed(host::field(&mut v, "error")),
        _ => Owner::Entry(host::field(&mut v, "entry")),
    }
}
