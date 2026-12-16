use serde_json::Value;
use std::{fs, path::Path};

fn count(value: &Value) -> usize {
    match value {
        Value::Array(a) => a.len(),
        Value::Object(o) => o.len(),
        _ => 0,
    }
}

fn main() {
    let dir = Path::new("beside");
    if dir.exists() {
        fs::remove_dir_all(dir).unwrap();
    }
    fs::create_dir_all(dir.join("data")).unwrap();
    let mut manifests: Vec<&str> = include!("dataset.in");
    manifests.extend(["{}", "null", "bad", r#"{"forma":"other.forma"}"#,
        r#"{"forma":false,"modules":[],"hatches":{}}"#,
        r#"{"modules":true,"hatches":"name"}"#, r#"{"modules":{"x":1}}"#,
        r#"{"modules":[1,2]}"#, r#"{"hatches":[1]}"#]);
    let mut seed = 517u32;
    for i in 0..(manifests.len()+32) {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let flags = if i<manifests.len() {0} else {seed>>28};
        let text = manifests.get(i).unwrap_or(&manifests[(seed as usize)%manifests.len()]);
        let json: Value = serde_json::from_str(text).unwrap_or_default();
        fs::write(dir.join("app.json"), text).unwrap();
        for (bit, name) in [(1,"app.ts"), (2,"data/Cargo.toml"), (4,"app.forma")] {
            let file = dir.join(name);
            if flags & bit != 0 { fs::write(file, "").unwrap(); }
            else if file.exists() { fs::remove_file(file).unwrap(); }
        }
        let app = flags&8 == 0;
        let path = dir.join(if app {"app.contract"} else {"lib.contract"});
        let design = match contract::design_path(&path) {
            None => u32::MAX,
            Some(p) if p==dir.join("app.forma") => 12,
            Some(p) => {assert_eq!(p,dir.join("other.forma")); 11}
        };
        let named = if json["forma"].is_string() {11} else {u32::MAX};
        println!("{} {} {} {} {} {} {} {} {}", flags&1!=0,flags&2!=0,count(&json["modules"]),
                 count(&json["hatches"]),contract::code_beside(&path),named,app,flags&4!=0,design);
    }
}
