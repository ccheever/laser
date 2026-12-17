//! Transfers between places, including the hidden temporaries of ANF.
//!
//! Enforces whole-owner movement (forbidding partial moves that leave owned siblings behind),
//! shared transfer sets for `DropLocal` insertion and C11 trap-cleanup invalidation, and
//! protocol consumer validation for `LinearProtocol` builtins.
//!
//! @ref LLP 0031.000#summary — Step 16.2 compositional aggregate ownership consolidation
//! @ref LLP 0014#11-explicit-typedir-droplocal-compositional-linearity--self-contained-cancellation-consumers — no hidden drop flags

use std::collections::BTreeSet;

use laser_syntax::{ParamMode, Span};

use crate::aggregates::TypeDefs;
use crate::ir::*;
use crate::laws::{ActiveLock, LockKind, Part};
use crate::laws_audit::{check_expr_reads, check_lock_conflict};
use crate::types::*;

pub(crate) fn reject(diags: &mut Vec<Diagnostic>, span: Span, message: impl Into<String>) {
    diags.push(Diagnostic {
        code: "LSR1005",
        severity: Severity::Error,
        span,
        message: message.into(),
        hint: None,
    });
}

// A field may be taken by consuming its whole root only if doing so cannot
// silently discard a sibling. This also excludes extracting from a view.
fn whole_owner(expr: &PureExpr, defs: TypeDefs<'_>) -> Option<LocalId> {
    match expr {
        PureExpr::Local(id, ..) => Some(*id),
        PureExpr::FieldGet {
            base,
            record,
            field_idx,
            ..
        } if base.ty() == Ty::Record(*record) => {
            let fields = &defs.records.get(record.0 as usize)?.fields;
            if fields.iter().enumerate().any(|(i, f)| {
                i != *field_idx as usize && defs.ownership(f.ty) != OwnershipKind::Copy
            }) {
                return None;
            }
            whole_owner(base, defs)
        }
        _ => None,
    }
}

/// A constructor initializes its fields in order. All other owned values
/// have a single source place (including a call's result temporary).
fn sources(value: &PureExpr) -> &[PureExpr] {
    match value {
        PureExpr::RecordLit { fields, .. } | PureExpr::SumLit { fields, .. } => fields,
        _ => std::slice::from_ref(value),
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn transfer(
    f: &IrFunction,
    defs: TypeDefs<'_>,
    value: &PureExpr,
    locks: &[ActiveLock],
    linear: &mut BTreeSet<LocalId>,
    affine: &mut BTreeSet<LocalId>,
    diags: &mut Vec<Diagnostic>,
) {
    for expr in sources(value) {
        let span = expr.span();
        let live = match defs.ownership(expr.ty()) {
            OwnershipKind::Copy => {
                check_expr_reads(f, defs, expr, locks, linear, affine, span, diags);
                continue;
            }
            OwnershipKind::LinearProtocol => &mut *linear,
            OwnershipKind::AffineRaii => &mut *affine,
        };
        let Some(id) = whole_owner(expr, defs) else {
            reject(
                diags,
                span,
                "expected a whole owned value, cannot fabricate an owner or leave owned siblings behind",
            );
            continue;
        };
        let decl = &f.locals[id.0 as usize];
        if decl.is_param && decl.mode != ParamMode::Move {
            diags.push(Diagnostic {
                code: "LSR1012",
                severity: Severity::Error,
                span,
                message: format!("cannot move caller-owned parameter `{}`", decl.name),
                hint: Some("Declare the parameter `move` to take ownership.".into()),
            });
            continue;
        }
        check_lock_conflict(
            f,
            ActiveLock {
                view: None,
                root: id,
                part: Part::Whole,
                kind: LockKind::Exclusive,
                span,
            },
            locks,
            diags,
        );
        if !live.remove(&id) {
            reject(
                diags,
                span,
                format!(
                    "owned value `{}` was already moved (use-after-move)",
                    decl.name
                ),
            );
        }
    }
}

impl TypeDefs<'_> {
    /// Share the transfer set between normal-path `DropLocal` insertion and
    /// invalidating old C descriptors for a subsequent trap cleanup.
    pub fn moved_affine(self, value: &PureExpr, mut visit: impl FnMut(LocalId)) {
        for expr in sources(value) {
            if self.ownership(expr.ty()) == OwnershipKind::AffineRaii {
                if let Some(id) = whole_owner(expr, self) {
                    visit(id);
                }
            }
        }
    }
}

pub(crate) fn forget_transferred(value: &PureExpr, defs: TypeDefs<'_>, live: &mut Vec<LocalId>) {
    if !live.is_empty() {
        defs.moved_affine(value, |id| live.retain(|l| *l != id));
    }
}

pub(crate) fn check_live(
    f: &IrFunction,
    defs: TypeDefs<'_>,
    id: LocalId,
    span: Span,
    linear: &BTreeSet<LocalId>,
    affine: &BTreeSet<LocalId>,
    diags: &mut Vec<Diagnostic>,
) {
    let l = &f.locals[id.0 as usize];
    if l.is_param && l.mode != ParamMode::Move {
        return;
    }
    let missing = match defs.ownership(l.ty) {
        OwnershipKind::LinearProtocol => !linear.contains(&id),
        OwnershipKind::AffineRaii => !affine.contains(&id),
        OwnershipKind::Copy => false,
    };
    if missing {
        reject(
            diags,
            span,
            format!("use of already-moved value `{}`", l.name),
        );
    }
}

pub(crate) fn check_builtin(
    f: &IrFunction,
    defs: TypeDefs<'_>,
    name: &str,
    dst: Option<LocalId>,
    args: &[(ParamMode, PureExpr)],
    span: Span,
    diags: &mut Vec<Diagnostic>,
) {
    if name.starts_with("__modcall_") || name == "__frame_cap" {
        return;
    }
    let valid_lease = name == "lease_arena"
        && matches!(args,
            [(ParamMode::InOut, vm), (ParamMode::Move, raw), (ParamMode::InOut, alloc)]
            if vm.ty() == Ty::IbexRealm && raw.ty() == Ty::OwnByteBuf && alloc.ty() == Ty::AllocCap
        );
    if let Some(id) = dst {
        let result = f.locals[id.0 as usize].ty;
        if defs.ownership(result) == OwnershipKind::LinearProtocol
            && !(valid_lease && result == Ty::HostArenaLease)
        {
            reject(
                diags,
                span,
                format!("builtin `{name}` cannot create a linear owner"),
            );
        }
    }
    for (i, (mode, arg)) in args.iter().enumerate() {
        if defs.ownership(arg.ty()) != OwnershipKind::LinearProtocol {
            continue;
        }
        let valid = match (name, arg.ty()) {
            ("publish", Ty::FrameBuffer(_)) => i == 0 && (1..=2).contains(&args.len()),
            ("cancel_frame", Ty::FrameBuffer(_))
            | ("abort_lease", Ty::HostArenaLease)
            | ("discard", Ty::FrameBuffer(_) | Ty::HostArenaLease) => args.len() == 1,
            ("reclaim", Ty::HostArenaLease) => {
                i == 1
                    && args.len() == 2
                    && args[0].0 == ParamMode::InOut
                    && args[0].1.ty() == Ty::IbexRealm
            }
            _ => false,
        };
        if !valid || *mode != ParamMode::Move {
            reject(
                diags,
                span,
                format!(
                    "invalid consumer `{name}` for linear value, use an explicit `move` and a matching consumer"
                ),
            );
        }
    }
}
