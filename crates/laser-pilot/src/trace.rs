use crate::value::TaskId;
use laser_core::{Json, sha256::Sha256};

#[derive(Clone, Debug, Default)]
pub struct Trace {
    pub records: Vec<Json>,
    pub enabled: bool,
    next: u64,
}

impl Trace {
    pub fn new() -> Self {
        Self {
            enabled: true,
            ..Self::default()
        }
    }
    pub fn emit(
        &mut self,
        task: TaskId,
        kind: &str,
        fields: impl IntoIterator<Item = (&'static str, Json)>,
    ) {
        if !self.enabled {
            return;
        }
        let mut j = Json::object();
        j.set("kind", kind);
        j.set("task", task as i64);
        j.set("seq", self.next as i64);
        self.next += 1;
        for (key, value) in fields {
            j.set(key, value);
        }
        self.records.push(j);
    }
    pub fn lines(&self) -> String {
        self.records
            .iter()
            .map(Json::to_string_compact)
            .collect::<Vec<_>>()
            .join("\n")
    }
}

pub fn redacted(bytes: &[u8]) -> Json {
    let mut hash = Sha256::new();
    hash.update(bytes);
    let mut j = Json::object();
    j.set("length", bytes.len() as i64);
    j.set("digest", format!("sha256:{}", hash.finish_hex()));
    j
}
