use crate::{
    copied::{self, Copy},
    host,
    record::Record,
    tree::Source,
};
use serde_json::json;
use std::path::Path;
pub fn governing(record: &Record, path: &str) -> Vec<Governing> {
    FromK::from_k(host::call(Path::new(""), 101, json!([record.documents.to_k(), path])))
}
pub fn decisions(root: &Path, record: &Record, files: &[String]) -> (Vec<Decision>, Vec<Unknown>) {
    FromK::from_k(host::panics(host::call(
        root,
        102,
        json!([record.documents.to_k(), record.index(), files.to_k()]),
    )))
}
pub fn checks(documents: &[Governing], copies: &[Copy], path: &str) -> Vec<Check> {
    FromK::from_k(host::call(
        Path::new(""),
        11,
        json!([documents.to_k(), copies.to_k(), path]),
    ))
}
pub fn answer(root: &Path, record: &Record, path: &str) -> Answer {
    FromK::from_k(host::panics(host::call(
        root,
        103,
        json!([record.documents.to_k(), record.index(), path]),
    )))
}
