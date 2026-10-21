//! Deterministic Pilot event stream. Each record starts with `kind`, `task`, and
//! a monotonically increasing `seq`; field insertion order is stable too.
//!
//! @ref LLP 0001.003#32-the-trace — logical close and host retirement are separate events
//! @ref LLP 0007#summary — census includes task frames and detached fake operation roots
//!
//! Runner epilogue (part of the fixture trace contract): once every task ends
//! without a fatal trap, consuming the root task result emits one `resource`
//! record with `action: "close"`, its resource `id`, and `owner: 0`. `run_main`
//! then emits its result `value`; test runs have no implicit result observation.
//! Both runners emit a `retention` census labelled `after-drain` if all tasks
//! ended, or `stopped` otherwise. A fatal trap skips root close but still emits
//! the census. Unreachable managed graphs are garbage, including cycles.
//! `unreachable_cycles` and `unreachable_cycle_objects` describe what explicit-break
//! reference counting would retain and what the v0.2 collector reclaims; they
//! are observations, never automatic test failures.
//!
//! Explicit `trace.census(label)` uses the same census fields: `label`, `live`,
//! `collectable`, `unreachable_cycles`, `unreachable_cycle_objects`, `reachable`, `pending_ops`,
//! `pending_retained`, and `root_sets`. `root_sets.fake_net_pending` is distinct
//! from task roots; detached operations retain their buffer and fenced token.
//! Heap IDs, root names, and pending operation IDs are walked in ordered
//! collections. Neither wall time nor Rust hash iteration enters the stream.
//! Changes to this epilogue or census shape require re-verifying CLI goldens.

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
    pub fn emit<'a>(
        &mut self,
        task: TaskId,
        kind: &str,
        fields: impl IntoIterator<Item = (&'a str, Json)>,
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
