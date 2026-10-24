//! Source-shaped, checked fragment extraction. Deliberately independent of native::ir.
//! @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — extraction stays trusted until S6
mod check;
mod print;
#[cfg(test)]
mod tests;
mod walk;

use laser_core::{Diagnostic, SourceMap};
use laser_sema::{DefId, Res, Tables};
use laser_syntax::ast::*;
use std::collections::BTreeMap;

pub struct Checked<'a> {
    pub(crate) tables: &'a Tables,
    pub(crate) functions: BTreeMap<DefId, (&'a Item, &'a FnDecl)>,
    pub(crate) closure: Vec<DefId>,
    pub(crate) chains: BTreeMap<DefId, Vec<DefId>>,
    pub(crate) entry: DefId,
    pub outside: Vec<String>,
}

pub struct Snapshot {
    pub modules: BTreeMap<String, String>,
    pub functions: usize,
    pub outside: Vec<String>,
}

pub struct Provenance<'a> {
    pub source: &'a str,
    pub semantics: &'a str,
    pub relation: &'a str,
    pub check_access: bool,
}

pub fn check<'a>(
    files: &'a [File],
    tables: &'a Tables,
    entry: &str,
) -> Result<Checked<'a>, Vec<Diagnostic>> {
    check::check(files, tables, entry)
}

impl Checked<'_> {
    pub fn lexer_contract(&self) -> Result<(), Vec<Diagnostic>> {
        check::lexer_contract(self)
    }
    /// Build all terms in memory before the CLI creates an output directory.
    pub fn print(
        &self,
        sources: &SourceMap,
        provenance: Provenance<'_>,
    ) -> Result<Snapshot, Vec<Diagnostic>> {
        print::print(self, sources, provenance)
    }
}

pub(crate) fn def(t: &Tables, node: laser_core::NodeId) -> Option<DefId> {
    match t.res(node) {
        Some(Res::Def(d) | Res::SelfValue(d)) => Some(d),
        _ => None,
    }
}

pub(crate) fn identity(item: &Item) -> Option<&str> {
    match item.attr("id")?.args.first()? {
        AttrArg::Str(_, s) => Some(s),
        _ => None,
    }
}

pub(crate) fn predicate(name: &str) -> Option<&'static str> {
    Some(match name {
        "letter" => "a3fc2b4958a8",
        "digit" => "3b963f8c22a5",
        "word" => "b0abd71ed059",
        "space" => "30d5dc1557a6",
        "hex" => "f065771e86ab",
        _ => return None,
    })
}
