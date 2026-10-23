//! Read-only refusal inventory; nothing from this scan is an executable embedding.
use super::*;

/// Count test closures affected by each observed extraction refusal. Reasons may
/// overlap, and a declaration shared by many tests counts once in each closure.
/// Probe every expression/statement so an early unsupported sibling cannot hide
/// a later one. The normal fail-closed emitter remains the authority to execute.
pub(crate) fn refusal_counts(files: &[File], tables: &Tables) -> (usize, BTreeMap<String, usize>) {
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
    let mut counts = BTreeMap::new();
    for test in &tests {
        let mut e = Emitter {
            tables,
            pending: BTreeSet::new(),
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
                .filter_map(|e| {
                    if let ExprKind::Call { callee, .. } = &e.kind {
                        Some(callee.id)
                    } else {
                        None
                    }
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
                if let ExprKind::Path(path) = &expr.kind {
                    if callee_nodes.contains(&expr.id) {
                        continue;
                    }
                    let local = [expr.id, path.id].iter().any(|id| {
                        matches!(tables.res(*id), Some(Res::Def(d) | Res::SelfValue(d))
                            if matches!(tables.def(d).kind, DefKind::Local | DefKind::Param | DefKind::Variant))
                    });
                    if !local {
                        continue;
                    }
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
        }
        for reason in reasons {
            *counts.entry(reason).or_insert(0) += 1;
        }
    }
    (tests.len(), counts)
}
