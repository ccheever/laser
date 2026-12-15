use crate::{
    copied::{self, Copy},
    host,
    record::Record,
    tree::Source,
};
use serde_json::json;
use std::path::Path;
pub fn governing(record: &Record, path: &str) -> Vec<Governing> {
    FromK::from_k(
        record
            .session
            .borrow_mut()
            .call(Path::new(""), 101, json!(path)),
    )
}
pub fn decisions(root: &Path, record: &Record, files: &[String]) -> (Vec<Decision>, Vec<Unknown>) {
    FromK::from_k(record.session.borrow_mut().call(root, 102, files.to_k()))
}
pub fn checks(documents: &[Governing], copies: &[Copy], path: &str) -> Vec<Check> {
    FromK::from_k(host::call(
        Path::new(""),
        11,
        json!([documents.to_k(), copies.to_k(), path]),
    ))
}
pub fn answer(root: &Path, record: &Record, path: &str) -> Answer {
    FromK::from_k(record.session.borrow_mut().call(root, 103, json!(path)))
}
