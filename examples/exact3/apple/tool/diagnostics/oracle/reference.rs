use exact_apple_tool::Failure;
use exact_diag::{ids, Class};
use serde_json::json;

fn main() {
    let error = contract::compile("not a component").unwrap_err();
    for (tag, failure) in [
        Failure::usage(ids::CLI_UNKNOWN_FLAG, "unknown option"),
        Failure::environment("no iOS runtime"),
        Failure::finding("label has no ink", &["cargo", "test"]),
        Failure::Admission(vec![]),
        Failure::from("unreadable product"),
        Failure::Compile(Box::new(error)),
    ].into_iter().enumerate() {
        let rank = match failure.class() {
            Class::Finding => 1,
            Class::Usage => 2,
            Class::Environment => 3,
            Class::Internal => 4,
        };
        println!("{}", json!(["class", tag, rank]));
    }
}
