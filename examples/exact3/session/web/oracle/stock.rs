extern crate exact_session_web;
use serde_json::json;
include!("lookup.rs");
include!("pipe.rs");
include!("undo_cases.rs");

fn main() {
    let dir = std::env::temp_dir().join(format!("lookup-{}", std::process::id()));
    command_rows();
    lookups(&dir);
    drive(&dir);
    std::fs::remove_dir_all(dir).unwrap();
}
fn command_rows() {
    // Additional cases exercise the original API's framing and serde escapes.
    for message in [
        json!({"position":"selection"}),
        json!({"edit_decision":{"id":9007199254740991u64,"accept":false}}),
        json!({"error":"é\n\"\\\u{1}\t\r🙂"}),
        json!({"reload_edit":{"baseline":true,"slot":"reopen-a","source_revision":"abc","url":"/x?name=\"b\""}}),
        json!({"reload_edit":{"baseline":false,"slot":"accepted-a","url":""}}),
        json!({"reload_edit":{"baseline":true,"slot":"reopen-b","source_revision":"def"}}),
    ] {
        let mut line=Vec::new();
        exact_session::api::send(&mut line,&message).unwrap();
        println!("{}",json!(["command",message,String::from_utf8(line).unwrap()]));
    }
}
