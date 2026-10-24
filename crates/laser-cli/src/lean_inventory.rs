//! Read-only refusal inventory; nothing from this scan is an executable embedding.
use super::*;

/// Count test closures affected by each observed extraction refusal. Reasons may
/// overlap, including refused/outside counts for a closure with both reasons;
/// a declaration shared by many tests counts once in each closure.
/// Probe every expression/statement so an early unsupported sibling cannot hide
/// a later one. The normal fail-closed emitter remains the authority to execute.
pub(crate) struct Inventory {
    pub tests: usize,
    pub embedded: usize,
    pub refused: usize,
    pub outside: usize,
    pub reasons: BTreeMap<String, usize>,
}
#[cfg(test)]
pub(crate) fn refusal_counts(files: &[File], tables: &Tables) -> (usize, BTreeMap<String, usize>) {
    let scan = inventory(files, tables);
    (scan.tests, scan.reasons)
}
pub(crate) fn inventory(files: &[File], tables: &Tables) -> Inventory {
    let mut functions = BTreeMap::new();
    let mut tests = Vec::new();
    for file in files {
        for item in &file.items {
            match &item.kind {
                ItemKind::Fn(_) => {
                    if let Some(Res::Def(d)) = tables.res(item.id) {
                        functions.insert(d, item);
                    }
                }
                ItemKind::Test(_) => tests.push(item),
                _ => (),
            }
        }
    }
    for item in core::functions(files) {
        if let Some(Res::Def(d)) = tables.res(item.id) {
            functions.insert(d, item);
        }
    }
    let mut counts = BTreeMap::new();
    let (mut embedded, mut refused, mut outside) = (0, 0, 0);
    let roots = if tests.is_empty() {
        core::functions(files)
    } else {
        tests.clone()
    };
    for test in &roots {
        let mut e = Emitter {
            files,
            tables,
            pending: BTreeSet::new(),
            shallow: false,
        };
        let mut reasons = BTreeSet::new();
        let mut items = vec![*test];
        let mut seen = BTreeSet::new();
        while let Some(item) = items.pop() {
            if let ItemKind::Fn(f) = &item.kind {
                if let Err(r) = e.function(item, f) {
                    reasons.insert(r.message);
                }
            }
            let mut expressions = Vec::new();
            let mut statements = Vec::new();
            crate::query_support::body(item, &mut |x| expressions.push(x.clone()), &mut |s| {
                statements.push(s.clone())
            });
            let callee_nodes: BTreeSet<_> = expressions
                .iter()
                .filter_map(|e| match &e.kind {
                    ExprKind::Call { callee, .. } => Some(callee.id),
                    ExprKind::MethodCall { receiver, .. }
                        if tables
                            .methods
                            .get(&e.id)
                            .is_some_and(|m| m.self_mode.is_none()) =>
                    {
                        Some(receiver.id)
                    }
                    _ => None,
                })
                .collect();
            for expr in &expressions {
                for d in crate::query_support::callees(tables, expr) {
                    if tables.def(d).builtin.is_some() || !seen.insert(d) {
                        continue;
                    }
                    if let Some(item) = functions.get(&d) {
                        items.push(*item);
                    } else {
                        reasons.insert("reachable user method or generated body".into());
                    }
                }
                // Callee and static-receiver paths are resolved by apply rather
                // than evaluated. Probing them alone invents first-class values.
                if matches!(expr.kind, ExprKind::Path(_)) && callee_nodes.contains(&expr.id) {
                    continue;
                }
                if let Err(r) = e.expr(expr) {
                    reasons.insert(r.message);
                }
            }
            for statement in statements {
                let b = Block {
                    id: statement.id,
                    span: statement.span,
                    stmts: vec![statement],
                };
                if let Err(r) = e.block(&b) {
                    reasons.insert(r.message);
                }
            }
            while let Some(d) = e.pending.pop_first() {
                if !seen.insert(d) {
                    continue;
                }
                if let Some(item) = functions.get(&d) {
                    items.push(*item);
                } else {
                    reasons.insert("reachable user method or generated body".into());
                }
            }
        }
        if reasons.iter().any(|r| r.starts_with("outside semantics:")) {
            outside += 1;
        }
        if reasons.iter().any(|r| !r.starts_with("outside semantics:")) {
            refused += 1;
        }
        if reasons.is_empty() {
            if !tests.is_empty() {
                embedded += 1;
            }
        }
        for reason in reasons {
            *counts.entry(reason).or_insert(0) += 1;
        }
    }
    Inventory {
        tests: tests.len(),
        embedded,
        refused,
        outside,
        reasons: counts,
    }
}
