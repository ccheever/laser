use serde_json::{json, Value};

#[path="permissions_ref.rs"]
mod reference;

pub fn cases() {
    for case in [
        json!([]), json!([null, "x", {"name":false}]),
        json!([{"name":false,"grantedBy":"a"},{"name":"a","grantedBy":""}]),
        json!([{"name":"a","grantedBy":"a","requires":{"t":[1,"a","other"]}}]),
        json!([{"name":"a","grantedBy":"b"},{"name":"b","grantedBy":"a"}]),
        json!([{"name":"a","grantedBy":"b"},{"name":"a","grantedBy":"c"},{"name":"c","grantedBy":"a"}]),
        json!([{"name":"a","requires":{"ios":["b"]}},{"name":"b","requires":{"linux":["a"]}}]),
        json!([{"name":"a","requires":{"t":["b","c"]}},{"name":"b"},{"name":"c","grantedBy":"a"}]),
        json!([{"name":"x","grantedBy":"b"},{"name":"b","requires":{"w":["z","c"]}},
               {"name":"c","grantedBy":"b"}]),
        json!([{"name":"a","requires":{"z":["b"],"a":["c"]}},{"name":"b","grantedBy":"a"},
               {"name":"c","grantedBy":"a"}]),
        json!([{"name":"a","grantedBy":"b","requires":{"a":["c"]}},{"name":"b","grantedBy":"a"},
               {"name":"c","grantedBy":"a"}]),
        json!([{"name":"","requires":{"":["b"]}},{"name":"b","grantedBy":""}]),
        json!([{"name":"á","requires":{"🥁":["b"]}},{"name":"b","requires":{"🥁":["á"]}}]),
        json!([{"name":"a","requires":{"i":["b","b"],"j":[]}},
               {"name":"b","requires":{"i":["c"]}},{"name":"c","requires":{"i":["a"]}}]),
        json!([{"name":"a","requires":{"a":1}},{"name":"b","grantedBy":false}]),
    ] {
        let answer=reference::acyclic(case.as_array().unwrap()).err().unwrap_or_default();
        println!("{case}\t{}",Value::String(answer));
    }
}

// Keep the spelling of raw keys. A Value tape cannot represent two
// occurrences of one key or the order in which the parser sees them.
pub fn raw_cases() {
    for src in [
        r#"[{"name":"a","requires":{"z":["b"]}},{"name":"b","grantedBy":"a"},{"name":"c","requires":{"a":["d"]}},{"name":"d","grantedBy":"c"}]"#,
        r#"[{"name":"c","requires":{"a":["d"]}},{"name":"d","grantedBy":"c"},{"name":"a","requires":{"z":["b"]}},{"name":"b","grantedBy":"a"}]"#,
        r#"[{"name":"a","requires":{"z":["b"]}},{"name":"b","grantedBy":"a"},{"name":"c","requires":{"a":["d"],"\u0061":[]}},{"name":"d","grantedBy":"c"}]"#,
        r#"[{"name":"a","requires":{"z":["b"]}},{"name":"b","grantedBy":"a"},{"name":"c","requires":{"\u0061":[],"a":["d"]}},{"name":"d","grantedBy":"c"}]"#,
        r#"[{"name":"a","requires":{"z":[],"a":[],"a":[]}},{"name":"b","requires":{"z":[]}}]"#,
        r#"[{"name":"a","grantedBy":"b","grantedBy":null},{"name":"b","grantedBy":"a"}]"#,
        r#"[{"name":"a","grantedBy":null,"grantedBy":"b"},{"name":"b","grantedBy":"a"}]"#,
        r#"[{"name":"a","requires":{"t":["b"]}},{"name":"b","grantedBy":"a"},{"name":"c","grantedBy":"d"},{"name":"d","grantedBy":"c"}]"#,
        r#"[{"name":"a","requires":{"z":["b"],"a":["x"]}},{"name":"b","grantedBy":"a"}]"#,
    ] {
        let items: Vec<Value> = serde_json::from_str(src).unwrap();
        let why=reference::acyclic(&items).err().unwrap_or_default();
        println!("{src}\t{}",Value::String(why));
    }
}
