extern crate exact_session_web;
use serde_json::json;
include!("lookup.rs");
include!("pipe.rs");
include!("undo_cases.rs");

fn main() {
    let dir = std::env::temp_dir().join(format!("lookup-{}", std::process::id()));
    lookups(&dir);
    drive(&dir);
    std::fs::remove_dir_all(dir).unwrap();
}
