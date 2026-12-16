use crate::host;
use serde_json::json;
use std::path::Path;

impl Status {
    pub fn word(self) -> &'static str {
        crate::host::word(self as u32 + 0)
    }
}
impl Pattern {
    pub fn is_dir(&self) -> bool {
        host::gv_matches(self.text.as_bytes(), b"", 0).unwrap()
    }
    pub fn contains(&self, path: &str) -> bool {
        host::gv_matches(self.text.as_bytes(), path.as_bytes(), 1).unwrap()
    }
    pub fn within(&self, path: &str) -> bool {
        host::gv_matches(self.text.as_bytes(), path.as_bytes(), 2).unwrap()
    }
}
pub fn is_number(s: &str) -> bool {
    host::gv_is_number(s.as_bytes()).unwrap()
}

// As stock: the public documents and problems, and the private
// `by_number` K computed when it read them. Every query sends K the
// caller's current documents; nothing of K's is kept between calls.
#[derive(Debug, Default)]
pub struct Record {
    pub documents: Vec<Document>,
    pub problems: Vec<Problem>,
    by_number: std::collections::BTreeMap<String, usize>,
}
impl Record {
    fn load(root: &Path, op: u32, input: serde_json::Value) -> std::io::Result<Self> {
        let mut session = host::Session::default();
        let mut data = session.call(root, op, input);
        if !data.is_object() {
            // K stopped on a failed read and names it; the error is the one
            // the host's request returned, kind and all.
            return Err(session.error(data));
        }
        Ok(Record {
            documents: crate::host::field(&mut data, "documents"),
            problems: crate::host::field(&mut data, "problems"),
            by_number: crate::host::field(&mut data, "index"),
        })
    }
    pub fn read(root: &Path) -> std::io::Result<Self> {
        Self::load(root, 2, json!(null))
    }
    pub fn parse(files: &[(String, String)]) -> Self {
        Self::load(Path::new(""), 1, files.to_k()).unwrap()
    }
    pub fn get(&self, number: &str) -> Option<&Document> {
        let i: Option<usize> = FromK::from_k(host::call(Path::new(""), 100, json!([self.index(), number])));
        i.map(|i| &self.documents[i])
    }
    pub(crate) fn index(&self) -> serde_json::Value {
        serde_json::Value::Object(self.by_number.iter().map(|(k, v)| (k.clone(), v.to_k())).collect())
    }
}
