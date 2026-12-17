//! @ref LLP 0049.010.000#revision — a separate, fully replayed
//! normal-return claim. No mask from this copy is given to emission.
use super::*;
use laser_ir::{FnId, IrStmt, PureExpr as E, ScalarTy, Ty, forward::Target};
use laser_syntax::{BinOp, ParamMode};

pub struct ContractFrame {
    pub qualified: String,
    pub original_id: u32,
    pub function_line: Option<usize>,
    pub call_line: Option<usize>,
    pub replay_id: u32,
    pub call: Option<(u32, u32, u32)>,
    pub ir_hash: String,
    pub interface: String,
}

pub struct ReturnProof {
    pub frames: Vec<ContractFrame>,
    pub witness: String,
    pub verdict: String,
}

pub(super) struct Graph<'a> {
    pub originals: &'a [IrModule],
    pub prior: &'a [BoundModule<'static>],
    pub hashes: GraphHashes,
}

fn atom(f: &IrFunction, x: &E, result: bool) -> bool {
    match x {
        E::Local(id, ..) => f.params.contains(id),
        E::ResultVal(..) => result,
        E::Int(..) => true,
        _ => false,
    }
}

fn eligible(f: &IrFunction) -> bool {
    let unsigned = |ty| matches!(ty, Ty::Scalar(ScalarTy::U32 | ScalarTy::U64));
    let clause = |x: &E, result| {
        matches!(x,E::Binary{op: BinOp::Eq | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge,lhs,rhs,..}
        if atom(f,lhs,result) && atom(f,rhs,result))
    };
    unsigned(f.ret_ty)
        && f.operation.is_none()
        && !f.facets.raw
        && f.facets.fail_sum.is_none()
        && f.validated.is_empty()
        && !f.ensures.is_empty()
        && f.locals
            .iter()
            .all(|l| unsigned(l.ty) && l.mode == ParamMode::In && !l.is_project)
        && f.requires.iter().all(|x| clause(x, false))
        && f.ensures.iter().all(|x| clause(x, true))
        && laser_ir::site_ids::function_site_ids(f).is_empty()
}

// Construct the path from the original IR. Nodes already replayed by the
// ordinary checker are used only for binding, never as replacement bodies.
impl Graph<'_> {
    pub(super) fn prove(
        &self,
        (root, origins): (&str, &SourceMap),
        id: FnId,
        hashes: (&str, &str),
        variants: &[AsmVariant],
        bin: &Path,
        file: &Path,
    ) -> Result<ReturnProof, String> {
        let find = |name: &str| {
            self.originals
                .iter()
                .find(|m| m.name == name)
                .ok_or("missing typed provider")
        };
        let mut original = find(root)?;
        let mut f = original.func(id);
        let mut copy = original.clone();
        copy.functions.clear();
        copy.imported_fns.clear();
        let mut digests = hashes;
        let mut choices = variants;
        let mut map = origins;
        let mut frames = vec![];
        loop {
            let name = format!("{}.{}", original.name, f.name);
            if !eligible(f) || choices.iter().any(|a| a.function() == f.name) {
                return Err(format!("unsupported return contract on {name}"));
            }
            let mut node = f.clone();
            frames.push(ContractFrame {
                qualified: name.clone(),
                original_id: f.id.0,
                function_line: map.row_at(f.header_span.start).map(|o| o.line),
                call_line: original
                    .returned_call(f.id)
                    .and_then(|call| map.row_at(call.span.start))
                    .map(|o| o.line),
                replay_id: 0,
                call: None,
                ir_hash: digests.0.to_string(),
                interface: digests.1.to_string(),
            });
            if matches!(node.body.as_slice(),[IrStmt::Return{value:Some(x),..}] if atom(f,x,false))
            {
                copy.functions.push(node);
                break;
            }
            let call = original
                .returned_call(f.id)
                .ok_or("expected direct return forwarding")?;
            let Target::Imported(import) = call.target else {
                return Err("expected an imported return".into());
            };
            if !call
                .args
                .iter()
                .zip(&import.params)
                .all(|((mode, arg), (_, _, ty, _))| {
                    *mode == ParamMode::In && atom(f, arg, false) && arg.ty() == *ty
                })
                || call.args.len() != import.params.len()
                || frames.len() >= self.originals.len()
            {
                return Err(format!("invalid forwarding path at {name}"));
            }
            let next = find(&import.module)?;
            let provider = self
                .prior
                .iter()
                .find(|m| m.module.name == next.name)
                .ok_or("unverified return provider")?;
            let target = next.imported_target(import).ok_or("signature mismatch")?;
            // The only changed operation is resolution of this exact edge.
            // Its local callee ID is assigned below after reversing the list.
            node.body[0] = IrStmt::Call {
                dst: Some(call.dst),
                callee: FnId(0),
                args: call.args.to_vec(),
                is_try: false,
                on_err_drops: vec![],
                requires_unchecked: false,
                site_id: u32::MAX,
                span: call.span,
            };
            copy.functions.push(node);
            original = next;
            f = target;
            choices = &provider.variants;
            map = &provider.origins;
            digests = (&provider.ir_hash, &provider.interface);
        }
        if frames.len() < 2 {
            return Err("no imported result".into());
        }
        frames.reverse();
        copy.functions.reverse();
        for (i, node) in copy.functions.iter_mut().enumerate() {
            node.id = FnId(i as u32);
            // A replay module owns its own symbol table. The frames
            // retain the qualified names of the originals.
            node.name = format!("replayed_{i}");
            if let IrStmt::Call { callee, .. } = &mut node.body[0] {
                *callee = FnId(i as u32 - 1);
            }
        }
        laser_ir::assign_site_ids(&mut copy);
        let bindings = frames
            .iter()
            .map(|r| {
                (
                    r.qualified.clone(),
                    format!("{}:{}", r.ir_hash, r.interface),
                )
            })
            .collect::<Vec<_>>();
        let (ir, spec) = (self.hashes)(&copy, &bindings);
        let (witness, total_sites, table) = build_module_lsrw_with_diags(&copy, &ir, &spec);
        let path = file.with_extension(format!("return-{}.lsrw", id.0));
        std::fs::write(&path, &witness).map_err(|e| e.to_string())?;
        let input = crate::lean_mask::LeanInput {
            path,
            witness,
            total_sites,
        };
        let (mask, witness, verdict) = crate::lean_mask::bound_mask(&mut copy, bin, input)?;
        for (frame, node) in frames.iter_mut().zip(&copy.functions) {
            let id = node.id.0;
            frame.replay_id = id;
            check_coverage(&table, &mask, id, node.ensures.len())
                .map_err(|(_, why)| format!("{}: {why}", frame.qualified))?;
            let row = mask
                .fn_masks
                .iter()
                .find(|row| row.fn_id == id)
                .ok_or("missing replay row")?;
            if !row.cutpoints_ok {
                return Err("unproved return cutpoint".into());
            }
            if let IrStmt::Call {
                site_id,
                span,
                callee,
                ..
            } = &node.body[0]
            {
                if !copy.func(*callee).requires.is_empty() && !row.approved_sites.contains(site_id)
                {
                    return Err("unproved forwarded requirement".into());
                }
                frame.call = Some((span.start, span.end, *site_id));
            }
        }
        Ok(ReturnProof {
            frames,
            witness,
            verdict,
        })
    }
}
