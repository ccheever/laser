//! @ref LLP 0049.017.013.004#the-visit-contract
//! Preserve the identities of the IR functions independently of PC order.
use super::{
    BoundModule, Entry, IrStmt, ParamMode, PureExpr, Result, Ty, U32, expanded, first, points,
    script, stmts, term,
};
use laser_ir::{IrFunction, ScalarTy};
use laser_pilot::region::entry::local::{GroupWidth, Procedure};

fn signature(f: &IrFunction) -> bool {
    f.ret_ty == U32
        && f.operation.is_none()
        && f.validated.is_empty()
        && !f.view_method
        && f.facets.no_gc
        && f.facets.fuel
        && !f.facets.raw
        && !f.facets.may_gc
        && f.facets.fail_sum.is_none()
        && !f.facets.must_tail
        && !f.facets.preserve_none
        && f.certify.no_alloc
        && f.requires.is_empty()
        && f.ensures.is_empty()
}

fn scalar(f: &IrFunction, id: laser_ir::LocalId) -> bool {
    let p = &f.locals[id.0 as usize];
    p.ty == U32 && p.mode == ParamMode::In
}

pub(in super::super) fn program(
    v: &BoundModule<'_>,
    entry: &Entry,
    procs: &[Procedure],
    values: bool,
    group: Option<&[GroupWidth]>,
) -> Result<String> {
    let m = v.module();
    let mask = v.mask();
    if !v.variants().is_empty()
        || !m.imported_fns.is_empty()
        || !m.externs.is_empty()
        || !m.imported_roms.is_empty()
        || !m.records.is_empty()
        || !m.sums.is_empty()
        || (!values && m.functions.len() != procs.len() + 1)
        || m.functions.len() > 9
        || m.functions
            .iter()
            .filter(|g| g.is_pub || g.export_abi)
            .count()
            != 1
        || !m.functions.iter().all(signature)
    {
        return Err("expected one closed public loop and private word procedures".into());
    }
    if mask.approved_sites != mask.total_sites
        || mask.fn_masks.len() != m.functions.len()
        || !m.functions.iter().all(|f| {
            mask.fn_masks
                .iter()
                .any(|a| a.fn_id == f.id.0 && a.cutpoints_ok)
        })
    {
        return Err("local call requires every portable check and cutpoint".into());
    }
    let f = m
        .functions
        .iter()
        .find(|f| f.is_pub && f.export_abi && f.name == entry.name)
        .ok_or("expected named public entry")?;
    let [left, right, scalars @ ..] = f.params.as_slice() else {
        return Err("missing views".into());
    };
    if scalars.len() > 3 || !scalars.iter().all(|&id| scalar(f, id)) {
        return Err("expected two views followed by up to three scalar arguments".into());
    }
    let mut params = Vec::new();
    for &id in [left, right] {
        let p = &f.locals[id.0 as usize];
        let Ty::Slice {
            elem: ScalarTy::U32,
            writable,
        } = p.ty
        else {
            return Err("expected u32 view".into());
        };
        if p.mode
            != if writable {
                ParamMode::InOut
            } else {
                ParamMode::In
            }
        {
            return Err("unexpected view authority".into());
        }
        params.push(format!(".view {} {writable}", id.0));
    }
    params.extend(scalars.iter().map(|id| format!(".scalar {}", id.0)));
    let mut defs = Vec::new();
    let mut conventions = Vec::new();
    let mut remaining = 252;
    // @ref LLP 0049.017.013.005#revision-for-selection
    // Keep the whole portable family, including helpers that have
    // no physical definition under value observation.
    for leaf in m.functions.iter().filter(|g| !g.is_pub) {
        if leaf.params.len() > 8 || !leaf.params.iter().all(|&id| scalar(leaf, id)) {
            return Err("expected private word inputs".into());
        }
        let formals = leaf.params.iter().map(|id| id.0).collect::<Vec<_>>();
        defs.push(format!(
            "⟨{}, {formals:?}, {}⟩",
            leaf.id.0,
            stmts(&leaf.body, &mut remaining, None)?
        ));
    }
    for proc in procs {
        let leaf = m
            .functions
            .iter()
            .find(|g| !g.is_pub && !g.export_abi && g.name == proc.name)
            .ok_or_else(|| format!("expected private definition for {}", proc.name))?;
        if leaf.params.len() != proc.inputs.len() {
            return Err("helper signature and physical arguments disagree".into());
        }
        conventions.push(format!(
            "⟨{}, {}, {:?}, {}, {:?}⟩",
            leaf.id.0, proc.pc, proc.inputs, proc.result, proc.writes
        ));
    }
    let [
        IrStmt::If {
            cond:
                PureExpr::Binary {
                    op: laser_syntax::BinOp::Gt,
                    lhs,
                    rhs,
                    ..
                },
            then_body,
            else_body,
            ..
        },
        setup @ ..,
        IrStmt::ForCounted {
            iv,
            start,
            end: PureExpr::SliceLen { slice, .. },
            invariants,
            body,
            ..
        },
        IrStmt::Return {
            value: Some(result),
            ..
        },
    ] = f.body.as_slice()
    else {
        return Err("expected a short-view guard, one counted loop and return".into());
    };
    let [
        IrStmt::Return {
            value: Some(miss), ..
        },
    ] = then_body.as_slice()
    else {
        return Err("expected immediate return for short second view".into());
    };
    if !matches!(lhs.as_ref(),PureExpr::SliceLen{slice,..} if slice==left)
        || !matches!(rhs.as_ref(),PureExpr::SliceLen{slice,..} if slice==right)
        || !else_body.is_empty()
        || slice != left
        || first(start).is_err()
        || !invariants.is_empty()
    {
        return Err("expected first length > second length guard and full first range".into());
    }
    expanded(setup, expanded(body, 1)?)?;
    let mut visible = f.params.clone();
    for s in setup {
        let IrStmt::Let { dst, .. } = s else {
            return Err("expected scalar initial values".into());
        };
        visible.push(*dst);
    }
    let cuts = entry.iterations.iter().collect::<Vec<_>>();
    let (cut, points) = points(f, &visible, &cuts, &[0, 2], 4 + scalars.len(), true)?;
    let batch = match group {
        Some(widths) => {
            let nodes = widths
                .iter()
                .zip(points)
                .zip(&cuts)
                .map(|((w, p), c)| {
                    let point = match w {
                        GroupWidth::Cases => format!("Batch.counted {p}"),
                        GroupWidth::Fixed(k) => format!("Batch.point {k} {p}"),
                    };
                    if c.bias == 0 {
                        point
                    } else {
                        format!("Batch.biased {} ({point})", c.bias)
                    }
                })
                .collect::<Vec<_>>();
            format!(
                "def groupPoints : List Batch.Point := [{}]\n",
                nodes.join(", ")
            )
        }
        None => String::new(),
    };
    let bindings = stmts(setup, &mut remaining, None)?;
    let visit = script(body, &mut remaining, Some(iv.0), true)?;
    Ok(format!(
        "def params : List Param := [{}]\ndef defs : List Definition := [{}]\ndef procs : List Convention := [{}]\ndef cut : Cut := {cut}\n{batch}def program : Loop := ⟨{}, {bindings}, {}, {visit}, {}⟩\n",
        params.join(", "),
        defs.join(", "),
        conventions.join(", "),
        term(miss)?,
        iv.0,
        term(result)?
    ))
}
