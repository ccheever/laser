use serde_json::json;
fn main(){
    let rosters = [
        r#"[]"#,r#" [ "tile", "map", "", "tile" ] "#,
        r#"["abc","\u0061bc","\ud83d\ude80","🚀","a\n\t\b\f\r\/\\\""]"#,
        r#"["\u0000"]"#," [\t\r\n\"é\" ]  ","", "null","[","[\"no end",
        r#"["a",]"#, r#"["a""b"]"#,r#"[{}]"#,r#"["\ud800"]"#,
        r#"["\udfff"]"#, r#"["\x41"]"#,"[0]","[] []","[true]"
    ];
    for raw in rosters {
        let names=serde_json::from_slice::<Vec<String>>(raw.as_bytes()).ok();
        println!("{}",json!([raw,names]));
    }
}
