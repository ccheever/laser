use crate::host::{self, Session};
use serde_json::json;
use std::cell::RefCell;
use std::path::Path;

impl Status {
    pub fn word(self) -> &'static str {
        match self {
            Self::Holds => "holds",
            Self::Fails => "fails",
            Self::Unmeasured => "unmeasured",
        }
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

#[derive(Debug, Default, serde::Deserialize)]
pub struct Record {
    pub documents: Vec<Document>,
    pub problems: Vec<Problem>,
    #[serde(skip)]
    pub(crate) session: RefCell<Session>,
}
impl Record {
    fn load(root: &Path, op: u32, input: serde_json::Value) -> std::io::Result<Self> {
        let mut host = Session::default();
        let data = host.call(root, op, input);
        if let Some(msg) = data.as_str() {
            return Err(std::io::Error::other(msg.to_owned()));
        }
        let mut rec: Self = serde_json::from_value(data)?;
        rec.session = RefCell::new(host);
        Ok(rec)
    }
    pub fn read(root: &Path) -> std::io::Result<Self> {
        Self::load(root, 2, json!(null))
    }
    pub fn parse(files: &[(String, String)]) -> Self {
        Self::load(Path::new(""), 1, json!(files)).unwrap()
    }
    pub fn get(&self, number: &str) -> Option<&Document> {
        let i = self
            .session
            .borrow_mut()
            .call(Path::new(""), 100, json!(number));
        self.documents.get(i.as_u64()? as usize)
    }
}
