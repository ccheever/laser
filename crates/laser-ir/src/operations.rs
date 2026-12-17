//! @ref LLP 0043.025.006#static-selection — bind one named operation before
//! lowering values. No function pointer, erased IR type or fabricated body.
use crate::elaborate::{Elaborator, FnElab, FnSigInfo, needs_named_args};
use crate::{FnId, IrFunction, ScalarTy, Ty};
use laser_syntax::{CallArg, Expr, FnDecl, ParamMode, Span, TypeExpr};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) struct Template {
    decl: FnDecl,
    slot: usize,
    signature: FnSigInfo,
    inputs: Vec<(String, ParamMode, Ty, bool)>,
    result: Ty,
    instances: BTreeMap<String, FnId>,
}

pub(crate) struct Binding {
    pub name: String,
    pub called: bool,
    pub origin: crate::OperationOrigin,
    target: FnId,
}

fn instance_name(template: &str, target: &str) -> String {
    format!("__kfn_{}_{template}_{target}", template.len())
}

fn fixed_scalar(ty: &TypeExpr) -> bool {
    matches!(ty, TypeExpr::Named { name, args, .. }
        if args.is_empty() && matches!(name.as_str(), "bool" | "u8" | "u32" | "u64" | "i32" | "i64" | "f32" | "f64"))
}

fn operation_type(ty: &TypeExpr) -> Option<&[TypeExpr]> {
    match ty {
        TypeExpr::Named { name, args, .. } if name == "__kFn" => Some(args),
        _ => None,
    }
}

impl Elaborator<'_> {
    fn ambiguous(&self, name: &str) -> bool {
        self.const_by_name.contains_key(name)
            || self.invalid_constants.contains_key(name)
            || self.imported_fn_by_name.contains_key(name)
            || self.record_by_name.contains_key(name)
            || self.sum_by_name.contains_key(name)
    }

    pub(crate) fn register_template(&mut self, f: &FnDecl) -> bool {
        let Some(slot) = f
            .params
            .iter()
            .position(|p| operation_type(&p.ty).is_some())
        else {
            return false;
        };
        if let Err(message) = self.template_header(f, slot) {
            self.err("LSR0105", f.header_span, message, None);
        }
        true
    }

    fn template_header(&mut self, f: &FnDecl, slot: usize) -> Result<(), &'static str> {
        if f.is_pub || !f.attrs.is_empty() {
            return Err(
                "function parameters require a private function. Export a wrapper with a concrete target",
            );
        }
        let param = &f.params[slot];
        if param.mode != ParamMode::In || param.is_project {
            return Err("an operation parameter cannot be edited, projected or moved");
        }
        let mut names = BTreeSet::new();
        let mut params = Vec::new();
        for (i, p) in f.params.iter().enumerate() {
            if !names.insert(&p.name) {
                return Err("duplicate parameter in function with an operation");
            }
            let ty = if i == slot {
                // The source-only slot counts towards arity and cannot have
                // the same type as an adjacent ordinary parameter.
                Ty::Hole
            } else if operation_type(&p.ty).is_some() {
                return Err("only one function parameter is supported");
            } else {
                self.resolve_type(&p.ty, p.mode)
            };
            params.push((p.name.clone(), p.mode, ty, p.is_project));
        }
        let Some((ret, fields)) = operation_type(&param.ty).and_then(|a| a.split_first()) else {
            return Err("expected an operation result");
        };
        // @ref LLP 0048.000#revision — the result must pass the same
        // post-resolution check as a record parameter, even if unused.
        let result = self.resolve_type(ret, ParamMode::In);
        if !(fixed_scalar(ret) || matches!(result, Ty::Record(_))
            && matches!(ret, TypeExpr::Named { args, .. } if args.is_empty())) {
            return Err("an operation must return a fixed-width scalar or Copy record");
        }
        let mut inputs = Vec::new();
        let mut labels = BTreeSet::new();
        for field in fields {
            let (label, mode, ty) = match field {
                TypeExpr::Named { name, args, .. }
                    if matches!(name.as_str(), "__kIn" | "__kEdit") =>
                {
                    let [
                        TypeExpr::Named {
                            name: label,
                            args: empty,
                            ..
                        },
                        ty,
                    ] = args.as_slice()
                    else {
                        return Err("expected an operation input label");
                    };
                    if !empty.is_empty() || !labels.insert(label) {
                        return Err("invalid or repeated operation input label");
                    }
                    (
                        label.clone(),
                        if name == "__kEdit" {
                            ParamMode::InOut
                        } else {
                            ParamMode::In
                        },
                        ty,
                    )
                }
                _ => (String::new(), ParamMode::In, field),
            };
            let input = self.resolve_type(ty, mode);
            let TypeExpr::Named { name, args, .. } = ty else {
                return Err("expected a concrete operation input");
            };
            match input {
                Ty::Scalar(_) if mode == ParamMode::In && fixed_scalar(ty) => {}
                Ty::Slice { .. }
                    if name == "Slice"
                        && matches!(args.as_slice(),[elem] if fixed_scalar(elem)) => {}
                Ty::Record(_) if mode == ParamMode::In && args.is_empty() => {}
                _ => return Err("expected a fixed-width scalar, scalar slice or Copy record"),
            }
            inputs.push((label, mode, input, false));
        }
        if !labels.is_empty() && labels.len() != inputs.len()
            || labels.is_empty() && needs_named_args(&inputs)
        {
            return Err(
                "name every operation input for a named, repeated or four-argument signature",
            );
        }
        let signature = FnSigInfo {
            requires_named_args: needs_named_args(&params),
            params,
            ret_ty: f
                .ret_ty
                .as_ref()
                .map(|ty| self.resolve_type(ty, ParamMode::In))
                .unwrap_or(Ty::Scalar(ScalarTy::Unit)),
            facets: self.resolve_facets(&f.attrs, &f.facets),
        };
        self.templates.insert(
            f.name.clone(),
            Template {
                decl: f.clone(),
                slot,
                signature,
                inputs,
                result,
                instances: BTreeMap::new(),
            },
        );
        Ok(())
    }

    pub(crate) fn check_operation_inputs(&mut self, order: &[crate::Aggregate]) {
        let mut ready = None;
        let mut errors = Vec::new();
        for (name, t) in &self.templates {
            for input in t.inputs.iter().map(|arg| &arg.2).chain([&t.result]) {
                if let Ty::Record(id) = input {
                    let allowed = ready.get_or_insert_with(|| {
                        crate::shared_records::plain_records(&self.records, order, false)
                    });
                    if !allowed.contains(id) {
                        errors.push((t.decl.header_span, format!("operation in `{name}` requires nonempty Copy records with fixed-width fields")));
                        break;
                    }
                }
            }
        }
        for (span, message) in errors {
            self.err("LSR0105", span, message, None);
        }
    }

    // @ref LLP 0043.028.000#closure — only ordinary names are selectable.
    // Drain every reserved ID even after a diagnostic. Reordering needs a
    // body per signature, including erroneous ones and size conversions.
    pub(crate) fn finish_instances(&mut self, functions: &mut Vec<IrFunction>) {
        let mut errors = Vec::new();
        for (name, t) in &self.templates {
            let param = &t.decl.params[t.slot].name;
            if self.ambiguous(name)
                || self.ambiguous(param)
                || self.fn_by_name.contains_key(param)
                || self.templates.contains_key(param)
            {
                errors.push((
                    t.decl.header_span,
                    format!("ambiguous operation or function name in `{name}`"),
                ));
            }
        }
        for (span, message) in errors {
            self.err("LSR0105", span, message, None);
        }
        let before = self.diags.len();
        while let Some((template, target)) = self.pending_instances.pop_first() {
            let t = &self.templates[&template];
            let id = t.instances[&target];
            let mut f = t.decl.clone();
            f.name = instance_name(&template, &target);
            let op = Binding {
                name: f.params.remove(t.slot).name,
                called: false,
                target: self.fn_by_name[&target],
                origin: crate::OperationOrigin { template, target },
            };
            functions.push(self.elaborate_fn(&f, Some(op), id));
        }
        let mut seen = BTreeSet::new();
        let errors = self.diags.split_off(before);
        self.diags.extend(errors.into_iter().filter(|d| {
            seen.insert((
                d.code,
                d.span.start,
                d.span.end,
                d.message.clone(),
                d.hint.clone(),
            ))
        }));
        if !self
            .diags
            .iter()
            .any(|d| d.severity == crate::Severity::Error)
        {
            let unused: Vec<_> = self
                .templates
                .iter()
                .filter(|(_, t)| t.instances.is_empty())
                .map(|(name, t)| {
                    (
                        t.decl.header_span,
                        format!("`{name}` needs a concrete call with a named K function"),
                    )
                })
                .collect();
            for (span, message) in unused {
                self.err("LSR0105", span, message, None);
            }
        }
        order_instances(self, functions);
    }
}

impl FnElab<'_, '_> {
    pub(crate) fn check_operation_shadow(&mut self, name: &str, span: Span) {
        if self.operation.as_ref().is_some_and(|op| op.name == name) {
            self.elab.err(
                "LSR0105",
                span,
                format!("cannot shadow operation `{name}`"),
                None,
            );
        }
    }

    fn explicit_edits(
        &mut self,
        name: &str,
        params: &[(String, ParamMode, Ty, bool)],
        args: &[CallArg],
    ) -> Result<(), ()> {
        for (arg, (key, mode, ..)) in args.iter().zip(params) {
            if *mode == ParamMode::InOut && (arg.mode != Some(*mode) || arg.label.is_none()) {
                self.elab.err(
                    "LSR0107",
                    arg.span,
                    format!("call to `{name}` requires `edit {key}:`"),
                    None,
                );
                return Err(());
            }
        }
        Ok(())
    }

    // @ref LLP 0043.025.007#scope-of-the-loan — concrete argument modes
    // and mandatory names must be checked before removing the static slot.
    pub(crate) fn local_call(
        &mut self,
        name: &str,
        args: &[CallArg],
        span: Span,
    ) -> Result<Option<(FnId, Option<usize>)>, ()> {
        if let Some(op) = self.operation.as_mut().filter(|op| op.name == name) {
            if self.in_contract {
                self.elab.err(
                    "LSR0107",
                    span,
                    "an operation cannot run in a contract",
                    None,
                );
                return Err(());
            }
            let id = op.target;
            let inputs = self.elab.templates[&op.origin.template].inputs.clone();
            let named = inputs.first().is_some_and(|i| !i.0.is_empty());
            if !named && args.iter().any(|arg| arg.label.is_some()) {
                self.elab.err(
                    "LSR0109",
                    span,
                    "an anonymous operation signature takes positional arguments",
                    None,
                );
                return Err(());
            }
            if !self.check_call_signature(name, &inputs, named, args, span) {
                return Err(());
            }
            self.explicit_edits(name, &inputs, args)?;
            self.operation.as_mut().unwrap().called = true;
            return Ok(Some((id, None)));
        }
        if let Some(&id) = self.elab.fn_by_name.get(name) {
            self.check_named_arg_rule(name, id, args, span);
            // @ref LLP 0043.039.001#resolved-arguments — labels and extra
            // modes are checked above. Beam alone can infer a missing edit.
            if self.joined_k_caller {
                let params = self.elab.fn_sigs[id.0 as usize].params.clone();
                self.explicit_edits(name, &params, args)?;
            }
            return Ok(Some((id, None)));
        }
        let Some(t) = self.elab.templates.get(name) else {
            return Ok(None);
        };
        if self.binding(name).is_some() || self.in_contract {
            self.elab.err(
                "LSR0105",
                span,
                "an operation needs an unshadowed function call outside a contract",
                None,
            );
            return Err(());
        }
        let slot = t.slot;
        let sig = t.signature.clone();
        if !self.check_call_signature(name, &sig.params, sig.requires_named_args, args, span) {
            return Err(());
        }
        self.explicit_edits(name, &sig.params, args)?;
        let Some(arg) = args.get(slot) else {
            return Err(());
        };
        let Expr::Ident(target, _) = &arg.value else {
            self.elab.err(
                "LSR0105",
                arg.span,
                "pass a named K function directly",
                None,
            );
            return Err(());
        };
        let expected = &self.elab.templates[name];
        // Compare the two interfaces before substituting the concrete
        // target. It may accept labels the forwarding caller never saw.
        let target = if let Some(op) = &mut self.operation {
            let outer = &self.elab.templates[&op.origin.template];
            if target != &op.name
                || outer.inputs != expected.inputs
                || outer.result != expected.result
            {
                self.elab.err(
                    "LSR0105",
                    arg.span,
                    format!("forward `{}` with its exact operation signature", op.name),
                    None,
                );
                return Err(());
            }
            op.called = true;
            &op.origin.target
        } else {
            let Some(&callee) = self
                .elab
                .fn_by_name
                .get(target)
                .filter(|_| self.binding(target).is_none() && !self.elab.ambiguous(target))
            else {
                self.elab.err(
                    "LSR0105",
                    arg.span,
                    format!(
                        "`{target}` must name an unshadowed ordinary function in this K module"
                    ),
                    None,
                );
                return Err(());
            };
            let actual = &self.elab.fn_sigs[callee.0 as usize];
            if actual.ret_ty != expected.result
                || actual.params.len() != expected.inputs.len()
                || actual
                    .params
                    .iter()
                    .zip(&expected.inputs)
                    .any(|((a, m, x, p), (b, n, y, _))| {
                        (!b.is_empty() && a != b) || m != n || x != y || *p
                    })
            {
                self.elab.err("LSR0105",arg.span,format!("`{target}` does not match the inputs, labels, modes and result of operation `{}`",sig.params[slot].0),None);
                return Err(());
            }
            target
        };
        let id = if let Some(&id) = expected.instances.get(target) {
            id
        } else {
            let id = FnId(self.elab.fn_sigs.len() as u32);
            let mut concrete = sig;
            concrete.params.remove(slot);
            self.elab.fn_sigs.push(concrete);
            self.elab
                .templates
                .get_mut(name)
                .unwrap()
                .instances
                .insert(target.clone(), id);
            self.elab
                .pending_instances
                .insert((name.to_string(), target.clone()));
            id
        };
        Ok(Some((id, Some(slot))))
    }
}

// @ref LLP 0043.025.006#concrete-obligations — the Lean checker only
// consumes facts from earlier callees. Order by postorder of the resolved
// calls, including ordinary helpers. A component containing an instance
// must be acyclic. Existing ordinary recursion remains an ordinary call.
fn order_instances(elab: &mut Elaborator<'_>, functions: &mut [IrFunction]) {
    functions.sort_by(|a, b| (a.span.start, &a.name).cmp(&(b.span.start, &b.name)));
    let n = elab.fn_sigs.len();
    let mut edges = vec![Vec::new(); n];
    let mut callers = vec![Vec::new(); n];
    for f in functions.iter_mut() {
        let i = f.id.0 as usize;
        crate::sizes::visit_calls(&mut f.body, &mut |callee| {
            let j = callee.0 as usize;
            edges[i].push(j);
            callers[j].push(i);
        });
    }
    // Reversing the first two calls cannot reverse the two bodies.
    let mut key = vec![0; n];
    for (k, f) in functions.iter().enumerate() {
        key[f.id.0 as usize] = k;
    }
    for outgoing in &mut edges {
        outgoing.sort_unstable_by_key(|&i| key[i]);
        outgoing.dedup();
    }
    let mut order = Vec::new();
    let mut seen = vec![false; n];
    for f in functions.iter() {
        let mut stack = vec![(f.id.0 as usize, false)];
        while let Some((i, exit)) = stack.pop() {
            if exit {
                order.push(i);
            } else if !seen[i] {
                seen[i] = true;
                stack.push((i, true));
                stack.extend(edges[i].iter().rev().map(|&j| (j, false)));
            }
        }
    }
    let mut component = vec![None; n];
    let mut rank = vec![0; n];
    for (pos, &root) in order.iter().enumerate().rev() {
        rank[root] = pos;
        if component[root].is_some() {
            continue;
        }
        let mut todo = vec![root];
        while let Some(i) = todo.pop() {
            if component[i].is_none() {
                component[i] = Some(root);
                todo.extend_from_slice(&callers[i]);
            }
        }
    }
    for f in functions.iter().filter(|f| f.operation.is_some()) {
        let i = f.id.0 as usize;
        if edges[i].iter().any(|&j| component[j] == component[i]) {
            elab.err(
                "LSR0105",
                f.header_span,
                format!("recursive call through `{}`", f.name),
                None,
            );
        }
    }
    functions.sort_by_key(|f| rank[f.id.0 as usize]);
}
