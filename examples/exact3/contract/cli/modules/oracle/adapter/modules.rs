use crate::CompileError;
#[cfg(test)]
use contract_syntax::{Expr, Field, ModuleKind, Span, Stmt};
use contract_syntax::{File, ModuleDecl, ShapeDecl, TypeExpr, scope::Scope};

mod output;
pub(crate) mod store;
use store::Doc;

pub(crate) fn written(ty: &TypeExpr) -> String {
    let mut d = Doc::default();
    let t = d.ty(ty);
    let (result, id, status) = d.run(3, t);
    assert_eq!(status, 0);
    result.string(id)
}
pub(crate) fn records(m: &ModuleDecl) -> Vec<ShapeDecl> {
    let mut d = Doc::default();
    let module = d.module(m);
    let (result, id, status) = d.run(4, module);
    assert_eq!(status, 0);
    result
        .items(id)
        .iter()
        .map(|&x| result.shape_at(x))
        .collect()
}
pub(crate) fn desugar(file: &mut File, scopes: &[Scope]) -> Result<(), Vec<CompileError>> {
    let mut d = Doc::default();
    let root = d.input(file, scopes);
    let (result, id, status) = d.run(0, root);
    result.write_file(result.get(root, 0), file);
    if status == 0 {
        Ok(())
    } else {
        Err(result.errors(id))
    }
}
