//! Typed K alternatives for Clang. Fixed leaves have a separate validator
//! for one immutable input view. The programmer is responsible
//! for equivalence to the portable body. No proof is transferred to the asm.
//! @ref LLP 0011.000#6-c11-codegen-portable-simd--runtime-contract — keep the ordinary C ABI.
use crate::emit::{CEmitter, EmitOptions, EmittedBundle};
use laser_ir::*;
use laser_syntax::{
    BinOp, ParamMode, UnaryOp,
    compact::{AsmOperand, AsmVariant},
};
use std::{collections::BTreeMap, fmt::Write as _};

#[derive(Clone)]
pub(crate) struct NativeBody {
    pub reference: Option<String>,
    pub body: String,
    pub prelude: String,
    pub keep_bridge: bool,
}

// Checked arithmetic can trap even inside PureExpr. A register alternative
// cannot report such a trap, so require explicitly total operations here.
fn total(e: &PureExpr) -> bool {
    use BinOp::*;
    match e {
        PureExpr::Int(..) | PureExpr::Bool(..) | PureExpr::Byte(..) | PureExpr::Local(..) => true,
        PureExpr::Cast { expr, .. }
        | PureExpr::Unary {
            expr,
            op: UnaryOp::Not | UnaryOp::BitNot,
            ..
        } => total(expr),
        PureExpr::Binary {
            op:
                WrapAdd | WrapSub | WrapMul | Eq | Ne | Lt | Le | Gt | Ge | And | Or | BitAnd | BitOr
                | BitXor | Shl | Shr,
            lhs,
            rhs,
            ..
        } => total(lhs) && total(rhs),
        _ => false,
    }
}

fn leaf(stmts: &[IrStmt]) -> bool {
    stmts.iter().all(|s| match s {
        IrStmt::Let { value, .. }
        | IrStmt::Assign { value, .. }
        | IrStmt::Return {
            value: Some(value), ..
        } => total(value),
        // The four bit scans are total even for zero. Recursively validate
        // their arguments so a nested checked op cannot disappear.
        IrStmt::BuiltinCall {
            dst: Some(_),
            name,
            args,
            on_err_drops,
            ..
        } if matches!(name.as_str(), "ctz32" | "ctz64" | "clz32" | "clz64") => {
            matches!(args.as_slice(),[(ParamMode::In,arg)] if total(arg)) && on_err_drops.is_empty()
        }
        IrStmt::ForCounted {
            start,
            end,
            invariants,
            body,
            ..
        } => invariants.is_empty() && total(start) && total(end) && leaf(body),
        IrStmt::If {
            cond,
            then_body,
            else_body,
            ..
        } => total(cond) && leaf(then_body) && leaf(else_body),
        _ => false,
    })
}

fn returns(stmts: &[IrStmt]) -> bool {
    match stmts.last() {
        Some(IrStmt::Return { value: Some(_), .. }) => true,
        Some(IrStmt::If {
            then_body,
            else_body,
            ..
        }) => returns(then_body) && returns(else_body),
        _ => false,
    }
}

fn validate(f: &IrFunction, v: &AsmVariant) -> Result<(), String> {
    let ty = match v.width() {
        32 => Ty::Scalar(ScalarTy::U32),
        64 => Ty::Scalar(ScalarTy::U64),
        _ => return Err("invalid register width".into()),
    };
    if f.ret_ty != ty
        || f.params.len() != v.inputs().len()
        || !f.params.iter().zip(v.inputs()).all(|(idx, name)| {
            let p = &f.locals[idx.0 as usize];
            p.ty == ty && p.mode == ParamMode::In && !p.is_mut && !p.is_project && &p.name == name
        })
    {
        return Err(format!(
            "K line {}: assembly signature does not match {}",
            v.line(),
            f.name
        ));
    }
    if !f.requires.is_empty()
        || !f.ensures.is_empty()
        || !leaf(&f.body)
        || !returns(&f.body)
        || f.locals.iter().any(|p| !matches!(p.ty, Ty::Scalar(_)))
    {
        return Err(format!(
            "K line {}: assembly requires a total scalar leaf with a return, no user calls, memory or contracts. Use explicit wrapping operators for arithmetic",
            v.line()
        ));
    }
    Ok(())
}

fn native(f: &IrFunction, v: &AsmVariant, reference: Option<String>, pfx: &str) -> NativeBody {
    let arm = v.arch() == "arm64";
    let scratch = v
        .instructions()
        .iter()
        .any(|i| i.operands.contains(&AsmOperand::Tmp));
    let cty = format!("uint{}_t", v.width());
    let mut body = format!(
        "    /* Trusted K assembly, line {}. */\n    {cty} _result;\n",
        v.line()
    );
    if scratch {
        writeln!(body, "    {cty} _tmp;").unwrap();
    }
    let args = f
        .params
        .iter()
        .map(|p| format!("l_{}", p.0))
        .collect::<Vec<_>>();
    if let Some(ref name) = reference {
        writeln!(body, "    {cty} _expected = 0;").unwrap();
        writeln!(
            body,
            "    uint32_t _status = {pfx}{name}({}, &_expected);",
            args.join(", ")
        )
        .unwrap();
        writeln!(body, "    if (_status != LASER_OK) return _status;").unwrap();
    }
    let mut template = Vec::new();
    for ins in v.instructions() {
        let mut op = ins.opcode.clone();
        if !arm {
            op.push(if v.width() == 64 { 'q' } else { 'l' });
        }
        let operands = ins
            .operands
            .iter()
            .map(|operand| {
                let index = match operand {
                    AsmOperand::Out => 0,
                    AsmOperand::Tmp => 1,
                    AsmOperand::Input(i) => 1 + usize::from(scratch) + i,
                    AsmOperand::Immediate(n) => {
                        return format!("{}{n}", if arm { "#" } else { "$" });
                    }
                };
                let modifier = if arm && v.width() == 32 { "w" } else { "" };
                format!("%{modifier}{index}")
            })
            .collect::<Vec<_>>();
        let normal = format!("{op} {}", operands.join(", "));
        if arm {
            template.push(normal);
        } else {
            // Preserve the same dataflow if the C consumer uses -masm=intel.
            let reversed = operands
                .iter()
                .rev()
                .map(|a| a.trim_start_matches('$'))
                .collect::<Vec<_>>();
            template.push(format!(
                "{{{normal}|{} {}}}",
                ins.opcode,
                reversed.join(", ")
            ));
        }
    }
    // Every destination is a full-width early-clobber output. This prevents
    // overlap even when the last use of an input is in a later instruction.
    let tmp = if scratch { r#", "=&r"(_tmp)"# } else { "" };
    let inputs = args
        .iter()
        .map(|a| format!(r#""r"({a})"#))
        .collect::<Vec<_>>()
        .join(", ");
    let text = template.join("\\n\\t");
    writeln!(
        body,
        r#"    __asm__("{text}" : "=&r"(_result){tmp} : {inputs} : "cc");"#
    )
    .unwrap();
    if reference.is_some() {
        body.push_str("    if (_result != _expected) return LASER_TRAP_CONTRACT;\n");
    }
    body.push_str("    *out_ret = _result;\n    return LASER_OK;\n");
    NativeBody { reference, body, prelude: String::new(), keep_bridge: false }
}

/// Use only for explicitly selected native builds. Never store these objects
/// under the portable IR's cache key, even if the reference text is identical.
pub fn emit_assembly(
    m: &IrModule,
    variants: &[AsmVariant],
    arch: &str,
    check: bool,
    opts: EmitOptions,
) -> Result<EmittedBundle, String> {
    emit_assembly_with_record(m, variants, arch, check, opts, None)
}

/// Like emit_assembly, optionally requesting inlining for an ordinary
/// K record function in the same module. The assembly policy is unchanged.
pub fn emit_assembly_with_record(
    m: &IrModule,
    variants: &[AsmVariant],
    arch: &str,
    check: bool,
    opts: EmitOptions,
    record: Option<&str>,
) -> Result<EmittedBundle, String> {
    render(m, variants, arch, check, opts, record, None)
}

/// @ref LLP 0046.023#revision — callers cannot supply replacements,
/// change the IR or reuse an old verdict for another set of variants.
pub fn emit_proved_assembly(
    proof: &crate::ProvedAssembly<'_>,
    opts: EmitOptions,
    record: Option<&str>,
) -> Result<EmittedBundle, String> {
    // @ref LLP 0046.025#revision — selected and portable declarations
    // are both excluded as ordinary inlining targets.
    if let Some(name) = record && proof.portable().iter().any(|n| n == name) {
        return Err(format!("cannot apply --inline-record to assembly function {name}"));
    }
    let (m, variants) = proof.inputs()?;
    render(m, variants, "arm64", false, opts, record, Some(proof))
}

pub(crate) fn standalone(m: &IrModule, opts: &EmitOptions) -> Result<(), String> {
    eligible(m, opts, false)
}

// @ref LLP 0049.009.001#revision — only sealed replay can supply K dependencies.
pub(crate) fn eligible(m: &IrModule, opts: &EmitOptions, replayed: bool) -> Result<(), String> {
    if (!replayed && !m.imported_fns.is_empty())
        || !m.imported_roms.is_empty()
        || !m.externs.is_empty()
        || m.has_errors()
        || opts.header_inline
        || !opts.static_internal
        || opts.guard_loops
        || opts.guard_sums
        || opts.audit_deleted_checks
        || !crate::is_valid_symbol_prefix(&opts.symbol_prefix)
    {
        return Err("use a standalone native module without loop specialization or audit".into());
    }
    Ok(())
}

fn render(
    m: &IrModule, variants: &[AsmVariant], arch: &str, check: bool,
    mut opts: EmitOptions, record: Option<&str>, proof: Option<&crate::ProvedAssembly<'_>>,
) -> Result<EmittedBundle, String> {
    let target = match arch {
        "arm64" => "__aarch64__",
        "x86_64" => "__x86_64__",
        _ => return Err("unsupported native architecture".into()),
    };
    if variants.is_empty() {
        return Err("no unsafe asm alternatives in this module".into());
    }
    eligible(m, &opts, proof.is_some())?;
    if proof.is_none() && m.functions
        .iter()
        .any(|f| f.certify != CertifySet::default())
    {
        return Err("certification cannot cover native alternatives".into());
    }
    let mut native_bodies = BTreeMap::new();
    for v in variants {
        let f = m
            .functions
            .iter()
            .find(|f| f.name == v.function())
            .ok_or("no matching assembly function")?;
        let row = if let Some(spec) = v.reverse() {
            if check {
                return Err("reverse requires separate comparison buffers".into());
            }
            Some(crate::reverse::validate(m, f, v, spec)?)
        } else if let Some(leaf) = v.fixed() {
            crate::machine::validate(m, f, v, leaf)?
        } else {
            if proof.is_some() {
                return Err("unmodeled instruction in proved assembly".into());
            }
            validate(f, v)?;
            None
        };
        if v.arch() != arch {
            continue;
        }
        let reference = check.then(|| format!("__k_reference_{}", f.name));
        if m.functions
            .iter()
            .any(|f| Some(&f.name) == reference.as_ref())
        {
            return Err("reference symbol collision".into());
        }
        let body = if let Some(spec) = v.reverse() {
            crate::reverse::render(m, f, row.unwrap(), spec, &opts.symbol_prefix)?
        } else if let Some(leaf) = v.fixed() {
            let reserved = format!("__k_fixed_{}", f.name);
            if m.functions.iter().any(|g| g.name == reserved) {
                return Err("fixed symbol collision".into());
            }
            crate::machine::render(f, leaf, row, reference, &opts.symbol_prefix, proof.is_some())
        } else {
            native(f, v, reference, &opts.symbol_prefix)
        };
        if native_bodies
            .insert(f.name.clone(), body)
            .is_some()
        {
            return Err("duplicate native target".into());
        }
    }
    for v in variants {
        if !native_bodies.contains_key(v.function()) {
            return Err(format!("{} has no {arch} alternative", v.function()));
        }
    }
    opts.force_all_checks |= proof.is_none();
    let mut e = CEmitter::new(m, opts);
    let mode = if check { "differential" } else { "trusted" };
    let notice = if proof.is_some() {
        "// Laser K Arm64. Lean checked portable IR and modeled instruction results. ABI, code generation and final binary remain trusted.\n".into()
    } else {
        format!("// Laser K {mode} assembly for {arch}, outside portable verification.\n")
    };
    e.check_reverse_exports = proof.is_some_and(|p| p.check_reverse_exports);
    e.asm_bodies = native_bodies;
    write!(
        e.c,
        "{notice}#if !defined({target})\n#error Wrong architecture for K assembly\n#endif\n"
    )
    .unwrap();
    if let Some(name) = record {
        crate::inline_records::apply_named(&mut e, name)?;
    }
    let mut bundle = e.try_finish(&[])?;
    bundle.c_header.insert_str(0, &notice);
    bundle.rust_ffi.insert_str(0, &notice);
    Ok(bundle)
}
