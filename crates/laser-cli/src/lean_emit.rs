//! Checked test-closure extraction. No evaluation or Pilot lowering is shared.
//! @ref LLP 0002#a1-an-executable-model — unsupported extraction must be explicit
use laser_core::{NodeId, Span};
use laser_sema::{DefId, DefKind, Res, Tables, Ty, types::IntKind};
use laser_syntax::ast::*;
use std::collections::{BTreeMap, BTreeSet};

type Result<T> = std::result::Result<T, Refusal>;
#[derive(Debug)]
pub(crate) struct Refusal {
    pub span: Span,
    pub message: String,
}
fn refuse<T>(span: Span, what: impl Into<String>) -> Result<T> {
    Err(Refusal {
        span,
        message: what.into(),
    })
}
/// Lean string literals have different escapes from JSON (notably NUL).
pub(crate) fn string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
fn list(xs: impl IntoIterator<Item = String>) -> String {
    format!("[{}]", xs.into_iter().collect::<Vec<_>>().join(", "))
}
fn label_term(label: &Option<Ident>) -> String {
    label
        .as_ref()
        .map(|l| format!("(some {})", string(&l.name)))
        .unwrap_or_else(|| "none".into())
}
fn op(o: BinOp) -> &'static str {
    match o {
        BinOp::Add => "add",
        BinOp::Sub => "sub",
        BinOp::Mul => "mul",
        BinOp::Div => "div",
        BinOp::Rem => "rem",
        BinOp::Eq => "eq",
        BinOp::Ne => "ne",
        BinOp::Lt => "lt",
        BinOp::Le => "le",
        BinOp::Gt => "gt",
        BinOp::Ge => "ge",
        BinOp::And => "and",
        BinOp::Or => "or",
        BinOp::BitAnd => "bitAnd",
        BinOp::BitOr => "bitOr",
        BinOp::BitXor => "bitXor",
        BinOp::Shl => "shl",
        BinOp::Shr => "shr",
    }
}
fn contains_view(ty: &Ty) -> bool {
    match ty {
        Ty::View { .. } => true,
        Ty::Tuple(ts) | Ty::Adt { args: ts, .. } => ts.iter().any(contains_view),
        Ty::Array(_, t) | Ty::Region { inner: t, .. } => contains_view(t),
        Ty::Fn { params, ret, .. } => params.iter().any(contains_view) || contains_view(ret),
        _ => false,
    }
}
struct Emitter<'a> {
    files: &'a [File],
    tables: &'a Tables,
    pending: BTreeSet<DefId>,
    shallow: bool,
}
impl Emitter<'_> {
    fn byte_view_receiver<'a>(&self, e: &'a Expr) -> Option<(&'a Expr, &'static str)> {
        let ExprKind::MethodCall { receiver, args, .. } = &e.kind else {
            return None;
        };
        if !args.is_empty() {
            return None;
        }
        let method = self.tables.methods.get(&e.id)?;
        match self.tables.def(method.fn_def).builtin.as_deref()? {
            "string.view" => Some((receiver, "string.view")),
            "bytes.view" => Some((receiver, "bytes.view")),
            _ => None,
        }
    }
    fn iter_expr(&mut self, e: &Expr) -> Result<String> {
        if let Some((base, kind)) = self.byte_view_receiver(e) {
            return Ok(format!(
                "(.builtin {} [{}])",
                string(kind),
                self.expr(base)?
            ));
        }
        self.expr(e)
    }
    fn function(&mut self, item: &Item, f: &FnDecl) -> Result<String> {
        if item.attr("extern").is_some() {
            return refuse(item.span, "outside semantics: extern");
        }
        let d = self.def(item.id, item.span)?;
        for (present, reason) in [
            (f.is_async, "outside semantics: tasks/async"),
            (!f.generics.is_empty(), "generic function"),
            (!f.uses.is_empty(), "authority-using function"),
        ] {
            if present {
                return refuse(item.span, reason);
            }
        }
        let sig = self.tables.fn_sigs.get(&d).ok_or_else(|| Refusal {
            span: item.span,
            message: "missing checked function signature".into(),
        })?;
        if contains_view(&sig.ret) {
            return refuse(item.span, "view results require retained backing semantics");
        }
        self.ty(&sig.ret, item.span)?;
        let mut params = Vec::new();
        if let Some(own) = &f.self_param {
            let id = self.def(own.id, own.span)?;
            let ty = &self.tables.def_types[&id];
            self.ty(ty, own.span)?;
            if !matches!(ty, Ty::Adt { def, .. } if self.tables.def(*def).kind == DefKind::Resource)
            {
                return refuse(item.span, "user method");
            }
            params.push(format!(
                "({}, {}, {})",
                id.0,
                own.mode == ParamMode::Inout,
                matches!(own.mode, ParamMode::Default | ParamMode::Read)
            ));
        }
        for (id, mode, ty) in &sig.params {
            self.ty(ty, item.span)?;
            params.push(format!(
                "({}, {}, {})",
                id.0,
                *mode == ParamMode::Inout,
                matches!(mode, ParamMode::Default | ParamMode::Read)
                    && !laser_sema::is_copyable(self.tables, ty)
            ));
        }
        let FnBody::Block(body) = &f.body else {
            return refuse(item.span, "hole or foreign function");
        };
        if self.shallow {
            return Ok(format!(
                "def fn{} : Nat → Shallow.Action\n  | 0 => throw (.unknown \"function fuel exhausted\")\n  | fuel + 1 => {}\n",
                d.0,
                {
                    let body = self.block(body)?;
                    let contract = self.contracts(d, f)?;
                    let measure = f
                        .decreases
                        .as_ref()
                        .map(|e| self.shallow_observation(e).map(|s| format!("(some {s})")))
                        .transpose()?
                        .unwrap_or_else(|| "none".into());
                    format!(
                        "(Shallow.contracted {} {{ {contract} }} {measure} {body})",
                        d.0
                    )
                }
            ));
        }
        Ok(format!(
            "{{ id := {}, params := {}, body := {}, decreases := {}, {} }}",
            d.0,
            list(params),
            self.block(body)?,
            f.decreases
                .as_ref()
                .map(|e| self.expr(e).map(|e| format!("(some {e})")))
                .transpose()?
                .unwrap_or_else(|| "none".into()),
            self.contracts(d, f)?
        ))
    }
    fn def(&self, id: NodeId, span: Span) -> Result<DefId> {
        match self.tables.res(id) {
            Some(Res::Def(d) | Res::SelfValue(d)) => Ok(d),
            _ => refuse(span, "unresolved declaration in checked embedding"),
        }
    }
    fn int_kind(&self, ty: &Ty, span: Span) -> Result<&'static str> {
        match ty {
            Ty::Int(IntKind::I53) => Ok("i53"),
            Ty::Int(IntKind::I64) => Ok("i64"),
            Ty::Int(IntKind::U8) => Ok("u8"),
            Ty::Int(IntKind::Size) => Ok("size"),
            _ => refuse(span, "stage 0 integers are i53, i64, u8, and size"),
        }
    }
    fn ty(&self, ty: &Ty, span: Span) -> Result<()> {
        match ty {
            Ty::Float(_) if self.shallow => refuse(span, "shallow floating-point values"),
            Ty::Int(_) => self.int_kind(ty, span).map(|_| ()),
            Ty::Bool
            | Ty::Str
            | Ty::Bytes
            | Ty::Unit
            | Ty::Never
            | Ty::Float(laser_sema::types::FloatKind::F64) => Ok(()),
            Ty::Tuple(ts) => ts.iter().try_for_each(|t| self.ty(t, span)),
            Ty::View {
                mutable: false,
                elem,
            } => self.ty(elem, span),
            Ty::Adt { def, args } => {
                let info = self.tables.def(*def);
                if self.shallow
                    && (matches!(
                        info.kind,
                        DefKind::Resource | DefKind::Newtype | DefKind::Refinement
                    ) || info.name == "Number")
                {
                    return refuse(
                        span,
                        "shallow resource, nominal, refinement, or Number value",
                    );
                }
                if info.form == Some(Form::Object) {
                    return refuse(span, "outside semantics: object identity");
                }
                if matches!(
                    info.name.as_str(),
                    "Task" | "Scope" | "Channel" | "Sender" | "Receiver" | "Future" | "Join"
                ) && info.span.is_none()
                {
                    return refuse(span, "outside semantics: tasks/channels");
                }
                if matches!(
                    info.name.as_str(),
                    "List" | "Option" | "Result" | "Range" | "Utf8Error" | "Number"
                ) && info.span.is_none()
                    || matches!(
                        info.kind,
                        DefKind::Enum | DefKind::Resource | DefKind::Newtype | DefKind::Refinement
                    )
                    || info.kind == DefKind::Record
                        && info.form == Some(Form::Value)
                        && info.span.is_some()
                {
                    for arg in args {
                        self.ty(arg, span)?;
                    }
                    if matches!(info.kind, DefKind::Enum | DefKind::Record) && info.span.is_some() {
                        // Recursively inspecting payloads would loop on recursive enums;
                        // concrete constructors and patterns check the reached payloads.
                        if self.tables.generics.get(def).is_some_and(|g| !g.is_empty()) {
                            return refuse(span, "generic user enums or records");
                        }
                    }
                    Ok(())
                } else {
                    refuse(span, format!("type `{}` is outside stage 0", info.name))
                }
            }
            _ => refuse(span, format!("type outside stage 0: {ty:?}")),
        }
    }
    fn literal(&self, l: &Lit, ty: &Ty, span: Span) -> Result<String> {
        Ok(match l {
            Lit::Int(n) => format!("(.int .{} {n})", self.int_kind(ty, span)?),
            Lit::Bool(b) => format!("(.bool {b})"),
            Lit::Str(s) => format!("(.str {})", list(s.bytes().map(|b| b.to_string()))),
            Lit::Bytes(bs) => format!("(.bytes {})", list(bs.iter().map(|b| b.to_string()))),
            Lit::Unit => ".unit".into(),
            Lit::Float(f) => {
                // Literal grammar allows leading zeroes; Number lexemes use JSON grammar.
                let text = f.text.replace('_', "");
                let text = text.trim_start_matches('0');
                let text = if text.is_empty() || text.starts_with(['.', 'e', 'E']) {
                    format!("0{text}")
                } else {
                    text.to_owned()
                };
                format!("(.f64 {})", string(&text))
            }
        })
    }
    fn variant(&self, def: DefId, span: Span) -> Result<(String, usize, String)> {
        let info = self.tables.def(def);
        let Some(parent) = info.parent else {
            return refuse(span, "variant without family");
        };
        let family = self.tables.def(parent);
        let variants = self.tables.variants.get(&parent).ok_or_else(|| Refusal {
            span,
            message: "variant family has no cases".into(),
        })?;
        let ordinal = variants
            .iter()
            .position(|(d, _)| *d == def)
            .ok_or_else(|| Refusal {
                span,
                message: "unknown variant ordinal".into(),
            })?;
        // Builtin Option's canonical tags are selected by name, independent
        // of declaration order. User enum Ord follows declaration order.
        let tag = match (family.name.as_str(), info.name.as_str()) {
            ("Option", "None") => 0,
            ("Option", "Some") => 1,
            ("Result", "Ok") => 0,
            ("Result", "Err") => 1,
            _ => ordinal,
        };
        let name = if family.span.is_none() {
            info.name.clone()
        } else {
            format!("{}.{}", family.name, info.name)
        };
        let family = if family.span.is_none() {
            family.name.clone()
        } else {
            format!("enum:{}", parent.0)
        };
        Ok((family, tag, name))
    }
    fn pattern(&mut self, pat: &Pattern) -> Result<String> {
        let ty = self.tables.ty(pat.id).unwrap_or(&Ty::Unit);
        self.ty(ty, pat.span)?;
        Ok(match &pat.kind {
            PatternKind::Wild => ".wild".into(),
            PatternKind::Binding { name, sub } => {
                let d = self
                    .def(name.id, name.span)
                    .or_else(|_| self.def(pat.id, pat.span))?;
                let sub = sub
                    .as_ref()
                    .map(|p| self.pattern(p))
                    .transpose()?
                    .unwrap_or_else(|| ".wild".into());
                format!("(.bind {} {sub})", d.0)
            }
            PatternKind::Lit(l) => format!("(.lit {})", self.literal(l, ty, pat.span)?),
            PatternKind::NegativeInt(n) => {
                format!("(.lit (.int .{} (-{n})))", self.int_kind(ty, pat.span)?)
            }
            PatternKind::Range { lo, hi, inclusive } => {
                format!("(.range ({lo}) ({hi}) {inclusive})")
            }
            PatternKind::Tuple(ps) => {
                let ps = ps
                    .iter()
                    .map(|p| self.pattern(p))
                    .collect::<Result<Vec<_>>>()?;
                format!("(.tuple {})", list(ps))
            }
            PatternKind::Path(path) | PatternKind::TupleStruct { path, .. } => {
                let d = self
                    .def(path.id, path.span)
                    .or_else(|_| self.def(pat.id, pat.span))?;
                let (fam, tag, _) = self.variant(d, pat.span)?;
                let fields = match &pat.kind {
                    PatternKind::TupleStruct { fields, .. } => fields.as_slice(),
                    _ => &[],
                };
                let fields = fields
                    .iter()
                    .map(|p| self.pattern(p))
                    .collect::<Result<Vec<_>>>()?;
                format!("(.variant {} {tag} {})", string(&fam), list(fields))
            }
            PatternKind::Record { fields, .. } => {
                let Ty::Adt { def, .. } = ty else {
                    return refuse(pat.span, "record pattern without record type");
                };
                if self.tables.def(*def).kind != DefKind::Record {
                    return refuse(pat.span, "record-shaped enum pattern");
                }
                let fields = fields
                    .iter()
                    .map(|f| {
                        let pat = if let Some(pat) = &f.pat {
                            self.pattern(pat)?
                        } else {
                            self.pattern(&Pattern {
                                id: f.id,
                                span: f.span,
                                kind: PatternKind::Binding {
                                    name: f.name.clone(),
                                    sub: None,
                                },
                            })?
                        };
                        Ok(format!("({}, {pat})", string(&f.name.name)))
                    })
                    .collect::<Result<Vec<_>>>()?;
                format!("(.record {} {})", def.0, list(fields))
            }
        })
    }
    fn block(&mut self, b: &Block) -> Result<String> {
        if self.shallow {
            return self.shallow_block(b);
        }
        let mut es = Vec::new();
        for s in &b.stmts {
            let term = match &s.kind {
                StmtKind::Let { ghost: true, .. } => return refuse(s.span, "ghost binding"),
                StmtKind::Let { pat, init, .. } => {
                    if [pat.id, init.id]
                        .iter()
                        .any(|id| self.tables.ty(*id).is_some_and(contains_view))
                    {
                        return refuse(s.span, "stored view binding");
                    }
                    format!("(.bind {} {})", self.pattern(pat)?, self.expr(init)?)
                }
                StmtKind::Assign {
                    target,
                    op: o,
                    value,
                } => {
                    self.place(target)?;
                    format!(
                        "(.assign {} {} {})",
                        self.expr(target)?,
                        o.map(|o| format!("(some .{})", op(o)))
                            .unwrap_or_else(|| "none".into()),
                        self.expr(value)?
                    )
                }
                StmtKind::Assert { cond, message } => {
                    let msg = message
                        .as_ref()
                        .map(|e| self.expr(e))
                        .transpose()?
                        .map(|s| format!("(some {s})"))
                        .unwrap_or_else(|| "none".into());
                    format!("(.assert {} {msg})", self.expr(cond)?)
                }
                StmtKind::Using { name, init } => format!(
                    "(.bind (.bind {} .wild) {})",
                    self.def(name.id, name.span)?.0,
                    self.expr(init)?
                ),
                StmtKind::Expr(e) => self.expr(e)?,
                _ => return refuse(s.span, "resource, region, or authority statement"),
            };
            es.push(self.located(s.span, term));
        }
        let mut cleanups: Vec<_> = self
            .tables
            .cleanups
            .get(&b.id)
            .into_iter()
            .flatten()
            .map(|d| d.0)
            .collect();
        if cleanups.is_empty() {
            for stmt in &b.stmts {
                if let StmtKind::Using { name, .. } = &stmt.kind {
                    cleanups.push(self.def(name.id, name.span)?.0);
                }
            }
        }
        if cleanups.is_empty() {
            Ok(self.located(b.span, format!("(.block {})", list(es))))
        } else {
            Ok(self.located(
                b.span,
                format!(
                    "(.cleanup {} {})",
                    list(cleanups.into_iter().map(|id| id.to_string())),
                    list(es)
                ),
            ))
        }
    }
    fn place(&self, e: &Expr) -> Result<()> {
        match &e.kind {
            ExprKind::Path(path) => {
                let d = self
                    .def(e.id, e.span)
                    .or_else(|_| self.def(path.id, path.span))?;
                if matches!(self.tables.def(d).kind, DefKind::Local | DefKind::Param) {
                    Ok(())
                } else {
                    refuse(e.span, "nonlocal place")
                }
            }
            ExprKind::Index { base, .. } | ExprKind::Field { base, .. } => self.place(base),
            _ => refuse(
                e.span,
                "stage 0 place must be a local, value field, or list index",
            ),
        }
    }
    fn apply(&mut self, def: DefId, args: &[&Expr], span: Span) -> Result<String> {
        let info = self.tables.def(def);
        if info.kind == DefKind::Variant {
            let (fam, tag, name) = self.variant(def, span)?;
            let args = args
                .iter()
                .map(|a| self.expr(a))
                .collect::<Result<Vec<_>>>()?;
            return Ok(format!(
                "(.variant {} {tag} {} {})",
                string(&fam),
                string(&name),
                list(args)
            ));
        }
        if info
            .builtin
            .as_deref()
            .is_some_and(|b| b.starts_with("newtype."))
        {
            return self.nominal(def, args, span);
        }
        if info.name == "close" && args.len() == 1 && args.first().is_some_and(|a|
            matches!(self.tables.ty(a.id), Some(Ty::Adt { def: family, .. })
                if self.tables.def(*family).kind == DefKind::Resource && info.parent == Some(*family))) {
            return Ok(format!("(.close {})", self.expr(args[0])?));
        }
        if let Some(builtin) = info.builtin.as_deref() {
            let builtin = match builtin {
                "view.len" => "list.len",
                "view.is_empty" => "list.is_empty",
                "view.get" => "list.get",
                "view.to_list" => "list.to_list",
                "derive.clone" | "list.clone" | "string.clone" | "bytes.clone" => "clone",
                b => b,
            };
            if !supported(builtin) {
                return refuse(span, format!("library operation `{builtin}`"));
            }
            if builtin == "list.join"
                && !matches!(self.tables.ty(args[0].id), Some(Ty::Adt { args, .. }) if args == &[Ty::Str])
            {
                return refuse(span, "list.join with non-string Display");
            }
            if matches!(builtin, "list.push" | "list.pop" | "list.extend") {
                self.place(args[0])?;
            }
            let mut args = args
                .iter()
                .map(|a| self.expr(a))
                .collect::<Result<Vec<_>>>()?;
            if builtin == "number.from_i53" {
                let Ty::Adt { def: family, .. } = &self
                    .tables
                    .fn_sigs
                    .get(&def)
                    .ok_or_else(|| Refusal {
                        span,
                        message: "missing checked builtin signature".into(),
                    })?
                    .ret
                else {
                    return refuse(span, "Number constructor return missing");
                };
                args.push(format!("(.lit (.int .size {}))", family.0));
            }
            if builtin == "int.try_from" {
                let Ty::Adt { args: types, .. } = &self
                    .tables
                    .fn_sigs
                    .get(&def)
                    .ok_or_else(|| Refusal {
                        span,
                        message: "missing checked builtin signature".into(),
                    })?
                    .ret
                else {
                    return refuse(span, "integer conversion without destination");
                };
                args.insert(
                    0,
                    format!("(.lit (.int .{} 0))", self.int_kind(&types[0], span)?),
                );
            }
            return Ok(format!("(.builtin {} {})", string(builtin), list(args)));
        }
        if info.kind != DefKind::Fn {
            return refuse(span, "indirect function call");
        }
        if let Some(sig) = self.tables.fn_sigs.get(&def) {
            for (mode, arg) in sig
                .self_mode
                .into_iter()
                .chain(sig.params.iter().map(|(_, mode, _)| *mode))
                .zip(args)
            {
                if mode == ParamMode::Inout {
                    self.place(arg)?;
                }
            }
        }
        self.pending.insert(def);
        let args = args
            .iter()
            .map(|a| self.expr(a))
            .collect::<Result<Vec<_>>>()?;
        Ok(format!("(.call {} {})", def.0, list(args)))
    }
    fn located(&self, span: Span, term: String) -> String {
        format!(
            "(.at ({}, {}, {}) {term})",
            span.file.0, span.start, span.end
        )
    }
    fn expr(&mut self, e: &Expr) -> Result<String> {
        if self.shallow {
            return self.shallow_expr(e);
        }
        let term = self.expr_inner(e)?;
        Ok(self.located(e.span, term))
    }
    fn expr_inner(&mut self, e: &Expr) -> Result<String> {
        if self.shallow {
            return self.shallow_expr(e);
        }
        let ty = self.tables.ty(e.id).ok_or_else(|| Refusal {
            span: e.span,
            message: "missing checked expression type".into(),
        })?;
        // Callee paths carry function types and are handled by apply, never expr.
        self.ty(ty, e.span)?;
        Ok(match &e.kind {
            ExprKind::Lit(l) => format!("(.lit {})", self.literal(l, ty, e.span)?),
            ExprKind::Path(path) => {
                let d = self
                    .def(e.id, e.span)
                    .or_else(|_| self.def(path.id, path.span))?;
                match self.tables.def(d).kind {
                    DefKind::Local | DefKind::Param => format!("(.var {})", d.0),
                    DefKind::Variant => self.apply(d, &[], e.span)?,
                    _ => return refuse(e.span, "constant or first-class function value"),
                }
            }
            ExprKind::Tuple(es) | ExprKind::List(es) => {
                let kind = if matches!(e.kind, ExprKind::Tuple(_)) {
                    "tuple"
                } else {
                    "list"
                };
                let args = es
                    .iter()
                    .map(|e| self.expr(e))
                    .collect::<Result<Vec<_>>>()?;
                format!("(.{kind} {})", list(args))
            }
            ExprKind::Call { args, .. }
                if self
                    .tables
                    .contracts
                    .values()
                    .any(|c| c.olds.contains(&e.id)) =>
            {
                if args.len() != 1 {
                    return refuse(e.span, "invalid checked old operand");
                }
                format!("(.old {})", e.id.0)
            }
            ExprKind::Call { callee, args } => {
                let d = self
                    .def(callee.id, callee.span)
                    .or_else(|_| match &callee.kind {
                        ExprKind::Path(p) => self.def(p.id, p.span),
                        _ => refuse(callee.span, "indirect call"),
                    })?;
                self.apply(d, &args.iter().collect::<Vec<_>>(), e.span)?
            }
            ExprKind::MethodCall { receiver, args, .. } => {
                let m = self.tables.methods.get(&e.id).ok_or_else(|| Refusal {
                    span: e.span,
                    message: "method resolution missing".into(),
                })?;
                if m.frozen_depth != 0 {
                    return refuse(e.span, "frozen receiver");
                }
                let args = m
                    .self_mode
                    .map(|_| receiver.as_ref())
                    .into_iter()
                    .chain(args.iter())
                    .collect::<Vec<_>>();
                self.apply(m.fn_def, &args, e.span)?
            }
            ExprKind::Index { base, index } => {
                format!("(.index {} {})", self.expr(base)?, self.expr(index)?)
            }
            ExprKind::Record { fields, .. } => {
                let Ty::Adt { def, .. } = ty else {
                    return refuse(e.span, "record without nominal type");
                };
                if !matches!(
                    self.tables.def(*def).kind,
                    DefKind::Record | DefKind::Resource
                ) {
                    return refuse(e.span, "record-shaped enum constructor");
                }
                let declared = self.tables.fields.get(def).ok_or_else(|| Refusal {
                    span: e.span,
                    message: "record has no checked field layout".into(),
                })?;
                let layout = list(declared.iter().map(|(n, _)| string(n)));
                let fields = fields
                    .iter()
                    .map(|f| {
                        let value = if let Some(value) = &f.value {
                            self.expr(value)?
                        } else {
                            self.expr(&Expr {
                                id: f.id,
                                span: f.span,
                                kind: ExprKind::Path(Path {
                                    id: f.name.id,
                                    span: f.span,
                                    segments: vec![PathSegment {
                                        name: f.name.clone(),
                                        args: vec![],
                                    }],
                                }),
                            })?
                        };
                        Ok(format!("({}, {value})", string(&f.name.name)))
                    })
                    .collect::<Result<Vec<_>>>()?;
                if self.tables.def(*def).kind == DefKind::Resource {
                    let close = self.resource_close(*def, e.span)?;
                    format!(
                        "(.resource {} {} {layout} {})",
                        def.0,
                        close.0,
                        list(fields)
                    )
                } else {
                    format!("(.record {} {layout} {})", def.0, list(fields))
                }
            }
            ExprKind::Field { base, name } => {
                if !matches!(self.tables.ty(base.id), Some(Ty::Adt { def, .. }) if matches!(self.tables.def(*def).kind, DefKind::Record | DefKind::Resource | DefKind::Newtype | DefKind::Refinement))
                {
                    return refuse(e.span, "field access outside value records");
                }
                format!("(.field {} {})", self.expr(base)?, string(&name.name))
            }
            ExprKind::Unary {
                op: UnOp::Neg,
                expr,
            } if matches!(expr.kind, ExprKind::Lit(Lit::Int(_))) => {
                let ExprKind::Lit(Lit::Int(n)) = expr.kind else {
                    unreachable!()
                };
                format!("(.lit (.int .{} (-{n})))", self.int_kind(ty, e.span)?)
            }
            ExprKind::Unary { op, expr } => format!(
                "(.{} {})",
                if *op == UnOp::Neg { "neg" } else { "not" },
                self.expr(expr)?
            ),
            ExprKind::Binary { op: o, lhs, rhs } => format!(
                "(.binary .{} {} {})",
                op(*o),
                self.expr(lhs)?,
                self.expr(rhs)?
            ),
            ExprKind::Cast { expr, .. } if matches!(ty, Ty::Float(_)) => {
                format!("(.toFloat {})", self.expr(expr)?)
            }
            ExprKind::Cast { expr, .. }
                if matches!(self.tables.ty(expr.id), Some(Ty::Float(_))) =>
            {
                return refuse(e.span, "float-to-integer cast");
            }
            ExprKind::Cast { expr, .. } => format!(
                "(.cast .{} {})",
                self.int_kind(ty, e.span)?,
                self.expr(expr)?
            ),
            ExprKind::Range { lo, hi, inclusive } => {
                format!("(.range {} {} {inclusive})", self.expr(lo)?, self.expr(hi)?)
            }
            ExprKind::Block(b) => self.block(b)?,
            ExprKind::If { cond, then, else_ } => format!(
                "(.ifE {} {} {})",
                self.expr(cond)?,
                self.block(then)?,
                else_
                    .as_ref()
                    .map(|e| self.expr(e))
                    .transpose()?
                    .unwrap_or_else(|| "(.lit .unit)".into())
            ),
            ExprKind::Match { scrutinee, arms } => {
                let value = self.expr(scrutinee)?;
                let arms = arms
                    .iter()
                    .map(|a| {
                        let pat = self.pattern(&a.pat)?;
                        let guard = a
                            .guard
                            .as_ref()
                            .map(|e| self.expr(e))
                            .transpose()?
                            .map(|e| format!("(some {e})"))
                            .unwrap_or_else(|| "none".into());
                        Ok(format!("({pat}, {guard}, {})", self.expr(&a.body)?))
                    })
                    .collect::<Result<Vec<_>>>()?;
                format!("(.matchE {value} {})", list(arms))
            }
            ExprKind::For {
                label,
                pat,
                iter,
                body,
                spec,
            } => format!(
                "(.forSpec {} {} {} {} {} {})",
                label_term(label),
                list(
                    spec.invariants
                        .iter()
                        .map(|e| self.expr(e))
                        .collect::<Result<Vec<_>>>()?
                ),
                spec.decreases
                    .as_ref()
                    .map(|e| self.expr(e).map(|s| format!("(some {s})")))
                    .transpose()?
                    .unwrap_or_else(|| "none".into()),
                self.pattern(pat)?,
                self.iter_expr(iter)?,
                self.block(body)?
            ),
            ExprKind::While {
                label,
                cond,
                body,
                spec,
            } => format!(
                "(.whileSpec {} {} {} {} {})",
                label_term(label),
                list(
                    spec.invariants
                        .iter()
                        .map(|e| self.expr(e))
                        .collect::<Result<Vec<_>>>()?
                ),
                spec.decreases
                    .as_ref()
                    .map(|e| self.expr(e).map(|s| format!("(some {s})")))
                    .transpose()?
                    .unwrap_or_else(|| "none".into()),
                self.expr(cond)?,
                self.block(body)?
            ),
            ExprKind::Loop { label, body } => match label {
                Some(l) => format!("(.loopAt {} {})", string(&l.name), self.block(body)?),
                None => format!("(.loop {})", self.block(body)?),
            },
            ExprKind::Return(value) | ExprKind::Break { label: None, value } => {
                let kind = if matches!(e.kind, ExprKind::Return(_)) {
                    "ret"
                } else {
                    "breakE"
                };
                let v = value
                    .as_ref()
                    .map(|e| self.expr(e))
                    .transpose()?
                    .unwrap_or_else(|| "(.lit .unit)".into());
                format!("(.{kind} {v})")
            }
            ExprKind::Break {
                label: Some(l),
                value,
            } => format!(
                "(.breakTo {} {})",
                string(&l.name),
                value
                    .as_ref()
                    .map(|e| self.expr(e))
                    .transpose()?
                    .unwrap_or_else(|| "(.lit .unit)".into())
            ),
            ExprKind::Continue { label } => label
                .as_ref()
                .map(|l| format!("(.continueTo {})", string(&l.name)))
                .unwrap_or_else(|| ".continueE".into()),
            ExprKind::Try(e) => format!("(.tryE {})", self.expr(e)?),
            ExprKind::Unsafe(_) => return refuse(e.span, "outside semantics: unsafe"),
            ExprKind::Async(_) | ExprKind::Await(_) => {
                return refuse(e.span, "outside semantics: tasks/async");
            }
            ExprKind::Template(_) => return refuse(e.span, "template expression"),
            _ => {
                return refuse(
                    e.span,
                    "expression outside stage 0 (closures, async, labels, updates, or foreign code)",
                );
            }
        })
    }
}
fn supported(name: &str) -> bool {
    matches!(
        name,
        "clone"
            | "float.is_nan"
            | "float.to_string"
            | "number.from_i53"
            | "number.to_i53"
            | "number.to_f64"
            | "list.empty"
            | "list.push"
            | "list.pop"
            | "list.extend"
            | "list.last"
            | "list.join"
            | "list.len"
            | "list.is_empty"
            | "list.get"
            | "list.slice"
            | "list.to_list"
            | "string.bytes"
            | "string.is_empty"
            | "string.concat"
            | "string.starts_with"
            | "string.ends_with"
            | "string.split"
            | "string.repeat"
            | "string.byte_len"
            | "string.scalar_len"
            | "string.from_utf8"
            | "bytes.from_list"
            | "bytes.to_list"
            | "bytes.len"
            | "bytes.is_empty"
            | "bytes.slice"
            | "option.is_some"
            | "option.is_none"
            | "option.unwrap"
            | "option.unwrap_or"
            | "option.ok_or"
            | "result.is_ok"
            | "result.is_err"
            | "result.unwrap"
            | "result.unwrap_or"
            | "result.ok"
            | "result.err"
            | "int.to_string"
            | "int.try_from"
            | "bool.to_string"
            | "int.abs"
            | "int.min"
            | "int.max"
            | "int.div_floor"
            | "int.rem_euclid"
            | "int.checked_add"
            | "int.checked_sub"
            | "int.checked_mul"
            | "int.checked_div"
            | "int.wrapping_add"
            | "int.wrapping_sub"
            | "int.wrapping_mul"
            | "int.saturating_add"
            | "int.saturating_sub"
            | "unreachable"
    )
}

pub(crate) fn emit(files: &[File], tables: &Tables, revision: &str) -> Result<String> {
    let mut e = Emitter {
        files,
        tables,
        pending: BTreeSet::new(),
        shallow: false,
    };
    let mut functions = BTreeMap::new();
    let mut tests = Vec::new();
    for f in files {
        for item in &f.items {
            match &item.kind {
                ItemKind::Fn(fun) => {
                    functions.insert(e.def(item.id, item.span)?, (item, fun));
                }
                ItemKind::Test(t) => {
                    if t.is_property {
                        return refuse(item.span, "ghost property");
                    }
                    tests.push(format!("⟨{}, {}⟩", string(&t.name), e.block(&t.body)?))
                }
                _ => (),
            }
        }
    }
    if tests.is_empty() {
        return refuse(
            files[0].span,
            "stage 0 embeds test closures; package has no test blocks",
        );
    }
    for item in core::functions(files) {
        if let ItemKind::Fn(f) = &item.kind {
            functions.insert(e.def(item.id, item.span)?, (item, f));
        }
    }
    let mut done = BTreeSet::new();
    let mut defs = Vec::new();
    while let Some(d) = e.pending.pop_first() {
        if !done.insert(d) {
            continue;
        }
        let (item, f) = functions.get(&d).ok_or_else(|| Refusal {
            span: files[0].span,
            message: "reachable user method or generated body".into(),
        })?;
        defs.push(e.function(item, f)?);
    }
    Ok(format!(
        "import Laser\nopen Laser\n\n-- Checked source revision: {revision}\n-- Scope: every test block and its transitive direct-call closure; main is not run.\nset_option maxRecDepth 100000\nset_option maxHeartbeats 0\n\ndef program : Laser.Program :=\n  ⟨{}, {}⟩\n\ndef deepFunctionIds : List Nat := {}\n\ndef main : IO Unit := Laser.Observe.print program {}\n",
        list(defs),
        list(tests),
        list(done.iter().map(|d| d.0.to_string())),
        string(revision)
    ))
}

#[path = "lean_inventory.rs"]
mod inventory;
pub(crate) use inventory::inventory;
#[cfg(test)]
pub(crate) use inventory::refusal_counts;

#[path = "lean_shallow.rs"]
mod shallow;
pub(crate) use shallow::emit as emit_shallow;

#[cfg(test)]
pub(crate) fn shallow_expression(expr: &Expr, tables: &Tables) -> Result<String> {
    Emitter {
        files: &[],
        tables,
        pending: BTreeSet::new(),
        shallow: true,
    }
    .expr(expr)
}

#[path = "lean_core.rs"]
mod core;

/// Source fragments use exactly the same translation as their enclosing body.
pub(crate) fn proof_expr(files: &[File], tables: &Tables, expr: &Expr) -> Result<String> {
    Emitter {
        files,
        tables,
        pending: BTreeSet::new(),
        shallow: true,
    }
    .expr(expr)
}
pub(crate) fn proof_block(files: &[File], tables: &Tables, block: &Block) -> Result<String> {
    Emitter {
        files,
        tables,
        pending: BTreeSet::new(),
        shallow: true,
    }
    .block(block)
}

pub(crate) fn proof_open_block(files: &[File], tables: &Tables, block: &Block) -> Result<String> {
    Emitter {
        files,
        tables,
        pending: BTreeSet::new(),
        shallow: true,
    }
    .shallow_open_block(block)
}

pub(crate) fn proof_observation(files: &[File], tables: &Tables, expr: &Expr) -> Result<String> {
    Emitter {
        files,
        tables,
        pending: BTreeSet::new(),
        shallow: true,
    }
    .shallow_observation(expr)
}
