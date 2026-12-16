//! @ref LLP 0043.030.001#commit — a field edit is a private variable
//! plus a store after the call. No address into the record escapes.
use std::collections::BTreeMap;

use laser_syntax::{CallArg, Expr, ParamMode, Span};

use crate::elaborate::FnElab;
use crate::ir::*;
use crate::types::*;

type Param = (String, ParamMode, Ty, bool);

pub(crate) struct FieldPlace {
    root: LocalId,
    path: Vec<(RecordId, u32)>,
    pub(crate) ty: Ty,
}

impl FieldPlace {
    pub(crate) fn store(mut self, value: PureExpr, span: Span) -> IrStmt {
        let (record, field_idx) = self.path.remove(0);
        IrStmt::FieldAssign {
            base: self.root,
            record,
            field_idx,
            nested: self.path,
            value,
            span,
        }
    }
}

// Visit actual operands, not labels or the names of functions. A method
// receiver is an operand. K has no local binding expressions in arguments.
fn visit(expr: &Expr, computed: bool, f: &mut impl FnMut(&str, bool)) {
    match expr {
        Expr::Ident(name, _) => f(name, computed),
        Expr::Field { base, .. } => visit(base, computed, f),
        Expr::Unary { expr, .. } => visit(expr, true, f),
        Expr::Paren(e, _) | Expr::Try { expr: e, .. } => visit(e, computed, f),
        Expr::Binary { lhs, rhs, .. } => {
            visit(lhs, true, f);
            visit(rhs, true, f);
        }
        Expr::Call { callee, args, .. } => {
            if !matches!(**callee, Expr::Ident(..)) {
                visit(callee, false, f);
            }
            for arg in args {
                // A nested call evaluates its inputs before the outer
                // call. An edit still needs exclusive access.
                visit(
                    &arg.value,
                    arg.mode.unwrap_or(ParamMode::In) == ParamMode::In,
                    f,
                );
            }
        }
        Expr::WhenIs {
            scrutinee, body, ..
        }
        | Expr::Forall {
            guard: scrutinee,
            body,
            ..
        } => {
            visit(scrutinee, computed, f);
            visit(body, computed, f);
        }
        Expr::With { expr, .. } => visit(expr, computed, f),
        Expr::Int(..)
        | Expr::Float(..)
        | Expr::Bool(..)
        | Expr::Byte(..)
        | Expr::ByteStr(..)
        | Expr::Str(..)
        | Expr::Hole(_) => {}
    }
}

fn field_edit(arg: &CallArg) -> bool {
    arg.mode == Some(ParamMode::InOut) && matches!(arg.value, Expr::Field { .. })
}

impl FnElab<'_, '_> {
    // @ref LLP 0043.003#commit-point — nested assignments and edit
    // arguments resolve the same mutable path and first-field lock.
    pub(crate) fn field_place(&self, target: &Expr) -> Result<FieldPlace, String> {
        let mut fields = Vec::new();
        let mut root = target;
        while let Expr::Field { base, field, .. } = root {
            fields.push(field);
            root = base;
        }
        let Expr::Ident(name, _) = root else {
            return Err("nested writes require a local record or edit parameter".into());
        };
        let id = self
            .lookup(name)
            .ok_or_else(|| format!("unknown record binding `{name}`"))?;
        let binding = &self.locals[id.0 as usize];
        if !binding.is_mut
            || binding.is_temp
            || binding.is_project
            || (binding.is_param && binding.mode != ParamMode::InOut)
        {
            return Err(format!(
                "nested write requires a var or edit record `{name}`"
            ));
        }
        let mut ty = binding.ty;
        let mut path = Vec::new();
        for field in fields.into_iter().rev() {
            let Ty::Record(rid) = ty else {
                return Err(format!("expected a record before `{field}`"));
            };
            let record = &self.elab.records[rid.0 as usize];
            if record.ownership != OwnershipKind::Copy
                || record.layout_kind != LayoutKind::Default
                || record.size == 0
            {
                return Err(format!(
                    "nested write through `{}` requires an ordinary Copy record",
                    record.name
                ));
            }
            let (index, child) = self
                .find_field(rid, field)
                .ok_or_else(|| format!("no field `{field}` on `{}`", record.name))?;
            path.push((rid, index));
            ty = child;
        }
        if !matches!(ty, Ty::Scalar(_) | Ty::Record(_))
            || self.elab.type_defs().ownership(ty) != OwnershipKind::Copy
        {
            return Err("nested writes require a scalar or Copy record leaf".into());
        }
        if path.is_empty() {
            return Err("expected a record field".into());
        }
        Ok(FieldPlace { root: id, path, ty })
    }

    // @ref LLP 0043.030.001#extent — only a direct edit reserves
    // a record for this call. A nested call commits before returning.
    // Audit original operands, since sequencing may hide a read in a let.
    // A whole-record edit keeps K's existing distinction between a
    // competing place (c.total) and a computed value (c.total * 4).
    // A field edit rejects all peer uses, including computations.
    fn record_conflicts(&mut self, args: &[CallArg], skip: Option<usize>) {
        let mut edits = BTreeMap::new();
        for (i, arg) in args.iter().enumerate() {
            if Some(i) == skip || arg.mode != Some(ParamMode::InOut) {
                continue;
            }
            let mut root = &arg.value;
            while let Expr::Field { base, .. } | Expr::Paren(base, _) = root {
                root = base;
            }
            if let Expr::Ident(name, _) = root
                && let Some(id) = self.lookup(name)
                && matches!(self.locals[id.0 as usize].ty, Ty::Record(_))
            {
                edits.insert(id, (i, field_edit(arg)));
            }
        }
        if edits.is_empty() {
            return;
        }
        for (i, arg) in args.iter().enumerate() {
            if Some(i) == skip {
                continue;
            }
            let mut conflict = None;
            visit(&arg.value, false, &mut |name, computed| {
                if let Some(id) = self.lookup(name)
                    && let Some(&(other, field)) = edits.get(&id)
                    && other != i
                    && (field || !computed)
                {
                    conflict = Some(id);
                }
            });
            if let Some(id) = conflict {
                let name = &self.locals[id.0 as usize].name;
                self.elab.err("LSR1003", arg.span,
                    format!("aliasing conflict on `{name}`. An edit needs exclusive access across arguments"),
                    Some("Read the value into a separate local before the call."));
                return;
            }
        }
    }

    fn capture_field(
        &mut self,
        arg: &CallArg,
        param: &Param,
        value: PureExpr,
        out: &mut Vec<IrStmt>,
        commits: &mut Vec<IrStmt>,
    ) -> PureExpr {
        let (label, ParamMode::InOut, expected, false) = param else {
            return value;
        };
        if arg.label.as_ref() != Some(label) {
            return value;
        }
        let Ok(place) = self.field_place(&arg.value) else {
            return value;
        };
        let ty = place.ty;
        if ty != *expected || value.ty() != ty || !matches!(value, PureExpr::FieldGet { .. }) {
            return value;
        }
        let allowed = match ty {
            Ty::Scalar(s) => s != ScalarTy::Unit,
            Ty::Record(id) => {
                let def = &self.elab.records[id.0 as usize];
                def.layout_kind == LayoutKind::Default && def.size != 0
            }
            _ => false,
        };
        if !allowed {
            return value;
        }
        let span = arg.span;
        // A real writable local, deliberately outside the source scopes.
        // All other expression temporaries still fail check_arg.
        let dst = self.fresh_tmp(ty, span);
        let binding = &mut self.locals[dst.0 as usize];
        binding.name = format!("__kWriteback{}", dst.0);
        binding.is_temp = false;
        binding.is_mut = true;
        out.push(IrStmt::Let { dst, value, span });
        let local = PureExpr::Local(dst, ty, span);
        commits.push(place.store(local.clone(), span));
        local
    }

    pub(crate) fn runtime_args(
        &mut self,
        name: &str,
        args: &[CallArg],
        skip: Option<usize>,
        params: &[Param],
        normal: bool,
        out: &mut Vec<IrStmt>,
    ) -> (Vec<(ParamMode, PureExpr)>, Vec<IrStmt>) {
        if self.elab.k_imports && args.len() > 1 {
            self.record_conflicts(args, skip);
        }
        let mut cargs = Vec::with_capacity(params.len());
        let mut commits = Vec::new();
        for (j, a) in args.iter().enumerate() {
            if Some(j) == skip {
                continue;
            }
            let param = params.get(cargs.len());
            let mode = a
                .mode
                .or_else(|| param.map(|p| p.1))
                .unwrap_or(ParamMode::In);
            let boundary = out.len();
            let mut pe = self.call_operand(a, param, out);
            if self.elab.k_imports
                && normal
                && !self.in_contract
                && field_edit(a)
                && let Some(p) = param
            {
                pe = self.capture_field(a, p, pe, out, &mut commits);
            }
            self.sequence_before(
                cargs
                    .iter_mut()
                    .filter_map(|(mode, value)| (*mode == ParamMode::In).then_some(value)),
                boundary,
                out,
            );
            cargs.push((mode, self.check_arg(pe, name, param)));
        }
        (cargs, commits)
    }
}
