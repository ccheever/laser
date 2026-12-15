use super::{ca::*,Doc};
use contract_syntax::*;
use std::collections::{BTreeMap,BTreeSet};
#[path="reference_gates.rs"]
mod gates;
#[path="reference_arity.rs"]
mod arity;
#[path="reference_sends.rs"]
mod sends;

pub fn diagnostics(op:u32, _: &Doc, ck:&contract_types::Checked<'_>)->Vec<AnalyzeError> {
    match op {
        2=>gates::check(&ck.expanded.root,&ck.file.fns),
        4=>sends::check(&ck.expanded.root),
        6=>arity::check(ck.file,&ck.types,&ck.expanded.root).err().into_iter().collect(),
        _=>unreachable!(),
    }
}
pub fn later(_: &Doc,body:&[Stmt], prior:&[&str], defs:&[Binding])->bool {
    let mut written=prior.iter().copied().collect();
    let derives=defs.iter().map(|d|(d.name.as_str(),d)).collect();
    later_read(body,&mut written,&derives)
}
