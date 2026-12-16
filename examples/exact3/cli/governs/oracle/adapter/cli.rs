use crate::{answer::Answer, host};
use exact_op::{Outcome, Request};
use serde_json::json;
use std::path::Path;
pub fn render(a: &Answer, asked: &str) -> String {
    FromK::from_k(host::call(Path::new(""), 19, json!([a.to_k(), asked])))
}
pub fn run(request: &Request) -> Outcome {
    let mut v = host::call(Path::new(""), 20, json!([request.cwd.to_k(), request.target]));
    Outcome {
        result: v["result"].take(),
        text: host::field(&mut v, "text"),
        findings: host::field(&mut v, "findings"),
        ..Default::default()
    }
}
#[cfg(test)]
fn pattern_for(path: &str, kind: &str) -> String {
    FromK::from_k(host::call(Path::new(""), 21, json!([path, kind])))
}
