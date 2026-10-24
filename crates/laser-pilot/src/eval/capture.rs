use super::{Evaluator, Flow};
use crate::{fault::Trap, place::Environment};
use laser_core::NodeId;
use laser_sema::tables::CaptureMode;
use laser_syntax::ast::*;
use std::collections::{BTreeMap, BTreeSet};

impl Evaluator<'_> {
    pub(crate) fn capture(
        &mut self,
        node: NodeId,
        body: &Expr,
        params: &[ClosureParam],
    ) -> Result<Environment, Flow> {
        let ghost = self.cx.world().ghost_enabled;
        let bound = params.iter().map(|p| p.name.name.clone()).collect();
        let mut runtime_free = BTreeSet::new();
        free_expr(body, &bound, &mut runtime_free, ghost);
        let mut all_free = BTreeSet::new();
        free_expr(body, &bound, &mut all_free, true);
        let ghost_only = all_free
            .difference(&runtime_free)
            .cloned()
            .collect::<BTreeSet<_>>();
        let captures = if let Some(info) = self.program.tables.closures.get(&node) {
            info.captures
                .iter()
                .map(|(def, mode)| {
                    self.program
                        .binding_name(*def)
                        .map(|n| (n, *mode))
                        .ok_or_else(|| Trap::new("E_UNRESOLVED_NAME", "capture definition missing"))
                })
                .collect::<Result<Vec<_>, _>>()?
                .into_iter()
                .filter(|(name, _)| !ghost_only.contains(name))
                .collect()
        } else if cfg!(test) && self.program.tables.defs.is_empty() {
            // Deliberately unchecked runtime fixtures have no checker identities.
            // Production and partially checked programs must never infer missing captures.
            runtime_free
                .into_iter()
                .filter_map(|name| self.lookup(&name).map(|p| (name, p)))
                .map(|(name, place)| {
                    let value = self.cx.world().read(&place)?;
                    Ok((
                        name,
                        if value.copyable() {
                            CaptureMode::Copy
                        } else {
                            CaptureMode::Move
                        },
                    ))
                })
                .collect::<Result<Vec<_>, Trap>>()?
        } else {
            return Err(Trap::unsupported("checked closure captures missing").into());
        };
        let mut env = BTreeMap::new();
        for (name, mode) in captures {
            let place = self
                .lookup(&name)
                .ok_or_else(|| Trap::new("E_UNRESOLVED_NAME", format!("capture {name}")))?;
            let scopes = place.read_scopes.clone();
            let mut captured = match mode {
                CaptureMode::View => place,
                CaptureMode::Copy => {
                    let value = self.cx.world().read(&place)?;
                    self.cx.world_mut().heap.cell(value)
                }
                CaptureMode::Move => {
                    self.cx.world().check_write(&place, true)?;
                    let value = self.cx.world_mut().heap.take(&place)?;
                    self.cx.world_mut().heap.cell(value)
                }
            };
            captured.read_scopes.extend(scopes);
            captured.read_scopes.sort_unstable();
            captured.read_scopes.dedup();
            env.insert(name, captured);
        }
        Ok(vec![env.into()])
    }
}
fn use_name(name: &str, bound: &BTreeSet<String>, free: &mut BTreeSet<String>) {
    if !bound.contains(name) {
        free.insert(name.to_owned());
    }
}
fn bind_pattern(p: &Pattern, bound: &mut BTreeSet<String>) {
    match &p.kind {
        PatternKind::Binding { name, sub } => {
            bound.insert(name.name.clone());
            if let Some(p) = sub {
                bind_pattern(p, bound);
            }
        }
        PatternKind::Tuple(xs) | PatternKind::TupleStruct { fields: xs, .. } => {
            for p in xs {
                bind_pattern(p, bound);
            }
        }
        PatternKind::Record { fields, .. } => {
            for field in fields {
                if let Some(p) = &field.pat {
                    bind_pattern(p, bound);
                } else {
                    bound.insert(field.name.name.clone());
                }
            }
        }
        _ => {}
    }
}
fn free_block(block: &Block, bound: &BTreeSet<String>, free: &mut BTreeSet<String>, ghost: bool) {
    let mut bound = bound.clone();
    for stmt in &block.stmts {
        match &stmt.kind {
            StmtKind::Let {
                pat,
                init,
                ghost: erased,
                ..
            } => {
                if !erased || ghost {
                    free_expr(init, &bound, free, ghost);
                }
                bind_pattern(pat, &mut bound);
            }
            StmtKind::Using { name, init } => {
                free_expr(init, &bound, free, ghost);
                bound.insert(name.name.clone());
            }
            StmtKind::Expr(e) => free_expr(e, &bound, free, ghost),
            StmtKind::Assign { target, value, .. } => {
                free_expr(target, &bound, free, ghost);
                free_expr(value, &bound, free, ghost);
            }
            StmtKind::Assert { cond, message } => {
                free_expr(cond, &bound, free, ghost);
                if let Some(e) = message {
                    free_expr(e, &bound, free, ghost);
                }
            }
            StmtKind::Region { name, body } => {
                let mut local = bound.clone();
                local.insert(name.name.clone());
                free_block(body, &local, free, ghost);
            }
            StmtKind::Provide { bindings, body } => {
                let mut local = bound.clone();
                for binding in bindings {
                    free_expr(&binding.value, &bound, free, ghost);
                    local.insert(binding.name.name.clone());
                }
                free_block(body, &local, free, ghost);
            }
        }
    }
}
fn free_expr(e: &Expr, bound: &BTreeSet<String>, free: &mut BTreeSet<String>, ghost: bool) {
    match &e.kind {
        ExprKind::Path(p) => {
            if let Some(segment) = p.segments.first() {
                use_name(&segment.name.name, bound, free);
            }
        }
        ExprKind::Field { base, .. }
        | ExprKind::Unary { expr: base, .. }
        | ExprKind::Try(base)
        | ExprKind::Cast { expr: base, .. }
        | ExprKind::Await(base) => free_expr(base, bound, free, ghost),
        ExprKind::Index { base, index } => {
            free_expr(base, bound, free, ghost);
            free_expr(index, bound, free, ghost);
        }
        ExprKind::Call { callee, args } => {
            free_expr(callee, bound, free, ghost);
            for arg in args {
                free_expr(arg, bound, free, ghost);
            }
        }
        ExprKind::MethodCall { receiver, args, .. } => {
            free_expr(receiver, bound, free, ghost);
            for arg in args {
                free_expr(arg, bound, free, ghost);
            }
        }
        ExprKind::Record { fields, .. } | ExprKind::RecordUpdate { fields, .. } => {
            if let ExprKind::RecordUpdate { base, .. } = &e.kind {
                free_expr(base, bound, free, ghost);
            }
            for field in fields {
                if let Some(value) = &field.value {
                    free_expr(value, bound, free, ghost);
                } else {
                    use_name(&field.name.name, bound, free);
                }
            }
        }
        ExprKind::Tuple(xs) | ExprKind::List(xs) => {
            for e in xs {
                free_expr(e, bound, free, ghost);
            }
        }
        ExprKind::Template(parts) => {
            for p in parts {
                if let TemplatePart::Expr(e) = p {
                    free_expr(e, bound, free, ghost);
                }
            }
        }
        ExprKind::Binary { lhs, rhs, .. }
        | ExprKind::Range {
            lo: lhs, hi: rhs, ..
        } => {
            free_expr(lhs, bound, free, ghost);
            free_expr(rhs, bound, free, ghost);
        }
        ExprKind::Block(b)
        | ExprKind::Async(b)
        | ExprKind::Unsafe(b)
        | ExprKind::Loop { body: b, .. } => free_block(b, bound, free, ghost),
        ExprKind::If { cond, then, else_ } => {
            free_expr(cond, bound, free, ghost);
            free_block(then, bound, free, ghost);
            if let Some(e) = else_ {
                free_expr(e, bound, free, ghost);
            }
        }
        ExprKind::While {
            cond, spec, body, ..
        } => {
            free_expr(cond, bound, free, ghost);
            for e in spec.invariants.iter().chain(spec.decreases.as_deref()) {
                free_expr(e, bound, free, ghost);
            }
            free_block(body, bound, free, ghost);
        }
        ExprKind::For {
            pat,
            iter,
            spec,
            body,
            ..
        } => {
            free_expr(iter, bound, free, ghost);
            let mut local = bound.clone();
            bind_pattern(pat, &mut local);
            for e in spec.invariants.iter().chain(spec.decreases.as_deref()) {
                free_expr(e, &local, free, ghost);
            }
            free_block(body, &local, free, ghost);
        }
        ExprKind::Match { scrutinee, arms } => {
            free_expr(scrutinee, bound, free, ghost);
            for arm in arms {
                let mut local = bound.clone();
                bind_pattern(&arm.pat, &mut local);
                if let Some(guard) = &arm.guard {
                    free_expr(guard, &local, free, ghost);
                }
                free_expr(&arm.body, &local, free, ghost);
            }
        }
        ExprKind::Closure { params, body } => {
            let mut local = bound.clone();
            local.extend(params.iter().map(|p| p.name.name.clone()));
            free_expr(body, &local, free, ghost);
        }
        ExprKind::Return(Some(e)) | ExprKind::Break { value: Some(e), .. } => {
            free_expr(e, bound, free, ghost)
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ghost_free_variables_are_selected_by_execution_mode() {
        let source = "test \"captures\" { ghost let saved = ghost_only\n let live = runtime\n ghost let checked = saved }";
        let mut diags = laser_core::diag::Diagnostics::new();
        let (file, _) = laser_syntax::parse_file(laser_core::FileId(0), source, 0, &mut diags);
        assert!(!diags.has_errors(), "{:?}", diags.items);
        let ItemKind::Test(test) = &file.items[0].kind else {
            panic!()
        };
        for (ghost, expected) in [
            (false, vec!["runtime"]),
            (true, vec!["ghost_only", "runtime"]),
        ] {
            let mut free = BTreeSet::new();
            free_block(&test.body, &BTreeSet::new(), &mut free, ghost);
            assert_eq!(free.into_iter().collect::<Vec<_>>(), expected);
        }
    }
}
