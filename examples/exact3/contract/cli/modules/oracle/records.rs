#![allow(dead_code)]
// Build this probe beside the stock modules, then beside the installed
// ones. The full CLI suite need not request Rust emission for a module.
use contract::CompileError;
use contract_syntax::{Field, ModuleDecl, ModuleKind, Span, TypeExpr};
mod module_events;
mod modules;
mod shape_schema;

fn main() {
    // MODULE_FIXTURE
    let m = module("sample");
    let shapes = modules::records(&m);
    assert!(!shapes.is_empty());
    println!("{shapes:?}");
    let ty = TypeExpr::Named("word".into(), Span::default());
    println!("{}", modules::written(&ty));
    #[cfg(check_adapter)]
    cli_k::check_written(|| modules::written(&ty));
}
