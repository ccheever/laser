//! Infer private receiver permissions before any caller is checked.
// @ref LLP 0001.019#2-read-only-access-a-read-mode-enforced-by-what-the-scope-touched — public access remains declared
use super::Checker;
use crate::tables::*;
use laser_core::{Diagnostic, Rewrite, RewriteEdit, Span};
use laser_syntax::ast::*;
use std::collections::HashSet;

impl Checker<'_> {
    pub fn finalize_read_parameters(&mut self, files: &[File]) {
        let mut methods = vec![];
        for file in files {
            for i in &file.items {
                collect(i, &mut methods);
            }
        }
        for (i, f) in methods {
            let Some(d) = self.items.get(&i.id).copied() else {
                continue;
            };
            if let Some(s) = &f.self_param {
                if let Some(Res::SelfValue(sd)) = self.tables.res(s.id) {
                    self.read_parameter(
                        sd,
                        s.mode,
                        s.span,
                        Span::new(s.span.file, s.span.end.saturating_sub(4), s.span.end),
                    );
                    if s.mode == ParamMode::Read
                        && !self.handle_bearing(&self.tables.def_types[&sd])
                    {
                        self.tables.fn_sigs.get_mut(&d).unwrap().self_mode =
                            Some(ParamMode::Default);
                        self.tables.defs[sd.0 as usize].param_mode = Some(ParamMode::Default);
                    }
                }
            }
            for p in &f.params {
                if let Some(Res::Def(pd)) = self.tables.res(p.id) {
                    self.read_parameter(pd, p.mode, p.span, p.name.span);
                    if p.mode == ParamMode::Read
                        && !self.handle_bearing(&self.tables.def_types[&pd])
                    {
                        for (id, mode, _) in &mut self.tables.fn_sigs.get_mut(&d).unwrap().params {
                            if *id == pd {
                                *mode = ParamMode::Default;
                            }
                        }
                        self.tables.defs[pd.0 as usize].param_mode = Some(ParamMode::Default);
                    }
                }
            }
        }
    }
    pub fn infer_read_methods(&mut self, files: &[File]) {
        let mut methods = vec![];
        for file in files {
            for item in &file.items {
                collect(item, &mut methods);
            }
        }
        let mut candidates = methods
            .iter()
            .filter_map(|(i, f)| {
                let d = *self.items.get(&i.id)?;
                (f.self_param.as_ref()?.mode == ParamMode::Default
                    && matches!(f.body, FnBody::Block(_))
                    && !self.tables.view_origins.contains_key(&d)
                    && !self
                        .tables
                        .fn_sigs
                        .get(&d)
                        .is_some_and(|s| self.handle_bearing(&s.ret)))
                .then_some(d)
            })
            .collect::<HashSet<_>>();
        loop {
            let previous = candidates.clone();
            for (i, f) in &methods {
                let Some(d) = self.items.get(&i.id).copied() else {
                    continue;
                };
                if !candidates.contains(&d) {
                    continue;
                }
                if let FnBody::Block(b) = &f.body {
                    // Receiver aliases are deliberately conservative. Any call that can retain
                    // or mutate a self-derived handle prevents inference.
                    let mut aliases = HashSet::from(["self".to_owned()]);
                    if !self.read_block_safe(b, &mut aliases, &previous) {
                        candidates.remove(&d);
                    }
                }
            }
            if candidates == previous {
                break;
            }
        }
        for (i, f) in methods {
            let Some(d) = self.items.get(&i.id).copied() else {
                continue;
            };
            if !candidates.contains(&d) {
                continue;
            }
            let receiver = f.self_param.as_ref().unwrap();
            if i.is_pub {
                self.diags.push(
                    Diagnostic::note(
                        "N_READ_SELF",
                        receiver.span,
                        "this method can declare read self",
                    )
                    .with_rewrite(Rewrite {
                        edits: vec![RewriteEdit {
                            span: Span::new(
                                receiver.span.file,
                                receiver.span.start,
                                receiver.span.start,
                            ),
                            text: "read ".into(),
                        }],
                        explains: "make the public read-only receiver contract explicit".into(),
                    }),
                );
            } else {
                self.tables.fn_sigs.get_mut(&d).unwrap().self_mode = Some(ParamMode::Read);
                self.tables.inferred_read_self.insert(d);
                if let Some(Res::SelfValue(p)) = self.tables.res(receiver.id) {
                    self.tables.defs[p.0 as usize].param_mode = Some(ParamMode::Read);
                    self.tables.read_bindings.insert(p);
                }
            }
        }
    }
    fn read_block_safe(
        &self,
        b: &Block,
        aliases: &mut HashSet<String>,
        candidates: &HashSet<DefId>,
    ) -> bool {
        b.stmts.iter().all(|s| match &s.kind {
            StmtKind::Assign { target, value, .. } => {
                if mentions(target, aliases) || !self.read_expr_safe(value, aliases, candidates) {
                    return false;
                }
                if mentions(value, aliases) {
                    if let ExprKind::Path(p) = &target.kind {
                        if let Some(s) = p.segments.first() {
                            aliases.insert(s.name.name.clone());
                        }
                    }
                }
                true
            }
            StmtKind::Let { pat, init, .. } => {
                if !self.read_expr_safe(init, aliases, candidates) {
                    return false;
                }
                if mentions(init, aliases) {
                    bind_names(pat, aliases);
                }
                true
            }
            StmtKind::Using { name, init } => {
                if !self.read_expr_safe(init, aliases, candidates) {
                    return false;
                }
                if mentions(init, aliases) {
                    aliases.insert(name.name.clone());
                }
                true
            }
            StmtKind::Expr(init) => self.read_expr_safe(init, aliases, candidates),
            StmtKind::Assert { cond, message } => {
                self.read_expr_safe(cond, aliases, candidates)
                    && message
                        .as_ref()
                        .is_none_or(|e| self.read_expr_safe(e, aliases, candidates))
            }
            StmtKind::Provide { bindings, body } => {
                bindings.iter().all(|b| !mentions(&b.value, aliases))
                    && self.read_block_safe(body, aliases, candidates)
            }
            StmtKind::Region { body, .. } => self.read_block_safe(body, aliases, candidates),
        })
    }
    fn read_expr_safe(
        &self,
        e: &Expr,
        aliases: &mut HashSet<String>,
        candidates: &HashSet<DefId>,
    ) -> bool {
        match &e.kind {
            ExprKind::MethodCall {
                receiver,
                method,
                args,
                ..
            } => {
                let methods = self
                    .tables
                    .fn_sigs
                    .iter()
                    .filter(|(d, _)| self.tables.def(**d).name == method.name)
                    .collect::<Vec<_>>();
                let known = !methods.is_empty()
                    && methods.iter().all(|(d, s)| {
                        s.self_mode == Some(ParamMode::Read)
                            || (candidates.contains(d) && !self.tables.def(**d).is_pub)
                    });
                (!mentions(receiver, aliases) || known || method.name == "clone")
                    && args.iter().all(|e| !mentions(e, aliases))
                    && self.read_expr_safe(receiver, aliases, candidates)
                    && args
                        .iter()
                        .all(|e| self.read_expr_safe(e, aliases, candidates))
            }
            ExprKind::Call { callee, args } => {
                !mentions(callee, aliases)
                    && args.iter().all(|e| !mentions(e, aliases))
                    && self.read_expr_safe(callee, aliases, candidates)
                    && args
                        .iter()
                        .all(|e| self.read_expr_safe(e, aliases, candidates))
            }
            ExprKind::RecordUpdate { base, fields } => {
                self.read_expr_safe(base, aliases, candidates)
                    && fields.iter().all(|f| {
                        f.value
                            .as_ref()
                            .map_or(!aliases.contains(&f.name.name), |e| {
                                !mentions(e, aliases) && self.read_expr_safe(e, aliases, candidates)
                            })
                    })
            }
            ExprKind::Record { fields, .. } => fields.iter().all(|f| {
                f.value
                    .as_ref()
                    .map_or(!aliases.contains(&f.name.name), |e| {
                        !mentions(e, aliases) && self.read_expr_safe(e, aliases, candidates)
                    })
            }),
            ExprKind::Closure { .. } | ExprKind::Async(_) => !mentions(e, aliases),
            ExprKind::Unsafe(_) => false,
            ExprKind::Block(b) => self.read_block_safe(b, aliases, candidates),
            ExprKind::If { cond, then, else_ } => {
                self.read_expr_safe(cond, aliases, candidates)
                    && self.read_block_safe(then, aliases, candidates)
                    && else_
                        .as_ref()
                        .is_none_or(|e| self.read_expr_safe(e, aliases, candidates))
            }
            ExprKind::Match { scrutinee, arms } => {
                let derived = mentions(scrutinee, aliases);
                self.read_expr_safe(scrutinee, aliases, candidates)
                    && arms.iter().all(|a| {
                        if derived {
                            bind_names(&a.pat, aliases);
                        }
                        a.guard
                            .as_ref()
                            .is_none_or(|e| self.read_expr_safe(e, aliases, candidates))
                            && self.read_expr_safe(&a.body, aliases, candidates)
                    })
            }
            ExprKind::For {
                pat,
                iter,
                spec,
                body,
                ..
            } => {
                if !self.read_expr_safe(iter, aliases, candidates) {
                    return false;
                }
                if mentions(iter, aliases) {
                    bind_names(pat, aliases);
                }
                spec.invariants
                    .iter()
                    .chain(spec.decreases.as_deref())
                    .all(|e| self.read_expr_safe(e, aliases, candidates))
                    && self.read_loop_safe(None, body, aliases, candidates)
            }
            ExprKind::While {
                cond, spec, body, ..
            } => {
                spec.invariants
                    .iter()
                    .chain(spec.decreases.as_deref())
                    .all(|e| self.read_expr_safe(e, aliases, candidates))
                    && self.read_loop_safe(Some(cond), body, aliases, candidates)
            }
            ExprKind::Loop { body, .. } => self.read_loop_safe(None, body, aliases, candidates),
            ExprKind::Return(Some(e)) => !mentions(e, aliases),
            _ => children(e)
                .into_iter()
                .all(|e| self.read_expr_safe(e, aliases, candidates)),
        }
    }
    fn read_loop_safe(
        &self,
        cond: Option<&Expr>,
        body: &Block,
        aliases: &mut HashSet<String>,
        candidates: &HashSet<DefId>,
    ) -> bool {
        // A later iteration can use an alias established by an earlier one.
        loop {
            let previous = aliases.clone();
            if !cond.is_none_or(|e| self.read_expr_safe(e, aliases, candidates))
                || !self.read_block_safe(body, aliases, candidates)
            {
                return false;
            }
            if *aliases == previous {
                return true;
            }
        }
    }
}
fn collect<'a>(i: &'a Item, out: &mut Vec<(&'a Item, &'a FnDecl)>) {
    match &i.kind {
        ItemKind::Fn(f) => out.push((i, f)),
        ItemKind::Impl(im) => {
            for m in &im.items {
                if let ImplItem::Fn(i) = m {
                    collect(i, out);
                }
            }
        }
        ItemKind::Resource(r) => {
            for i in &r.signatures {
                collect(i, out);
            }
        }
        _ => {}
    }
}
fn bind_names(p: &Pattern, names: &mut HashSet<String>) {
    match &p.kind {
        PatternKind::Binding { name, sub } => {
            names.insert(name.name.clone());
            if let Some(p) = sub {
                bind_names(p, names);
            }
        }
        PatternKind::Tuple(ps) | PatternKind::TupleStruct { fields: ps, .. } => {
            for p in ps {
                bind_names(p, names);
            }
        }
        PatternKind::Record { fields, .. } => {
            for f in fields {
                if let Some(p) = &f.pat {
                    bind_names(p, names);
                } else {
                    names.insert(f.name.name.clone());
                }
            }
        }
        _ => {}
    }
}
fn mentions(e: &Expr, names: &HashSet<String>) -> bool {
    if let ExprKind::Record { fields, .. } | ExprKind::RecordUpdate { fields, .. } = &e.kind {
        if fields
            .iter()
            .any(|f| f.value.is_none() && names.contains(&f.name.name))
        {
            return true;
        }
    }
    if let ExprKind::Path(p) = &e.kind {
        return p
            .segments
            .first()
            .is_some_and(|s| names.contains(&s.name.name));
    }
    children(e).into_iter().any(|e| mentions(e, names))
}
fn block_exprs(b: &Block) -> Vec<&Expr> {
    b.stmts
        .iter()
        .flat_map(|s| match &s.kind {
            StmtKind::Let { init, .. } | StmtKind::Using { init, .. } | StmtKind::Expr(init) => {
                vec![init]
            }
            StmtKind::Assign { target, value, .. } => vec![target, value],
            StmtKind::Assert { cond, message } => {
                std::iter::once(cond).chain(message.iter()).collect()
            }
            StmtKind::Provide { bindings, body } => bindings
                .iter()
                .map(|b| &b.value)
                .chain(block_exprs(body))
                .collect(),
            StmtKind::Region { body, .. } => block_exprs(body),
        })
        .collect()
}
fn children(e: &Expr) -> Vec<&Expr> {
    match &e.kind {
        ExprKind::Field { base, .. } => vec![base],
        ExprKind::Index { base, index } => vec![base, index],
        ExprKind::Call { callee, args } => std::iter::once(callee.as_ref()).chain(args).collect(),
        ExprKind::MethodCall { receiver, args, .. } => {
            std::iter::once(receiver.as_ref()).chain(args).collect()
        }
        ExprKind::Tuple(es) | ExprKind::List(es) => es.iter().collect(),
        ExprKind::Unary { expr, .. }
        | ExprKind::Cast { expr, .. }
        | ExprKind::Try(expr)
        | ExprKind::Await(expr)
        | ExprKind::Closure { body: expr, .. } => vec![expr],
        ExprKind::Binary { lhs, rhs, .. }
        | ExprKind::Range {
            lo: lhs, hi: rhs, ..
        } => vec![lhs, rhs],
        ExprKind::Block(b)
        | ExprKind::Async(b)
        | ExprKind::Unsafe(b)
        | ExprKind::Loop { body: b, .. } => block_exprs(b),
        ExprKind::If { cond, then, else_ } => std::iter::once(cond.as_ref())
            .chain(block_exprs(then))
            .chain(else_.iter().map(|e| e.as_ref()))
            .collect(),
        ExprKind::For {
            iter, spec, body, ..
        }
        | ExprKind::While {
            cond: iter,
            spec,
            body,
            ..
        } => std::iter::once(iter.as_ref())
            .chain(spec.invariants.iter())
            .chain(spec.decreases.as_deref())
            .chain(block_exprs(body))
            .collect(),
        ExprKind::Match { scrutinee, arms } => std::iter::once(scrutinee.as_ref())
            .chain(
                arms.iter()
                    .flat_map(|a| a.guard.iter().chain(std::iter::once(&a.body))),
            )
            .collect(),
        ExprKind::Return(e) | ExprKind::Break { value: e, .. } => {
            e.iter().map(|e| e.as_ref()).collect()
        }
        ExprKind::Record { fields, .. } => fields.iter().filter_map(|f| f.value.as_ref()).collect(),
        ExprKind::RecordUpdate { base, fields } => std::iter::once(base.as_ref())
            .chain(fields.iter().filter_map(|f| f.value.as_ref()))
            .collect(),
        ExprKind::Template(ps) => ps
            .iter()
            .filter_map(|p| {
                if let TemplatePart::Expr(e) = p {
                    Some(e)
                } else {
                    None
                }
            })
            .collect(),
        _ => vec![],
    }
}

impl Checker<'_> {
    pub fn record_last_names(&mut self, item: &Item) {
        self.last_name_uses.clear();
        fn visit(c: &mut Checker<'_>, e: &Expr) {
            if let ExprKind::Path(p) = &e.kind {
                if let Some(s) = p.segments.first() {
                    let end = c.last_name_uses.entry(s.name.name.clone()).or_default();
                    *end = (*end).max(e.span.end);
                }
            }
            for child in children(e) {
                visit(c, child);
            }
        }
        let body = match &item.kind {
            ItemKind::Fn(FnDecl {
                body: FnBody::Block(b),
                ..
            }) => Some(b),
            ItemKind::Test(t) => Some(&t.body),
            _ => None,
        };
        if let Some(b) = body {
            for e in block_exprs(b) {
                visit(self, e);
            }
        }
    }
}

impl Checker<'_> {
    pub fn record_view_lifetimes(&mut self, stmt: &Stmt) {
        if let StmtKind::Let { pat, .. } = &stmt.kind {
            if let Some(Res::Def(d)) = self.tables.res(pat.id) {
                if matches!(
                    self.tables.def_types.get(&d),
                    Some(crate::types::Ty::View { .. })
                ) {
                    self.view_use_ends.entry(d).or_insert(stmt.span.end);
                    self.tables
                        .view_binding_last_uses
                        .entry(d)
                        .or_insert(stmt.id);
                }
            }
        }
        fn visit(c: &mut Checker<'_>, e: &Expr, stmt: &Stmt) {
            if c.tables.view_loans.contains_key(&e.id)
                && c.view_temporary_ends
                    .get(&e.id)
                    .is_none_or(|end| *end <= stmt.span.end)
            {
                c.view_temporary_ends.insert(e.id, stmt.span.end);
                c.tables.view_temporary_last_uses.insert(e.id, stmt.id);
            }
            if let ExprKind::Path(_) = &e.kind {
                if let Some(d) = c.place_def(e) {
                    if matches!(
                        c.tables.def_types.get(&d),
                        Some(crate::types::Ty::View { .. })
                    ) && c
                        .view_use_ends
                        .get(&d)
                        .is_none_or(|end| *end <= stmt.span.end)
                    {
                        c.view_use_ends.insert(d, stmt.span.end);
                        c.tables.view_binding_last_uses.insert(d, stmt.id);
                    }
                }
            }
            for e in children(e) {
                visit(c, e, stmt);
            }
        }
        let exprs = match &stmt.kind {
            StmtKind::Let { init, .. } | StmtKind::Using { init, .. } | StmtKind::Expr(init) => {
                vec![init]
            }
            StmtKind::Assign { target, value, .. } => vec![target, value],
            StmtKind::Assert { cond, message } => {
                std::iter::once(cond).chain(message.iter()).collect()
            }
            StmtKind::Provide { bindings, body } => bindings
                .iter()
                .map(|b| &b.value)
                .chain(block_exprs(body))
                .collect(),
            StmtKind::Region { body, .. } => block_exprs(body),
        };
        for e in exprs {
            visit(self, e, stmt);
        }
    }
}
