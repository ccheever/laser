//! Optional runtime guards for a private u32 sum. A loop may only read
//! data into scalar temporaries and update one accumulator. All prefix sums
//! are bounded by the starting value plus an upper bound on total growth.
//! @ref LLP 0018.000#summary — retain the original loop and static check mask.
use laser_ir::*;
use laser_syntax::{BinOp, ParamMode};

const U32_TY: Ty = Ty::Scalar(ScalarTy::U32);

fn local(f: &IrFunction, id: LocalId) -> &LocalDecl {
    &f.locals[id.0 as usize]
}

fn input(f: &IrFunction, x: &PureExpr) -> Option<String> {
    match x {
        PureExpr::Int(n, U32_TY, _) if u32::try_from(*n).is_ok() => Some(format!("{n}u")),
        PureExpr::Local(id, U32_TY, _) => {
            let p = local(f, *id);
            (p.is_param && !p.is_mut && p.mode == ParamMode::In && !p.is_project && p.ty == U32_TY)
                .then(|| format!("l_{}", id.0))
        }
        _ => None,
    }
}

fn narrow_bound(x: &PureExpr) -> Option<u32> {
    let PureExpr::Cast {
        expr,
        to: ScalarTy::U32,
        sign_ext_bits: 0,
        ..
    } = x
    else {
        return None;
    };
    match expr.ty() {
        Ty::Scalar(ScalarTy::Bool) => Some(1),
        Ty::Scalar(ScalarTy::U8) if matches!(**expr, PureExpr::Local(..)) => Some(255),
        _ => None,
    }
}

// The only quantities used by the guard are immutable parameters and the
// captured count. No evaluation of a body expression before the first write.
fn growth(
    f: &IrFunction,
    iv: LocalId,
    n: &str,
    x: &PureExpr,
    tests: &mut Vec<String>,
) -> Option<String> {
    let is_iv = |v: &PureExpr| matches!(v,PureExpr::Local(id,U32_TY,_) if *id==iv);
    let triangle = || format!("({n} * ({n} - 1u) / 2u)");
    let product = |term: &str| format!("({n} * ({term}))");
    if is_iv(x) {
        return Some(triangle());
    }
    if let Some(upper) = narrow_bound(x) {
        return Some(product(&format!("{upper}u")));
    }
    if let Some(value) = input(f, x) {
        return Some(product(&value));
    }
    let PureExpr::Binary {
        op,
        lhs,
        rhs,
        ty: U32_TY,
        ..
    } = x
    else {
        return None;
    };
    match op {
        BinOp::Rem if is_iv(lhs) => {
            let d = input(f, rhs)?;
            tests.push(format!("{d} != 0u"));
            // min(sum(i), n*(d-1)) works even for long periods and large n.
            let a = triangle();
            let b = product(&format!("{d} - 1u"));
            Some(format!("({a} < {b} ? {a} : {b})"))
        }
        // Pair reductions must pass checked_pair. No second route
        // around a rejected proposal.
        _ => None,
    }
}

fn initial_cell(
    f: &IrFunction,
    iv: LocalId,
    items: &[IrStmt],
    tests: &mut Vec<String>,
) -> Option<(String, LocalId)> {
    let [
        prefix @ ..,
        IrStmt::SliceLoad {
            dst,
            slice,
            index: read,
            ..
        },
        IrStmt::SliceStore {
            slice: target,
            index: write,
            ..
        },
    ] = items
    else {
        return None;
    };
    let array = local(f, *slice);
    let Ty::FixedArray {
        elem: ScalarTy::U32,
        len,
    } = array.ty
    else {
        return None;
    };
    if slice != target || array.is_param || !array.is_mut || array.is_project || *dst == iv {
        return None;
    }
    let PureExpr::Local(key, U32_TY, _) = read else {
        return None;
    };
    if !matches!(write,PureExpr::Local(other,U32_TY,_) if other==key) || key == dst {
        return None;
    }
    // A compound indexed assignment captures its key in a generated let.
    // Only unwrap that exact single definition before testing the index.
    let key_expr = match prefix {
        [] => read,
        [
            IrStmt::Let {
                dst: captured,
                value,
                ..
            },
        ] if captured == key && *captured != iv && !local(f, *captured).is_param => value,
        _ => return None,
    };
    let index = match key_expr {
        PureExpr::Local(k, U32_TY, _)
            if *k != iv && k != dst && (prefix.is_empty() || k != key) =>
        {
            let p = local(f, *k);
            if p.is_mut || p.is_project || p.mode != ParamMode::In || p.ty != U32_TY {
                return None;
            }
            format!("l_{}", k.0)
        }
        _ => input(f, key_expr)?,
    };
    tests.push(format!("{index} < {len}u"));
    Some((format!("l_{}.data[{index}]", slice.0), *dst))
}

// Limit duplicated code, including expressions hidden inside let bindings.
fn small(expr: &PureExpr, left: &mut usize) -> bool {
    if *left == 0 {
        return false;
    }
    *left -= 1;
    match expr {
        PureExpr::Cast { expr, .. } | PureExpr::Unary { expr, .. } => small(expr, left),
        PureExpr::Binary { lhs, rhs, .. } => small(lhs, left) && small(rhs, left),
        PureExpr::Int(..) | PureExpr::Byte(..) | PureExpr::Bool(..) | PureExpr::Local(..) => true,
        _ => false,
    }
}

pub(crate) fn sum_guard(
    f: &IrFunction,
    iv: LocalId,
    end_tmp: u32,
    body: &[IrStmt],
) -> Option<(String, u32)> {
    if body.len() > 5 || local(f, iv).ty != U32_TY || local(f, iv).is_mut {
        return None;
    }
    let mut left = 40;
    for stmt in body {
        let fits = match stmt {
            IrStmt::Assign { value, .. } | IrStmt::Let { value, .. } => small(value, &mut left),
            IrStmt::SliceLoad { index, .. } => small(index, &mut left),
            IrStmt::SliceStore { index, value, .. } => {
                small(index, &mut left) && small(value, &mut left)
            }
            _ => false,
        };
        if !fits {
            return None;
        }
    }
    let n = format!("((uint64_t)_end_{end_tmp})");
    let mut tests = vec![format!("_end_{end_tmp} != 0u")];
    let (last, prefix) = body.split_last()?;
    let (base, old, value) = match last {
        IrStmt::Assign { dst, value, .. } => {
            let acc = local(f, *dst);
            if *dst == iv || acc.ty != U32_TY || !acc.is_mut || acc.is_param || acc.is_project {
                return None;
            }
            for s in prefix {
                let (IrStmt::Let { dst: tmp, .. } | IrStmt::SliceLoad { dst: tmp, .. }) = s else {
                    return None;
                };
                let t = local(f, *tmp);
                if tmp == dst
                    || *tmp == iv
                    || t.is_mut
                    || t.is_param
                    || !matches!(t.ty, Ty::Scalar(_))
                {
                    return None;
                }
            }
            (format!("l_{}", dst.0), *dst, value)
        }
        IrStmt::SliceStore { value, .. } => {
            let (base, old) = initial_cell(f, iv, body, &mut tests)?;
            (base, old, value)
        }
        _ => return None,
    };
    let PureExpr::Binary {
        op: BinOp::Add,
        lhs,
        rhs,
        ty: U32_TY,
        unchecked: false,
        site_id,
        ..
    } = value
    else {
        return None;
    };
    if !matches!(**lhs,PureExpr::Local(id,U32_TY,_) if id==old) {
        return None;
    }
    let increase = growth(f, iv, &n, rhs, &mut tests)?;
    // Multiplication widens first. Even MAX*MAX+MAX fits in u64.
    tests.push(format!("(uint64_t){base} + {increase} <= UINT32_MAX"));
    Some((tests.join(" &&\n        "), *site_id))
}
