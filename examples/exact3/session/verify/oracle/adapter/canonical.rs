use exact_core_engine::CanonicalCore;
use std::path::Path;
include!("project.rs");
include!("index.rs");
include!("inventory.rs");
include!("closed.rs");

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CanonicalState {
    pub digest: [u8; 32],
    pub bytes: Vec<u8>,
    pub opaque: Vec<&'static str>,
    pub boundary_violations: Vec<&'static str>,
    pub work_items: usize,
    pub work_bytes: usize,
}

impl CanonicalState {
    pub fn from_core(
        core: CanonicalCore,
        provider_key: Option<&[u8]>,
        force_hash_collision: bool,
    ) -> Self {
        let (bytes, digest) = projected(core.bytes, provider_key, force_hash_collision);
        Self {
            work_bytes: bytes.len(),
            bytes,
            digest,
            opaque: core.opaque,
            boundary_violations: core.boundary_violations,
            work_items: core.work_items,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StaticClass {
    Fixed,
    CrossSessionCounter,
    InternTable,
    Diagnostic,
}
