//! Checked AST and sema tables to the native IR. Sema has already decided
//! types, method resolutions, parameter modes, and which reads move; this
//! pass only chooses representations and refuses what it cannot yet lower.

use crate::ir::{self, Builtin, Expr, ExprKind, Hold, Local, LocalId, Pat, Place, Proj, Ty, Use};
use laser_core::Span;
use laser_sema::{
    DefId, Res, Tables,
    tables::DefKind,
    types::{IntKind, Ty as STy},
};
use laser_syntax::ast::{self, BinOp, ExprKind as E, Form, ParamMode, PatternKind, StmtKind, UnOp};
use std::collections::{BTreeSet, HashMap};

#[derive(Clone, Debug)]
pub struct Unsupported {
    pub span: Span,
    pub what: String,
}

type R<T> = Result<T, Unsupported>;

fn refuse<T>(span: Span, what: impl Into<String>) -> R<T> {
    Err(Unsupported {
        span,
        what: what.into(),
    })
}

pub fn lower(files: &[ast::File], tables: &Tables) -> Result<ir::Program, Vec<Unsupported>> {
    let mut cx = Lower {
        tables,
        program: ir::Program::default(),
        records: HashMap::new(),
        enums: HashMap::new(),
        fns: HashMap::new(),
        errors: vec![],
    };
    let items: Vec<&ast::Item> = files.iter().flat_map(|f| &f.items).collect();
    // Names first, so record fields and enum payloads can refer to each other.
    let mut shapes = vec![];
    for item in &items {
        let declared = match &item.kind {
            ast::ItemKind::Type(decl) => cx.declare_record(item, decl),
            ast::ItemKind::Enum(decl) => cx.declare_enum(item, decl),
            _ => Ok(None),
        };
        match declared {
            Ok(Some(shape)) => shapes.push(shape),
            Ok(None) => {}
            Err(e) => cx.errors.push(e),
        }
    }
    for (span, def) in shapes {
        if let Err(e) = cx.define_shape(span, def) {
            cx.errors.push(e);
        }
    }
    // Free functions and the methods of non-generic impls, indexed first so
    // bodies can call forward.
    let mut functions = vec![];
    for item in &items {
        match &item.kind {
            ast::ItemKind::Fn(decl) => functions.push((*item, decl, false)),
            ast::ItemKind::Impl(im) if im.generics.is_empty() => {
                for member in &im.items {
                    if let ast::ImplItem::Fn(m) = member {
                        if let ast::ItemKind::Fn(decl) = &m.kind {
                            functions.push((m, decl, true));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    for (item, decl, _) in &functions {
        if let Some(def) = cx.item_def(item, Some(&decl.name)) {
            let index = cx.fns.len();
            cx.fns.insert(def, index);
        }
    }
    for (item, decl, method) in &functions {
        if let Err(e) = cx.function(item, decl, *method) {
            cx.errors.push(e);
        }
    }
    for item in &items {
        let result = match &item.kind {
            ast::ItemKind::Test(test) => cx.test(test),
            ast::ItemKind::Impl(im) if !im.generics.is_empty() => refuse(item.span, "generic impls"),
            // Types are declared above and traits carry no code a concrete
            // call reaches; using what the slice cannot represent is refused
            // where it is used.
            ast::ItemKind::Fn(_)
            | ast::ItemKind::Impl(_)
            | ast::ItemKind::Type(_)
            | ast::ItemKind::Enum(_)
            | ast::ItemKind::Trait(_)
            | ast::ItemKind::Import(_) => Ok(()),
            _ => refuse(item.span, "this kind of item"),
        };
        if let Err(e) = result {
            cx.errors.push(e);
        }
    }
    if cx.errors.is_empty() {
        Ok(cx.program)
    } else {
        Err(cx.errors)
    }
}

struct Lower<'t> {
    tables: &'t Tables,
    program: ir::Program,
    records: HashMap<DefId, usize>,
    enums: HashMap<DefId, usize>,
    fns: HashMap<DefId, usize>,
    errors: Vec<Unsupported>,
}

/// Per-body state: the locals table and the sema defs bound to them.
#[derive(Default)]
struct Body {
    locals: Vec<Local>,
    by_def: HashMap<DefId, LocalId>,
}

impl<'t> Lower<'t> {
    fn item_def(&self, item: &ast::Item, name: Option<&ast::Ident>) -> Option<DefId> {
        let res = self
            .tables
            .res(item.id)
            .or_else(|| name.and_then(|n| self.tables.res(n.id)));
        match res {
            Some(Res::Def(d)) => Some(d),
            _ => None,
        }
    }

    /// Registers a non-generic `value` record. Object records need
    /// reference-counted cells and frozen ones shared immutable storage;
    /// neither is lowered yet, so they stay unregistered and refuse at use.
    fn declare_record(&mut self, item: &ast::Item, decl: &ast::TypeDecl) -> R<Option<(Span, DefId)>> {
        let ast::TypeDef::Record(_) = &decl.def else {
            return Ok(None);
        };
        let Some(def) = self.item_def(item, Some(&decl.name)) else {
            return Ok(None);
        };
        if !decl.generics.is_empty() || self.tables.def(def).form != Some(Form::Value) {
            return Ok(None);
        }
        self.records.insert(def, self.program.records.len());
        self.program.records.push(ir::RecordDef {
            name: decl.name.name.clone(),
            fields: vec![],
        });
        Ok(Some((item.span, def)))
    }

    fn declare_enum(&mut self, item: &ast::Item, decl: &ast::EnumDecl) -> R<Option<(Span, DefId)>> {
        if !decl.generics.is_empty() {
            return refuse(item.span, "generic enums");
        }
        let def = self
            .item_def(item, Some(&decl.name))
            .ok_or_else(|| Unsupported {
                span: item.span,
                what: "enum without a checked definition".into(),
            })?;
        self.enums.insert(def, self.program.enums.len());
        self.program.enums.push(ir::EnumDef {
            name: decl.name.name.clone(),
            variants: vec![],
        });
        Ok(Some((item.span, def)))
    }

    /// Record fields and enum payloads, once every name is registered.
    /// Record-shaped variants become positional payloads in declaration order.
    fn define_shape(&mut self, span: Span, def: DefId) -> R<()> {
        let field_ty = |cx: &Self, t: &STy| -> R<Ty> {
            let t = cx.ty(t, span)?;
            if contains_view(&t) {
                return refuse(span, "a view stored in a record or enum");
            }
            Ok(t)
        };
        if let Some(&index) = self.records.get(&def) {
            let fields = self.tables.fields.get(&def).cloned().unwrap_or_default();
            let fields = fields
                .iter()
                .map(|(n, t)| Ok((n.clone(), field_ty(self, t)?)))
                .collect::<R<Vec<_>>>()?;
            self.program.records[index].fields = fields;
            return Ok(());
        }
        let index = self.enums[&def];
        let mut variants = vec![];
        for (vdef, payload) in self.tables.variants.get(&def).cloned().unwrap_or_default() {
            let tys = payload
                .iter()
                .map(|t| field_ty(self, t))
                .collect::<R<Vec<_>>>()?;
            variants.push((self.tables.def(vdef).name.clone(), tys));
        }
        self.program.enums[index].variants = variants;
        Ok(())
    }

    fn prelude(&self, def: DefId, name: &str) -> bool {
        let info = self.tables.def(def);
        info.span.is_none() && info.name == name
    }

    fn ty(&self, t: &STy, span: Span) -> R<Ty> {
        Ok(match t {
            STy::Bool => Ty::Bool,
            STy::Int(k) => Ty::Int(*k),
            STy::Str => Ty::Str,
            STy::Bytes => Ty::Bytes,
            STy::Unit => Ty::Unit,
            STy::Never => Ty::Never,
            STy::Tuple(ts) if ts.is_empty() => Ty::Unit,
            STy::Tuple(ts) => Ty::Tuple(
                ts.iter()
                    .map(|t| self.ty(t, span))
                    .collect::<R<Vec<_>>>()?,
            ),
            STy::View {
                mutable: false,
                elem,
            } => Ty::View(Box::new(self.ty(elem, span)?)),
            STy::Adt { def, args } => {
                let info = self.tables.def(*def);
                let arg = |i: usize| -> R<Box<Ty>> {
                    Ok(Box::new(self.ty(args.get(i).unwrap_or(&STy::Error), span)?))
                };
                if info.builtin.as_deref() == Some("list") {
                    Ty::List(arg(0)?)
                } else if self.prelude(*def, "Option") {
                    Ty::Option(arg(0)?)
                } else if self.prelude(*def, "Result") {
                    Ty::Result(arg(0)?, arg(1)?)
                } else if self.prelude(*def, "Utf8Error") {
                    Ty::Utf8Error
                } else if info.builtin.as_deref() == Some("caps") {
                    Ty::Caps
                } else if info.builtin.as_deref() == Some("console") {
                    Ty::Console
                } else if let Some(i) = self.enums.get(def) {
                    Ty::Enum(*i)
                } else if let Some(i) = self.records.get(def) {
                    Ty::Record(*i)
                } else {
                    return refuse(span, match info.form {
                        Some(Form::Object) => format!("the object type {}", info.name),
                        Some(Form::Frozen) => format!("the frozen type {}", info.name),
                        _ => format!("the type {}", info.name),
                    });
                }
            }
            other => return refuse(span, format!("the type {other:?}")),
        })
    }

    fn node_ty(&self, node: laser_core::NodeId, span: Span) -> R<Ty> {
        match self.tables.ty(node) {
            Some(t) => self.ty(t, span),
            None => refuse(span, "an expression without a checked type"),
        }
    }

    fn function(&mut self, item: &ast::Item, decl: &ast::FnDecl, method: bool) -> R<()> {
        let def = self
            .item_def(item, Some(&decl.name))
            .ok_or_else(|| Unsupported {
                span: item.span,
                what: "function without a checked definition".into(),
            })?;
        if !decl.generics.is_empty() || decl.is_async {
            return refuse(item.span, "generic or async functions");
        }
        if !decl.requires.is_empty() || !decl.ensures.is_empty() {
            return refuse(item.span, "contracts");
        }
        let ast::FnBody::Block(block) = &decl.body else {
            return refuse(item.span, "a function without a body");
        };
        let sig = self.tables.fn_sigs.get(&def).ok_or_else(|| Unsupported {
            span: item.span,
            what: "function without a checked signature".into(),
        })?;
        let mut body = Body::default();
        let mut params = vec![];
        if let Some(receiver) = &decl.self_param {
            let Some(Res::SelfValue(sdef)) = self.tables.res(receiver.id) else {
                return refuse(receiver.span, "a receiver without a checked definition");
            };
            let Some(sty) = self.tables.def_types.get(&sdef) else {
                return refuse(receiver.span, "a receiver without a checked type");
            };
            let ty = self.ty(sty, receiver.span)?;
            let hold = hold_for(receiver.mode, &ty);
            params.push(bind(&mut body, sdef, "self", ty, hold));
        }
        for (param, (pdef, mode, pty)) in decl.params.iter().zip(&sig.params) {
            let ty = self.ty(pty, param.span)?;
            let hold = hold_for(*mode, &ty);
            params.push(bind(&mut body, *pdef, &param.name.name, ty, hold));
        }
        let ret = self.ty(&sig.ret, item.span)?;
        if decl.name.name == "main" && !method {
            if params.len() != 1 || body.locals[params[0]].ty != Ty::Caps || ret != Ty::Unit {
                return refuse(item.span, "a main other than fn main(caps: Caps)");
            }
            self.program.main = Some(self.fns[&def]);
        }
        let mut block = self.block(&mut body, block)?;
        if ret == Ty::Unit {
            block = discard(block);
        }
        // Methods of different types may share a name; the index separates them.
        let name = if method {
            format!("{}_{}", decl.name.name, self.fns[&def])
        } else {
            decl.name.name.clone()
        };
        self.program.functions.push(ir::Function {
            name,
            params,
            locals: body.locals,
            ret,
            body: block,
        });
        Ok(())
    }

    fn test(&mut self, test: &ast::TestDecl) -> R<()> {
        let mut body = Body::default();
        let block = discard(self.block(&mut body, &test.body)?);
        self.program.tests.push(ir::Test {
            name: test.name.clone(),
            locals: body.locals,
            body: block,
        });
        Ok(())
    }

    fn block(&mut self, b: &mut Body, block: &ast::Block) -> R<ir::Block> {
        let mut stmts = vec![];
        let mut tail = None;
        for (i, stmt) in block.stmts.iter().enumerate() {
            let last = i + 1 == block.stmts.len();
            match &stmt.kind {
                StmtKind::Expr(e) if last => tail = Some(Box::new(self.expr(b, e)?)),
                StmtKind::Expr(e) => stmts.push(ir::Stmt::Expr(self.expr(b, e)?)),
                StmtKind::Let { pat, init, .. } => {
                    let init = self.expr(b, init)?;
                    let pat = self.pattern(b, pat, &init.ty.clone(), Hold::Owned)?;
                    stmts.push(ir::Stmt::Let(pat, init));
                }
                StmtKind::Assign { target, op, value } => {
                    let place = self.place(b, target)?.ok_or_else(|| Unsupported {
                        span: target.span,
                        what: "assignment to a non-place".into(),
                    })?;
                    let rhs = self.expr(b, value)?;
                    let value = match op {
                        None => rhs,
                        Some(op) => {
                            let Ty::Int(kind) = place.ty else {
                                return refuse(stmt.span, "compound assignment to a non-integer");
                            };
                            let current = Expr {
                                ty: place.ty.clone(),
                                kind: ExprKind::Read(place.clone(), Use::Copy),
                            };
                            arith(*op, kind, current, rhs, stmt.span)?
                        }
                    };
                    stmts.push(ir::Stmt::Assign(place, value));
                }
                StmtKind::Assert { cond, .. } => stmts.push(ir::Stmt::Assert(self.expr(b, cond)?)),
                _ => return refuse(stmt.span, "this statement"),
            }
        }
        Ok(ir::Block { stmts, tail })
    }

    fn local_of(&self, b: &Body, node: laser_core::NodeId) -> Option<LocalId> {
        match self.tables.res(node) {
            Some(Res::Def(d) | Res::SelfValue(d)) => b.by_def.get(&d).copied(),
            _ => None,
        }
    }

    /// The place an expression names, or None for a value expression.
    fn place(&mut self, b: &mut Body, e: &ast::Expr) -> R<Option<Place>> {
        match &e.kind {
            E::Path(path) if path.segments.len() == 1 => {
                let Some(local) = self.local_of(b, path.id).or_else(|| self.local_of(b, e.id))
                else {
                    return Ok(None);
                };
                Ok(Some(Place {
                    root: local,
                    proj: vec![],
                    ty: b.locals[local].ty.clone(),
                }))
            }
            E::Index { base, index } => {
                let Some(mut place) = self.place(b, base)? else {
                    return Ok(None);
                };
                let (Ty::List(elem) | Ty::View(elem)) = place.ty.clone() else {
                    return refuse(e.span, "indexing this type");
                };
                place.proj.push(Proj::Index(Box::new(self.expr(b, index)?)));
                place.ty = *elem;
                Ok(Some(place))
            }
            E::Field { base, name } => {
                let Some(mut place) = self.place(b, base)? else {
                    return Ok(None);
                };
                // `caps.console` and other fields without storage are values.
                let Some((index, ty)) = self.field(&place.ty, &name.name) else {
                    return Ok(None);
                };
                place.proj.push(Proj::TupleField(index));
                place.ty = ty;
                Ok(Some(place))
            }
            _ => Ok(None),
        }
    }

    /// A tuple or record field's position and type.
    fn field(&self, ty: &Ty, name: &str) -> Option<(usize, Ty)> {
        match ty {
            Ty::Tuple(ts) => {
                let i: usize = name.parse().ok()?;
                Some((i, ts.get(i)?.clone()))
            }
            Ty::Record(r) => self.program.records[*r]
                .fields
                .iter()
                .position(|(n, _)| n == name)
                .map(|i| (i, self.program.records[*r].fields[i].1.clone())),
            _ => None,
        }
    }

    /// A local with no source binding, for values the lowering sequences.
    fn temp_local(&self, b: &mut Body, name: &str, ty: Ty) -> LocalId {
        b.locals.push(Local {
            name: name.into(),
            ty,
            hold: Hold::Owned,
        });
        b.locals.len() - 1
    }

    fn read(&self, b: &Body, place: Place, node: laser_core::NodeId) -> Expr {
        let use_ = if place.ty.is_scalar() {
            Use::Copy
        } else if self.tables.moves.contains(&node)
            && place.proj.is_empty()
            && b.locals[place.root].hold == Hold::Owned
        {
            Use::Move
        } else {
            Use::Clone
        };
        Expr {
            ty: place.ty.clone(),
            kind: ExprKind::Read(place, use_),
        }
    }

    /// A shared reference to the operand, borrowing a place when it is one.
    fn reference(&mut self, b: &mut Body, e: &ast::Expr) -> R<Expr> {
        if let Some(place) = self.place(b, e)? {
            return Ok(Expr {
                ty: place.ty.clone(),
                kind: ExprKind::Borrow(place),
            });
        }
        let value = self.expr(b, e)?;
        Ok(Expr {
            ty: value.ty.clone(),
            kind: ExprKind::BorrowTemp(Box::new(value)),
        })
    }

    /// A view operand: a view value as is, or a view of a whole list.
    fn view(&mut self, b: &mut Body, e: &ast::Expr) -> R<Expr> {
        let inner = self.reference(b, e)?;
        Ok(match &inner.ty {
            Ty::View(_) => match inner.kind {
                ExprKind::Borrow(place) => self.read(b, place, e.id),
                ExprKind::BorrowTemp(value) => *value,
                _ => unreachable!(),
            },
            Ty::List(elem) => Expr {
                ty: Ty::View(elem.clone()),
                kind: ExprKind::ViewOf(Box::new(inner)),
            },
            _ => return refuse(e.span, "a view of this type"),
        })
    }

    /// An argument for a parameter held as `hold` with type `ty`.
    fn argument(&mut self, b: &mut Body, e: &ast::Expr, ty: &Ty, hold: Hold) -> R<Expr> {
        match hold {
            Hold::MutRef => {
                let place = self.place(b, e)?.ok_or_else(|| Unsupported {
                    span: e.span,
                    what: "an inout argument that is not a place".into(),
                })?;
                Ok(Expr {
                    ty: place.ty.clone(),
                    kind: ExprKind::BorrowMut(place),
                })
            }
            Hold::Ref => self.reference(b, e),
            Hold::Owned if matches!(ty, Ty::View(_)) => self.view(b, e),
            Hold::Owned => self.expr(b, e),
        }
    }

    fn expr(&mut self, b: &mut Body, e: &ast::Expr) -> R<Expr> {
        let ty = self.node_ty(e.id, e.span)?;
        let kind = match &e.kind {
            E::Lit(lit) => match lit {
                ast::Lit::Int(n) => ExprKind::Int(*n as i128),
                ast::Lit::Bool(v) => ExprKind::Bool(*v),
                ast::Lit::Str(s) => ExprKind::Str(s.clone()),
                ast::Lit::Unit => ExprKind::Unit,
                _ => return refuse(e.span, "this literal"),
            },
            E::Path(path) => {
                if let Some(place) = self.place(b, e)? {
                    return Ok(self.read(b, place, e.id));
                }
                let def = match self.tables.res(path.id).or_else(|| self.tables.res(e.id)) {
                    Some(Res::Def(d)) => d,
                    _ => return refuse(e.span, "an unresolved path"),
                };
                if self.tables.def(def).kind == DefKind::Variant {
                    ExprKind::Variant(self.variant_index(def, e.span)?, vec![])
                } else {
                    return refuse(e.span, "a function or constant used as a value");
                }
            }
            E::Field { base, name } if name.name == "console" && self.node_ty(base.id, base.span)? == Ty::Caps => {
                ExprKind::Unit
            }
            E::Field { base, name } => {
                if let Some(place) = self.place(b, e)? {
                    return Ok(self.read(b, place, e.id));
                }
                // A field of a temporary: hold it, move the field out, drop the rest.
                let value = self.expr(b, base)?;
                let Some((index, field_ty)) = self.field(&value.ty, &name.name) else {
                    return refuse(e.span, "this field access");
                };
                let holder = self.temp_local(b, "of", value.ty.clone());
                let field = Place {
                    root: holder,
                    proj: vec![Proj::TupleField(index)],
                    ty: field_ty.clone(),
                };
                let use_ = if field_ty.is_scalar() { Use::Copy } else { Use::Move };
                ExprKind::Block(ir::Block {
                    stmts: vec![ir::Stmt::Let(Pat::Bind(holder), value)],
                    tail: Some(Box::new(Expr {
                        ty: field_ty,
                        kind: ExprKind::Read(field, use_),
                    })),
                })
            }
            E::Record { path, fields } => return self.record(b, e, ty, path, fields),
            E::RecordUpdate { base, fields } => return self.record_update(b, e, ty, base, fields),
            E::Index { .. } => {
                let place = self.place(b, e)?.ok_or_else(|| Unsupported {
                    span: e.span,
                    what: "indexing a temporary".into(),
                })?;
                return Ok(self.read(b, place, e.id));
            }
            E::Call { callee, args } => return self.call(b, e, ty, callee, args),
            E::MethodCall {
                receiver,
                method,
                args,
                ..
            } => return self.method(b, e, ty, receiver, method, args),
            E::Tuple(xs) if xs.is_empty() => ExprKind::Unit,
            E::Tuple(xs) => ExprKind::Tuple(
                xs.iter()
                    .map(|x| self.expr(b, x))
                    .collect::<R<Vec<_>>>()?,
            ),
            E::List(xs) => ExprKind::List(
                xs.iter()
                    .map(|x| self.expr(b, x))
                    .collect::<R<Vec<_>>>()?,
            ),
            // `-9223372036854775808` is one in-range constant, not a negation.
            E::Unary {
                op: UnOp::Neg,
                expr,
            } if matches!(expr.kind, E::Lit(ast::Lit::Int(_))) => {
                let (E::Lit(ast::Lit::Int(n)), Ty::Int(k)) = (&expr.kind, &ty) else {
                    return refuse(e.span, "negating a non-integer literal");
                };
                let value = -(*n as i128);
                if !(k.range().0..=k.range().1).contains(&value) {
                    return refuse(e.span, "a negative literal outside its type");
                }
                ExprKind::Int(value)
            }
            E::Unary { op, expr } => {
                let inner = self.expr(b, expr)?;
                match (op, &ty) {
                    (UnOp::Not, Ty::Bool) => ExprKind::Not(Box::new(inner)),
                    (UnOp::Neg, Ty::Int(k)) => ExprKind::Neg(*k, Box::new(inner)),
                    _ => return refuse(e.span, "this unary operator"),
                }
            }
            E::Binary { op, lhs, rhs } => return self.binary(b, e, ty, *op, lhs, rhs),
            E::Cast { expr, ty: target } => {
                let Ty::Int(to) = ty else {
                    return refuse(target.span, "a cast to a non-integer");
                };
                let inner = self.expr(b, expr)?;
                if !matches!(inner.ty, Ty::Int(_)) {
                    return refuse(e.span, "a cast from a non-integer");
                }
                ExprKind::Cast(to, Box::new(inner))
            }
            E::Block(block) => ExprKind::Block(self.block(b, block)?),
            E::If { cond, then, else_ } => {
                let cond = self.expr(b, cond)?;
                let unit = |block: ir::Block| if ty == Ty::Unit { discard(block) } else { block };
                let then = unit(self.block(b, then)?);
                let else_ = match else_ {
                    None => None,
                    Some(x) => Some(match &x.kind {
                        E::Block(block) => self.block(b, block)?,
                        _ => ir::Block {
                            stmts: vec![],
                            tail: Some(Box::new(self.expr(b, x)?)),
                        },
                    }),
                };
                ExprKind::If(Box::new(cond), then, else_.map(unit))
            }
            E::Match { scrutinee, arms } => return self.match_(b, e, ty, scrutinee, arms),
            E::While { label, cond, body } => ExprKind::While(
                label.as_ref().map(|l| l.name.clone()),
                Box::new(self.expr(b, cond)?),
                discard(self.block(b, body)?),
            ),
            E::Loop { label, body } => {
                ExprKind::Loop(label.as_ref().map(|l| l.name.clone()), discard(self.block(b, body)?))
            }
            E::For {
                label,
                pat,
                iter,
                body,
            } => return self.for_(b, e, label, pat, iter, body),
            E::Return(value) => ExprKind::Return(match value {
                Some(v) => Some(Box::new(self.expr(b, v)?)),
                None => None,
            }),
            E::Break { label, value: None } => {
                ExprKind::Break(label.as_ref().map(|l| l.name.clone()))
            }
            E::Continue { label } => ExprKind::Continue(label.as_ref().map(|l| l.name.clone())),
            _ => return refuse(e.span, "this expression"),
        };
        Ok(Expr { ty, kind })
    }

    /// The value of a shorthand or explicit field initializer, in sema's shape.
    fn initializer(&mut self, b: &mut Body, f: &ast::FieldInit) -> R<Expr> {
        match &f.value {
            Some(v) => self.expr(b, v),
            None => self.expr(b, &shorthand(f)),
        }
    }

    /// `Point { x, y }` or a record-shaped variant. Pilot evaluates fields as
    /// written; when that differs from declaration order the values are held
    /// in locals first, so both emitters can build the value positionally.
    fn record(
        &mut self,
        b: &mut Body,
        e: &ast::Expr,
        ty: Ty,
        path: &ast::Path,
        fields: &[ast::FieldInit],
    ) -> R<Expr> {
        let def = match self.tables.res(path.id).or_else(|| self.tables.res(e.id)) {
            Some(Res::Def(d)) => d,
            _ => return refuse(e.span, "an unresolved record constructor"),
        };
        let variant = if self.tables.def(def).kind == DefKind::Variant {
            Some(self.variant_index(def, e.span)?)
        } else if matches!(ty, Ty::Record(_)) {
            None
        } else {
            return refuse(e.span, "constructing this type");
        };
        let names: Vec<String> = match variant {
            Some(_) => self.tables.fields.get(&def).into_iter().flatten().map(|(n, _)| n.clone()).collect(),
            None => self.program.records[match ty {
                Ty::Record(r) => r,
                _ => unreachable!(),
            }]
            .fields
            .iter()
            .map(|(n, _)| n.clone())
            .collect(),
        };
        let mut written = vec![];
        for f in fields {
            let Some(pos) = names.iter().position(|n| *n == f.name.name) else {
                return refuse(f.span, format!("the field {}", f.name.name));
            };
            written.push((pos, self.initializer(b, f)?));
        }
        let in_order = written.iter().enumerate().all(|(i, (pos, _))| i == *pos)
            && written.len() == names.len();
        let mut stmts = vec![];
        let values = if in_order {
            written.into_iter().map(|(_, v)| v).collect()
        } else {
            let mut held: Vec<Option<Expr>> = vec![None; names.len()];
            for (pos, value) in written {
                let t = value.ty.clone();
                let local = self.temp_local(b, &names[pos], t.clone());
                stmts.push(ir::Stmt::Let(Pat::Bind(local), value));
                let place = Place { root: local, proj: vec![], ty: t.clone() };
                let use_ = if t.is_scalar() { Use::Copy } else { Use::Move };
                held[pos] = Some(Expr { ty: t, kind: ExprKind::Read(place, use_) });
            }
            held.into_iter()
                .map(|v| v.ok_or_else(|| Unsupported { span: e.span, what: "a record missing a field".into() }))
                .collect::<R<Vec<_>>>()?
        };
        let kind = match variant {
            Some(v) => ExprKind::Variant(v, values),
            None => ExprKind::Tuple(values),
        };
        let value = Expr { ty: ty.clone(), kind };
        Ok(if stmts.is_empty() {
            value
        } else {
            Expr { ty, kind: ExprKind::Block(ir::Block { stmts, tail: Some(Box::new(value)) }) }
        })
    }

    /// `{ ..base, f: v }`: the base, then each field assigned as written,
    /// which is Pilot's evaluation order.
    fn record_update(
        &mut self,
        b: &mut Body,
        e: &ast::Expr,
        ty: Ty,
        base: &ast::Expr,
        fields: &[ast::FieldInit],
    ) -> R<Expr> {
        if !matches!(ty, Ty::Record(_)) {
            return refuse(e.span, "updating this type");
        }
        let base = match self.place(b, base)? {
            Some(place) => self.read(b, place, base.id),
            None => self.expr(b, base)?,
        };
        let holder = self.temp_local(b, "upd", ty.clone());
        let mut stmts = vec![ir::Stmt::Let(Pat::Bind(holder), base)];
        for f in fields {
            let Some((index, field_ty)) = self.field(&ty, &f.name.name) else {
                return refuse(f.span, format!("the field {}", f.name.name));
            };
            let value = self.initializer(b, f)?;
            let place = Place { root: holder, proj: vec![Proj::TupleField(index)], ty: field_ty };
            stmts.push(ir::Stmt::Assign(place, value));
        }
        let whole = Place { root: holder, proj: vec![], ty: ty.clone() };
        Ok(Expr {
            ty: ty.clone(),
            kind: ExprKind::Block(ir::Block {
                stmts,
                tail: Some(Box::new(Expr { ty, kind: ExprKind::Read(whole, Use::Move) })),
            }),
        })
    }

    fn binary(
        &mut self,
        b: &mut Body,
        e: &ast::Expr,
        ty: Ty,
        op: BinOp,
        lhs: &ast::Expr,
        rhs: &ast::Expr,
    ) -> R<Expr> {
        let cmp = match op {
            BinOp::Eq => Some(ir::CmpOp::Eq),
            BinOp::Ne => Some(ir::CmpOp::Ne),
            BinOp::Lt => Some(ir::CmpOp::Lt),
            BinOp::Le => Some(ir::CmpOp::Le),
            BinOp::Gt => Some(ir::CmpOp::Gt),
            BinOp::Ge => Some(ir::CmpOp::Ge),
            _ => None,
        };
        if let Some(cmp) = cmp {
            let operand_ty = self.node_ty(lhs.id, lhs.span)?;
            let (a, c) = if operand_ty.is_scalar() {
                (self.expr(b, lhs)?, self.expr(b, rhs)?)
            } else {
                (self.reference(b, lhs)?, self.reference(b, rhs)?)
            };
            return Ok(Expr {
                ty,
                kind: ExprKind::Compare(cmp, Box::new(a), Box::new(c)),
            });
        }
        let a = self.expr(b, lhs)?;
        let c = self.expr(b, rhs)?;
        match (op, &a.ty) {
            (BinOp::And, Ty::Bool) => Ok(Expr {
                ty,
                kind: ExprKind::And(Box::new(a), Box::new(c)),
            }),
            (BinOp::Or, Ty::Bool) => Ok(Expr {
                ty,
                kind: ExprKind::Or(Box::new(a), Box::new(c)),
            }),
            (_, Ty::Int(kind)) => arith(op, *kind, a, c, e.span),
            _ => refuse(e.span, "this binary operator"),
        }
    }

    fn variant_index(&self, def: DefId, span: Span) -> R<usize> {
        let info = self.tables.def(def);
        let parent = info.parent.filter(|p| self.tables.variants.contains_key(p));
        let parent = parent.or_else(|| {
            self.tables
                .variants
                .iter()
                .find(|(_, vs)| vs.iter().any(|(v, _)| *v == def))
                .map(|(p, _)| *p)
        });
        parent
            .and_then(|p| self.tables.variants[&p].iter().position(|(v, _)| *v == def))
            .ok_or_else(|| Unsupported {
                span,
                what: format!("the variant {}", info.name),
            })
    }

    fn call(
        &mut self,
        b: &mut Body,
        e: &ast::Expr,
        ty: Ty,
        callee: &ast::Expr,
        args: &[ast::Expr],
    ) -> R<Expr> {
        let E::Path(path) = &callee.kind else {
            return refuse(callee.span, "calling a computed function");
        };
        let def = match self.tables.res(path.id).or_else(|| self.tables.res(callee.id)) {
            Some(Res::Def(d)) => d,
            _ => return refuse(callee.span, "an unresolved callee"),
        };
        let info = self.tables.def(def);
        if info.kind == DefKind::Variant {
            let payload = args
                .iter()
                .map(|a| self.expr(b, a))
                .collect::<R<Vec<_>>>()?;
            let index = self.variant_index(def, callee.span)?;
            return Ok(Expr {
                ty,
                kind: ExprKind::Variant(index, payload),
            });
        }
        if let Some(name) = info.builtin.clone() {
            return self.builtin(b, e, ty, &name, None, args);
        }
        let Some(&index) = self.fns.get(&def) else {
            return refuse(callee.span, format!("calling {}", info.name));
        };
        let sig = self.tables.fn_sigs[&def].clone();
        let mut lowered = vec![];
        for (arg, (_, mode, pty)) in args.iter().zip(&sig.params) {
            let pty = self.ty(pty, arg.span)?;
            lowered.push(self.argument(b, arg, &pty, hold_for(*mode, &pty))?);
        }
        Ok(Expr {
            ty,
            kind: ExprKind::Call(index, lowered),
        })
    }

    fn method(
        &mut self,
        b: &mut Body,
        e: &ast::Expr,
        ty: Ty,
        receiver: &ast::Expr,
        method: &ast::Ident,
        args: &[ast::Expr],
    ) -> R<Expr> {
        let Some(res) = self.tables.methods.get(&e.id).cloned() else {
            return refuse(method.span, format!("the method {}", method.name));
        };
        let receiver = res.self_mode.is_some().then_some(receiver);
        if let Some(name) = self.tables.def(res.fn_def).builtin.clone() {
            return self.builtin(b, e, ty, &name, receiver, args);
        }
        let Some(&index) = self.fns.get(&res.fn_def) else {
            return refuse(method.span, format!("the method {}", method.name));
        };
        let sig = self.tables.fn_sigs[&res.fn_def].clone();
        let mut lowered = vec![];
        if let (Some(receiver), Some(mode)) = (receiver, sig.self_mode) {
            let rty = self.node_ty(receiver.id, receiver.span)?;
            lowered.push(self.argument(b, receiver, &rty, hold_for(mode, &rty))?);
        }
        for (arg, (_, mode, pty)) in args.iter().zip(&sig.params) {
            let pty = self.ty(pty, arg.span)?;
            lowered.push(self.argument(b, arg, &pty, hold_for(*mode, &pty))?);
        }
        Ok(Expr {
            ty,
            kind: ExprKind::Call(index, lowered),
        })
    }

    fn builtin(
        &mut self,
        b: &mut Body,
        e: &ast::Expr,
        ty: Ty,
        name: &str,
        receiver: Option<&ast::Expr>,
        args: &[ast::Expr],
    ) -> R<Expr> {
        let operands: Vec<&ast::Expr> = receiver.into_iter().chain(args).collect();
        let (op, holds): (Builtin, &[Hold]) = match name {
            "list.empty" => (Builtin::ListEmpty, &[]),
            "list.push" => (Builtin::ListPush, &[Hold::MutRef, Hold::Owned]),
            "list.len" | "view.len" => (Builtin::Len, &[Hold::Ref]),
            "string.bytes" => (Builtin::StrBytes, &[Hold::Ref]),
            "bytes.to_list" => (Builtin::BytesToList, &[Hold::Ref]),
            "bytes.from_list" => (Builtin::BytesFromList, &[Hold::Owned]),
            "string.from_utf8" => (Builtin::StrFromUtf8, &[Hold::Owned]),
            "option.is_none" => (Builtin::IsNone, &[Hold::Ref]),
            "option.is_some" => (Builtin::IsSome, &[Hold::Ref]),
            "derive.clone" => (Builtin::Clone, &[Hold::Ref]),
            "console.print" => (Builtin::Print, &[Hold::Owned, Hold::Ref]),
            "int.to_string" => (Builtin::IntToString, &[Hold::Owned]),
            "string.concat" => (Builtin::StrConcat, &[Hold::Ref, Hold::Ref]),
            _ => return refuse(e.span, format!("the library function {name}")),
        };
        if operands.len() != holds.len() {
            return refuse(e.span, format!("{name} with these arguments"));
        }
        let mut lowered = vec![];
        for (operand, hold) in operands.into_iter().zip(holds) {
            let operand_ty = self.node_ty(operand.id, operand.span)?;
            lowered.push(match hold {
                // A view receiver is already a reference value.
                Hold::Ref if matches!(operand_ty, Ty::View(_)) => self.expr(b, operand)?,
                _ => self.argument(b, operand, &operand_ty, *hold)?,
            });
        }
        Ok(Expr {
            ty,
            kind: ExprKind::Builtin(op, lowered),
        })
    }

    /// Defs referenced anywhere under `node`, for the borrow decisions below.
    fn mentions(&self, visit: impl FnOnce(&mut dyn FnMut(&ast::Expr))) -> BTreeSet<DefId> {
        let mut out = BTreeSet::new();
        visit(&mut |e: &ast::Expr| {
            if let E::Path(p) = &e.kind {
                for node in [p.id, e.id] {
                    if let Some(Res::Def(d) | Res::SelfValue(d)) = self.tables.res(node) {
                        out.insert(d);
                    }
                }
            }
        });
        out
    }

    fn root_def(&self, b: &Body, place: &Place) -> Option<DefId> {
        b.by_def
            .iter()
            .find(|(_, l)| **l == place.root)
            .map(|(d, _)| *d)
    }

    fn match_(
        &mut self,
        b: &mut Body,
        e: &ast::Expr,
        ty: Ty,
        scrutinee: &ast::Expr,
        arms: &[ast::Arm],
    ) -> R<Expr> {
        let place = self.place(b, scrutinee)?;
        // Matching a place by reference avoids copying it, which is only the
        // same as Pilot's read-then-match when no arm can touch that place.
        let borrow = place.as_ref().is_some_and(|p| {
            !p.ty.is_scalar()
                && self.root_def(b, p).is_some_and(|root| {
                    !self
                        .mentions(|f| arms.iter().for_each(|a| walk_arm(a, f)))
                        .contains(&root)
                })
        });
        let (scrutinee, hold) = match place {
            Some(place) if borrow => (
                Expr {
                    ty: place.ty.clone(),
                    kind: ExprKind::Borrow(place),
                },
                Hold::Ref,
            ),
            Some(place) => (self.read(b, place, scrutinee.id), Hold::Owned),
            None => (self.expr(b, scrutinee)?, Hold::Owned),
        };
        let mut lowered = vec![];
        for arm in arms {
            let pat = self.pattern(b, &arm.pat, &scrutinee.ty.clone(), hold)?;
            let guard = match &arm.guard {
                Some(g) => Some(self.expr(b, g)?),
                None => None,
            };
            let mut body = self.expr(b, &arm.body)?;
            if ty == Ty::Unit && !matches!(body.ty, Ty::Unit | Ty::Never) {
                body = Expr {
                    ty: Ty::Unit,
                    kind: ExprKind::Block(ir::Block { stmts: vec![ir::Stmt::Expr(body)], tail: None }),
                };
            }
            lowered.push(ir::Arm { pat, guard, body });
        }
        let _ = e;
        Ok(Expr {
            ty,
            kind: ExprKind::Match(Box::new(scrutinee), lowered),
        })
    }

    fn for_(
        &mut self,
        b: &mut Body,
        e: &ast::Expr,
        label: &Option<ast::Ident>,
        pat: &ast::Pattern,
        iter: &ast::Expr,
        body: &ast::Block,
    ) -> R<Expr> {
        let label = label.as_ref().map(|l| l.name.clone());
        if let E::Range { lo, hi, inclusive } = &iter.kind {
            let lo = self.expr(b, lo)?;
            let hi = self.expr(b, hi)?;
            let PatternKind::Binding { name, sub: None } = &pat.kind else {
                return refuse(pat.span, "a pattern over an integer range");
            };
            let Some(Res::Def(def)) = self.tables.res(pat.id).or_else(|| self.tables.res(name.id))
            else {
                return refuse(pat.span, "an unresolved loop binding");
            };
            let local = bind(b, def, &name.name, lo.ty.clone(), Hold::Owned);
            let body = discard(self.block(b, body)?);
            return Ok(Expr {
                ty: Ty::Unit,
                kind: ExprKind::ForRange(
                    label,
                    local,
                    Box::new(lo),
                    Box::new(hi),
                    *inclusive,
                    body,
                ),
            });
        }
        let source = match self.place(b, iter)? {
            Some(place) => {
                let root = self.root_def(b, &place);
                if root.is_some_and(|r| {
                    self.mentions(|f| walk_block(body, f)).contains(&r)
                }) {
                    return refuse(iter.span, "a loop body that touches the collection it iterates");
                }
                let inner = Expr {
                    ty: place.ty.clone(),
                    kind: ExprKind::Borrow(place),
                };
                (self.view_of_ref(inner, iter.span)?, false)
            }
            None => (self.expr(b, iter)?, true),
        };
        let (view, owned) = source;
        let elem = match &view.ty {
            Ty::List(t) | Ty::View(t) => (**t).clone(),
            _ => return refuse(iter.span, "iterating this type"),
        };
        let hold = if owned { Hold::Owned } else { Hold::Ref };
        let pat = self.pattern(b, pat, &elem, hold)?;
        let body = discard(self.block(b, body)?);
        let _ = e;
        Ok(Expr {
            ty: Ty::Unit,
            kind: ExprKind::ForEach(label, pat, Box::new(view), owned, body),
        })
    }

    fn view_of_ref(&self, inner: Expr, span: Span) -> R<Expr> {
        Ok(match inner.ty.clone() {
            Ty::View(_) => match inner.kind {
                ExprKind::Borrow(place) => Expr {
                    ty: place.ty.clone(),
                    kind: ExprKind::Read(place, Use::Copy),
                },
                _ => inner,
            },
            Ty::List(elem) => Expr {
                ty: Ty::View(elem),
                kind: ExprKind::ViewOf(Box::new(inner)),
            },
            _ => return refuse(span, "iterating this type"),
        })
    }

    fn pattern(&mut self, b: &mut Body, p: &ast::Pattern, ty: &Ty, hold: Hold) -> R<Pat> {
        Ok(match &p.kind {
            PatternKind::Wild => Pat::Wild,
            PatternKind::Binding { name, sub: None } => {
                let Some(Res::Def(def)) = self.tables.res(p.id).or_else(|| self.tables.res(name.id))
                else {
                    return refuse(p.span, "an unresolved binding");
                };
                Pat::Bind(bind(b, def, &name.name, ty.clone(), hold))
            }
            PatternKind::Lit(ast::Lit::Int(n)) => Pat::Int(*n as i128),
            PatternKind::Lit(ast::Lit::Bool(v)) => Pat::Bool(*v),
            PatternKind::NegativeInt(n) => Pat::Int(-(*n as i128)),
            PatternKind::Range { lo, hi, inclusive } => Pat::Range(*lo, *hi, *inclusive),
            PatternKind::Tuple(ps) => {
                let Ty::Tuple(ts) = ty else {
                    return refuse(p.span, "a tuple pattern on a non-tuple");
                };
                Pat::Tuple(
                    ps.iter()
                        .zip(ts)
                        .map(|(p, t)| self.pattern(b, p, t, hold))
                        .collect::<R<Vec<_>>>()?,
                )
            }
            PatternKind::Path(path) | PatternKind::TupleStruct { path, .. } => {
                let def = match self.tables.res(path.id).or_else(|| self.tables.res(p.id)) {
                    Some(Res::Def(d)) if self.tables.def(d).kind == DefKind::Variant => d,
                    _ => return refuse(p.span, "a constant pattern"),
                };
                let index = self.variant_index(def, p.span)?;
                let payload = self.payload(ty, index, p.span)?;
                let fields = match &p.kind {
                    PatternKind::TupleStruct { fields, .. } => fields.as_slice(),
                    _ => &[],
                };
                Pat::Variant(
                    index,
                    fields
                        .iter()
                        .zip(&payload)
                        .map(|(p, t)| self.pattern(b, p, t, hold))
                        .collect::<R<Vec<_>>>()?,
                )
            }
            PatternKind::Record { path, fields, .. } => {
                let def = match path {
                    Some(path) => match self.tables.res(path.id).or_else(|| self.tables.res(p.id)) {
                        Some(Res::Def(d)) => Some(d),
                        _ => return refuse(p.span, "an unresolved record pattern"),
                    },
                    None => None,
                };
                let variant = match def {
                    Some(d) if self.tables.def(d).kind == DefKind::Variant => {
                        Some((d, self.variant_index(d, p.span)?))
                    }
                    _ => None,
                };
                let (names, tys): (Vec<String>, Vec<Ty>) = match variant {
                    Some((d, v)) => (
                        self.tables.fields.get(&d).into_iter().flatten().map(|(n, _)| n.clone()).collect(),
                        self.payload(ty, v, p.span)?,
                    ),
                    None => match ty {
                        Ty::Record(r) => self.program.records[*r].fields.iter().cloned().unzip(),
                        _ => return refuse(p.span, "a record pattern on this type"),
                    },
                };
                let mut pats = vec![Pat::Wild; names.len()];
                for f in fields {
                    let Some(pos) = names.iter().position(|n| *n == f.name.name) else {
                        return refuse(f.span, format!("the field {}", f.name.name));
                    };
                    let sub = match &f.pat {
                        Some(sub) => self.pattern(b, sub, &tys[pos], hold)?,
                        None => self.pattern(
                            b,
                            &ast::Pattern {
                                id: f.id,
                                span: f.span,
                                kind: PatternKind::Binding { name: f.name.clone(), sub: None },
                            },
                            &tys[pos],
                            hold,
                        )?,
                    };
                    pats[pos] = sub;
                }
                match variant {
                    Some((_, v)) => Pat::Variant(v, pats),
                    None => Pat::Tuple(pats),
                }
            }
            _ => return refuse(p.span, "this pattern"),
        })
    }

    fn payload(&self, ty: &Ty, variant: usize, span: Span) -> R<Vec<Ty>> {
        Ok(match (ty, variant) {
            (Ty::Option(_), 0) => vec![],
            (Ty::Option(t), 1) => vec![(**t).clone()],
            (Ty::Result(t, _), 0) => vec![(**t).clone()],
            (Ty::Result(_, e), 1) => vec![(**e).clone()],
            (Ty::Enum(i), v) => self.program.enums[*i].variants[v].1.clone(),
            _ => return refuse(span, "a variant pattern on this type"),
        })
    }
}

/// A block whose value is discarded: a non-unit tail becomes a statement,
/// which Rust requires and C does not mind.
fn discard(mut block: ir::Block) -> ir::Block {
    if let Some(tail) = block.tail.take() {
        if matches!(tail.ty, Ty::Unit | Ty::Never) {
            block.tail = Some(tail);
        } else {
            block.stmts.push(ir::Stmt::Expr(*tail));
        }
    }
    block
}

/// How a parameter of this mode and type is held: scalars by value, other
/// default- and read-mode values by shared reference.
fn hold_for(mode: ParamMode, ty: &Ty) -> Hold {
    match mode {
        ParamMode::Inout => Hold::MutRef,
        ParamMode::Own => Hold::Owned,
        ParamMode::Default | ParamMode::Read if ty.is_scalar() => Hold::Owned,
        ParamMode::Default | ParamMode::Read => Hold::Ref,
    }
}

fn bind(b: &mut Body, def: DefId, name: &str, ty: Ty, hold: Hold) -> LocalId {
    let id = b.locals.len();
    b.locals.push(Local {
        name: name.to_string(),
        ty,
        hold,
    });
    b.by_def.insert(def, id);
    id
}

/// The expression sema checks for a shorthand `{ name }` initializer.
fn shorthand(f: &ast::FieldInit) -> ast::Expr {
    ast::Expr {
        id: f.id,
        span: f.span,
        kind: E::Path(ast::Path {
            id: f.name.id,
            span: f.span,
            segments: vec![ast::PathSegment {
                name: f.name.clone(),
                args: vec![],
            }],
        }),
    }
}

/// Views borrow; storing one would need a lifetime the slice does not model.
fn contains_view(t: &Ty) -> bool {
    match t {
        Ty::View(_) => true,
        Ty::List(t) | Ty::Option(t) => contains_view(t),
        Ty::Result(a, b) => contains_view(a) || contains_view(b),
        Ty::Tuple(ts) => ts.iter().any(contains_view),
        _ => false,
    }
}

fn arith(op: BinOp, kind: IntKind, a: Expr, c: Expr, span: Span) -> R<Expr> {
    use ir::ArithOp as A;
    let op = match op {
        BinOp::Add => A::Add,
        BinOp::Sub => A::Sub,
        BinOp::Mul => A::Mul,
        BinOp::Div => A::Div,
        BinOp::Rem => A::Rem,
        BinOp::BitAnd => A::BitAnd,
        BinOp::BitOr => A::BitOr,
        BinOp::BitXor => A::BitXor,
        BinOp::Shl => A::Shl,
        BinOp::Shr => A::Shr,
        _ => return refuse(span, "this integer operator"),
    };
    Ok(Expr {
        ty: Ty::Int(kind),
        kind: ExprKind::Arith(op, kind, Box::new(a), Box::new(c)),
    })
}

fn walk_arm(arm: &ast::Arm, f: &mut dyn FnMut(&ast::Expr)) {
    if let Some(g) = &arm.guard {
        walk(g, f);
    }
    walk(&arm.body, f);
}

fn walk_block(block: &ast::Block, f: &mut dyn FnMut(&ast::Expr)) {
    for stmt in &block.stmts {
        match &stmt.kind {
            StmtKind::Let { init, .. } => walk(init, f),
            StmtKind::Assign { target, value, .. } => {
                walk(target, f);
                walk(value, f);
            }
            StmtKind::Assert { cond, message } => {
                walk(cond, f);
                if let Some(m) = message {
                    walk(m, f);
                }
            }
            StmtKind::Expr(e) => walk(e, f),
            StmtKind::Using { init, .. } => walk(init, f),
            StmtKind::Provide { bindings, body } => {
                bindings.iter().for_each(|b| walk(&b.value, f));
                walk_block(body, f);
            }
            StmtKind::Region { body, .. } => walk_block(body, f),
        }
    }
}

/// Every subexpression; conservative for the borrow decisions it serves.
fn walk(e: &ast::Expr, f: &mut dyn FnMut(&ast::Expr)) {
    f(e);
    match &e.kind {
        E::Field { base, .. } => walk(base, f),
        E::Index { base, index } => {
            walk(base, f);
            walk(index, f);
        }
        E::Call { callee, args } => {
            walk(callee, f);
            args.iter().for_each(|a| walk(a, f));
        }
        E::MethodCall { receiver, args, .. } => {
            walk(receiver, f);
            args.iter().for_each(|a| walk(a, f));
        }
        E::Record { fields, .. } | E::RecordUpdate { fields, .. } => {
            if let E::RecordUpdate { base, .. } = &e.kind {
                walk(base, f);
            }
            fields.iter().filter_map(|x| x.value.as_ref()).for_each(|v| walk(v, f));
        }
        E::Tuple(xs) | E::List(xs) => xs.iter().for_each(|x| walk(x, f)),
        E::Template(parts) => parts.iter().for_each(|p| {
            if let ast::TemplatePart::Expr(x) = p {
                walk(x, f)
            }
        }),
        E::Unary { expr, .. }
        | E::Try(expr)
        | E::Cast { expr, .. }
        | E::Await(expr) => walk(expr, f),
        E::Binary { lhs, rhs, .. } | E::Range { lo: lhs, hi: rhs, .. } => {
            walk(lhs, f);
            walk(rhs, f);
        }
        E::Block(b) | E::Async(b) | E::Unsafe(b) | E::Loop { body: b, .. } => walk_block(b, f),
        E::If { cond, then, else_ } => {
            walk(cond, f);
            walk_block(then, f);
            if let Some(x) = else_ {
                walk(x, f);
            }
        }
        E::Match { scrutinee, arms } => {
            walk(scrutinee, f);
            arms.iter().for_each(|a| walk_arm(a, f));
        }
        E::For { iter, body, .. } => {
            walk(iter, f);
            walk_block(body, f);
        }
        E::While { cond, body, .. } => {
            walk(cond, f);
            walk_block(body, f);
        }
        E::Closure { body, .. } => walk(body, f),
        E::Return(Some(x)) | E::Break { value: Some(x), .. } => walk(x, f),
        _ => {}
    }
}
