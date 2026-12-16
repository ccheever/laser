// The serde_json reader depth applies to each input separately.
pub fn limits() -> Vec<exact_cli::spec::OpSpec> {
    let deep = format!("{}0{}", "[".repeat(127), "]".repeat(127)).leak() as &'static str;
    let defs = r#"{"$defs":{"a":4,"input":null,"z":5,"ñ":-1.2345678901234567},"x":1.0000000000000002}"#;
    [deep, defs].into_iter().map(|output| exact_cli::spec::OpSpec {
        target: None,
        output,
        refused: Some(deep),
        ..exact_cli::table::OPERATIONS[0]
    }).collect()
}
