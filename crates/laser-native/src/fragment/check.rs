// @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — closed whole-closure allowlist
use super::{
    Checked, def, identity, predicate,
    walk::{self, Walk},
};
use laser_core::{Diagnostic, Span};
use laser_sema::{DefId, Tables, Ty, tables::DefKind, types::Effect};
use laser_syntax::ast::*;
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn buffer<'a>(t: &Tables, ty: &'a Ty) -> Option<&'a Ty> {
    match ty {
        Ty::View {
            mutable: false,
            elem,
        } if **elem == Ty::Int(laser_sema::types::IntKind::U8) => Some(elem),
        Ty::Adt { def, args } if t.def(*def).builtin.as_deref() == Some("list") => args.first(),
        _ => None,
    }
}

pub(super) fn flat(t: &Tables, ty: &Ty) -> bool {
    match ty {
        Ty::Bool | Ty::Int(_) | Ty::Unit | Ty::Never => true,
        Ty::Tuple(ts) => ts.iter().all(|t| matches!(t, Ty::Bool | Ty::Int(_))),
        Ty::Adt { def, args } => {
            let d = t.def(*def);
            if d.name == "Option" && d.span.is_none() {
                args.len() == 1 && matches!(args[0], Ty::Bool | Ty::Int(_))
            } else {
                d.kind == DefKind::Record
                    && d.form == Some(Form::Value)
                    && args.is_empty()
                    && t.fields.get(def).is_some_and(|fs| {
                        fs.iter().all(|(_, t)| matches!(t, Ty::Bool | Ty::Int(_)))
                    })
            }
        }
        _ => false,
    }
}

fn element(t: &Tables, ty: &Ty) -> bool {
    match ty {
        Ty::Bool | Ty::Int(_) => true,
        Ty::Tuple(ts) => !ts.is_empty() && flat(t, ty),
        Ty::Adt { def, .. } => {
            t.def(*def).kind == DefKind::Record
                && flat(t, ty)
                && t.fields.get(def).is_some_and(|fs| !fs.is_empty())
        }
        _ => false,
    }
}

pub(super) fn builtin(t: &Tables, d: DefId) -> bool {
    matches!(
        t.def(d).builtin.as_deref(),
        Some(
            "list.len"
                | "view.len"
                | "option.is_some"
                | "option.is_none"
                | "option.unwrap"
                | "int.try_from"
                | "int.wrapping_add"
                | "int.wrapping_sub"
                | "int.wrapping_mul"
                | "int.ctz"
                | "int.clz"
        )
    ) || t.def(d).kind == DefKind::Variant
        && t.def(d).span.is_none()
        && matches!(t.def(d).name.as_str(), "Some" | "None")
}

pub(super) fn lexer_contract(c: &Checked<'_>) -> Result<(), Vec<Diagnostic>> {
    use laser_sema::types::IntKind::{Size, U8, U32};
    let t = c.tables;
    let sig = &t.fn_sigs[&c.entry];
    let (item, _) = c.functions[&c.entry];
    let mut errors = vec![];
    let fail = |errors: &mut Vec<Diagnostic>, message: &str| {
        errors.push(Diagnostic::error("E_FRAGMENT_TYPE", item.span,
        format!("lexer-v1 {message}; caller chain: {}. Rewrite: retain the published lex_spans signature and flat Token/Refusal/Level/LexOut layouts", t.def(c.entry).name)))
    };
    let names = ["b", "n", "toks", "tok_cap", "refs", "levels", "saved"];
    if sig.params.len() != 7 {
        fail(&mut errors, "requires seven parameters");
    }
    let record = |ty: &Ty, name: &str, fs: &[(&str, Ty)]| match ty {
        Ty::Adt { def, args } => {
            args.is_empty()
                && t.def(*def).name == name
                && t.fields.get(def).is_some_and(|actual| {
                    actual.len() == fs.len()
                        && actual
                            .iter()
                            .zip(fs)
                            .all(|((a, b), (c, d))| a == c && b == d)
                })
        }
        _ => false,
    };
    for (i, (d, mode, ty)) in sig.params.iter().enumerate().take(7) {
        let valid = match i {
            0 => {
                *ty == (Ty::View {
                    mutable: false,
                    elem: Box::new(Ty::Int(U8)),
                }) && *mode == ParamMode::Default
            }
            1 | 3 => *ty == Ty::Int(Size) && *mode == ParamMode::Default,
            _ => {
                *mode == ParamMode::Inout
                    && buffer(t, ty).is_some_and(|elem| match i {
                        2 => record(
                            elem,
                            "Token",
                            &[
                                ("start", Ty::Int(U32)),
                                ("end", Ty::Int(U32)),
                                ("line", Ty::Int(U32)),
                                ("col_kind", Ty::Int(U32)),
                            ],
                        ),
                        4 => record(
                            elem,
                            "Refusal",
                            &[
                                ("id", Ty::Int(U32)),
                                ("line", Ty::Int(U32)),
                                ("col", Ty::Int(U32)),
                            ],
                        ),
                        _ => record(
                            elem,
                            "Level",
                            &[("indent", Ty::Int(Size)), ("attributes", Ty::Bool)],
                        ),
                    })
            }
        };
        if !valid || t.def(*d).name != names[i] {
            fail(
                &mut errors,
                &format!(
                    "parameter {} must be `{}` with its published type/mode",
                    i + 1,
                    names[i]
                ),
            );
        }
    }
    if !record(
        &sig.ret,
        "LexOut",
        &[
            ("ntok", Ty::Int(Size)),
            ("nref", Ty::Int(Size)),
            ("consumed", Ty::Int(Size)),
        ],
    ) {
        fail(&mut errors, "requires the three-size LexOut result");
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

pub(super) fn check<'a>(
    files: &'a [File],
    tables: &'a Tables,
    entry: &str,
) -> Result<Checked<'a>, Vec<Diagnostic>> {
    let mut functions = BTreeMap::new();
    fn items<'a>(xs: &'a [Item], t: &Tables, out: &mut BTreeMap<DefId, (&'a Item, &'a FnDecl)>) {
        for i in xs {
            if let ItemKind::Fn(f) = &i.kind {
                if let Some(d) = def(t, i.id) {
                    out.insert(d, (i, f));
                }
            }
            if let ItemKind::Impl(i) = &i.kind {
                for x in &i.items {
                    if let ImplItem::Fn(x) = x {
                        items(std::slice::from_ref(x), t, out);
                    }
                }
            }
        }
    }
    for f in files {
        items(&f.items, tables, &mut functions);
    }
    let entries = functions
        .iter()
        .filter(|(_, (_, f))| f.name.name == entry)
        .map(|(d, _)| *d)
        .collect::<Vec<_>>();
    if entries.len() != 1 {
        return Err(vec![Diagnostic::error(
            "E_FRAGMENT_CALL",
            files[0].span,
            format!(
                "expected one entry `{entry}`; found {}. Rewrite: select a unique direct function",
                entries.len()
            ),
        )]);
    }
    let entry = entries[0];
    let mut checked = Checked {
        tables,
        functions,
        closure: vec![],
        chains: BTreeMap::new(),
        entry,
        outside: vec![],
    };
    let mut c = Checker {
        checked: &checked,
        diagnostics: vec![],
        chain: vec![],
        visited: BTreeSet::new(),
        order: vec![],
        chains: BTreeMap::new(),
    };
    c.function(entry);
    let mut diags = c.diagnostics;
    let order = c.order;
    let chains = c.chains;
    diags.sort_by_key(|d| (d.span, d.code));
    if !diags.is_empty() {
        return Err(diags);
    }
    checked.closure = order;
    checked.chains = chains;
    for (d, (_, f)) in &checked.functions {
        if !checked.closure.contains(d) {
            checked.outside.push(f.name.name.clone());
        }
    }
    for f in files {
        for i in &f.items {
            if let ItemKind::Test(t) = &i.kind {
                checked.outside.push(format!("test {}", t.name));
            }
        }
    }
    Ok(checked)
}

struct Checker<'a, 'b> {
    checked: &'b Checked<'a>,
    diagnostics: Vec<Diagnostic>,
    chain: Vec<DefId>,
    visited: BTreeSet<DefId>,
    order: Vec<DefId>,
    chains: BTreeMap<DefId, Vec<DefId>>,
}

impl Checker<'_, '_> {
    fn error(&mut self, code: &'static str, span: Span, message: &str, rewrite: &str) {
        let t = self.checked.tables;
        let chain = self
            .chain
            .iter()
            .map(|d| t.def(*d).name.as_str())
            .collect::<Vec<_>>()
            .join(" -> ");
        let mut diag = Diagnostic::error(
            code,
            span,
            format!("{message}; caller chain: {chain}. Rewrite: {rewrite}"),
        )
        .needs_intent(rewrite);
        for d in &self.chain {
            if let Some(s) = t.def(*d).span {
                diag = diag.with_related(s, format!("called from {}", t.def(*d).name));
            }
        }
        self.diagnostics.push(diag);
    }
    fn function(&mut self, d: DefId) {
        let t = self.checked.tables;
        if self.chain.contains(&d) {
            self.error(
                "E_FRAGMENT_CALL",
                t.def(d).span.unwrap(),
                "static call cycle",
                "replace recursion with a bounded while loop",
            );
            return;
        }
        if !self.visited.insert(d) {
            return;
        }
        let Some(&(item, f)) = self.checked.functions.get(&d) else {
            return;
        };
        self.chain.push(d);
        self.chains.insert(d, self.chain.clone());
        let sig = &t.fn_sigs[&d];
        if sig.is_async
            || sig.effects.effects.iter().any(|e| *e != Effect::Trap)
            || !sig.effects.vars.is_empty()
            || !sig.uses.is_empty()
        {
            self.error(
                "E_FRAGMENT_EFFECT",
                item.span,
                "only synchronous trap effects are admitted",
                "move allocation, I/O and capability setup outside the entry closure",
            );
        }
        if !sig.generics.is_empty()
            || f.self_param.is_some()
            || !f.requires.is_empty()
            || !f.ensures.is_empty()
            || f.decreases.is_some()
        {
            self.error(
                "E_FRAGMENT_CONSTRUCT",
                item.span,
                "generic/method/contract declaration",
                "use a monomorphic free function with explicit asserts",
            );
        }
        if item
            .attrs
            .iter()
            .any(|a| !matches!(a.name.name.as_str(), "id"))
        {
            self.error("E_FRAGMENT_PRIMITIVE", item.span, "unlisted function attribute or primitive identity", "use ordinary scalar source; supply a checked exact-term lane bridge before folding");
        }
        if predicate(&f.name.name).is_some_and(|id| identity(item) != Some(id)) {
            self.error(
                "E_FRAGMENT_PRIMITIVE",
                item.span,
                "predicate declaration identity does not match the published identity",
                "restore the predicate's reviewed #[id] or rename it to retain a direct call",
            );
        }
        for (p, mode, ty) in &sig.params {
            let buf = buffer(t, ty);
            if (!flat(t, ty) && !buf.is_some_and(|e| element(t, e))) || *mode == ParamMode::Own {
                self.error(
                    "E_FRAGMENT_TYPE",
                    t.def(*p).span.unwrap_or(item.span),
                    "parameter is outside scalar/flat record/borrowed buffer types",
                    "borrow []u8 or List<scalar/flat record>; pass scalars by value or root inout",
                );
            }
        }
        if !flat(t, &sig.ret) {
            self.error(
                "E_FRAGMENT_TYPE",
                item.span,
                "escaping or unsupported result",
                "return scalar values or a flat value record; keep buffers as parameters",
            );
        }
        match &f.body {
            FnBody::Block(b) => walk::block(self, b),
            _ => self.error(
                "E_FRAGMENT_CONSTRUCT",
                item.span,
                "missing executable source body",
                "replace the hole/intrinsic with ordinary fragment source",
            ),
        }
        self.chain.pop();
        self.order.push(d);
    }
    fn call(&mut self, e: &Expr, d: Option<DefId>, args: &[Expr]) {
        let t = self.checked.tables;
        let Some(d) = d else {
            self.error(
                "E_FRAGMENT_CALL",
                e.span,
                "indirect or unresolved call",
                "call a monomorphic function directly",
            );
            return;
        };
        if self.checked.functions.contains_key(&d) {
            self.aliases(e, d, args);
            if self.chain.contains(&d) {
                self.error(
                    "E_FRAGMENT_CALL",
                    e.span,
                    &format!("static call cycle closes at {}", t.def(d).name),
                    "replace recursion with a bounded while loop",
                );
            } else {
                self.function(d);
            }
        } else if !builtin(t, d) {
            self.error("E_FRAGMENT_CALL", e.span, "disallowed host/library call", "replace it with scalar operations, indexing, len, or an admitted integer/Option operation");
        }
    }
    fn aliases(&mut self, e: &Expr, d: DefId, args: &[Expr]) {
        let t = self.checked.tables;
        let mut mutable = BTreeSet::new();
        let mut shared = BTreeSet::new();
        for (a, (_, mode, ty)) in args.iter().zip(&t.fn_sigs[&d].params) {
            let roots = reads(t, a);
            if roots.iter().any(|r| mutable.contains(r)) {
                self.error(
                    "E_FRAGMENT_CALL",
                    a.span,
                    "argument reads an already reserved inout root",
                    "take scalar snapshots before the inout argument and use disjoint buffer roots",
                );
            }
            if *mode == ParamMode::Inout {
                let root = root(t, a);
                if !matches!(a.kind, ExprKind::Path(_))
                    || root.is_none()
                    || root.is_some_and(|r| shared.contains(&r) || !mutable.insert(r))
                {
                    self.error(
                        "E_FRAGMENT_CALL",
                        e.span,
                        "overlapping or non-root inout place",
                        "pass each complete root once; separate shared borrows from mutable roots",
                    );
                }
            } else if buffer(t, ty).is_some() {
                shared.extend(roots);
            }
        }
    }
    fn pattern(&mut self, p: &Pattern, binding: bool) {
        let ok = if binding {
            match &p.kind {
                PatternKind::Binding { sub: None, .. } | PatternKind::Wild => true,
                PatternKind::Tuple(ps) => {
                    for p in ps {
                        self.pattern(p, true);
                    }
                    true
                }
                _ => false,
            }
        } else {
            matches!(
                p.kind,
                PatternKind::Wild
                    | PatternKind::Lit(Lit::Int(_) | Lit::Bool(_))
                    | PatternKind::NegativeInt(_)
            )
        };
        if !ok {
            self.error(
                "E_FRAGMENT_CONSTRUCT",
                p.span,
                "unsupported pattern",
                "use scalar literal match arms and _, or plain local bindings",
            );
        }
    }
}

impl Walk for Checker<'_, '_> {
    fn stmt(&mut self, s: &Stmt) {
        let t = self.checked.tables;
        match &s.kind {
            StmtKind::Let {
                ghost, pat, init, ..
            } => {
                self.pattern(pat, true);
                if *ghost || !t.ty(init.id).is_some_and(|ty| flat(t, ty)) {
                    self.error(
                        "E_FRAGMENT_TYPE",
                        s.span,
                        "unsupported local value or buffer descriptor copy",
                        "keep buffers in parameter bindings and scalarize owned state",
                    );
                }
            }
            StmtKind::Assign { target, .. }
                if t.ty(target.id).is_some_and(|ty| buffer(t, ty).is_some()) =>
            {
                self.error(
                    "E_FRAGMENT_TYPE",
                    target.span,
                    "buffer descriptor rebinding",
                    "assign scalar elements or fields without rebinding the descriptor",
                );
            }
            StmtKind::Assert {
                message: Some(message),
                ..
            } if !matches!(message.kind, ExprKind::Lit(Lit::Str(_))) => {
                self.error("E_FRAGMENT_CONSTRUCT", message.span, "computed assert message", "use a literal diagnostic message; keep formatting and allocation outside the closure");
            }
            StmtKind::Using { .. } | StmtKind::Region { .. } | StmtKind::Provide { .. } => {
                self.error(
                    "E_FRAGMENT_CONSTRUCT",
                    s.span,
                    "resource/region/capability construct",
                    "supply storage from the caller and move setup outside the closure",
                );
            }
            _ => (),
        }
    }
    fn expr(&mut self, e: &Expr) {
        let t = self.checked.tables;
        match &e.kind {
            ExprKind::Call { callee, args } => self.call(e, def(t, callee.id), args),
            ExprKind::MethodCall { .. } => {
                self.call(e, t.methods.get(&e.id).map(|r| r.fn_def), &[])
            }
            ExprKind::While { label, spec, .. } => {
                if label.is_some() {
                    self.error(
                        "E_FRAGMENT_CONSTRUCT",
                        e.span,
                        "labelled loop",
                        "use nearest-loop exits",
                    );
                }
                if spec.decreases.is_none() || spec.invariants.is_empty() {
                    self.error("E_FRAGMENT_BOUND", e.span, "while needs an explicit rank and bounding invariant", "write invariant cursor <= end and decreases end - cursor (allow overshoot where needed)");
                } else if !has_bound(spec) {
                    self.error("E_FRAGMENT_BOUND", e.span, "loop invariant does not state a scalar rank bound", "bound the rank's cursor/counter with <=, >=, < or > against length, capacity or a literal");
                }
                for clause in spec.invariants.iter().chain(spec.decreases.as_deref()) {
                    let mut clauses = ClauseShapes {
                        tables: t,
                        failures: vec![],
                    };
                    walk::expr(&mut clauses, clause);
                    for span in clauses.failures {
                        self.error("E_FRAGMENT_BOUND", span, "loop clause requires statement preparation not represented by the schema", "hoist the call/memory read/block into explicit scalar loop state and annotate that state");
                    }
                }
            }
            ExprKind::For {
                label, iter, pat, ..
            } => {
                self.pattern(pat, true);
                if label.is_some()
                    || !matches!(
                        iter.kind,
                        ExprKind::Range {
                            inclusive: false,
                            ..
                        }
                    )
                {
                    self.error(
                        "E_FRAGMENT_BOUND",
                        e.span,
                        "for is not a half-open integer range",
                        "use for i in start..end with scalar endpoints",
                    );
                }
            }
            ExprKind::Match { arms, .. } => {
                for a in arms {
                    self.pattern(&a.pat, false);
                    if a.guard.is_some() {
                        self.error(
                            "E_FRAGMENT_CONSTRUCT",
                            a.span,
                            "guarded match arm",
                            "put the guard in an explicit if inside an ordered arm",
                        );
                    }
                }
            }
            ExprKind::Continue { label: Some(_) }
            | ExprKind::Break { label: Some(_), .. }
            | ExprKind::Break { value: Some(_), .. }
            | ExprKind::Loop { .. }
            | ExprKind::Closure { .. }
            | ExprKind::Async(_)
            | ExprKind::Await(_)
            | ExprKind::Unsafe(_)
            | ExprKind::Try(_)
            | ExprKind::Template(_)
            | ExprKind::List(_)
            | ExprKind::RecordUpdate { .. }
            | ExprKind::Lit(Lit::Float(_) | Lit::Str(_) | Lit::Bytes(_)) => {
                self.error(
                    "E_FRAGMENT_CONSTRUCT",
                    e.span,
                    "construct outside the closed fragment",
                    "use bounded structured control, scalar literals and caller-owned buffers",
                );
            }
            _ => (),
        }
        if let ExprKind::Path(_) = &e.kind {
            if def(t, e.id).is_some_and(|d| t.def(d).kind == DefKind::Const) {
                self.error("E_FRAGMENT_CONSTRUCT", e.span, "external constant dependency", "write the scalar literal directly; only threshold_digit has a declared data-pool elaboration");
            }
        }
    }
}

pub(super) fn root(t: &Tables, e: &Expr) -> Option<DefId> {
    match &e.kind {
        ExprKind::Path(_) => def(t, e.id),
        ExprKind::Field { base, .. } | ExprKind::Index { base, .. } => root(t, base),
        _ => None,
    }
}

fn reads(t: &Tables, e: &Expr) -> BTreeSet<DefId> {
    struct Roots<'a>(&'a Tables, BTreeSet<DefId>);
    impl Walk for Roots<'_> {
        fn expr(&mut self, e: &Expr) {
            if let ExprKind::Path(_) = e.kind {
                if let Some(d) = def(self.0, e.id) {
                    self.1.insert(d);
                }
            }
        }
    }
    let mut r = Roots(t, BTreeSet::new());
    walk::expr(&mut r, e);
    r.1
}

fn has_bound(spec: &LoopSpec) -> bool {
    struct Bounds(bool);
    impl Walk for Bounds {
        fn expr(&mut self, e: &Expr) {
            if matches!(
                e.kind,
                ExprKind::Binary {
                    op: BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge,
                    ..
                }
            ) {
                self.0 = true;
            }
        }
    }
    let mut bounds = Bounds(false);
    for inv in &spec.invariants {
        walk::expr(&mut bounds, inv);
    }
    bounds.0
}

struct ClauseShapes<'a> {
    tables: &'a Tables,
    failures: Vec<Span>,
}
impl Walk for ClauseShapes<'_> {
    fn expr(&mut self, e: &Expr) {
        let supported = match &e.kind {
            ExprKind::Lit(Lit::Int(_) | Lit::Bool(_))
            | ExprKind::Path(_)
            | ExprKind::Field { .. }
            | ExprKind::Unary { .. }
            | ExprKind::Binary { .. }
            | ExprKind::Cast { .. } => true,
            ExprKind::MethodCall { .. } => self.tables.methods.get(&e.id).is_some_and(|m| {
                matches!(
                    self.tables.def(m.fn_def).builtin.as_deref(),
                    Some("list.len" | "view.len")
                )
            }),
            _ => false,
        };
        if !supported {
            self.failures.push(e.span);
        }
    }
}
