use super::*;
#[test]
fn empty_package_registers_complete_prelude() {
    let mut diags = Diagnostics::new();
    let tables = check_package(&[], &mut diags);
    assert!(!diags.has_errors());
    assert!(
        tables
            .defs
            .iter()
            .any(|d| d.builtin.as_deref() == Some("http.get"))
    );
    assert!(
        tables
            .fn_sigs
            .values()
            .all(|s| !s.ret.is_error() && s.params.iter().all(|(_, _, t)| !t.is_error()))
    );
}

use crate::tables::FnSig;
use crate::types::*;
use laser_core::{FileId, NodeId, Span};
use laser_syntax::ast::ParamMode;
use laser_syntax::ast::*;
use std::cell::Cell;
#[path = "tests_core.rs"]
mod core_cases;
#[path = "tests_ownership.rs"]
mod ownership_cases;
#[path = "tests_prelude.rs"]
mod prelude_cases;
#[derive(Default)]
struct B {
    next: Cell<u32>,
}
impl B {
    fn id(&self) -> NodeId {
        let n = self.next.get();
        self.next.set(n + 1);
        NodeId(n)
    }
    fn span(&self) -> Span {
        Span::new(FileId(0), self.next.get(), self.next.get() + 1)
    }
    fn ident(&self, n: &str) -> Ident {
        Ident {
            id: self.id(),
            span: self.span(),
            name: n.into(),
        }
    }
    fn path(&self, n: &str) -> Path {
        Path {
            id: self.id(),
            span: self.span(),
            segments: n
                .split('.')
                .map(|n| PathSegment {
                    name: self.ident(n),
                    args: vec![],
                })
                .collect(),
        }
    }
    fn ty(&self, s: &str) -> Type {
        let kind = if s == "()" {
            TypeKind::Tuple(vec![])
        } else if let Some(s) = s.strip_prefix("[]") {
            TypeKind::View {
                mutable: false,
                elem: Box::new(self.ty(s)),
            }
        } else if let Some((base, r)) = s.split_once(" @") {
            TypeKind::Region {
                inner: Box::new(self.ty(base)),
                region: self.ident(r),
            }
        } else {
            let (name, args) = s
                .split_once('<')
                .map(|(n, a)| (n, split_types(a.strip_suffix('>').unwrap_or(a))))
                .unwrap_or((s, vec![]));
            let mut p = self.path(name);
            if let Some(last) = p.segments.last_mut() {
                last.args = args.iter().map(|s| self.ty(s)).collect();
            }
            TypeKind::Path(p)
        };
        Type {
            id: self.id(),
            span: self.span(),
            kind,
        }
    }
    fn ft(&self, params: Vec<Type>, ret: Type) -> Type {
        Type {
            id: self.id(),
            span: self.span(),
            kind: TypeKind::Fn {
                is_async: false,
                param_modes: vec![ParamMode::Default; params.len()],
                params,
                ret: Some(Box::new(ret)),
                effects: None,
                uses: None,
            },
        }
    }
    fn expr(&self, kind: ExprKind) -> Expr {
        Expr {
            id: self.id(),
            span: self.span(),
            kind,
        }
    }
    fn int(&self, n: u128) -> Expr {
        self.expr(ExprKind::Lit(Lit::Int(n)))
    }
    fn bool(&self, v: bool) -> Expr {
        self.expr(ExprKind::Lit(Lit::Bool(v)))
    }
    fn string(&self, v: &str) -> Expr {
        self.expr(ExprKind::Lit(Lit::Str(v.into())))
    }
    fn unit(&self) -> Expr {
        self.expr(ExprKind::Lit(Lit::Unit))
    }
    fn name(&self, n: &str) -> Expr {
        self.expr(ExprKind::Path(self.path(n)))
    }
    fn call(&self, n: &str, args: Vec<Expr>) -> Expr {
        self.expr(ExprKind::Call {
            callee: Box::new(self.name(n)),
            args,
        })
    }
    fn method(&self, e: Expr, n: &str, args: Vec<Expr>) -> Expr {
        self.expr(ExprKind::MethodCall {
            receiver: Box::new(e),
            method: self.ident(n),
            turbofish: vec![],
            args,
        })
    }
    fn binary(&self, a: Expr, op: BinOp, b: Expr) -> Expr {
        self.expr(ExprKind::Binary {
            op,
            lhs: Box::new(a),
            rhs: Box::new(b),
        })
    }
    fn field_expr(&self, e: Expr, n: &str) -> Expr {
        self.expr(ExprKind::Field {
            base: Box::new(e),
            name: self.ident(n),
        })
    }
    fn list(&self, es: Vec<Expr>) -> Expr {
        self.expr(ExprKind::List(es))
    }
    fn stmt(&self, kind: StmtKind) -> Stmt {
        Stmt {
            id: self.id(),
            span: self.span(),
            kind,
        }
    }
    fn es(&self, e: Expr) -> Stmt {
        self.stmt(StmtKind::Expr(e))
    }
    fn pat(&self, kind: PatternKind) -> Pattern {
        Pattern {
            id: self.id(),
            span: self.span(),
            kind,
        }
    }
    fn bindpat(&self, n: &str) -> Pattern {
        self.pat(PatternKind::Binding {
            name: self.ident(n),
            sub: None,
        })
    }
    fn let_(&self, n: &str, ty: Option<&str>, init: Expr) -> Stmt {
        self.letmut(n, ty, init, false)
    }
    fn letmut(&self, n: &str, ty: Option<&str>, init: Expr, mutable: bool) -> Stmt {
        self.stmt(StmtKind::Let {
            ghost: false,
            mutable,
            pat: self.bindpat(n),
            ty: ty.map(|s| self.ty(s)),
            init,
        })
    }
    fn block(&self, stmts: Vec<Stmt>) -> Block {
        Block {
            id: self.id(),
            span: self.span(),
            stmts,
        }
    }
    fn param(&self, n: &str, t: &str, mode: ParamMode) -> Param {
        Param {
            id: self.id(),
            span: self.span(),
            attrs: vec![],
            mode,
            name: self.ident(n),
            ty: self.ty(t),
        }
    }
    fn item(&self, kind: ItemKind) -> Item {
        Item {
            id: self.id(),
            span: self.span(),
            docs: vec![],
            attrs: vec![],
            is_pub: false,
            kind,
        }
    }
    fn fun(&self, n: &str, params: Vec<Param>, ret: &str, stmts: Vec<Stmt>) -> Item {
        self.item(ItemKind::Fn(FnDecl {
            name: self.ident(n),
            is_async: false,
            generics: vec![],
            self_param: None,
            params,
            ret: Some(self.ty(ret)),
            effects: None,
            uses: vec![],
            requires: vec![],
            ensures: vec![],
            decreases: None,
            body: FnBody::Block(self.block(stmts)),
        }))
    }
    fn test(&self, n: &str, stmts: Vec<Stmt>) -> Item {
        self.item(ItemKind::Test(TestDecl {
            is_property: false,
            name_span: self.span(),
            name: n.into(),
            body: self.block(stmts),
        }))
    }
    fn row(&self, names: &[&str]) -> EffectRow {
        EffectRow {
            id: self.id(),
            span: self.span(),
            effects: names.iter().map(|n| self.ident(n)).collect(),
            plus: vec![],
        }
    }
    fn field(&self, n: &str, t: &str) -> Field {
        Field {
            id: self.id(),
            span: self.span(),
            name: self.ident(n),
            ty: self.ty(t),
        }
    }
    fn record(&self, n: &str, form: Option<Form>, fields: Vec<Field>) -> Item {
        self.item(ItemKind::Type(TypeDecl {
            name: self.ident(n),
            form,
            generics: vec![],
            def: TypeDef::Record(fields),
        }))
    }
    fn rec(&self, n: &str, fields: Vec<(&str, Expr)>) -> Expr {
        self.expr(ExprKind::Record {
            path: self.path(n),
            fields: fields
                .into_iter()
                .map(|(n, e)| FieldInit {
                    id: self.id(),
                    span: self.span(),
                    name: self.ident(n),
                    value: Some(e),
                })
                .collect(),
        })
    }
    fn generic(&self, n: &str, bounds: &[&str]) -> GenericParam {
        GenericParam {
            id: self.id(),
            span: self.span(),
            name: self.ident(n),
            bounds: bounds.iter().map(|n| self.path(n)).collect(),
        }
    }
    fn attr(&self, n: &str, args: &[&str]) -> Attr {
        Attr {
            id: self.id(),
            span: self.span(),
            name: self.ident(n),
            args: args.iter().map(|n| AttrArg::Ident(self.ident(n))).collect(),
        }
    }
    fn file(&self, items: Vec<Item>) -> File {
        File {
            id: self.id(),
            span: self.span(),
            file: FileId(0),
            profile: None,
            items,
        }
    }
    fn run(&self, items: Vec<Item>) -> (Tables, Diagnostics) {
        let mut d = Diagnostics::new();
        let t = check_package(&[self.file(items)], &mut d);
        (t, d)
    }
}
fn split_types(s: &str) -> Vec<&str> {
    let mut d = 0;
    let mut start = 0;
    let mut out = vec![];
    for (i, c) in s.char_indices() {
        match c {
            '<' => d += 1,
            '>' => d -= 1,
            ',' if d == 0 => {
                out.push(s[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    if !s[start..].is_empty() {
        out.push(s[start..].trim());
    }
    out
}
fn decl(t: &Tables, n: &str) -> DefId {
    DefId(
        t.defs
            .iter()
            .position(|d| d.name == n && d.span.is_some())
            .unwrap() as u32,
    )
}
fn sig<'a>(t: &'a Tables, n: &str) -> &'a FnSig {
    &t.fn_sigs[&decl(t, n)]
}
fn codes(d: &Diagnostics) -> Vec<&'static str> {
    d.items.iter().map(|d| d.code).collect()
}
fn clean(d: &Diagnostics) {
    assert!(!d.has_errors(), "{:#?}", d.items);
}
fn has(d: &Diagnostics, code: &str) {
    assert!(
        codes(d).contains(&code),
        "expected {code}, got {:#?}",
        d.items
    );
}
fn function(i: &mut Item) -> &mut FnDecl {
    if let ItemKind::Fn(f) = &mut i.kind {
        f
    } else {
        panic!("test item is not a function")
    }
}

#[path = "tests_edges.rs"]
mod edge_cases;
#[path = "tests_extended.rs"]
mod extended_cases;

#[path = "tests_integration.rs"]
mod parser_integration;

#[path = "tests_review.rs"]
mod review_cases;

#[path = "tests_review2.rs"]
mod review2;

// Legacy fixtures above use explicit discards and owned callbacks where the
// second-iteration contract changed their formerly valid spelling.
#[path = "tests_amendments.rs"]
mod amendments;

#[path = "tests_amendment_review.rs"]
mod amendment_review;
#[path = "tests_composition.rs"]
mod composition;
#[path = "tests_composition_review.rs"]
mod composition_review;
