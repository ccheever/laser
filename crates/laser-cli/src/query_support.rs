//! Shared source selection and stable item lookup for semantic queries.
use crate::commands::Compilation;
use laser_core::{Json, Span};
use laser_sema::{DefId, DefKind, ItemState, Tables, tables::FnSig};
use laser_syntax::ast::*;
use std::path::{Path as FsPath, PathBuf};

pub(crate) fn contains(outer: Span, inner: Span) -> bool {
    outer.file == inner.file && outer.start <= inner.start && inner.end <= outer.end
}
pub(crate) fn items(c: &Compilation) -> Vec<(String, &Item)> {
    fn walk<'a>(
        declarations: &'a [Item],
        prefix: &str,
        sm: &laser_core::SourceMap,
        out: &mut Vec<(String, &'a Item)>,
    ) {
        for item in declarations {
            let name = item
                .name()
                .map(|i| i.name.as_str())
                .or_else(|| match &item.kind {
                    ItemKind::Test(t) => Some(t.name.as_str()),
                    _ => None,
                });
            if let Some(name) = name {
                out.push((format!("{prefix}{name}"), item));
            }
            match &item.kind {
                ItemKind::Impl(i) => {
                    let namespace = sm.get(i.for_type.span.file).slice(i.for_type.span);
                    for member in &i.items {
                        if let ImplItem::Fn(i) | ImplItem::Type(i) = member {
                            walk(
                                std::slice::from_ref(i),
                                &format!("{prefix}{namespace}."),
                                sm,
                                out,
                            );
                        }
                    }
                }
                ItemKind::Resource(r) => {
                    walk(&r.signatures, &format!("{prefix}{}.", r.name.name), sm, out)
                }
                ItemKind::Trait(t) => {
                    for member in &t.items {
                        if let TraitItem::Fn(i) | TraitItem::Type(i) = member {
                            walk(
                                std::slice::from_ref(i),
                                &format!("{prefix}{}.", t.name.name),
                                sm,
                                out,
                            );
                        }
                    }
                }
                _ => (),
            }
        }
    }
    let mut out = Vec::new();
    for file in &c.files {
        walk(&file.items, "", &c.inputs.sources, &mut out);
    }
    out.sort_by_key(|(name, item)| (name.clone(), item.span.file, item.span.start));
    out
}
pub(crate) fn definition(tables: &Tables, item: &Item) -> Option<DefId> {
    if let Some(laser_sema::Res::Def(id)) = tables.res(item.id) {
        return Some(id);
    }
    tables
        .defs
        .iter()
        .enumerate()
        .find(|(_, d)| {
            !matches!(
                d.kind,
                DefKind::Param | DefKind::Local | DefKind::Field | DefKind::Generic
            ) && (d.node == Some(item.id)
                || item.name().is_some_and(|n| d.node == Some(n.id))
                || d.span.is_some_and(|s| contains(item.span, s))
                    && item.name().is_some_and(|n| n.name == d.name))
        })
        .map(|(i, _)| DefId(i as u32))
}
pub(crate) fn signature<'a>(c: &'a Compilation, item: &Item) -> Option<&'a FnSig> {
    let tables = c.tables.as_ref()?;
    tables.fn_sigs.get(&definition(tables, item)?)
}
pub(crate) fn state(c: &Compilation, item: &Item) -> &'static str {
    if c.parse_diags
        .items
        .iter()
        .chain(&c.check_diags.items)
        .any(|d| d.is_error() && contains(item.span, d.span))
    {
        return "invalid";
    }
    let state = c.tables.as_ref().and_then(|t| {
        definition(t, item).and_then(|id| t.item_states.get(&id).copied().or(t.def(id).state))
    });
    match state {
        Some(ItemState::Invalid) => "invalid",
        Some(ItemState::Incomplete) => "incomplete",
        _ if matches!(&item.kind, ItemKind::Fn(f) if matches!(f.body, FnBody::Todo(_))) => {
            "incomplete"
        }
        _ => "complete",
    }
}
pub(crate) fn base(c: &Compilation, name: &str, item: &Item) -> Json {
    let mut r = Json::object();
    r.set("name", name);
    r.set(
        "span",
        laser_core::diag::span_json(&c.inputs.sources, item.span),
    );
    r.set("state", state(c, item));
    r
}
pub(crate) fn split_subject(subject: &str) -> (&str, Option<&str>) {
    match subject.rsplit_once(':') {
        Some((file, item)) if file.ends_with(".lsr") => (file, Some(item)),
        _ => (subject, None),
    }
}
pub(crate) fn load_file_package(path: &str) -> Result<Compilation, String> {
    let file = FsPath::new(path)
        .canonicalize()
        .map_err(|e| format!("{path}: {e}"))?;
    let root = file
        .parent()
        .and_then(|parent| parent.ancestors().find(|p| crate::input::laser_package(p)));
    let mut paths = match root {
        Some(root) => source_paths(root, true)?,
        None => vec![file.to_string_lossy().into_owned()],
    };
    // Excluded fixtures are independent programs. Selecting one explicitly
    // must never silently check its enclosing positive package instead.
    if !paths.iter().any(|path| FsPath::new(path) == file) {
        paths = vec![file.to_string_lossy().into_owned()];
    }
    let c = Compilation::load(&paths, true)?;
    if !c.inputs.canonical_paths.contains(&file) {
        return Err(format!(
            "requested source file {path} is not in the loaded compilation"
        ));
    }
    Ok(c)
}
// Negative conformance fixtures are separate packages, not imported source.
pub(crate) fn source_paths(root: &FsPath, package: bool) -> Result<Vec<String>, String> {
    fn walk(
        root: &FsPath,
        dir: &FsPath,
        package: bool,
        paths: &mut Vec<PathBuf>,
        errors: &mut Vec<String>,
    ) {
        let entries = match std::fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(e) => {
                errors.push(format!("{}: {e}", dir.display()));
                return;
            }
        };
        let mut entries = entries
            .filter_map(|e| match e {
                Ok(e) => Some(e.path()),
                Err(e) => {
                    errors.push(e.to_string());
                    None
                }
            })
            .collect::<Vec<_>>();
        entries.sort();
        for path in entries {
            let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
            if path.is_symlink() {
                if package {
                    errors.push(format!(
                        "{}: symbolic links are not supported in source packages",
                        path.display()
                    ));
                }
                continue;
            }
            if name.starts_with('.') || matches!(name, "target" | "node_modules" | "negative") {
                continue;
            }
            if path.is_dir() {
                if package && path != root && crate::input::laser_package(&path) {
                    continue;
                }
                walk(root, &path, package, paths, errors);
            } else if path.extension().is_some_and(|e| e == "lsr") {
                paths.push(path);
            }
        }
    }
    let mut paths = Vec::new();
    let mut errors = Vec::new();
    if package && root.is_symlink() {
        errors.push(format!(
            "{}: symbolic links are not supported in source packages",
            root.display()
        ));
    } else {
        walk(root, root, package, &mut paths, &mut errors);
    }
    if !errors.is_empty() {
        return Err(errors.join("\n"));
    }
    paths.sort();
    Ok(paths
        .into_iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect())
}

pub(crate) fn callees(t: &Tables, e: &Expr) -> Vec<DefId> {
    use laser_sema::Res;
    let mut found = Vec::new();
    if let Some(method) = t.methods.get(&e.id) {
        found.push(method.fn_def);
    }
    if let ExprKind::Call { callee, .. } = &e.kind {
        if let Some(Res::Def(id)) = t.res(callee.id) {
            if t.fn_sigs.contains_key(&id) {
                found.push(id);
            }
        }
        if let Some(callables) = t.callables.get(&callee.id) {
            found.extend(callables.iter().map(|c| c.sig.def));
        }
    }
    found.sort();
    found.dedup();
    found
}

pub(crate) fn body(item: &Item, expr: &mut impl FnMut(&Expr), stmt: &mut impl FnMut(&Stmt)) {
    match &item.kind {
        ItemKind::Fn(f) => {
            for e in f
                .requires
                .iter()
                .chain(&f.ensures)
                .chain(f.decreases.iter())
            {
                walk_expr(e, expr, stmt);
            }
            if let FnBody::Block(b) = &f.body {
                block(b, expr, stmt);
            }
        }
        ItemKind::Test(t) => block(&t.body, expr, stmt),
        ItemKind::Const(c) => walk_expr(&c.value, expr, stmt),
        _ => (),
    }
}
pub(crate) fn block(b: &Block, visit: &mut impl FnMut(&Expr), stmt: &mut impl FnMut(&Stmt)) {
    for s in &b.stmts {
        stmt(s);
        match &s.kind {
            StmtKind::Let { init, .. } | StmtKind::Using { init, .. } | StmtKind::Expr(init) => {
                walk_expr(init, visit, stmt)
            }
            StmtKind::Region { body, .. } => block(body, visit, stmt),
            StmtKind::Provide { bindings, body } => {
                for b in bindings {
                    walk_expr(&b.value, visit, stmt);
                }
                block(body, visit, stmt);
            }
            StmtKind::Assign { target, value, .. } => {
                walk_expr(target, visit, stmt);
                walk_expr(value, visit, stmt);
            }
            StmtKind::Assert { cond, message } => {
                walk_expr(cond, visit, stmt);
                if let Some(e) = message {
                    walk_expr(e, visit, stmt);
                }
            }
        }
    }
}
pub(crate) fn walk_expr(e: &Expr, visit: &mut impl FnMut(&Expr), stmt: &mut impl FnMut(&Stmt)) {
    visit(e);
    match &e.kind {
        ExprKind::Template(parts) => {
            for p in parts {
                if let TemplatePart::Expr(e) = p {
                    walk_expr(e, visit, stmt);
                }
            }
        }
        ExprKind::Field { base, .. }
        | ExprKind::Unary { expr: base, .. }
        | ExprKind::Try(base)
        | ExprKind::Await(base)
        | ExprKind::Cast { expr: base, .. } => walk_expr(base, visit, stmt),
        ExprKind::Index { base, index } => {
            walk_expr(base, visit, stmt);
            walk_expr(index, visit, stmt);
        }
        ExprKind::Call { callee, args } => {
            walk_expr(callee, visit, stmt);
            for e in args {
                walk_expr(e, visit, stmt);
            }
        }
        ExprKind::MethodCall { receiver, args, .. } => {
            walk_expr(receiver, visit, stmt);
            for e in args {
                walk_expr(e, visit, stmt);
            }
        }
        ExprKind::RecordUpdate { base, fields } => {
            walk_expr(base, visit, stmt);
            for field in fields {
                if let Some(value) = &field.value {
                    walk_expr(value, visit, stmt);
                }
            }
        }
        ExprKind::Record { fields, .. } => {
            for f in fields {
                if let Some(e) = &f.value {
                    walk_expr(e, visit, stmt);
                }
            }
        }
        ExprKind::Tuple(es) | ExprKind::List(es) => {
            for e in es {
                walk_expr(e, visit, stmt);
            }
        }
        ExprKind::Binary { lhs, rhs, .. }
        | ExprKind::Range {
            lo: lhs, hi: rhs, ..
        } => {
            walk_expr(lhs, visit, stmt);
            walk_expr(rhs, visit, stmt);
        }
        ExprKind::Block(b)
        | ExprKind::Async(b)
        | ExprKind::Unsafe(b)
        | ExprKind::Loop { body: b, .. } => block(b, visit, stmt),
        ExprKind::If { cond, then, else_ } => {
            walk_expr(cond, visit, stmt);
            block(then, visit, stmt);
            if let Some(e) = else_ {
                walk_expr(e, visit, stmt);
            }
        }
        ExprKind::Match { scrutinee, arms } => {
            walk_expr(scrutinee, visit, stmt);
            for a in arms {
                if let Some(e) = &a.guard {
                    walk_expr(e, visit, stmt);
                }
                walk_expr(&a.body, visit, stmt);
            }
        }
        ExprKind::For {
            iter, spec, body, ..
        } => {
            walk_expr(iter, visit, stmt);
            for e in spec.invariants.iter().chain(spec.decreases.as_deref()) {
                walk_expr(e, visit, stmt);
            }
            block(body, visit, stmt);
        }
        ExprKind::While {
            cond, spec, body, ..
        } => {
            walk_expr(cond, visit, stmt);
            for e in spec.invariants.iter().chain(spec.decreases.as_deref()) {
                walk_expr(e, visit, stmt);
            }
            block(body, visit, stmt);
        }
        ExprKind::Closure { body, .. }
        | ExprKind::Return(Some(body))
        | ExprKind::Break {
            value: Some(body), ..
        } => walk_expr(body, visit, stmt),
        _ => (),
    }
}

pub(crate) fn identity(item: &Item) -> Option<String> {
    item.attr("id")
        .and_then(|a| a.args.first())
        .and_then(|a| match a {
            AttrArg::Str(_, s) => Some(s.clone()),
            AttrArg::Ident(i) => Some(i.name.clone()),
            _ => None,
        })
}

pub(crate) fn load_subject(subject: &str) -> Result<Compilation, String> {
    load_preferred_subject(subject, None).map(|(c, _)| c)
}

pub(crate) fn load_preferred_subject(
    subject: &str,
    fallback: Option<&str>,
) -> Result<(Compilation, String), String> {
    let (path, name) = split_subject(subject);
    if name.is_some() {
        let c = load_file_package(path)?;
        let selection = if matching_items(&c, subject)?.is_empty() {
            fallback.unwrap_or(subject)
        } else {
            subject
        };
        return Ok((c, selection.into()));
    }
    let subjects = std::iter::once(subject).chain(fallback).collect::<Vec<_>>();
    let mut found = vec![Vec::new(); subjects.len()];
    for path in source_paths(FsPath::new("."), false)? {
        let inputs = crate::input::Inputs::read(std::slice::from_ref(&path))?;
        let parsed = Compilation::from_inputs(inputs, false)?;
        for (index, subject) in subjects.iter().enumerate() {
            if items(&parsed)
                .iter()
                .any(|(_, item)| identity(item).as_deref() == Some(*subject))
            {
                found[index].push(path.clone());
            }
        }
    }
    // An exact match wins even if it is ambiguous: a synthetic suffix must
    // never hide duplicate identities or select a different declaration.
    let index = found
        .iter()
        .position(|paths| !paths.is_empty())
        .unwrap_or(0);
    let subject = subjects[index];
    let found = &found[index];
    if found.len() != 1 {
        return Err(format!(
            "item identity `{subject}` matched {} files; use file:name for an item without an id",
            found.len()
        ));
    }
    Ok((load_file_package(&found[0])?, subject.into()))
}

fn matching_items<'a>(
    c: &'a Compilation,
    subject: &str,
) -> Result<Vec<(String, &'a Item)>, String> {
    let (path, name) = split_subject(subject);
    let canonical = name
        .map(|_| std::fs::canonicalize(path).map_err(|e| e.to_string()))
        .transpose()?;
    Ok(items(c)
        .into_iter()
        .filter(|(n, item)| match name {
            Some(name) => {
                n == name
                    && canonical.as_ref() == c.inputs.canonical_paths.get(item.span.file.0 as usize)
            }
            None => identity(item).as_deref() == Some(subject),
        })
        .collect())
}

pub(crate) fn select<'a>(c: &'a Compilation, subject: &str) -> Result<(String, &'a Item), String> {
    let mut candidates = matching_items(c, subject)?;
    if candidates.len() > 1 {
        let bodies = candidates.iter().filter(|(_, item)| {
            matches!(&item.kind, ItemKind::Fn(f) if !matches!(f.body, FnBody::None))
        }).cloned().collect::<Vec<_>>();
        let definitions = candidates
            .iter()
            .filter_map(|(_, item)| c.tables.as_ref().and_then(|t| definition(t, item)))
            .collect::<std::collections::BTreeSet<_>>();
        if bodies.len() == 1 && definitions.len() == 1 {
            candidates = bodies;
        }
    }
    if candidates.len() != 1 {
        return Err(format!(
            "item `{subject}` matched {} declarations",
            candidates.len()
        ));
    }
    Ok(candidates.remove(0))
}

// Query substitution mirrors the checked representation without changing shared sema interfaces.
pub(crate) fn substitute(
    ty: &laser_sema::Ty,
    vars: &std::collections::BTreeMap<DefId, laser_sema::Ty>,
) -> laser_sema::Ty {
    use laser_sema::Ty;
    match ty {
        Ty::Param(id) => vars.get(id).cloned().unwrap_or_else(|| ty.clone()),
        Ty::Adt { def, args } => Ty::adt(*def, args.iter().map(|t| substitute(t, vars)).collect()),
        Ty::Tuple(ts) => Ty::Tuple(ts.iter().map(|t| substitute(t, vars)).collect()),
        Ty::Array(n, t) => Ty::Array(*n, Box::new(substitute(t, vars))),
        Ty::Region { inner, region } => Ty::Region {
            inner: Box::new(substitute(inner, vars)),
            region: *region,
        },
        Ty::View { mutable, elem } => Ty::View {
            mutable: *mutable,
            elem: Box::new(substitute(elem, vars)),
        },
        Ty::Fn {
            is_async,
            params,
            param_modes,
            ret,
            effects,
            uses,
        } => Ty::Fn {
            is_async: *is_async,
            params: params.iter().map(|t| substitute(t, vars)).collect(),
            ret: Box::new(substitute(ret, vars)),
            effects: effects.clone(),
            param_modes: param_modes.clone(),
            uses: uses.clone(),
        },
        _ => ty.clone(),
    }
}
