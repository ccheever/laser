use laser_core::{FileId, NodeId, Span};
use laser_syntax::ast::*;
use std::cell::Cell;

#[derive(Default)]
pub(super) struct Ast(Cell<u32>);
impl Ast {
    pub fn http_get(&self, net: Expr, path: &str) -> Expr {
        let client = self.method(
            self.method(net, "https_origin", vec![self.s("https://fake.invalid")]),
            "unwrap",
            vec![],
        );
        self.method(client, "get", vec![self.s(path)])
    }
    pub fn id(&self) -> NodeId {
        let id = self.0.get();
        self.0.set(id + 1);
        NodeId(id)
    }
    pub fn span(&self) -> Span {
        Span::new(FileId(0), 1, 2)
    }
    pub fn ident(&self, name: &str) -> Ident {
        Ident {
            id: self.id(),
            span: self.span(),
            name: name.into(),
        }
    }
    pub fn path(&self, name: &str) -> Path {
        Path {
            id: self.id(),
            span: self.span(),
            segments: name
                .split('.')
                .map(|n| PathSegment {
                    name: self.ident(n),
                    args: vec![],
                })
                .collect(),
        }
    }
    pub fn ty(&self, name: &str) -> Type {
        Type {
            id: self.id(),
            span: self.span(),
            kind: TypeKind::Path(self.path(name)),
        }
    }
    pub fn expr(&self, kind: ExprKind) -> Expr {
        Expr {
            id: self.id(),
            span: self.span(),
            kind,
        }
    }
    pub fn n(&self, n: u128) -> Expr {
        self.expr(ExprKind::Lit(Lit::Int(n)))
    }
    pub fn s(&self, s: &str) -> Expr {
        self.expr(ExprKind::Lit(Lit::Str(s.into())))
    }
    pub fn b(&self, b: bool) -> Expr {
        self.expr(ExprKind::Lit(Lit::Bool(b)))
    }
    pub fn unit(&self) -> Expr {
        self.expr(ExprKind::Lit(Lit::Unit))
    }
    pub fn name(&self, name: &str) -> Expr {
        self.expr(ExprKind::Path(self.path(name)))
    }
    pub fn list(&self, xs: Vec<Expr>) -> Expr {
        self.expr(ExprKind::List(xs))
    }
    pub fn call(&self, name: &str, args: Vec<Expr>) -> Expr {
        self.expr(ExprKind::Call {
            callee: Box::new(self.name(name)),
            args,
        })
    }
    pub fn method(&self, receiver: Expr, name: &str, args: Vec<Expr>) -> Expr {
        self.expr(ExprKind::MethodCall {
            receiver: Box::new(receiver),
            method: self.ident(name),
            turbofish: vec![],
            args,
        })
    }
    pub fn binary(&self, op: BinOp, lhs: Expr, rhs: Expr) -> Expr {
        self.expr(ExprKind::Binary {
            op,
            lhs: Box::new(lhs),
            rhs: Box::new(rhs),
        })
    }
    pub fn field(&self, base: Expr, name: &str) -> Expr {
        self.expr(ExprKind::Field {
            base: Box::new(base),
            name: self.ident(name),
        })
    }
    pub fn index(&self, base: Expr, index: Expr) -> Expr {
        self.expr(ExprKind::Index {
            base: Box::new(base),
            index: Box::new(index),
        })
    }
    pub fn stmt(&self, kind: StmtKind) -> Stmt {
        Stmt {
            id: self.id(),
            span: self.span(),
            kind,
        }
    }
    pub fn e(&self, expr: Expr) -> Stmt {
        self.stmt(StmtKind::Expr(expr))
    }
    pub fn block(&self, stmts: Vec<Stmt>) -> Block {
        Block {
            id: self.id(),
            span: self.span(),
            stmts,
        }
    }
    pub fn pat(&self, kind: PatternKind) -> Pattern {
        Pattern {
            id: self.id(),
            span: self.span(),
            kind,
        }
    }
    pub fn binding(&self, name: &str) -> Pattern {
        self.pat(PatternKind::Binding {
            name: self.ident(name),
            sub: None,
        })
    }
    pub fn let_(&self, name: &str, init: Expr) -> Stmt {
        self.stmt(StmtKind::Let {
            ghost: false,
            mutable: true,
            pat: self.binding(name),
            ty: None,
            init,
        })
    }
    pub fn using(&self, name: &str, init: Expr) -> Stmt {
        self.stmt(StmtKind::Using {
            name: self.ident(name),
            init,
        })
    }
    pub fn assign(&self, target: Expr, value: Expr) -> Stmt {
        self.stmt(StmtKind::Assign {
            target,
            op: None,
            value,
        })
    }
    pub fn assert_eq(&self, a: Expr, b: Expr) -> Stmt {
        self.stmt(StmtKind::Assert {
            cond: self.binary(BinOp::Eq, a, b),
            message: Some(self.s("fixture assertion")),
        })
    }
    pub fn item(&self, kind: ItemKind) -> Item {
        Item {
            id: self.id(),
            span: self.span(),
            docs: vec![],
            attrs: vec![],
            is_pub: false,
            kind,
        }
    }
    pub fn function(&self, name: &str, params: &[(&str, ParamMode, &str)], body: Block) -> Item {
        self.item(ItemKind::Fn(FnDecl {
            name: self.ident(name),
            is_async: false,
            generics: vec![],
            self_param: None,
            params: params
                .iter()
                .map(|(name, mode, ty)| Param {
                    id: self.id(),
                    span: self.span(),
                    attrs: vec![],
                    mode: *mode,
                    name: self.ident(name),
                    ty: self.ty(ty),
                })
                .collect(),
            ret: None,
            effects: None,
            uses: vec![],
            requires: vec![],
            ensures: vec![],
            decreases: None,
            body: FnBody::Block(body),
        }))
    }
    pub fn record(&self, name: &str, form: Form, fields: &[(&str, &str)]) -> Item {
        self.item(ItemKind::Type(TypeDecl {
            name: self.ident(name),
            form: Some(form),
            generics: vec![],
            def: TypeDef::Record(
                fields
                    .iter()
                    .map(|(name, ty)| Field {
                        id: self.id(),
                        span: self.span(),
                        name: self.ident(name),
                        ty: self.ty(ty),
                    })
                    .collect(),
            ),
        }))
    }
    pub fn construct(&self, name: &str, fields: Vec<(&str, Expr)>) -> Expr {
        self.expr(ExprKind::Record {
            path: self.path(name),
            fields: fields
                .into_iter()
                .map(|(name, value)| FieldInit {
                    id: self.id(),
                    span: self.span(),
                    name: self.ident(name),
                    value: Some(value),
                })
                .collect(),
        })
    }
    pub fn closure(&self, params: &[&str], body: Expr) -> Expr {
        self.expr(ExprKind::Closure {
            params: params
                .iter()
                .map(|name| ClosureParam {
                    id: self.id(),
                    span: self.span(),
                    name: self.ident(name),
                    ty: None,
                })
                .collect(),
            body: Box::new(body),
        })
    }
    pub fn async_(&self, stmts: Vec<Stmt>) -> Expr {
        self.expr(ExprKind::Async(self.block(stmts)))
    }
    pub fn await_(&self, expr: Expr) -> Expr {
        self.expr(ExprKind::Await(Box::new(expr)))
    }
    pub fn test(&self, name: &str, stmts: Vec<Stmt>) -> Item {
        self.item(ItemKind::Test(TestDecl {
            is_property: false,
            name_span: self.span(),
            name: name.into(),
            body: self.block(stmts),
        }))
    }
    pub fn file(&self, items: Vec<Item>) -> File {
        File {
            id: self.id(),
            span: self.span(),
            file: FileId(0),
            profile: None,
            items,
        }
    }
}
