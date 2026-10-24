//! Checked AST and sema tables to the native IR. Sema has already decided
//! types, method resolutions, parameter modes, and which reads move; this
//! pass only chooses representations and refuses what it cannot yet lower.

use crate::ir::{self, Builtin, Expr, ExprKind, Hold, Local, LocalId, Pat, Place, Proj, Ty, Use};
use laser_core::Span;
use laser_sema::{
    DefId, Res, Tables,
    tables::DefKind,
    types::{FloatKind, IntKind, Ty as STy},
};
use laser_syntax::ast::{self, BinOp, ExprKind as E, Form, ParamMode, PatternKind, StmtKind, UnOp};
use std::collections::{BTreeSet, HashMap};

#[derive(Clone, Debug)]
pub struct Unsupported {
    pub span: Span,
    pub what: String,
}

mod access;
mod append;
mod calls;
mod constants;
mod control;
mod prelude;
pub(super) mod reachable;
mod specification;
mod string_views;

use access::conflicted;
use string_views::contains_view;

type R<T> = Result<T, Unsupported>;

fn refuse<T>(span: Span, what: impl Into<String>) -> R<T> {
    Err(Unsupported {
        span,
        what: what.into(),
    })
}

pub fn lower(files: &[ast::File], tables: &Tables) -> Result<ir::Program, Vec<Unsupported>> {
    lower_with_host(files, tables, false)
}

pub(super) fn lower_with_host(
    files: &[ast::File],
    tables: &Tables,
    host: bool,
) -> Result<ir::Program, Vec<Unsupported>> {
    let mut cx = Lower {
        tables,
        host,
        program: ir::Program::default(),
        records: HashMap::new(),
        enums: HashMap::new(),
        fns: HashMap::new(),
        constants: HashMap::new(),
        inner: vec![],
        held: vec![],
        olds: HashMap::new(),
        errors: vec![],
        loop_exits: vec![],
        while_conditions: vec![],
    };
    let items: Vec<&ast::Item> = files.iter().flat_map(|f| &f.items).collect();
    for item in &items {
        if let ast::ItemKind::Const(c) = &item.kind {
            if let Some(def) = cx.item_def(item, Some(&c.name)) {
                cx.constants.insert(def, c.value.clone());
            }
        }
    }
    // Names first, so record fields and enum payloads can refer to each other.
    let mut shapes = cx.prelude_shapes(&["FsError", "Number", "Value"]);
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
    // Bodies index these shapes. A refused field or payload leaves its
    // declaration empty, so report the shape errors before lowering uses.
    if !cx.errors.is_empty() {
        return Err(cx.errors);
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
            ast::ItemKind::Test(test) if !test.is_property => cx.test(item, test),
            ast::ItemKind::Test(_) => Ok(()),
            ast::ItemKind::Impl(im) if !im.generics.is_empty() => {
                refuse(item.span, "generic impls")
            }
            // Types are declared above and traits carry no code a concrete
            // call reaches; using what the slice cannot represent is refused
            // where it is used.
            ast::ItemKind::Fn(_)
            | ast::ItemKind::Impl(_)
            | ast::ItemKind::Type(_)
            | ast::ItemKind::Enum(_)
            | ast::ItemKind::Trait(_)
            | ast::ItemKind::Import(_)
            | ast::ItemKind::Const(_) => Ok(()),
            _ => refuse(item.span, "this kind of item"),
        };
        if let Err(e) = result {
            cx.errors.push(e);
        }
    }
    let inner = std::mem::take(&mut cx.inner);
    cx.program.functions.extend(inner);
    if cx.errors.is_empty() {
        for function in &mut cx.program.functions {
            access::consume_dead_byte_lists(&function.locals, &mut function.body);
        }
        for test in &mut cx.program.tests {
            access::consume_dead_byte_lists(&test.locals, &mut test.body);
        }
        cx.program.reservations = access::has_reservations(&mut cx.program);
        Ok(cx.program)
    } else {
        Err(cx.errors)
    }
}

struct Lower<'t> {
    tables: &'t Tables,
    host: bool,
    program: ir::Program,
    records: HashMap<DefId, usize>,
    enums: HashMap<DefId, usize>,
    fns: HashMap<DefId, usize>,
    constants: HashMap<DefId, ast::Expr>,
    /// Bodies split out of functions with `ensures`, indexed after `fns`.
    inner: Vec<ir::Function>,
    /// `old(e)` calls, by node, and the local holding their entry snapshot.
    olds: HashMap<laser_core::NodeId, LocalId>,
    /// Places earlier arguments of the calls being lowered hold. Pilot
    /// reserves each argument as it evaluates, so a later argument touching
    /// an overlapping local place traps; locals cannot alias otherwise, so
    /// this is decided here rather than at run time.
    held: Vec<(Place, ir::Resv)>,
    errors: Vec<Unsupported>,
    loop_exits: Vec<(Option<String>, Vec<ir::Stmt>)>,
    while_conditions: Vec<usize>,
}

/// Per-body state: the locals table and the sema defs bound to them.
#[derive(Default)]
struct Body {
    locals: Vec<Local>,
    local_depths: Vec<usize>,
    depth: usize,
    by_def: HashMap<DefId, LocalId>,
    ret: Option<Ty>,
    buffer_view_roots: BTreeSet<LocalId>,
    view_backings: HashMap<LocalId, BTreeSet<LocalId>>,
    scoped_temps: BTreeSet<LocalId>,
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
    /// Registers a non-generic record of any form.
    fn declare_record(
        &mut self,
        item: &ast::Item,
        decl: &ast::TypeDecl,
    ) -> R<Option<(Span, DefId)>> {
        let ast::TypeDef::Record(_) = &decl.def else {
            return Ok(None);
        };
        let Some(def) = self.item_def(item, Some(&decl.name)) else {
            return Ok(None);
        };
        // A frozen record is a value record natively: its fields cannot be
        // written (`E_ASSIGN_IMMUTABLE`), and its equality is structural, so
        // sharing one copy or many is unobservable.
        let form = self.tables.def(def).form;
        if !decl.generics.is_empty() {
            return Ok(None);
        }
        self.records.insert(def, self.program.records.len());
        self.program.records.push(ir::RecordDef {
            name: decl.name.name.clone(),
            fields: vec![],
            object: form == Some(Form::Object),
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
            STy::Float(FloatKind::F64) => Ty::F64,
            STy::Str => Ty::Str,
            STy::Bytes => Ty::Bytes,
            STy::Unit => Ty::Unit,
            STy::Never => Ty::Never,
            STy::Tuple(ts) if ts.is_empty() => Ty::Unit,
            STy::Tuple(ts) => {
                Ty::Tuple(ts.iter().map(|t| self.ty(t, span)).collect::<R<Vec<_>>>()?)
            }
            STy::View {
                mutable: false,
                elem,
            } => Ty::View(Box::new(self.ty(elem, span)?)),
            STy::Adt { def, args } => {
                let info = self.tables.def(*def);
                let arg = |i: usize| -> R<Box<Ty>> {
                    Ok(Box::new(self.ty(args.get(i).unwrap_or(&STy::Error), span)?))
                };
                if info.builtin.as_deref() == Some("frozen") {
                    return refuse(
                        span,
                        "Frozen<T> payloads, including frozen-list iteration and Frozen.get",
                    );
                } else if info.builtin.as_deref() == Some("list") {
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
                } else if info.builtin.as_deref() == Some("env") {
                    Ty::Env
                } else if info.builtin.as_deref() == Some("fs") {
                    Ty::Fs
                } else if info.builtin.as_deref() == Some("dir") {
                    Ty::Dir
                } else if let Some(i) = self.enums.get(def) {
                    Ty::Enum(*i)
                } else if let Some(&i) = self.records.get(def) {
                    if self.program.records[i].object {
                        Ty::Object(i)
                    } else {
                        Ty::Record(i)
                    }
                } else {
                    return refuse(
                        span,
                        match info.form {
                            Some(Form::Object) => format!("the object type {}", info.name),
                            Some(Form::Frozen) => format!("the frozen type {}", info.name),
                            _ => format!("the type {}", info.name),
                        },
                    );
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
        self.held.clear();
        let def = self
            .item_def(item, Some(&decl.name))
            .ok_or_else(|| Unsupported {
                span: item.span,
                what: "function without a checked definition".into(),
            })?;
        if !decl.generics.is_empty() || decl.is_async {
            return refuse(item.span, "generic or async functions");
        }
        let sig = self
            .tables
            .fn_sigs
            .get(&def)
            .cloned()
            .ok_or_else(|| Unsupported {
                span: item.span,
                what: "function without a checked signature".into(),
            })?;
        if let Some(measure) = &decl.decreases {
            return refuse(measure.span, "function decreases clause");
        }
        let mut body = Body::default();
        let params = self.params(&mut body, decl, &sig)?;
        let ret = self.ty(&sig.ret, item.span)?;
        body.ret = Some(ret.clone());
        if decl.name.name == "main" && !method {
            if params.len() != 1 || body.locals[params[0]].ty != Ty::Caps || ret != Ty::Unit {
                return refuse(item.span, "a main other than fn main(caps: Caps)");
            }
            self.program.main = Some(self.fns[&def]);
        }
        let mut block = match &decl.body {
            ast::FnBody::Block(block) => self.block(&mut body, block)?,
            // @ref LLP 0001.003#25-item-states-and-holes — a reached hole traps
            ast::FnBody::Todo(_) => ir::Block {
                stmts: vec![],
                tail: Some(Box::new(trap("E_HOLE_REACHED", "function body is todo"))),
            },
            ast::FnBody::None => return refuse(item.span, "a function without a body"),
        };
        if ret == Ty::Unit {
            block = discard(block);
        }
        // Methods of different types may share a name; the index separates them.
        let name = if method {
            format!("{}_{}", decl.name.name, self.fns[&def])
        } else {
            decl.name.name.clone()
        };
        let read_scoped = self.read_scoped(&body);
        let view_origin = self.tables.view_origins.get(&def).map(|origin| {
            origin
                .parameter
                .map_or(0, |i| i + usize::from(decl.self_param.is_some()))
        });
        let mut function = ir::Function {
            name,
            params,
            locals: body.locals,
            ret,
            view_origin,
            body: block,
            read_scoped,
        };
        if !decl.ensures.is_empty() {
            function = self.ensured(item, def, decl, &sig, function)?;
        } else if !decl.requires.is_empty() {
            let mut body = Body {
                locals: std::mem::take(&mut function.locals),
                by_def: body.by_def,
                buffer_view_roots: body.buffer_view_roots,
                local_depths: body.local_depths,
                depth: body.depth,
                view_backings: body.view_backings,
                scoped_temps: body.scoped_temps,
                ret: Some(function.ret.clone()),
            };
            let mut stmts = vec![];
            for clause in &decl.requires {
                stmts.push(self.check(&mut body, clause, "requires failed")?);
            }
            let inner = std::mem::replace(
                &mut function.body,
                ir::Block {
                    stmts: vec![],
                    tail: None,
                },
            );
            function.body = ir::Block {
                stmts,
                tail: Some(Box::new(Expr {
                    ty: function.ret.clone(),
                    kind: ExprKind::Block(inner),
                })),
            };
            function.locals = body.locals;
        }
        self.program.functions.push(function);
        Ok(())
    }

    /// The receiver, then the declared parameters, bound in `body`.
    fn params(
        &self,
        body: &mut Body,
        decl: &ast::FnDecl,
        sig: &laser_sema::tables::FnSig,
    ) -> R<Vec<LocalId>> {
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
            params.push(bind(body, sdef, "self", ty, hold));
        }
        for (param, (pdef, mode, pty)) in decl.params.iter().zip(&sig.params) {
            let ty = self.ty(pty, param.span)?;
            let hold = hold_for(*mode, &ty);
            params.push(bind(body, *pdef, &param.name.name, ty, hold));
        }
        Ok(params)
    }

    /// `if !(clause) { trap E_CONTRACT }`.
    fn check(&mut self, b: &mut Body, clause: &ast::Expr, message: &'static str) -> R<ir::Stmt> {
        let cond = self.expr(b, clause)?;
        Ok(ir::Stmt::Expr(Expr {
            ty: Ty::Unit,
            kind: ExprKind::If(
                Box::new(Expr {
                    ty: Ty::Bool,
                    kind: ExprKind::Not(Box::new(cond)),
                }),
                ir::Block {
                    stmts: vec![],
                    tail: Some(Box::new(trap("E_CONTRACT", message))),
                },
                None,
            ),
        }))
    }

    /// A function with `ensures`: its body moves to an inner function so every
    /// `return` reaches the exit checks, and the outer function checks
    /// `requires`, snapshots each `old(e)`, calls the body, and checks
    /// `ensures` against `result` and the parameters' final values, in
    /// Pilot's order.
    fn ensured(
        &mut self,
        item: &ast::Item,
        def: DefId,
        decl: &ast::FnDecl,
        sig: &laser_sema::tables::FnSig,
        inner: ir::Function,
    ) -> R<ir::Function> {
        let mut body = Body::default();
        let params = self.params(&mut body, decl, sig)?;
        let mentioned = self.mentions(|f| decl.ensures.iter().for_each(|e| walk(e, f)));
        let mut stmts = vec![];
        for clause in &decl.requires {
            stmts.push(self.check(&mut body, clause, "requires failed")?);
        }
        let mut olds = vec![];
        for clause in &decl.ensures {
            walk(clause, &mut |e| {
                if let E::Call { callee, args } = &e.kind {
                    if matches!(&callee.kind, E::Path(p) if p.segments.len() == 1 && p.segments[0].name.name == "old")
                        && args.len() == 1
                    {
                        olds.push((e.id, args[0].clone()));
                    }
                }
            });
        }
        for (node, operand) in olds {
            let value = self.expr(&mut body, &operand)?;
            let local = self.temp_local(&mut body, "old", value.ty.clone());
            stmts.push(ir::Stmt::Let(Pat::Bind(local), value));
            self.olds.insert(node, local);
        }
        let mut args = vec![];
        for &p in &params {
            let local = &body.locals[p];
            let place = Place {
                root: p,
                proj: vec![],
                ty: local.ty.clone(),
            };
            let ty = local.ty.clone();
            args.push(match local.hold {
                Hold::Owned if ty.is_scalar() => Expr {
                    ty,
                    kind: ExprKind::Read(place, Use::Copy),
                },
                Hold::Owned => {
                    let pdef = body.by_def.iter().find(|(_, l)| **l == p).map(|(d, _)| *d);
                    if pdef.is_some_and(|d| mentioned.contains(&d)) {
                        return refuse(
                            item.span,
                            "ensures reading an `own` parameter the body consumed",
                        );
                    }
                    Expr {
                        ty,
                        kind: ExprKind::Read(place, Use::Move),
                    }
                }
                Hold::Ref => Expr {
                    ty,
                    kind: ExprKind::Borrow(place),
                },
                Hold::MutRef => Expr {
                    ty,
                    kind: ExprKind::BorrowMut(place),
                },
            });
        }
        let ret = inner.ret.clone();
        let view_origin = inner.view_origin;
        let index = self.fns.len() + self.inner.len();
        self.inner.push(ir::Function {
            name: format!("{}_body", inner.name),
            ..inner
        });
        let result = self
            .tables
            .defs
            .iter()
            .position(|d| {
                d.parent == Some(def)
                    && d.name == "result"
                    && d.kind == DefKind::Param
                    && d.span.is_none()
            })
            .map(|i| DefId(i as u32));
        let result_local = match result {
            Some(r) => bind(&mut body, r, "result", ret.clone(), Hold::Owned),
            None => self.temp_local(&mut body, "result", ret.clone()),
        };
        stmts.push(ir::Stmt::Let(
            Pat::Bind(result_local),
            Expr {
                ty: ret.clone(),
                kind: ExprKind::Call(index, args),
            },
        ));
        for clause in &decl.ensures {
            stmts.push(self.check(&mut body, clause, "ensures failed")?);
        }
        let whole = Place {
            root: result_local,
            proj: vec![],
            ty: ret.clone(),
        };
        let use_ = if ret.is_scalar() {
            Use::Copy
        } else {
            Use::Move
        };
        Ok(ir::Function {
            name: decl.name.name.clone(),
            params,
            read_scoped: self.read_scoped(&body),
            locals: body.locals,
            ret: ret.clone(),
            view_origin,
            body: ir::Block {
                stmts,
                tail: Some(Box::new(Expr {
                    ty: ret,
                    kind: ExprKind::Read(whole, use_),
                })),
            },
        })
    }

    fn test(&mut self, item: &ast::Item, test: &ast::TestDecl) -> R<()> {
        self.held.clear();
        let mut body = Body::default();
        let block = discard(self.block(&mut body, &test.body)?);
        let def = self.item_def(item, None).ok_or_else(|| Unsupported {
            span: item.span,
            what: "an unresolved test declaration".into(),
        })?;
        self.program.tests.push(ir::Test {
            def,
            name: test.name.clone(),
            locals: body.locals,
            body: block,
        });
        Ok(())
    }

    fn block(&mut self, b: &mut Body, block: &ast::Block) -> R<ir::Block> {
        b.depth += 1;
        let mut stmts = vec![];
        let mut tail = None;
        for (i, stmt) in block.stmts.iter().enumerate() {
            let last = i + 1 == block.stmts.len();
            match &stmt.kind {
                StmtKind::Expr(e) if last => tail = Some(Box::new(self.expr(b, e)?)),
                StmtKind::Expr(e) => stmts.push(ir::Stmt::Expr(self.expr(b, e)?)),
                StmtKind::Let { ghost: true, .. } => continue,
                StmtKind::Let { pat, init, .. } => {
                    let value = self.expr(b, init)?;
                    let backings = if matches!(value.ty, Ty::View(_)) {
                        self.view_backings(b, init, b.depth)?
                    } else {
                        BTreeSet::new()
                    };
                    let pat = self.pattern(b, pat, &value.ty.clone(), Hold::Owned)?;
                    if let Pat::Bind(local) = &pat {
                        b.view_backings.insert(*local, backings);
                    }
                    stmts.push(ir::Stmt::Let(pat, value));
                }
                StmtKind::Assign { target, op, value } => {
                    let place = self.place(b, target)?.ok_or_else(|| Unsupported {
                        span: target.span,
                        what: "assignment to a non-place".into(),
                    })?;
                    self.refuse_buffer_view_write(b, target)?;
                    self.stable_receiver(b, &place, target.span)?;
                    // @ref LLP 0007#objects--2026-10-23 — P43: check the write before its RHS, as Pilot does
                    if let Some((code, message)) = self.conflict(b, &place, true, target.span)? {
                        let access = Expr {
                            ty: place.ty.clone(),
                            kind: ExprKind::Borrow(place),
                        };
                        stmts.push(ir::Stmt::Expr(conflicted(Some((code, message)), access)));
                        continue;
                    }
                    let freeze_receiver = self.crosses(b, &place)
                        && self
                            .root_def(b, &place)
                            .is_some_and(|root| self.mentions(|f| walk(value, f)).contains(&root));
                    let mut rhs = self.expr(b, value)?;
                    if matches!(place.ty, Ty::View(_)) {
                        let backings = self.view_backings(b, value, b.local_depths[place.root])?;
                        b.view_backings
                            .entry(place.root)
                            .or_default()
                            .extend(backings);
                    }
                    if op.is_none() {
                        self.reuse_concat(b, &place, value, &mut rhs);
                    }
                    let (value, old) = match op {
                        None => (rhs, None),
                        Some(op) => {
                            // @ref LLP 0007#checked-assignment-places--2026-10-23 — P59
                            let old = self.temp_local(b, "old", place.ty.clone());
                            let current = Expr {
                                ty: place.ty.clone(),
                                kind: ExprKind::Read(
                                    Place {
                                        root: old,
                                        proj: vec![],
                                        ty: place.ty.clone(),
                                    },
                                    Use::Copy,
                                ),
                            };
                            let value = match place.ty {
                                Ty::Int(kind) => arith(*op, kind, current, rhs, stmt.span)?,
                                Ty::F64 => float_arith(*op, current, rhs, stmt.span)?,
                                _ => {
                                    return refuse(
                                        stmt.span,
                                        "compound assignment to a non-number",
                                    );
                                }
                            };
                            (value, Some(old))
                        }
                    };
                    // @ref LLP 0007#build-6-append-and-lowering--2026-10-23 — P61: keep the receiver cell alive across RHS rebinding
                    let place = if freeze_receiver {
                        self.materialize_assignment(b, place, &mut stmts)
                    } else {
                        place
                    };
                    stmts.push(ir::Stmt::Assign(place, value, old));
                }
                StmtKind::Assert { cond, .. } => stmts.push(ir::Stmt::Assert(self.expr(b, cond)?)),
                _ => return refuse(stmt.span, "this statement"),
            }
        }
        b.depth -= 1;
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
            Ty::Record(r) | Ty::Object(r) => self.program.records[*r]
                .fields
                .iter()
                .position(|(n, _)| n == name)
                .map(|i| (i, self.program.records[*r].fields[i].1.clone())),
            _ => None,
        }
    }

    /// A local with no source binding, for values the lowering sequences.
    fn temp_local(&self, b: &mut Body, name: &str, ty: Ty) -> LocalId {
        b.local_depths.push(b.depth);
        b.locals.push(Local {
            name: name.into(),
            ty,
            hold: Hold::Owned,
        });
        b.locals.len() - 1
    }

    fn read(&self, b: &Body, place: Place, e: &ast::Expr) -> R<Expr> {
        let use_ = if place.ty.is_scalar() {
            Use::Copy
        } else if self.tables.moves.contains(&e.id)
            && place.proj.is_empty()
            && b.locals[place.root].hold == Hold::Owned
        {
            Use::Move
        } else {
            Use::Clone
        };
        if use_ == Use::Move && b.buffer_view_roots.contains(&place.root) {
            return refuse(
                e.span,
                "moving buffer view backing: native views cannot retain moved buffer storage",
            );
        }
        Ok(Expr {
            ty: place.ty.clone(),
            kind: ExprKind::Read(place, use_),
        })
    }

    /// A shared reference to the operand, borrowing a place when it is one.
    fn reference(&mut self, b: &mut Body, e: &ast::Expr) -> R<Expr> {
        if let Some(place) = self.place(b, e)? {
            self.stable_receiver(b, &place, e.span)?;
            let conflict = self.conflict(b, &place, false, e.span)?;
            return Ok(conflicted(
                conflict,
                Expr {
                    ty: place.ty.clone(),
                    kind: ExprKind::Borrow(place),
                },
            ));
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
        if let ExprKind::Borrow(place) = &inner.kind {
            if matches!(inner.ty, Ty::List(_)) && self.crosses(b, place) {
                return refuse(
                    e.span,
                    format!(
                        "a view of receiver `{}` across an object handle",
                        self.receiver_name(b, place)
                    ),
                );
            }
        }
        Ok(match &inner.ty {
            Ty::View(_) => match inner.kind {
                ExprKind::Borrow(place) => self.read(b, place, e)?,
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

    /// An argument for a parameter held as `hold`. A borrow of a place that
    /// crosses an object handle is reserved for the call, as Pilot's
    /// `prepare` does: exclusively for `inout`, for reading when the value is
    /// not copyable.
    fn argument(
        &mut self,
        b: &mut Body,
        call: &ast::Expr,
        e: &ast::Expr,
        ty: &Ty,
        hold: Hold,
        later: &[&ast::Expr],
    ) -> R<Expr> {
        match hold {
            Hold::MutRef => {
                let place = self.place(b, e)?.ok_or_else(|| Unsupported {
                    span: e.span,
                    what: "an inout argument that is not a place".into(),
                })?;
                self.stable_receiver(b, &place, e.span)?;
                let crosses = self.crosses(b, &place);
                let conflict = self.conflict(b, &place, true, e.span)?;
                let borrow = conflicted(
                    conflict,
                    Expr {
                        ty: place.ty.clone(),
                        kind: ExprKind::BorrowMut(place),
                    },
                );
                Ok(if crosses {
                    Expr {
                        ty: borrow.ty.clone(),
                        kind: ExprKind::Reserved(ir::Resv::Exclusive, Box::new(borrow)),
                    }
                } else {
                    borrow
                })
            }
            Hold::Ref => {
                // @ref LLP 0007#q3-parser-native-performance--2026-10-23 — P50: preserve snapshots only where later operands can change them
                if let Some(place) = self.place(b, e)? {
                    if !ty.is_scalar()
                        && !self.crosses(b, &place)
                        && self.root_def(b, &place).is_some_and(|root| {
                            !self
                                .mentions(|f| later.iter().for_each(|e| walk(e, f)))
                                .contains(&root)
                        })
                    {
                        return self.reference(b, e);
                    }
                }
                // Pilot copies these values before preparing later arguments.
                // Borrowing their original storage would let a later write
                // invalidate the address without an access reservation.
                if self
                    .tables
                    .ty(e.id)
                    .is_some_and(|t| laser_sema::is_copyable(self.tables, t))
                {
                    if !ty.is_scalar()
                        && !matches!(e.kind, E::Lit(ast::Lit::Str(_)))
                        && self
                            .tables
                            .view_loans
                            .get(&call.id)
                            .is_some_and(|loan| loan.backing == e.id)
                    {
                        return refuse(
                            e.span,
                            "view backing copied for a later argument: native cannot lend statement-temporary storage",
                        );
                    }
                    return Ok(Expr {
                        ty: ty.clone(),
                        kind: ExprKind::BorrowTemp(Box::new(self.expr(b, e)?)),
                    });
                }
                let borrow = self.reference(b, e)?;
                let reserve = matches!(&borrow.kind, ExprKind::Borrow(p) if self.crosses(b, p))
                    && !self
                        .tables
                        .ty(e.id)
                        .is_some_and(|t| laser_sema::is_copyable(self.tables, t));
                Ok(if reserve {
                    Expr {
                        ty: borrow.ty.clone(),
                        kind: ExprKind::Reserved(ir::Resv::Read, Box::new(borrow)),
                    }
                } else {
                    borrow
                })
            }
            Hold::Owned if matches!(ty, Ty::View(_)) => self.view(b, e),
            Hold::Owned => self.expr(b, e),
        }
    }

    fn expr(&mut self, b: &mut Body, e: &ast::Expr) -> R<Expr> {
        self.note_buffer_view(b, e)?;
        if matches!(e.kind, E::For { .. } | E::While { .. } | E::Loop { .. }) {
            self.note_loop_buffer_views(b, e)?;
        }
        let ty = self.node_ty(e.id, e.span)?;
        let kind = match &e.kind {
            E::Lit(lit) => match lit {
                ast::Lit::Int(n) => ExprKind::Int(*n as i128),
                ast::Lit::Float(n) => ExprKind::Float(n.value()),
                ast::Lit::Bool(v) => ExprKind::Bool(*v),
                ast::Lit::Str(s) => ExprKind::Str(s.clone()),
                ast::Lit::Bytes(v) => ExprKind::Bytes(v.clone()),
                ast::Lit::Unit => ExprKind::Unit,
            },
            E::Path(path) => {
                if let Some(place) = self.place(b, e)? {
                    return self.read_place(b, place, e);
                }
                let def = match self.tables.res(path.id).or_else(|| self.tables.res(e.id)) {
                    Some(Res::Def(d)) => d,
                    _ => return refuse(e.span, "an unresolved path"),
                };
                if self.constants.contains_key(&def) {
                    return self.constant(b, def, e.span);
                }
                if self.tables.def(def).kind == DefKind::Variant {
                    ExprKind::Variant(self.variant_index(def, e.span)?, vec![])
                } else {
                    return refuse(e.span, "a function used as a value");
                }
            }
            E::Field { base, name }
                if matches!(name.name.as_str(), "console" | "env" | "fs")
                    && self.node_ty(base.id, base.span)? == Ty::Caps =>
            {
                let caps = self.expr(b, base)?;
                ExprKind::Block(ir::Block {
                    stmts: vec![ir::Stmt::Expr(caps)],
                    tail: Some(Box::new(Expr {
                        ty: ty.clone(),
                        kind: ExprKind::Unit,
                    })),
                })
            }
            E::Field { base, name } => {
                if let Some(place) = self.place(b, e)? {
                    return self.read_place(b, place, e);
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
                let use_ = if field_ty.is_scalar() {
                    Use::Copy
                } else {
                    Use::Move
                };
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
            E::Index { base, index } => {
                if let Some(place) = self.place(b, e)? {
                    return self.read_place(b, place, e);
                }
                // @ref LLP 0007#first-native-path--2026-10-22 — P32: hold the temporary until its item is copied
                let value = self.expr(b, base)?;
                if !matches!(value.ty, Ty::List(_)) {
                    return refuse(e.span, "indexing this temporary");
                }
                let holder = self.temp_local(b, "indexed", value.ty.clone());
                let place = Place {
                    root: holder,
                    proj: vec![Proj::Index(Box::new(self.expr(b, index)?))],
                    ty: ty.clone(),
                };
                ExprKind::Block(ir::Block {
                    stmts: vec![ir::Stmt::Let(Pat::Bind(holder), value)],
                    tail: Some(Box::new(Expr {
                        ty: ty.clone(),
                        kind: ExprKind::Read(
                            place,
                            if ty.is_scalar() {
                                Use::Copy
                            } else {
                                Use::Clone
                            },
                        ),
                    })),
                })
            }
            E::Call { callee, args } => return self.call(b, e, ty, callee, args),
            E::MethodCall {
                receiver,
                method,
                args,
                ..
            } => return self.method(b, e, ty, receiver, method, args),
            E::Tuple(xs) if xs.is_empty() => ExprKind::Unit,
            E::Tuple(xs) => {
                ExprKind::Tuple(xs.iter().map(|x| self.expr(b, x)).collect::<R<Vec<_>>>()?)
            }
            E::List(xs) => {
                ExprKind::List(xs.iter().map(|x| self.expr(b, x)).collect::<R<Vec<_>>>()?)
            }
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
                    (UnOp::Neg, Ty::F64) => ExprKind::FloatNeg(Box::new(inner)),
                    _ => return refuse(e.span, "this unary operator"),
                }
            }
            E::Binary { op, lhs, rhs } => return self.binary(b, e, ty, *op, lhs, rhs),
            E::Cast { expr, ty: target } => {
                if ty == Ty::F64 {
                    let inner = self.expr(b, expr)?;
                    if !matches!(inner.ty, Ty::Int(_) | Ty::F64) {
                        return refuse(e.span, "a non-numeric cast to f64");
                    }
                    return Ok(Expr {
                        ty,
                        kind: ExprKind::FloatCast(Box::new(inner)),
                    });
                }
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
                let unit = |block: ir::Block| {
                    if ty == Ty::Unit {
                        discard(block)
                    } else {
                        block
                    }
                };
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
            E::Try(inner) => return self.try_(b, e, ty, inner),
            E::While {
                label,
                cond,
                spec,
                body,
            } => return self.spec_while(b, label, cond, spec, body),
            E::Loop { label, body } => {
                self.loop_exits
                    .push((label.as_ref().map(|l| l.name.clone()), vec![]));
                let body = self.block(b, body);
                self.loop_exits.pop();
                ExprKind::Loop(label.as_ref().map(|l| l.name.clone()), discard(body?))
            }
            E::For {
                label,
                pat,
                iter,
                spec,
                body,
            } => return self.for_(b, e, label, pat, iter, spec, body),
            E::Return(value) => ExprKind::Return(match value {
                Some(v) => Some(Box::new(self.expr(b, v)?)),
                None => None,
            }),
            E::Break { label, value: None } => return self.spec_jump(e.span, label, true),
            E::Continue { label } => return self.spec_jump(e.span, label, false),
            _ => return refuse(e.span, "this expression"),
        };
        Ok(Expr { ty, kind })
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
                // Pilot reads the left operand before evaluating the right one.
                // A borrowed left place would keep an address that a right
                // operand with statements (a block, a call) can invalidate, so
                // the left operand is copied unless the right one is a plain
                // place or literal, which cannot write.
                let rhs_is_plain =
                    matches!(rhs.kind, ast::ExprKind::Lit(_)) || self.place(b, rhs)?.is_some();
                let a = if rhs_is_plain {
                    self.reference(b, lhs)?
                } else {
                    let value = self.expr(b, lhs)?;
                    Expr {
                        ty: value.ty.clone(),
                        kind: ExprKind::BorrowTemp(Box::new(value)),
                    }
                };
                (a, self.reference(b, rhs)?)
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
            (_, Ty::F64) => float_arith(op, a, c, e.span),
            _ => refuse(e.span, "this binary operator"),
        }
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

/// The whole value of a local the lowering introduced, moved out.
fn take(b: &Body, local: LocalId) -> Expr {
    let ty = b.locals[local].ty.clone();
    let use_ = if ty.is_scalar() { Use::Copy } else { Use::Move };
    Expr {
        ty: ty.clone(),
        kind: ExprKind::Read(
            Place {
                root: local,
                proj: vec![],
                ty,
            },
            use_,
        ),
    }
}

fn trap(code: &'static str, message: &'static str) -> Expr {
    Expr {
        ty: Ty::Never,
        kind: ExprKind::Trap(code, message),
    }
}

fn bind(b: &mut Body, def: DefId, name: &str, ty: Ty, hold: Hold) -> LocalId {
    let id = b.locals.len();
    b.local_depths.push(b.depth);
    b.locals.push(Local {
        name: name.to_string(),
        ty,
        hold,
    });
    b.by_def.insert(def, id);
    id
}

// @ref LLP 0001.002#6-numeric-semantics — IEEE operations, without contraction
fn float_arith(op: BinOp, a: Expr, b: Expr, span: Span) -> R<Expr> {
    let op = match op {
        BinOp::Add => ir::ArithOp::Add,
        BinOp::Sub => ir::ArithOp::Sub,
        BinOp::Mul => ir::ArithOp::Mul,
        BinOp::Div => ir::ArithOp::Div,
        BinOp::Rem => ir::ArithOp::Rem,
        _ => return refuse(span, "this float operator"),
    };
    Ok(Expr {
        ty: Ty::F64,
        kind: ExprKind::FloatArith(op, Box::new(a), Box::new(b)),
    })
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
            StmtKind::Let { ghost: true, .. } => {}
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
            // Sema consumes shorthand fields through this synthesized path,
            // including moves that invalidate an earlier borrow or handle root.
            fields.iter().for_each(|x| match &x.value {
                Some(v) => walk(v, f),
                None => f(&calls::shorthand(x)),
            });
        }
        E::Tuple(xs) | E::List(xs) => xs.iter().for_each(|x| walk(x, f)),
        E::Template(parts) => parts.iter().for_each(|p| {
            if let ast::TemplatePart::Expr(x) = p {
                walk(x, f)
            }
        }),
        E::Unary { expr, .. } | E::Try(expr) | E::Cast { expr, .. } | E::Await(expr) => {
            walk(expr, f)
        }
        E::Binary { lhs, rhs, .. }
        | E::Range {
            lo: lhs, hi: rhs, ..
        } => {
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
        E::For {
            iter, spec, body, ..
        } => {
            walk(iter, f);
            for e in spec.invariants.iter().chain(spec.decreases.as_deref()) {
                walk(e, f);
            }
            walk_block(body, f);
        }
        E::While {
            cond, spec, body, ..
        } => {
            walk(cond, f);
            for e in spec.invariants.iter().chain(spec.decreases.as_deref()) {
                walk(e, f);
            }
            walk_block(body, f);
        }
        E::Closure { body, .. } => walk(body, f),
        E::Return(Some(x)) | E::Break { value: Some(x), .. } => walk(x, f),
        _ => {}
    }
}
