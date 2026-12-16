use serde_json::{json, Value};
fn main() {
    for s in std::fs::read_to_string("channel.ndjson").unwrap().lines() {
        let v: Value=serde_json::from_str(s).unwrap();
        let write=matches!(v["method"].as_str(),Some("transaction"|"undo"));
        println!("{}",json!([v["id"].to_string(),write,v.get("keep")!=Some(&json!(false)),
            v["restore"]==json!(true),!write&&v["texts"]==json!(true),
            !v["client"].is_null()&&!v["client"].is_string(),v.get("client").is_some()]));
    }
}
