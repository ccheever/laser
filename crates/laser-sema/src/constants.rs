//! Constant dependencies are resolved before body-local inference starts.
use crate::{check::Checker, tables::*, types::Ty};
use laser_syntax::ast::*;
use std::collections::{HashMap, HashSet};

impl Checker<'_> {
    pub fn constants(&mut self, files: &[File]) {
        let constants = files
            .iter()
            .flat_map(|f| f.items.iter())
            .filter(|i| matches!(i.kind, ItemKind::Const(_)))
            .map(|i| (self.items[&i.id], i))
            .collect::<HashMap<_, _>>();
        let mut done = HashSet::new();
        let mut active = vec![];
        let mut defs = constants.keys().copied().collect::<Vec<_>>();
        defs.sort();
        for d in defs {
            self.constant_dependency(d, &constants, &mut active, &mut done);
        }
    }
    fn constant_dependency(
        &mut self,
        d: DefId,
        constants: &HashMap<DefId, &Item>,
        active: &mut Vec<DefId>,
        done: &mut HashSet<DefId>,
    ) {
        if done.contains(&d) {
            return;
        }
        let Some(item) = constants.get(&d) else {
            return;
        };
        if let Some(start) = active.iter().position(|v| *v == d) {
            self.current = Some(d);
            let names = active[start..]
                .iter()
                .map(|d| self.tables.def(*d).name.as_str())
                .collect::<Vec<_>>()
                .join(" -> ");
            self.error(
                "E_CANNOT_INFER",
                item.span,
                format!(
                    "constant dependency cycle: {names} -> {}",
                    self.tables.def(d).name
                ),
            );
            for d in &active[start..] {
                done.insert(*d);
                self.tables.def_types.insert(*d, Ty::Error);
                self.state(*d, ItemState::Invalid);
            }
            self.current = None;
            return;
        }
        active.push(d);
        let module = self.tables.def(d).parent.unwrap_or(self.module);
        self.module = module;
        self.scopes.clear();
        let ItemKind::Const(c) = &item.kind else {
            return;
        };
        let mut paths = vec![];
        constant_paths(&c.value, &mut paths);
        let dependencies = paths
            .into_iter()
            .filter_map(|p| self.resolve_path(p))
            .filter(|d| constants.contains_key(d))
            .collect::<Vec<_>>();
        for dependency in dependencies {
            self.constant_dependency(dependency, constants, active, done);
        }
        self.module = module;
        if !done.contains(&d) {
            self.body_item(item);
            done.insert(d);
        }
        active.pop();
    }
}

fn constant_paths<'a>(e: &'a Expr, out: &mut Vec<&'a Path>) {
    match &e.kind {
        ExprKind::Path(p) => out.push(p),
        ExprKind::Tuple(es) | ExprKind::List(es) => {
            for e in es {
                constant_paths(e, out);
            }
        }
        ExprKind::Record { fields, .. } => {
            for f in fields {
                if let Some(e) = &f.value {
                    constant_paths(e, out);
                }
            }
        }
        ExprKind::Call { callee, args } => {
            constant_paths(callee, out);
            for e in args {
                constant_paths(e, out);
            }
        }
        ExprKind::Unary { expr, .. } | ExprKind::Cast { expr, .. } => constant_paths(expr, out),
        ExprKind::Binary { lhs, rhs, .. } => {
            constant_paths(lhs, out);
            constant_paths(rhs, out);
        }
        _ => {}
    }
}
