//! @ref LLP 0043.043.000#explicit-root — one edge serves return checking,
//! call loans and last use. A formal position is meaningful only for the
//! resolved function, after argument ordering and type checking.
use crate::laws::{ActiveLock, LockKind, Part};
use crate::laws_audit::block_always_terminates;
use crate::{Diagnostic, FnId, IrModule, IrStmt, LocalId, PureExpr, Severity, Ty};
use laser_syntax::{ParamMode, Span};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) struct Projections(BTreeMap<FnId, usize>);

fn invalid(diags: &mut Vec<Diagnostic>, span: Span, message: &str) {
    diags.push(Diagnostic {
        span,
        code: "LSR1002",
        severity: Severity::Error,
        message: message.into(),
        hint: Some("Return the declared read-only input or a window derived from it.".into()),
    });
}

impl Projections {
    pub(crate) fn check(module: &IrModule, diags: &mut Vec<Diagnostic>) -> Self {
        let mut table = Self(BTreeMap::new());
        for f in &module.functions {
            if !matches!(f.ret_ty, Ty::Slice { .. }) {
                continue;
            }
            let mut roots = f
                .params
                .iter()
                .enumerate()
                .filter(|(_, id)| f.locals[id.0 as usize].is_project);
            let Some((index, id)) = roots.next() else {
                continue;
            };
            if roots.next().is_some() {
                continue; // Law 1a diagnoses a missing or ambiguous root.
            }
            let root = &f.locals[id.0 as usize];
            if f.is_pub
                || f.export_abi
                || f.operation.is_some()
                || f.view_method
                || f.facets.raw
                || f.facets.fail_sum.is_some()
                || !matches!(
                    f.ret_ty,
                    Ty::Slice {
                        writable: false,
                        ..
                    }
                )
                || root.ty != f.ret_ty
                || root.is_mut
                || f.params
                    .iter()
                    .any(|p| f.locals[p.0 as usize].mode != ParamMode::In)
            {
                invalid(
                    diags,
                    f.header_span,
                    "a borrowed slice needs a private, read-only function and a matching input slice",
                );
                continue;
            }
            table.0.insert(f.id, index);
        }
        for f in &module.functions {
            let Some(&index) = table.0.get(&f.id) else {
                continue;
            };
            let root = f.params[index];
            // Count all definitions, including implicit outputs and nested
            // writes. A second definition invalidates the whole derivation.
            let mut written = BTreeSet::from([root]);
            let mut repeated = BTreeSet::new();
            crate::loop_writes::visit_bindings(&f.body, &mut |id| {
                if !written.insert(id) {
                    repeated.insert(id);
                }
            });
            let mut known = BTreeSet::new();
            if !repeated.contains(&root) {
                known.insert(root);
            }
            table.check_returns(&f.body, &mut known, &repeated, diags);
            if !block_always_terminates(&f.body) {
                invalid(
                    diags,
                    f.header_span,
                    "a borrowed slice function can fall through without a result",
                );
            }
        }
        table
    }

    pub(crate) fn edge(&self, stmt: &IrStmt) -> Option<(LocalId, LocalId)> {
        match stmt {
            IrStmt::SliceTake { dst, slice, .. } | IrStmt::SliceTail { dst, slice, .. } => {
                Some((*dst, *slice))
            }
            IrStmt::Call {
                dst: Some(dst),
                callee,
                args,
                ..
            } => match args.get(*self.0.get(callee)?)? {
                (ParamMode::In, PureExpr::Local(src, Ty::Slice { .. }, _)) => Some((*dst, *src)),
                _ => None,
            },
            _ => None,
        }
    }

    // Only facts available before a branch or loop can escape it. A
    // literal can be passed at a call but cannot stand in for a formal.
    fn check_returns(
        &self,
        body: &[IrStmt],
        known: &mut BTreeSet<LocalId>,
        repeated: &BTreeSet<LocalId>,
        diags: &mut Vec<Diagnostic>,
    ) {
        use IrStmt::*;
        for stmt in body {
            let edge = match stmt {
                Let {
                    dst,
                    value: PureExpr::Local(src, Ty::Slice { .. }, _),
                    ..
                } => Some((*dst, *src)),
                _ => self.edge(stmt),
            };
            if let Some((dst, src)) = edge {
                if known.contains(&src) && !repeated.contains(&dst) {
                    known.insert(dst);
                }
                continue;
            }
            let mut nested =
                |block: &[IrStmt]| self.check_returns(block, &mut known.clone(), repeated, diags);
            match stmt {
                If {
                    then_body,
                    else_body,
                    ..
                } => {
                    nested(then_body);
                    nested(else_body);
                }
                ForCounted { body, .. } | While { body, .. } | WithLock { body, .. } => {
                    nested(body)
                }
                Match { arms, .. } => {
                    for a in arms {
                        nested(&a.body);
                    }
                }
                SwitchInt { arms, default, .. } => {
                    for a in arms {
                        nested(&a.body);
                    }
                    nested(default);
                }
                Return {
                    value:
                        Some(PureExpr::Local(
                            id,
                            Ty::Slice {
                                writable: false, ..
                            },
                            _,
                        )),
                    ..
                } if known.contains(id) => {}
                Return { span, .. } | Tailcall { span, .. } => invalid(
                    diags,
                    *span,
                    "returned slice does not derive from its declared input",
                ),
                _ => {}
            }
        }
    }

    pub(crate) fn check_with(
        &self,
        init: &IrStmt,
        root: LocalId,
        span: Span,
        diags: &mut Vec<Diagnostic>,
    ) {
        if matches!(init, IrStmt::Call { callee, .. } if self.0.contains_key(callee))
            && !matches!(self.edge(init), Some((_, src)) if src == root)
        {
            invalid(
                diags,
                span,
                "a projected with binding needs a local slice root",
            );
        }
    }

    // The argument check already tested a shared whole-root lock. Install
    // its surviving edge *before* releasing any temporary arguments.
    pub(crate) fn attach(
        &self,
        stmt: &IrStmt,
        locks: &mut Vec<ActiveLock>,
        diags: &mut Vec<Diagnostic>,
    ) -> bool {
        let IrStmt::Call {
            callee,
            args,
            dst,
            span,
            ..
        } = stmt
        else {
            return false;
        };
        let Some(&index) = self.0.get(callee) else {
            return false;
        };
        if let Some((view, root)) = self.edge(stmt) {
            locks.push(ActiveLock {
                root,
                view: Some(view),
                kind: LockKind::Shared,
                part: Part::Whole,
                span: *span,
            });
        } else if dst.is_some()
            && !matches!(
                args.get(index),
                Some((
                    ParamMode::In,
                    PureExpr::RomRef { .. } | PureExpr::ByteStr(..)
                ))
            )
        {
            invalid(
                diags,
                *span,
                "cannot identify storage behind the projected argument",
            );
        }
        true
    }
}
