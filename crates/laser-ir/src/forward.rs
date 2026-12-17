//! @ref LLP 0049.010.002#revision — distinguish an implementation
//! delivering the public result from a declaration merely in scope.
use crate::{FnId, ImportedFnMeta, IrFunction, IrModule, IrStmt, LocalId, PureExpr};
use laser_syntax::{ParamMode, Span};

pub enum Target<'a> {
    Local(FnId),
    Imported(&'a ImportedFnMeta),
}

pub struct ReturnedCall<'a> {
    pub target: Target<'a>,
    pub dst: LocalId,
    pub args: &'a [(ParamMode, PureExpr)],
    pub span: Span,
}

impl IrModule {
    pub fn returned_call(&self, id: FnId) -> Option<ReturnedCall<'_>> {
        let f = self.func(id);
        if f.facets.fail_sum.is_some() {
            return None;
        }
        let [
            s,
            IrStmt::Return {
                value: Some(PureExpr::Local(result, ty, _)),
                ..
            },
        ] = f.body.as_slice()
        else {
            return None;
        };
        let (target, dst, args, drops, span) = match s {
            IrStmt::BuiltinCall {
                dst: Some(d),
                name,
                args,
                on_err_drops,
                span,
                ..
            } => {
                let callee = name.strip_prefix("__modcall_")?;
                let mut found = self.imported_fns.iter().filter(|i| i.name == callee);
                let import = found.next()?;
                if import.facets.fail_sum.is_some() || found.next().is_some() {
                    return None;
                }
                (Target::Imported(import), *d, args, on_err_drops, *span)
            }
            IrStmt::Call {
                dst: Some(d),
                callee,
                args,
                on_err_drops,
                is_try: false,
                span,
                ..
            } if self.func(*callee).facets.fail_sum.is_none() => {
                (Target::Local(*callee), *d, args, on_err_drops, *span)
            }
            _ => return None,
        };
        let output = f.locals.get(dst.0 as usize)?;
        if dst != *result
            || !output.is_temp
            || output.ty != *ty
            || *ty != f.ret_ty
            || !drops.is_empty()
        {
            return None;
        }
        Some(ReturnedCall {
            target,
            dst,
            args,
            span,
        })
    }

    // Preserve the resolved module and symbol. A local helper with
    // the same spelling in another file cannot satisfy this edge.
    pub fn imported_target(&self, import: &ImportedFnMeta) -> Option<&IrFunction> {
        if import.module != self.name
            || import.facets.fail_sum.is_some()
            || !matches!(import.ret_ty, crate::Ty::Scalar(_))
            || import
                .params
                .iter()
                .any(|(_, _, ty, _)| !matches!(ty, crate::Ty::Scalar(_) | crate::Ty::Slice { .. }))
        {
            return None;
        }
        let f = self
            .functions
            .iter()
            .find(|f| f.name == import.name && f.is_pub)?;
        if !f.export_abi
            || f.ret_ty != import.ret_ty
            || f.params.len() != import.params.len()
            || !f
                .params
                .iter()
                .zip(&import.params)
                .all(|(&id, (name, mode, ty, project))| {
                    let p = &f.locals[id.0 as usize];
                    (&p.name, p.mode, p.ty, p.is_project) == (name, *mode, *ty, *project)
                })
        {
            return None;
        }
        Some(f)
    }
}
