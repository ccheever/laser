use crate::{resource::quote, sanitize};
use std::collections::BTreeMap;

pub struct Modules {
    pub loaders: BTreeMap<String, String>,
    pub configs: BTreeMap<String, serde_json::Value>,
    pub views: BTreeMap<String, (String, String)>,
    pub grants: String,
}
impl Modules {
    pub fn enabled(&self) -> bool {
        !self.loaders.is_empty()
    }
    pub fn has_views(&self) -> bool {
        !self.views.is_empty()
    }
}
pub struct Facts {
    pub modules: Modules,
}
pub struct Plan {
    pub facts: Facts,
    pub routes: Vec<()>,
}
include!("runtime_body.rs");
