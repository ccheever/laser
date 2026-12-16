//! @ref LLP 0046.002#implementation — a separate validator for the fixed
//! leaf. No inferred compatibility with the old template grammar.
use crate::assembly::NativeBody;
use laser_ir::*;
use laser_syntax::{
    BinOp, ParamMode,
    compact::{AsmVariant, MachineLeaf},
};
use std::fmt::Write;

fn unsigned(ty: Ty) -> bool {
    matches!(ty, Ty::Scalar(ScalarTy::U64 | ScalarTy::U32 | ScalarTy::U8))
}

fn total(e: &PureExpr) -> bool {
    use BinOp::*;
    match e {
        PureExpr::Local(_, ty, _) | PureExpr::Int(_, ty, _) => unsigned(*ty),
        PureExpr::Binary {
            op: WrapAdd | WrapSub | WrapMul | BitAnd | BitOr | BitXor,
            lhs,
            rhs,
            ..
        } => total(lhs) && total(rhs),
        PureExpr::Binary {
            op: Shl | Shr,
            lhs,
            rhs,
            ..
        } => {
            lhs.ty() == Ty::Scalar(ScalarTy::U64)
                && matches!(**rhs, PureExpr::Int(0..=63, ..))
                && total(lhs)
        }
        _ => false,
    }
}

fn scalar(s: &IrStmt) -> bool {
    match s {
        IrStmt::Let { value, .. } | IrStmt::Assign { value, .. } => total(value),
        IrStmt::ForCounted {
            start: PureExpr::Int(0, ..),
            end: PureExpr::Int(1..=64, ..),
            invariants,
            body,
            ..
        } => {
            invariants.is_empty()
                && body
                    .iter()
                    .all(|s| matches!(s, IrStmt::Let { .. } | IrStmt::Assign { .. }) && scalar(s))
        }
        _ => false,
    }
}

fn result(stmt: &IrStmt) -> bool {
    matches!(stmt, IrStmt::Return { value: Some(value), .. } if total(value))
}

// @ref LLP 0046.014#second-review — the prefix cannot return. A
// selection has two total results and cannot guard a memory operation.
fn has_total_exit(body: &[IrStmt]) -> bool {
    let Some((last, prefix)) = body.split_last() else {
        return false;
    };
    if !prefix.iter().all(scalar) {
        return false;
    }
    match last {
        IrStmt::If {
            cond:
                PureExpr::Binary {
                    op: BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge,
                    lhs,
                    rhs,
                    ..
                },
            then_body,
            else_body,
            ..
        } => {
            total(lhs)
                && total(rhs)
                && matches!(&then_body[..], [x] if result(x))
                && matches!(&else_body[..], [y] if result(y))
        }
        _ => result(last),
    }
}

// @ref LLP 0046.017#proposal — both bodies must read exactly the
// same prefix. K can insert total scalar bindings after each load.
fn reads(mut body: &[IrStmt], arg: LocalId, bytes: u8) -> Option<&[IrStmt]> {
    for offset in (0..i128::from(bytes)).step_by(8) {
        let [
            IrStmt::SliceReadLe {
                slice,
                index: PureExpr::Int(i, ..),
                width: 8,
                signed: false,
                ..
            },
            rest @ ..,
        ] = body
        else {
            return None;
        };
        if *slice != arg || *i != offset {
            return None;
        }
        body = rest;
        while let [s @ IrStmt::Let { .. }, rest @ ..] = body {
            if !scalar(s) {
                return None;
            }
            body = rest;
        }
    }
    Some(body)
}

pub(super) fn validate(f: &IrFunction, v: &AsmVariant, leaf: &MachineLeaf) -> Result<(), String> {
    if leaf.inline_requested() && (f.export_abi || f.is_pub) {
        return Err(format!(
            "K line {}: inline blocks require a private K function",
            v.line()
        ));
    }
    let view = leaf.read_bytes() != 0;
    let u64_ty = Ty::Scalar(ScalarTy::U64);
    let ty = if view {
        Ty::Slice {
            elem: ScalarTy::U8,
            writable: false,
        }
    } else {
        u64_ty
    };
    if leaf.input_registers().len() != f.params.len()
        || !matches!(
            (leaf.read_bytes(), f.params.len()),
            (16 | 32 | 48 | 64, 1) | (0, 1..=6)
        )
        || f.ret_ty != u64_ty
        || f.params.len() != v.inputs().len()
        || !f.params.iter().zip(v.inputs()).all(|(id, name)| {
            let p = &f.locals[id.0 as usize];
            p.mode == ParamMode::In && !p.is_mut && !p.is_project && p.ty == ty && &p.name == name
        })
    {
        return Err(format!("K line {}: fixed signature mismatch", v.line()));
    }
    let body = if view {
        reads(&f.body, f.params[0], leaf.read_bytes()).ok_or_else(|| {
            format!(
                "K line {}: expected unconditional read_u64_le calls at every word in the first {} bytes",
                v.line(), leaf.read_bytes()
            )
        })?
    } else {
        &f.body
    };
    if !f.requires.is_empty()
        || !f.ensures.is_empty()
        || f.locals
            .iter()
            .any(|l| !(unsigned(l.ty) || view && l.id == f.params[0]))
        || !has_total_exit(body)
    {
        return Err(format!(
            "K line {}: fixed body needs total unsigned operations, constant shifts and one final return or two-arm selection, without contracts",
            v.line()
        ));
    }
    Ok(())
}

// @ref LLP 0046.015#revision — a register can occur in exactly one
// constraint. Tied inputs carry the result through the same variable.
// All arguments here are locals. No expression can lower to a call.
fn register_block(body: &mut String, leaf: &MachineLeaf, text: &str, args: &[String]) {
    let mut clobbers = leaf.writes().clone();
    let mut outputs = vec![];
    let mut inputs = vec![];
    let result = leaf.output_register();
    for (&i, arg) in leaf.input_registers().iter().zip(args) {
        let reg = format!("x{i}");
        let written = clobbers.remove(&reg);
        writeln!(
            body,
            r#"    register uint64_t kr{i} __asm__("{reg}") = (uint64_t)(uintptr_t){arg};"#
        )
        .unwrap();
        if written || i == result {
            outputs.push(format!(r#""+&r"(kr{i})"#));
        } else {
            inputs.push(format!(r#""r"(kr{i})"#));
        }
    }
    if !leaf.input_registers().contains(&result) {
        let reg = format!("x{result}");
        clobbers.remove(&reg);
        writeln!(
            body,
            r#"    register uint64_t kr{result} __asm__("{reg}");"#
        )
        .unwrap();
        outputs.push(format!(r#""=&r"(kr{result})"#));
    }
    if leaf.writes_flags() {
        clobbers.insert("cc".into());
    }
    if leaf.read_bytes() != 0 {
        clobbers.insert("memory".into());
    }
    let clobbers = clobbers
        .iter()
        .map(|s| format!(r#""{s}""#))
        .collect::<Vec<_>>()
        .join(", ");
    let operands = match (inputs.is_empty(), clobbers.is_empty()) {
        (true, true) => String::new(),
        (false, true) => format!(" : {}", inputs.join(", ")),
        (true, false) => format!(" : : {clobbers}"),
        (false, false) => format!(" : {} : {clobbers}", inputs.join(", ")),
    };
    writeln!(
        body,
        r#"    __asm__ volatile("{text}" : {}{operands});"#,
        outputs.join(", ")
    )
    .unwrap();
    writeln!(body, "    uint64_t result = kr{result};").unwrap();
}

pub(super) fn render(
    f: &IrFunction,
    leaf: &MachineLeaf,
    reference: Option<String>,
    pfx: &str,
) -> NativeBody {
    let symbol = format!("{pfx}__k_fixed_{}", f.name);
    let view = leaf.read_bytes() != 0;
    let formals = if view {
        "const uint8_t *base".into()
    } else {
        (0..f.params.len())
            .map(|i| format!("uint64_t arg{i}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let text = leaf
        .code()
        .iter()
        .map(|(s, _)| s.as_str())
        .collect::<Vec<_>>()
        .join("\\n\\t");
    // A single basic asm statement owns the return. The public ABI still
    // goes through a regular status-returning C function with a real call.
    let mut prelude = String::from(
        r#"#if !defined(__clang__) || defined(__arm64e__) || !defined(__AARCH64EL__) || !defined(__ARM_NEON) || !defined(__ARM_FEATURE_UNALIGNED) || !defined(__LP64__)
#error Unsupported fixed Arm64 target
#endif
_Static_assert(sizeof(uintptr_t) == 8, "fixed Arm64 pointer width");
"#,
    );
    if !leaf.block() {
        writeln!(
            prelude,
            r#"static __attribute__((naked, noinline, used)) uint64_t {symbol}({formals}) {{
    __asm__ volatile("{text}");
}}
"#
        )
        .unwrap();
    }
    let mut actual = f
        .params
        .iter()
        .map(|p| format!("l_{}", p.0))
        .collect::<Vec<_>>();
    let args = actual.join(", ");
    let mut body = String::new();
    if let Some(name) = &reference {
        writeln!(body,"    uint64_t expected = 0;\n    uint32_t status = {pfx}{name}({args}, &expected);\n    if (status != LASER_OK) return status;").unwrap();
    }
    if view {
        writeln!(
            body,
            "    if ({args}.len < {}u) return LASER_TRAP_BOUNDS;",
            leaf.read_bytes()
        )
        .unwrap();
        actual[0].push_str(".ptr");
    }
    if leaf.block() {
        register_block(&mut body, leaf, &text, &actual);
    } else {
        writeln!(
            body,
            "    uint64_t result = {symbol}({});",
            actual.join(", ")
        )
        .unwrap();
    }
    if reference.is_some() {
        body.push_str("    if (result != expected) return LASER_TRAP_CONTRACT;\n");
    }
    body.push_str("    *out_ret = result;\n    return LASER_OK;\n");
    NativeBody {
        reference,
        body,
        prelude,
        keep_bridge: leaf.block() && !leaf.inline_requested(),
    }
}
