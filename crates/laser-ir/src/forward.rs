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
        let f = self.imported_parameters(import)?;
        (matches!(import.ret_ty, crate::Ty::Scalar(_)) && f.ret_ty == import.ret_ty).then_some(f)
    }

    // @ref LLP 0049.012.003#revision — compare imported and original
    // records in their own tables before erasing a product to a tuple.
    pub fn imported_word_product(
        &self,
        client: &IrModule,
        import: &ImportedFnMeta,
    ) -> Option<&IrFunction> {
        use crate::{ScalarTy, Ty};
        let f = self.imported_scalar_product(client, import)?;
        let Ty::Record(id) = f.ret_ty else { return None };
        self.record(id)
            .fields
            .iter()
            .all(|field| field.ty == Ty::Scalar(ScalarTy::U64))
            .then_some(f)
    }

    // @ref LLP 0049.017.010.001#typed-edit-equations
    // Identity and layout cross a module boundary. Numeric RecordIds do not.
    // Each consumer still has to check the supported scalar widths.
    pub fn imported_scalar_product(
        &self,
        client: &IrModule,
        import: &ImportedFnMeta,
    ) -> Option<&IrFunction> {
        use crate::{OwnershipKind, RecordDef, Ty};
        let f = self.imported_parameters(import)?;
        let (Ty::Record(a), Ty::Record(b)) = (f.ret_ty, import.ret_ty) else {
            return None;
        };
        let src = RecordDef::resolved(&self.records, a)?;
        let dst = RecordDef::resolved(&client.records, b)?;
        (src.is_pub
            && src.defining_mod.is_none()
            && dst.defining_mod.as_ref() == Some(&self.name)
            && src.name == dst.name
            && src.ownership == OwnershipKind::Copy
            && dst.ownership == OwnershipKind::Copy
            && src.layout_kind == dst.layout_kind
            && src.size == dst.size
            && src.align == dst.align
            && !src.fields.is_empty()
            && src.fields.len() == dst.fields.len()
            && src.fields.iter().zip(&dst.fields).all(|(a, b)| {
                matches!(a.ty, Ty::Scalar(_))
                    && a.ty == b.ty
                    && a.name == b.name
                    && a.offset == b.offset
                    && a.size == b.size
                    && a.align == b.align
            }))
        .then_some(f)
    }

    fn imported_parameters(&self, import: &ImportedFnMeta) -> Option<&IrFunction> {
        if import.module != self.name
            || import.facets.fail_sum.is_some()
            || import
                .params
                .iter()
                .any(|(_, _, ty, _)| !matches!(ty, crate::Ty::Scalar(_) | crate::Ty::Slice { .. }))
        {
            return None;
        }
        let mut matches = self
            .functions
            .iter()
            .filter(|f| f.name == import.name && f.is_pub);
        let f = matches.next()?;
        if matches.next().is_some()
            || !f.export_abi
            || f.facets.fail_sum.is_some()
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

// @ref LLP 0049.017.010.001#typed-edit-equations
#[test]
fn scalar_import_requires_identical_layout_and_infallible_provider() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/crossing/resume/modules/typed/show.lsrk");
    let p = crate::load_k_program(&path).unwrap();
    assert!(!p.has_errors());
    let mut modules = p.modules;
    let i = modules.iter().position(|m| m.name == "plate").unwrap();
    let mut provider = modules.swap_remove(i);
    let client = modules.into_iter().find(|m| m.name == "show").unwrap();
    let imp = &client.imported_fns[0];
    let f = provider.imported_scalar_product(&client, imp).unwrap();
    let crate::Ty::Record(id) = f.ret_ty else { panic!() };
    assert!(provider.imported_word_product(&client, imp).is_none());
    provider.records[id.0 as usize].fields[0].offset += 1;
    assert!(provider.imported_scalar_product(&client, imp).is_none());
    provider.records[id.0 as usize].fields[0].offset -= 1;
    assert!(provider.imported_scalar_product(&client, imp).is_some());
    let f = provider.functions.iter_mut().find(|f| f.name == "stage").unwrap();
    f.facets.fail_sum = Some(crate::SumId(0));
    assert!(provider.imported_scalar_product(&client, imp).is_none());
}
