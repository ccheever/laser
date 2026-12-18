//! @ref LLP 0046.002#implementation — a separate validator for the fixed
//! leaf. No inferred compatibility with the old template grammar.
pub(super) mod portable;
pub(super) mod proof;
use crate::{assembly::NativeBody, names::c_field};
use laser_ir::*;
use laser_syntax::{
    BinOp, ParamMode,
    compact::{AsmVariant, MachineInput, MachineLeaf, MachineLocation},
};
use std::fmt::Write;

fn unsigned(ty: Ty) -> bool {
    matches!(ty, Ty::Scalar(ScalarTy::U64 | ScalarTy::U32 | ScalarTy::U8))
}

fn total(e: &PureExpr) -> bool {
    use BinOp::*;
    match e {
        PureExpr::Local(_, ty, _) | PureExpr::Int(_, ty, _) => unsigned(*ty),
        PureExpr::Cast {
            expr,
            to: ScalarTy::U64,
            sign_ext_bits: 0,
            ..
        } => matches!(**expr, PureExpr::Local(_, Ty::Scalar(ScalarTy::U32), _)),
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

// @ref LLP 0049.012.000#revision — closed, total word operations.
fn packed_tag(name: &str) -> Option<(&'static str, usize)> {
    Some(match name {
        "u8x8_popcnt" => ("pop8", 1),
        "u8x8_add_wrap" => ("add8", 2),
        "u8x8_sum" => ("sum8", 1),
        "u8x8_pair_sum" => ("pair8", 1),
        "u16x4_pair_sum" => ("pair16", 1),
        "u16x4_add_wrap" => ("add16", 2),
        "u32x2_add_wrap" => ("add32", 2),
        "u16x4_sum" => ("sum16", 1),
        "u32x2_sum" => ("sum32", 1),
        _ => return None,
    })
}

fn scalar(s: &IrStmt) -> bool {
    match s {
        IrStmt::Let { value, .. } | IrStmt::Assign { value, .. } => total(value),
        IrStmt::BuiltinCall {
            dst: Some(_),
            name,
            args,
            ..
        } => {
            packed_tag(name).is_some_and(|(_, n)| n == args.len())
                && args.iter().all(|(mode, e)| {
                    *mode == ParamMode::In && e.ty() == Ty::Scalar(ScalarTy::U64) && total(e)
                })
        }
        IrStmt::ForCounted {
            iv: _,
            span: _,
            start: PureExpr::Int(0, ..),
            end: PureExpr::Int(1..=64, ..),
            invariants,
            body,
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
fn has_total_exit(body: &[IrStmt], row: Option<&RecordDef>) -> bool {
    let Some((last, prefix)) = body.split_last() else {
        return false;
    };
    if !prefix.iter().all(scalar) {
        return false;
    }
    if let Some(row) = row {
        return matches!(last, IrStmt::Return {
            value: Some(PureExpr::RecordLit { record, fields, .. }), ..
        } if *record == row.id && fields.len() == row.fields.len()
            && fields.iter().all(|e| e.ty() == Ty::Scalar(ScalarTy::U64) && total(e)));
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

fn input_type(input: MachineInput) -> Option<Ty> {
    let elem = match input.unit {
        0 if input.bytes == 0 => return Some(Ty::Scalar(ScalarTy::U64)),
        1 => ScalarTy::U8,
        4 => ScalarTy::U32,
        8 => ScalarTy::U64,
        _ => return None,
    };
    matches!(input.bytes, 16 | 32 | 48 | 64).then_some(Ty::Slice {
        elem,
        writable: false,
    })
}

// @ref LLP 0049.017.007#revision — byte views use read_u64_le.
// Typed subscripts consume one element each.
fn stride(unit: u8) -> u8 {
    if unit == 4 { 4 } else { 8 }
}

fn load_unit(f: &IrFunction, dst: LocalId) -> Option<u8> {
    match f.locals.get(dst.0 as usize)?.ty {
        Ty::Scalar(ScalarTy::U32) => Some(4),
        Ty::Scalar(ScalarTy::U64) => Some(8),
        _ => None,
    }
}

// @ref LLP 0046.031#revision — the streams can interleave. Their
// original subscripts must form an ordered prefix within each view.
fn reads<'a>(f: &'a IrFunction, leaf: &MachineLeaf) -> Option<&'a [IrStmt]> {
    let mut body = f.body.as_slice();
    let mut next = vec![0; f.params.len()];
    let count: usize = leaf
        .layout()
        .iter()
        .map(|p| usize::from(p.bytes / stride(p.unit)))
        .sum();
    for _ in 0..count {
        let (stmt, rest) = body.split_first()?;
        let (slice, index, unit) = match stmt {
            IrStmt::SliceReadLe {
                slice,
                index: PureExpr::Int(i, ..),
                width: 8,
                signed: false,
                ..
            } => (slice, *i, 1),
            IrStmt::SliceLoad {
                dst,
                slice,
                index: PureExpr::Int(i, ..),
                unchecked: false,
                ..
            } => (slice, *i, load_unit(f, *dst)?),
            _ => return None,
        };
        let i = f.params.iter().position(|id| id == slice)?;
        let input = leaf.layout()[i];
        if input.unit != unit || next[i] >= input.bytes || i128::from(next[i] / unit) != index {
            return None;
        }
        next[i] += stride(unit);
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

pub(super) fn validate<'a>(
    m: &'a IrModule,
    f: &IrFunction,
    v: &AsmVariant,
    leaf: &MachineLeaf,
) -> Result<Option<&'a RecordDef>, String> {
    if leaf.inline_requested() && (f.export_abi || f.is_pub) {
        return Err(format!(
            "K line {}: inline blocks require a private K function",
            v.line()
        ));
    }
    let view = leaf.read_bytes() != 0;
    let u64_ty = Ty::Scalar(ScalarTy::U64);
    // @ref LLP 0046.020#revision — resolve the nominal record once,
    // independently of binding order. Each field needs exactly one register.
    let row = match (v.result_record(), f.ret_ty) {
        (None, t) if t == u64_ty && leaf.output_registers().len() == 1 => None,
        (Some(name), Ty::Record(id)) if leaf.block() => {
            let row = RecordDef::resolved(&m.records, id)
                .filter(|r| {
                    r.name == name && r.defining_mod.is_none() && r.ownership == OwnershipKind::Copy
                })
                .ok_or_else(|| {
                    format!("K line {}: expected a local copy record {name}", v.line())
                })?;
            // @ref LLP 0046.035#revision — a private field order or
            // padding must never be the basis of an authored store.
            if leaf.stores().is_some()
                && (row.layout_request.is_none()
                    || row.align != 8
                    || row.size as usize != 8 * row.fields.len()
                    || row
                        .fields
                        .iter()
                        .enumerate()
                        .any(|(i, f)| f.offset as usize != i * 8 || f.size != 8))
            {
                return Err(format!(
                    "K line {}: result stores require an explicit contiguous u64 record aligned to 8",
                    v.line()
                ));
            }
            for (i, field) in row.fields.iter().enumerate() {
                if field.ty != u64_ty || leaf.field_register(i, &field.name).is_none() {
                    return Err(format!(
                        "K line {}: expected a u64 output for {name}.{}",
                        v.line(),
                        field.name
                    ));
                }
            }
            if !(2..=8).contains(&row.fields.len())
                || row.fields.len() != leaf.output_registers().len()
            {
                return Err(format!("K line {}: extra output for {name}", v.line()));
            }
            Some(row)
        }
        _ => return Err(format!("K line {}: fixed signature mismatch", v.line())),
    };
    if leaf.input_registers().len() != f.params.len()
        || leaf.layout().len() != f.params.len()
        || f.params.len() != v.inputs().len()
        || !f
            .params
            .iter()
            .zip(v.inputs())
            .zip(leaf.layout())
            .all(|((id, name), &input)| {
                let p = &f.locals[id.0 as usize];
                p.mode == ParamMode::In
                    && !p.is_mut
                    && !p.is_project
                    && Some(p.ty) == input_type(input)
                    && &p.name == name
            })
    {
        return Err(format!("K line {}: fixed signature mismatch", v.line()));
    }
    let body = reads(f, leaf).ok_or_else(|| {
        let access = if leaf.layout().iter().any(|p| p.unit == 4) {
            "typed reads"
        } else if leaf.layout().iter().any(|p| p.unit == 8) {
            "u64 subscripts"
        } else {
            "read_u64_le calls"
        };
        format!(
            "K line {}: expected unconditional {access} in prefix order for each view",
            v.line()
        )
    })?;
    if !f.requires.is_empty()
        || !f.ensures.is_empty()
        || f.locals
            .iter()
            .any(|l| !(unsigned(l.ty) || view && f.params.contains(&l.id)))
        || !has_total_exit(body, row)
    {
        return Err(format!(
            "K line {}: fixed body needs total unsigned operations, constant shifts and one final return (a literal for records) or scalar two-arm selection, without contracts",
            v.line()
        ));
    }
    Ok(row)
}

// @ref LLP 0046.015#revision — a register can occur in exactly one
// constraint. Tied inputs carry the result through the same variable.
// All arguments here are locals. No expression can lower to a call.
fn register_block(
    body: &mut String,
    leaf: &MachineLeaf,
    text: &str,
    args: &[String],
    scratch: bool,
) {
    let mut clobbers = leaf.writes().clone();
    let mut outputs = vec![];
    let mut inputs = vec![];
    let results = if let Some(plan) = leaf.stores() {
        // @ref LLP 0046.035#revision — name both the exact object
        // written and the pinned input used for every store address.
        let target = if scratch { "&result" } else { "out_ret" };
        let object = if scratch { "result" } else { "*out_ret" };
        writeln!(
            body,
            r#"    register __typeof__(out_ret) kdest __asm__("x{}") = {target};"#,
            plan.base
        )
        .unwrap();
        inputs.push(r#""r"(kdest)"#.to_owned());
        outputs.push(format!(r#""=m"({object})"#));
        &[][..]
    } else {
        leaf.output_registers()
    };
    let places = leaf.input_registers();
    let mut pairs = std::collections::BTreeSet::new();
    for (&place, arg) in places.iter().zip(args) {
        let MachineLocation::X(i) = place else {
            continue;
        };
        let reg = format!("x{i}");
        let written = clobbers.remove(&reg);
        writeln!(
            body,
            r#"    register uint64_t kr{i} __asm__("{reg}") = (uint64_t)(uintptr_t){arg};"#
        )
        .unwrap();
        if written || results.contains(&MachineLocation::X(i)) {
            outputs.push(format!(r#""+&r"(kr{i})"#));
        } else {
            inputs.push(format!(r#""r"(kr{i})"#));
        }
    }
    // @ref LLP 0046.038#revision — initialize in lane order, from
    // already evaluated scalar locals. Tied writes include dead results.
    let has_vectors = places
        .iter()
        .chain(results)
        .any(|r| matches!(r, MachineLocation::Lane(..)));
    if has_vectors {
        body.push_str("    typedef uint64_t kpair __attribute__((vector_size(16)));\n");
    }
    for (low, place) in places.iter().enumerate() {
        let MachineLocation::Lane(v, 0) = *place else {
            continue;
        };
        let high = places
            .iter()
            .position(|&r| r == MachineLocation::Lane(v, 1))
            .unwrap();
        pairs.insert(v);
        writeln!(
            body,
            r#"    register kpair kv{v} __asm__("v{v}") = (kpair){{{}, {}}};"#,
            args[low], args[high]
        )
        .unwrap();
        let written = clobbers.remove(&format!("v{v}"));
        if written
            || results
                .iter()
                .any(|r| matches!(*r, MachineLocation::Lane(i, _) if i == v))
        {
            outputs.push(format!(r#""+&w"(kv{v})"#));
        } else {
            inputs.push(format!(r#""w"(kv{v})"#));
        }
    }
    // @ref LLP 0046.034#revision — one early output per physical
    // vector even when its lanes are separated in the result map.
    let mut vectors = std::collections::BTreeSet::new();
    for &place in results {
        match place {
            MachineLocation::X(r) => {
                if places.contains(&place) {
                    continue;
                }
                let reg = format!("x{r}");
                clobbers.remove(&reg);
                writeln!(body, r#"    register uint64_t kr{r} __asm__("{reg}");"#).unwrap();
                outputs.push(format!(r#""=&r"(kr{r})"#));
            }
            MachineLocation::Lane(v, _) if vectors.insert(v) => {
                if pairs.contains(&v) {
                    continue;
                }
                clobbers.remove(&format!("v{v}"));
                writeln!(body, r#"    register kpair kv{v} __asm__("v{v}");"#).unwrap();
                outputs.push(format!(r#""=&w"(kv{v})"#));
            }
            _ => {}
        }
    }
    if leaf.writes_flags() {
        clobbers.insert("cc".into());
    }
    if leaf.read_bytes() != 0 || leaf.stores().is_some() {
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
    if let [MachineLocation::X(result)] = results {
        writeln!(body, "    uint64_t result = kr{result};").unwrap();
    } else {
        for &place in results {
            if let MachineLocation::X(r) = place {
                writeln!(body, "    uint64_t saved{r} = kr{r};").unwrap();
            }
        }
        for v in vectors {
            writeln!(body, "    kpair savedv{v} = kv{v};").unwrap();
        }
    }
}

pub(super) const TARGET_CHECK: &str = r#"#if !defined(__clang__) || defined(__arm64e__) || !defined(__AARCH64EL__) || !defined(__ARM_NEON) || !defined(__ARM_FEATURE_UNALIGNED) || !defined(__LP64__)
#error Unsupported fixed Arm64 target
#endif
_Static_assert(sizeof(uintptr_t) == 8, "fixed Arm64 pointer width");
"#;

pub(super) fn render(
    f: &IrFunction,
    leaf: &MachineLeaf,
    row: Option<&RecordDef>,
    reference: Option<String>,
    pfx: &str,
    literal_words: bool,
) -> NativeBody {
    let symbol = format!("{pfx}__k_fixed_{}", f.name);
    let formals = leaf
        .layout()
        .iter()
        .enumerate()
        .map(|(i, p)| match p.unit {
            4 => format!("const uint32_t *base{i}"),
            8 => format!("const uint64_t *base{i}"),
            1 => format!("const uint8_t *base{i}"),
            _ => format!("uint64_t arg{i}"),
        })
        .collect::<Vec<_>>()
        .join(", ");
    let text = leaf
        .code()
        .iter()
        .map(|(s, word)| {
            if literal_words {
                format!(".inst 0x{word:08x}")
            } else {
                s.clone()
            }
        })
        .collect::<Vec<_>>()
        .join("\\n\\t");
    // A single basic asm statement owns the return. The public ABI still
    // goes through a regular status-returning C function with a real call.
    let mut prelude = String::from(TARGET_CHECK);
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
    // @ref LLP 0046.031#revision — pair each length with its own
    // pointer. No register is bound until all guards have succeeded.
    for (arg, input) in actual.iter_mut().zip(leaf.layout()) {
        if input.unit == 0 {
            continue;
        }
        writeln!(
            body,
            "    _Static_assert(sizeof(*{arg}.ptr) == {}, \"machine input width\");",
            input.unit
        )
        .unwrap();
        writeln!(
            body,
            "    if ({arg}.len < {}u) return LASER_TRAP_BOUNDS;",
            input.elements()
        )
        .unwrap();
        arg.push_str(".ptr");
    }
    if let Some(name) = &reference {
        let init = if row.is_some() {
            "__typeof__(*out_ret) expected = {0}"
        } else {
            "uint64_t expected = 0"
        };
        writeln!(body,"    {init};\n    uint32_t status = {pfx}{name}({args}, &expected);\n    if (status != LASER_OK) return status;").unwrap();
    }
    let direct = leaf.stores().is_some() && reference.is_none();
    if let (Some(_), Some(row)) = (leaf.stores(), row) {
        writeln!(body,r#"    _Static_assert(sizeof(*out_ret) == {} && _Alignof(__typeof__(*out_ret)) == 8, "result dimensions");"#,row.size).unwrap();
        for (i, field) in row.fields.iter().enumerate() {
            writeln!(body,r#"    _Static_assert(__builtin_offsetof(__typeof__(*out_ret), {}) == {}, "result field");"#,c_field(row,i),field.offset).unwrap();
        }
    }
    if leaf.block() {
        if row.is_some() && !direct {
            body.push_str("    __typeof__(*out_ret) result = {0};\n");
        }
        register_block(&mut body, leaf, &text, &actual, reference.is_some());
    } else {
        writeln!(
            body,
            "    uint64_t result = {symbol}({});",
            actual.join(", ")
        )
        .unwrap();
    }
    if direct {
        // Every guard precedes the block. The authored stores completed
        // publication. No local aggregate may overwrite them.
        body.push_str("    return LASER_OK;\n");
        return NativeBody {
            reference,
            body,
            prelude,
            keep_bridge: !leaf.inline_requested(),
        };
    }
    if let Some(row) = row {
        // @ref LLP 0046.020#revision — no aggregate writes between
        // binding the physical registers and snapshotting all results.
        for (i, field) in row.fields.iter().enumerate() {
            let member = c_field(row, i);
            if leaf.stores().is_none() {
                let saved = match leaf.field_register(i, &field.name).unwrap() {
                    MachineLocation::X(r) => format!("saved{r}"),
                    MachineLocation::Lane(v, k) => format!("savedv{v}[{k}]"),
                };
                writeln!(body, "    result.{member} = {saved};").unwrap();
            }
            if reference.is_some() {
                writeln!(
                    body,
                    "    if (result.{member} != expected.{member}) return LASER_TRAP_CONTRACT;"
                )
                .unwrap();
            }
        }
    } else if reference.is_some() {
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
