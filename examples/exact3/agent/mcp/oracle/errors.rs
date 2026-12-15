// Capture the public error strings independently from the RPC traces.
use exact_agent_mcp::{ContextError as C, DevPreflightSession, RegisterError as R};
use serde_json::json;

fn main() {
    let mut s = DevPreflightSession::new(".").unwrap();
    let deep = "[".repeat(128);
    for input in [
        "[1",
        "{",
        "\"x",
        " ",
        "{\"x\" 1}",
        "[1 1]",
        "{\"x\":1 1}",
        "falsx",
        "?",
        r#""\x""#,
        "[01]",
        "[1e4096]",
        r#""\uDC00""#,
        "\"\t\"",
        "{x:1}",
        r#""\uD800\u0041""#,
        "[1,]",
        "{} x",
        r#""\uD800""#,
        &deep,
        "{\n\"é\":\n  ?}",
    ] {
        let result = s.handle_line(input).unwrap();
        assert!(result.contains("-32700"), "{result}");
        println!("{}", json!([input, result]));
    }
    for msg in [
        R::EmptyName.to_string(),
        R::DuplicateName("x".into()).to_string(),
        R::ParamCountMismatch {
            expected: 3,
            found: 5,
        }
        .to_string(),
        R::InvalidParamName("x".into()).to_string(),
        R::DuplicateParamName("x".into()).to_string(),
        R::InvalidHandoffRoute("x".into()).to_string(),
        R::EmptyReadCollections.to_string(),
        C::InvalidRoute("x".into()).to_string(),
        C::TooManyQueryParams { found: 3, limit: 5 }.to_string(),
        C::TooManySelectionItems { found: 3, limit: 5 }.to_string(),
        C::InvalidEntry("x".into()).to_string(),
        C::TooLarge { bytes: 3, limit: 5 }.to_string(),
    ] {
        println!("{}", json!([msg]));
    }
}
