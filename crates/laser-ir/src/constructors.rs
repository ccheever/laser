//! Owned record & sum constructor lowering and exhaustive owned-payload match checking.
//!
//! @ref LLP 0031.000#summary — Step 16.2 compositional aggregate ownership consolidation
//! @ref LLP 0011.000#2-locked-canonical-beam-grammar-ll1-lossless-cst — explicit move arguments

use std::collections::{BTreeMap, BTreeSet};

use laser_syntax::{CallArg, ParamMode, Span};

use crate::elaborate::FnElab;
use crate::ir::*;
use crate::types::*;

impl FnElab<'_, '_> {
    pub(crate) fn lower_constructor(
        &mut self,
        ty: Ty,
        variant: Option<u32>,
        args: &[CallArg],
        span: Span,
        out: &mut Vec<IrStmt>,
    ) -> PureExpr {
        let expected = match ty {
            Ty::Sum(s) => self.elab.sums[s.0 as usize].variants[variant.unwrap() as usize]
                .fields
                .clone(),
            Ty::Record(r) => self.elab.records[r.0 as usize]
                .fields
                .iter()
                .map(|f| (f.name.clone(), f.ty))
                .collect(),
            _ => unreachable!(),
        };
        let owned = self.elab.type_defs().ownership(ty) != OwnershipKind::Copy;
        if self.elab.k_imports
            && let Ty::Record(record) = ty
            && !args.is_empty()
            && args.iter().all(|a| a.label.is_some())
            && (args.len() != expected.len()
                || args
                    .iter()
                    .zip(&expected)
                    .any(|(arg, (name, _))| arg.label.as_ref() != Some(name)))
        {
            return self.labelled_record(record, args, span, &expected, out);
        }
        if args.len() != expected.len() {
            self.elab.err(
                "LSR0106",
                span,
                format!(
                    "constructor has {} argument(s), expected {}",
                    args.len(),
                    expected.len()
                ),
                None,
            );
        }
        let mut fields = Vec::with_capacity(args.len());
        for (arg, (name, fty)) in args.iter().zip(&expected) {
            if self.elab.k_imports && variant.is_some() && arg.mode.is_some() {
                self.elab
                    .err("LSR0105", arg.span, "pass the payload by value", None);
            }
            let boundary = out.len();
            let value = self.lower_expr_to_pure(&arg.value, Some(*fty), out);
            self.sequence_before(&mut fields, boundary, out);
            let take = self.elab.type_defs().ownership(*fty) != OwnershipKind::Copy;
            if take && arg.mode != Some(ParamMode::Move) {
                self.elab.err(
                    "LSR1005",
                    arg.span,
                    format!("field `{name}` requires an explicit `move`"),
                    None,
                );
            }
            if arg.label.as_ref().is_some_and(|got| got != name) {
                self.elab.err(
                    "LSR0109",
                    arg.span,
                    format!("expected constructor field `{name}`"),
                    None,
                );
            }
            // @ref LLP 0034.002#flat-values — copyable fields cross the
            // same typed boundary. C accepts implicit bool/integer conversions.
            fields.push(self.check_type_at(value, *fty, || format!("field `{name}`")));
        }
        let value = match ty {
            Ty::Sum(sum) => PureExpr::SumLit {
                sum,
                variant: variant.unwrap(),
                fields,
                span,
            },
            Ty::Record(record) => PureExpr::RecordLit {
                record,
                fields,
                span,
            },
            _ => unreachable!(),
        };
        if !owned {
            return value;
        }

        // Make construction an ownership boundary, even in an unused expression.
        // This keeps an ignored result live until the checker diagnoses the leak.
        let dst = self.fresh_tmp(ty, span);
        out.push(IrStmt::Let { dst, value, span });
        PureExpr::Local(dst, ty, span)
    }

    // @ref LLP 0043.027.001#source-evaluation — sort values, never
    // initializers. A later edit or earlier trap must remain observable.
    fn labelled_record(
        &mut self,
        record: RecordId,
        args: &[CallArg],
        span: Span,
        expected: &[(String, Ty)],
        out: &mut Vec<IrStmt>,
    ) -> PureExpr {
        let invalid = PureExpr::Hole {
            expected: Ty::Record(record),
            span,
        };
        let mut slots: BTreeMap<_, _> = expected
            .iter()
            .enumerate()
            .map(|(i, (name, _))| (name.as_str(), i))
            .collect();
        let mut order = Vec::with_capacity(args.len());
        for arg in args {
            let name = arg.label.as_deref().expect("fully labelled record");
            let Some(index) = slots.remove(name) else {
                let reason = if expected.iter().any(|(n, _)| n == name) {
                    "duplicate"
                } else {
                    "unknown"
                };
                self.elab.err(
                    "LSR0109",
                    arg.span,
                    format!("{reason} constructor field `{name}`"),
                    None,
                );
                return invalid;
            };
            order.push(index);
        }
        if let Some((name, _)) = expected
            .iter()
            .find(|(name, _)| slots.contains_key(name.as_str()))
        {
            self.elab.err(
                "LSR0106",
                span,
                format!("missing constructor field `{name}`"),
                None,
            );
            return invalid;
        }
        let defs = self.elab.type_defs();
        if args.iter().any(|arg| arg.mode.is_some())
            || defs.ownership(Ty::Record(record)) != OwnershipKind::Copy
            || expected.iter().any(|(_, ty)| {
                ty.privilege() != Privilege::FirstClass
                    || defs.ownership(*ty) != OwnershipKind::Copy
            })
        {
            self.elab.err(
                "LSR0109",
                span,
                "reordered fields require Copy values without argument modes",
                Some("Use declaration order for ownership transfers.".into()),
            );
            return invalid;
        }
        let mut fields = vec![None; expected.len()];
        for (arg, slot) in args.iter().zip(order) {
            let (name, ty) = &expected[slot];
            let expr = self.lower_expr_to_pure(&arg.value, Some(*ty), out);
            let checked = self.check_type_at(expr, *ty, || format!("field `{name}`"));
            fields[slot] = Some(self.capture_bound(checked, out));
        }
        PureExpr::RecordLit {
            record,
            fields: fields
                .into_iter()
                .map(|f| f.expect("complete labels"))
                .collect(),
            span,
        }
    }

    pub(crate) fn check_patterns(&mut self, sid: SumId, arms: &[IrMatchArm], span: Span) {
        let mut seen = BTreeSet::new();
        let mut wildcard = false;
        for arm in arms {
            if wildcard || arm.variant.is_some_and(|tag| !seen.insert(tag)) {
                self.elab.err(
                    "LSR0115",
                    arm.span,
                    "duplicate or unreachable match arm",
                    None,
                );
            }
            wildcard |= arm.variant.is_none();
        }
        let Some(sum) = self.elab.sums.get(sid.0 as usize) else {
            return;
        };
        let mut missing = Vec::new();
        let mut loses_owner = false;
        for v in &sum.variants {
            if !seen.contains(&v.tag) {
                missing.push(format!("{}.{}", sum.name, v.name));
                loses_owner |= v
                    .fields
                    .iter()
                    .any(|&(_, ty)| self.elab.type_defs().ownership(ty) != OwnershipKind::Copy);
            }
        }
        if arms.is_empty() || (!missing.is_empty() && !wildcard) {
            let message = format!("non-exhaustive sum match, missing {}", missing.join(", "));
            self.elab.err("LSR0116", span, message, None);
        } else if loses_owner {
            self.elab.err(
                "LSR1005",
                span,
                "wildcard would discard an owned payload",
                Some("Bind and consume each owned variant explicitly."),
            );
        }
    }
}
