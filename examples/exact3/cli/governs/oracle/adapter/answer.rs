use crate::{
    copied::{self, Copy},
    host,
    record::Record,
    tree::Source,
};
use serde_json::{from_value, json};
use std::path::Path;
fn word<'de, D: serde::Deserializer<'de>>(d: D) -> Result<&'static str, D::Error> {
    use serde::Deserialize;
    let s = String::deserialize(d)?;
    [
        "full",
        "stub",
        "file",
        "absent",
        "directory",
        "holds",
        "fails",
        "unmeasured",
    ]
    .into_iter()
    .find(|x| *x == s)
    .ok_or_else(|| serde::de::Error::custom("unknown K enum tag"))
}
pub fn governing(record: &Record, path: &str) -> Vec<Governing> {
    from_value(
        record
            .session
            .borrow_mut()
            .call(Path::new(""), 101, json!(path)),
    )
    .unwrap()
}
pub fn decisions(root: &Path, record: &Record, files: &[String]) -> (Vec<Decision>, Vec<Unknown>) {
    from_value(record.session.borrow_mut().call(root, 102, json!(files))).unwrap()
}
pub fn checks(documents: &[Governing], copies: &[Copy], path: &str) -> Vec<Check> {
    from_value(host::call(
        Path::new(""),
        11,
        json!([documents, copies, path]),
    ))
    .unwrap()
}
pub fn answer(root: &Path, record: &Record, path: &str) -> Answer {
    from_value(record.session.borrow_mut().call(root, 103, json!(path))).unwrap()
}
type Word = &'static str;
