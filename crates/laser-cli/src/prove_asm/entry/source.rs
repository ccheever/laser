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

fn stmts(body: &[IrStmt], left: &mut usize) -> Result<String> {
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
                first(index)?;
                format!(".load {} {} 0", dst.0, slice.0)
            }
            IrStmt::SliceStore {
                slice,
                index,
                value,
                ..
            } => {
                first(index)?;
                format!(".store {} 0 {}", slice.0, term(value)?)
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
                    stmts(y, left)?,
                    stmts(n, left)?
                )
            }
            _ => return Err("statement outside public entry subset".into()),
        });
    }
    Ok(format!("[{}]", out.join(", ")))
}

pub(super) fn program(v: &BoundModule<'_>, entry: &Entry) -> Result<String> {
    let name = &entry.name;
    let m = v.module();
    let [f] = m.functions.as_slice() else {
        return Err("expected one K function".into());
    };
    if !v.variants().is_empty()
        || !m.imported_fns.is_empty()
        || !m.externs.is_empty()
        || !m.imported_roms.is_empty()
        || !m.records.is_empty()
        || !m.sums.is_empty()
        || &f.name != name
        || !f.export_abi
        || !f.is_pub
        || f.ret_ty != U32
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
            "expected one matching @export_abi pub fn {name} returning u32, no_gc, certify no_alloc, no contracts or other implementations"
        ));
    }
    let mask = v.mask();
    if mask.approved_sites != mask.total_sites
        || !matches!(mask.fn_masks.as_slice(),[row] if row.fn_id==f.id.0 && row.cutpoints_ok)
    {
        return Err("entry requires all portable check sites and cutpoints approved".into());
    }
    let mut slots = 1;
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
                slots += 2;
                format!(".view {} {}", id.0, p.mode == ParamMode::InOut)
            }
            _ => return Err(format!("unsupported entry parameter {}", p.name)),
        });
    }
    if slots > 8 {
        return Err("entry ABI exceeds x0..x7 with output".into());
    }
    let body = stmts(&f.body, &mut 256)?;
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
        stmts(&f.body, &mut 256)?
    ))
}
