use crate::{answer::Answer, host};
use exact_op::{Outcome, Request};
use serde_json::{from_value, json};
use std::path::Path;
pub fn render(a: &Answer, asked: &str) -> String {
    from_value(host::call(Path::new(""), 19, json!([a, asked]))).unwrap()
}
pub fn run(request: &Request) -> Outcome {
    let mut v = host::call(Path::new(""), 20, json!([request.cwd, request.target]));
    Outcome {
        result: v["result"].take(),
        text: from_value(v["text"].take()).unwrap(),
        findings: from_value(v["findings"].take()).unwrap(),
        ..Default::default()
    }
}
#[cfg(test)]
fn pattern_for(path: &str, kind: &str) -> String {
    from_value(host::call(Path::new(""), 21, json!([path, kind]))).unwrap()
}
