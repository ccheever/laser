//! @ref LLP 0049.019.001#evidence — serialize checked ANF directly.
//! Bindings, control flow, reads and writes survive into the Lean program.
//! The compiler supplies neither the expected trace nor read identities.
use laser_ir::{IrStmt, PureExpr, ScalarTy, Ty};
use laser_pilot::region::entry::Entry;
use laser_syntax::{BinOp, ParamMode};
use laser_verify::BoundModule;

const U32: Ty = Ty::Scalar(ScalarTy::U32);
type Result<T> = std::result::Result<T, String>;

fn term(e: &PureExpr) -> Result<String> {
    Ok(match e {
        PureExpr::Local(id, U32, _) => format!("(.localId {})", id.0),
        PureExpr::Int(n, U32, _) if u32::try_from(*n).is_ok() => format!("(.lit {n})"),
        PureExpr::SliceLen { slice, .. } => format!("(.length {})", slice.0),
        PureExpr::Binary {
            op,
            lhs,
            rhs,
            ty: U32,
            ..
        } => {
            let op = match op {
                BinOp::BitXor => "bxor",
                BinOp::BitOr => "bor",
                BinOp::BitAnd => "band",
                BinOp::WrapAdd => "plus",
                BinOp::WrapSub => "minus",
                BinOp::WrapMul => "times",
                _ => {
                    return Err(format!(
                        "entry needs wrapping or bitwise operations, got {op:?}"
                    ));
                }
            };
            format!("(.calc .{op} {} {})", term(lhs)?, term(rhs)?)
        }
        _ => return Err("entry needs a u32 local, length, constant or word expression".into()),
    })
}

fn first(index: &PureExpr) -> Result<()> {
    if !matches!(index, PureExpr::Int(0, U32, _)) {
        return Err("entry supports only a guarded first word".into());
    }
    Ok(())
}

fn access(index: &PureExpr, iv: Option<u32>) -> Result<u32> {
    match iv {
        None => {
            first(index)?;
            Ok(0)
        }
        Some(i) if matches!(index,PureExpr::Local(id,U32,_) if id.0==i) => Ok(i),
        _ => Err("iterate needs the loop variable as its index".into()),
    }
}

fn stmts(body: &[IrStmt], left: &mut usize, iv: Option<u32>) -> Result<String> {
    script(body, left, iv, false)
}

fn script(body: &[IrStmt], left: &mut usize, iv: Option<u32>, local: bool) -> Result<String> {
    let mut out = Vec::with_capacity(body.len());
    for stmt in body {
        *left = left
            .checked_sub(1)
            .ok_or("entry exceeds 256 K statements")?;
        out.push(match stmt {
            IrStmt::Let { dst, value, .. } | IrStmt::Assign { dst, value, .. } => {
                format!(".bind {} {}", dst.0, term(value)?)
            }
            IrStmt::SliceLoad {
                dst, slice, index, ..
            } => {
                format!(".load {} {} {}", dst.0, slice.0, access(index, iv)?)
            }
            IrStmt::SliceStore {
                slice,
                index,
                value,
                ..
            } => {
                format!(".store {} {} {}", slice.0, access(index, iv)?, term(value)?)
            }
            IrStmt::Call {
                dst: Some(dst),
                callee,
                args,
                is_try: false,
                on_err_drops,
                ..
            } if local && on_err_drops.is_empty() => {
                let actuals = args
                    .iter()
                    .map(|(mode, v)| {
                        if *mode != ParamMode::In {
                            return Err("procedure requires word arguments".into());
                        }
                        term(v)
                    })
                    .collect::<Result<Vec<_>>>()?;
                format!(".call {} {} [{}]", dst.0, callee.0, actuals.join(", "))
            }
            IrStmt::Return { value: Some(v), .. } => format!(".finish {}", term(v)?),
            IrStmt::If {
                cond,
                then_body,
                else_body,
                ..
            } => {
                let PureExpr::Binary {
                    op: op @ (BinOp::Eq | BinOp::Ne),
                    lhs,
                    rhs,
                    ..
                } = cond
                else {
                    return Err("entry needs ==0 or !=0 conditions".into());
                };
                first(rhs).map_err(|_| "entry needs a zero right operand")?;
                let (y, n) = if *op == BinOp::Eq {
                    (then_body, else_body)
                } else {
                    (else_body, then_body)
                };
                format!(
                    ".branch {} {} {}",
                    term(lhs)?,
                    script(y, left, iv, local)?,
                    script(n, left, iv, local)?
                )
            }
            _ => return Err("statement outside public entry subset".into()),
        });
    }
    Ok(format!("[{}]", out.join(", ")))
}

// @ref LLP 0049.017.012.000#a-cut-in-the-instruction-graph
// Each source branch repeats its entire continuation in sourceTrip.
// Charge it on both arms without actually expanding any shared tail.
fn expanded(body: &[IrStmt], mut suffix: usize) -> Result<usize> {
    for s in body.iter().rev() {
        if let IrStmt::If {
            then_body,
            else_body,
            ..
        } = s
        {
            suffix = expanded(then_body, suffix)? + expanded(else_body, suffix)?;
        }
        suffix += 1;
        if suffix > 1024 {
            return Err("iterate exceeds 1024 expanded K steps".into());
        }
    }
    Ok(suffix)
}

pub(super) mod local;
mod ranges;

fn points(
    f: &laser_ir::IrFunction,
    visible: &[laser_ir::LocalId],
    cuts: &[&laser_pilot::region::entry::Iteration],
    roots: &[usize],
    output: usize,
    name_first: bool,
) -> Result<(String, Vec<String>)> {
    let primary = cuts.first().ok_or("missing iteration header")?;
    let mut points = Vec::new();
    let mut first_cut = String::new();
    for (j, cut) in cuts.iter().enumerate() {
        for r in [cut.index, cut.remaining]
            .into_iter()
            .chain(cut.carries.iter().flat_map(|c| c.1.iter().copied()))
            .chain(cut.keep.iter().map(|x| x.0))
        {
            if roots.contains(&r) || r == output {
                return Err(format!("iterate w{r} overlaps a live view or output"));
            }
        }
        if cut.carries.len() != primary.carries.len() {
            return Err("iterate labels must carry the same locals".into());
        }
        let mut map = Vec::new();
        for (name, _) in &primary.carries {
            let (_, reg) = cut
                .carries
                .iter()
                .find(|(n, _)| n == name)
                .ok_or("iterate labels must carry the same locals")?;
            let ids = visible
                .iter()
                .filter(|id| {
                    let l = &f.locals[id.0 as usize];
                    !l.is_temp && l.name == *name && l.ty == U32
                })
                .collect::<Vec<_>>();
            let [id] = ids.as_slice() else {
                return Err(format!("iterate needs one visible u32 named {name}"));
            };
            map.push((id.0, reg));
        }
        // @ref LLP 0049.017.012.002#independent-edits-under-a-single-loan
        // Slot order follows the primary label even when this carry
        // list was written in another order. Never use a scratch slot.
        let mut facts = Vec::new();
        for &(dst, base, offset) in &cut.keep {
            let arg = match base {
                None => "none".to_owned(),
                Some(r) if r == cut.index => "some 0".to_owned(),
                Some(r) => {
                    let slot = map
                        .iter()
                        .flat_map(|(_, regs)| regs.iter())
                        .position(|&x| x == r)
                        .ok_or("keep source must be the index or a carried word")?;
                    format!("some {}", slot + 2)
                }
            };
            facts.push(format!("({dst}, {arg}, {offset})"));
        }
        let mut term = format!(
            "⟨{}, {}, {}, {map:?}, [{}]⟩",
            cut.pc,
            cut.index,
            cut.remaining,
            facts.join(", ")
        );
        if name_first && j == 0 {
            first_cut = term;
            term = "cut".into();
        }
        let (lo, hi) = cut.interval.unwrap_or((0, u32::MAX));
        points.push(format!("({term},{lo},{hi})"));
    }
    Ok((first_cut, points))
}

// Bind only names that exist before the range. Temporary and shadow
// names never become physical bindings through the proof interface.
fn range(
    f: &laser_ir::IrFunction,
    entry: &Entry,
    args: &[String],
    roots: &[usize],
    output: usize,
) -> Result<String> {
    let [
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
        return Err("iterate requires one full counted view range and scalar return".into());
    };
    if first(start).is_err() || !invariants.is_empty() || roots.len() != 1 {
        return Err("iterate requires a single view from zero, without extra invariants".into());
    }
    expanded(setup, expanded(body, 1)?)?;
    let mut visible = f.params.clone();
    for statement in setup {
        match statement {
            IrStmt::Let { dst, .. } => visible.push(*dst),
            IrStmt::Assign { .. } => (),
            _ => return Err("iterate requires a scalar preheader".into()),
        }
    }
    let cuts = entry.iterations.iter().collect::<Vec<_>>();
    let (first_cut, points) = points(f, &visible, &cuts, roots, output, true)?;
    let table = if entry.uses_blocks() {
        format!(
            "def points : List (Cut × Nat × Nat) := [{}]\n",
            points.join(", ")
        )
    } else {
        String::new()
    };
    let mut left = 254;
    Ok(format!(
        "def params : List Param := [{}]\ndef program : RangeCode := ⟨{}, {}, {}, {}, {}⟩\ndef cut : Cut := {first_cut}\n{table}",
        args.join(", "),
        stmts(setup, &mut left, None)?,
        iv.0,
        slice.0,
        stmts(body, &mut left, Some(iv.0))?,
        term(result)?,
    ))
}

pub(super) fn uses_ranges(m: &laser_ir::IrModule, entry: &Entry) -> bool {
    !entry.iterations.is_empty()
        && (entry.commute.is_some()
            || entry.iterations.iter().any(|cut| cut.range.is_some())
            || matches!(m.functions.as_slice(), [f] if ranges::pair(m, f.ret_ty)))
}

pub(super) fn program(v: &BoundModule<'_>, entry: &Entry) -> Result<String> {
    let name = &entry.name;
    let m = v.module();
    let [f] = m.functions.as_slice() else {
        return Err("expected one K function".into());
    };
    let supported_result = (m.records.is_empty() && f.ret_ty == U32)
        || (!entry.iterations.is_empty() && ranges::pair(m, f.ret_ty));
    if !v.variants().is_empty()
        || !m.imported_fns.is_empty()
        || !m.externs.is_empty()
        || !m.imported_roms.is_empty()
        || !supported_result
        || !m.sums.is_empty()
        || &f.name != name
        || !f.export_abi
        || !f.is_pub
        || f.operation.is_some()
        || !f.validated.is_empty()
        || f.view_method
        || !f.facets.no_gc
        || f.facets.raw
        || f.facets.may_gc
        || f.facets.fail_sum.is_some()
        || f.facets.must_tail
        || f.facets.preserve_none
        || !f.certify.no_alloc
        || !f.requires.is_empty()
        || !f.ensures.is_empty()
    {
        return Err(format!(
            "expected one matching @export_abi pub fn {name} returning u32 or an iterated pair of u32s, no_gc, certify no_alloc, no contracts or other implementations"
        ));
    }
    let mask = v.mask();
    if mask.approved_sites != mask.total_sites
        || !matches!(mask.fn_masks.as_slice(),[row] if row.fn_id==f.id.0 && row.cutpoints_ok)
    {
        return Err("entry requires all portable check sites and cutpoints approved".into());
    }
    let mut slots = 1;
    let mut roots = Vec::new();
    let mut args = Vec::new();
    for &id in &f.params {
        let p = &f.locals[id.0 as usize];
        args.push(match (p.ty, p.mode) {
            (U32, ParamMode::In) => {
                slots += 1;
                format!(".scalar {}", id.0)
            }
            (
                Ty::Slice {
                    elem: ScalarTy::U32,
                    writable: false,
                },
                ParamMode::In,
            )
            | (
                Ty::Slice {
                    elem: ScalarTy::U32,
                    writable: true,
                },
                ParamMode::InOut,
            ) => {
                // No instruction can copy or manufacture a pointer. A
                // register receiving immutable storage can never become
                // a write capability, even if its data is overwritten.
                if p.mode==ParamMode::In && let Some((line,reg))=entry.stores.iter().find(|(_,reg)|*reg==slots-1) {
                    return Err(format!("machine line {line}: store through x{reg} cannot write immutable parameter {}",p.name));
                }
                roots.push(slots-1);
                slots += 2;
                format!(".view {} {}", id.0, p.mode == ParamMode::InOut)
            }
            _ => return Err(format!("unsupported entry parameter {}", p.name)),
        });
    }
    if slots > 8 {
        return Err("entry ABI exceeds x0..x7 with output".into());
    }
    if !entry.iterations.is_empty() {
        let range = if uses_ranges(m, entry) {
            ranges::program(f, entry, &args, &roots, slots - 1)?
        } else {
            range(f, entry, &args, &roots, slots - 1)?
        };
        return Ok(format!("{range}def allowSplit := {}\n", entry.split_fits));
    }
    let body = stmts(&f.body, &mut 256, None)?;
    Ok(format!(
        "def params : List Param := [{}]\ndef program : List Stmt := {body}\n",
        args.join(", ")
    ))
}

// @ref LLP 0049.019.004#revision — inspect the same ANF terms as the
// build proof. The result is never an approval of portable check sites.
pub(super) fn scalar(m: &laser_ir::IrModule, name: &str) -> Result<String> {
    // Flow has already established the declaration and ABI constraints.
    let [f] = m.functions.as_slice() else {
        return Err("scalar refinement needs one standalone function".into());
    };
    if f.name != name {
        return Err("missing entry".into());
    }
    let [id] = f.params.as_slice() else {
        return Err("refinement needs one u32 argument".into());
    };
    let p = &f.locals[id.0 as usize];
    if f.ret_ty != U32 || p.ty != U32 || p.mode != ParamMode::In {
        return Err("refinement needs one u32 argument and u32 result".into());
    }
    Ok(format!(
        "def params : List Param := [.scalar {}]\ndef program : List Stmt := {}\n",
        id.0,
        stmts(&f.body, &mut 256, None)?
    ))
}
