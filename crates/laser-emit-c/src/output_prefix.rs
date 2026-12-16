//! @ref LLP 0036.003#revised-boundary — the output is write-only. The native
//! writer independently checks and counts stores. No IR fact about the
//! programmer's cursor can authorize publishing a spare element.
use crate::emit::{CEmitter, EmitOptions, EmittedBundle};
use crate::inline_records;
use laser_ir::*;
use laser_syntax::{BinOp, ParamMode, Span};
use laser_verify::CheckedModule;
use std::fmt::Write as _;

const U32: Ty = Ty::Scalar(ScalarTy::U32);
const INPUT: Ty = Ty::Slice {
    elem: ScalarTy::U8,
    writable: false,
};
const OUTPUT: Ty = Ty::Slice {
    elem: ScalarTy::U64,
    writable: true,
};

// @ref LLP 0037.002#a-read-through-the-output-parameter — the CLI
// owns the K source map. Keep the exact lowered location for other users.
#[derive(Debug)]
pub struct OutputError {
    pub span: Option<Span>,
    pub reason: String,
}

impl std::fmt::Display for OutputError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.span {
            Some(s) => write!(
                f,
                "--prefix-output at lowered bytes {}..{}: {}",
                s.start, s.end, self.reason
            ),
            None => f.write_str(&self.reason),
        }
    }
}

fn error(span: Span, why: &str) -> OutputError {
    OutputError {
        span: Some(span),
        reason: why.into(),
    }
}

struct Output(LocalId);

impl Output {
    // Even an argument to an otherwise pure function may be an escaping
    // alias. The descriptor itself is never a value in this fragment.
    fn value(&self, e: &PureExpr) -> Result<(), OutputError> {
        use PureExpr::*;
        match e {
            Local(id, ..) if *id == self.0 => Err(error(
                e.span(),
                "cannot read or forward output (write-only parameter)",
            )),
            Int(..) | Float(..) | Bool(..) | Byte(..) | Local(..) | SliceLen { .. } => Ok(()),
            Cast { expr, .. } | Unary { expr, .. } | FieldGet { base: expr, .. } => {
                self.value(expr)
            }
            Binary { lhs, rhs, .. } => {
                self.value(lhs)?;
                self.value(rhs)
            }
            RecordLit { fields, .. } => fields.iter().try_for_each(|field| self.value(field)),
            ByteStr(..)
            | RomRef { .. }
            | ContainerLen { .. }
            | SumLit { .. }
            | ResultVal(..)
            | WhenIs { .. }
            | Forall { .. }
            | FixedZero { .. }
            | Hole { .. }
            | ErrorWrap { .. } => Err(error(e.span(), "unsupported output producer expression")),
        }
    }

    fn body(&self, stmts: &[IrStmt]) -> Result<(), OutputError> {
        use IrStmt::*;
        for stmt in stmts {
            match stmt {
                Let { dst, value, .. } | Assign { dst, value, .. } if *dst != self.0 => {
                    self.value(value)?
                }
                SliceLoad { slice, span, .. } | SliceReadLe { slice, span, .. }
                    if *slice == self.0 =>
                {
                    return Err(error(
                        *span,
                        "cannot read a write-only output slot. Spare capacity may be uninitialized. Use an initialized slice without --prefix-output if reads are needed",
                    ));
                }
                SliceLoad {
                    dst, slice, index, ..
                }
                | SliceReadLe {
                    dst, slice, index, ..
                } if *slice != self.0 && *dst != self.0 => self.value(index)?,
                SliceStore {
                    slice,
                    index,
                    value,
                    ..
                } if *slice == self.0
                    && matches!(index.ty(), Ty::Scalar(ScalarTy::U32 | ScalarTy::U64)) =>
                {
                    self.value(index)?;
                    self.value(value)?;
                }
                Call {
                    dst,
                    args,
                    is_try: false,
                    on_err_drops,
                    ..
                } if *dst != Some(self.0) && on_err_drops.is_empty() => {
                    for (mode, arg) in args {
                        if *mode != ParamMode::In {
                            return Err(error(arg.span(), "calls require read-only arguments"));
                        }
                        self.value(arg)?;
                    }
                }
                If {
                    cond,
                    then_body,
                    else_body,
                    ..
                } => {
                    self.value(cond)?;
                    self.body(then_body)?;
                    self.body(else_body)?;
                }
                ForCounted {
                    iv,
                    start,
                    end,
                    invariants,
                    body,
                    ..
                } if *iv != self.0 && invariants.is_empty() => {
                    self.value(start)?;
                    self.value(end)?;
                    self.body(body)?;
                }
                While {
                    cond,
                    invariants,
                    decreases: None,
                    body,
                    ..
                } if invariants.is_empty() => {
                    self.value(cond)?;
                    self.body(body)?;
                }
                Return {
                    value: Some(value), ..
                } => self.value(value)?,
                Break(_) | Continue(_) => {}
                Let { span, .. }
                | Assign { span, .. }
                | FieldAssign { span, .. }
                | SliceLoad { span, .. }
                | SliceStore { span, .. }
                | SliceEqAt { span, .. }
                | SliceTail { span, .. }
                | SliceTake { span, .. }
                | FixedAsSlice { span, .. }
                | ArenaAsSlice { span, .. }
                | SliceReadLe { span, .. }
                | V128LoadU { span, .. }
                | V128Or { span, .. }
                | V128AllAscii { span, .. }
                | ArenaNew { span, .. }
                | ArenaPush { span, .. }
                | ArenaPop { span, .. }
                | ArenaClear { span, .. }
                | ArenaFill { span, .. }
                | ArenaGet { span, .. }
                | ArenaSet { span, .. }
                | PoolNew { span, .. }
                | PoolInsert { span, .. }
                | PoolGet { span, .. }
                | PoolUpdate { span, .. }
                | PoolRemove { span, .. }
                | PoolIsLive { span, .. }
                | CageLoad { span, .. }
                | CageStoreBarrier { span, .. }
                | Call { span, .. }
                | BuiltinCall { span, .. }
                | ForCounted { span, .. }
                | While { span, .. }
                | WithLock { span, .. }
                | Match { span, .. }
                | SwitchInt { span, .. }
                | Return { span, .. }
                | Give { span, .. }
                | Fail { span, .. }
                | Tailcall { span, .. }
                | DropLocal { span, .. } => {
                    return Err(error(
                        *span,
                        "only write-only indexed output, independent input reads and simple control flow are supported",
                    ));
                }
            }
        }
        Ok(())
    }
}

// @ref LLP 0036.005#publication-policy — descriptors and the return value
// are available on every normal exit. Spare elements are never readable.
fn result_predicate(f: &IrFunction, expr: &PureExpr) -> bool {
    let atom = |x: &PureExpr| match x {
        PureExpr::ResultVal(U32, _) => true,
        PureExpr::Int(c, U32, _) => u32::try_from(*c).is_ok(),
        PureExpr::SliceLen { slice, .. } => f.params.contains(slice),
        _ => false,
    };
    match expr {
        PureExpr::Binary {
            op: BinOp::And | BinOp::Or,
            lhs,
            rhs,
            ..
        } => result_predicate(f, lhs) && result_predicate(f, rhs),
        PureExpr::Binary {
            op: BinOp::Lt | BinOp::Le | BinOp::Eq | BinOp::Ge | BinOp::Gt,
            lhs,
            rhs,
            ..
        } => atom(lhs) && atom(rhs),
        _ => false,
    }
}

fn validate(
    m: &IrModule,
    f: &IrFunction,
    checked: Option<&CheckedModule<'_>>,
) -> Result<LocalId, OutputError> {
    let bad = || {
        error(
            f.header_span,
            "expected a standalone exported (optional Slice[u8], edit Slice[u64]) -> u32 with no_gc, certify no_alloc and no preconditions",
        )
    };
    let dst = match *f.params.as_slice() {
        [dst] => dst,
        [src, dst] => {
            let input = &f.locals[src.0 as usize];
            if input.ty != INPUT || input.mode != ParamMode::In {
                return Err(bad());
            }
            dst
        }
        _ => return Err(bad()),
    };
    let output = &f.locals[dst.0 as usize];
    if m.has_errors()
        || !m.externs.is_empty()
        || !m.imported_fns.is_empty()
        || !m.imported_roms.is_empty()
        || !f.export_abi
        || !f.facets.no_gc
        || f.facets.may_gc
        || f.facets.raw
        || f.facets.must_tail
        || f.facets.fail_sum.is_some()
        || !f.certify.no_alloc
        || !f.requires.is_empty()
        || f.ret_ty != U32
        || output.ty != OUTPUT
        || output.mode != ParamMode::InOut
    {
        return Err(bad());
    }
    if !f.ensures.is_empty() {
        let proof = checked
            .ok_or_else(|| error(f.header_span, "output ensures require Lean verification"))?;
        for (i, expr) in f.ensures.iter().enumerate() {
            if !result_predicate(f, expr) {
                return Err(error(
                    expr.span(),
                    &format!(
                        "{} ensures #{} requires a result or length comparison",
                        f.name,
                        i + 1
                    ),
                ));
            }
        }
        proof.check_results(f).map_err(|(index, why)| {
            let at = index.map_or(f.header_span, |i| f.ensures[i].span());
            error(at, &format!("{} {why}", f.name))
        })?;
    }
    let append = format!("{}_append", f.name);
    let words = format!("{append}_usize");
    if m.functions.iter().any(|other| {
        other.export_abi && (other.name == append || (f.params.len() == 1 && other.name == words))
    }) {
        return Err(error(
            f.header_span,
            "append binding would shadow another export",
        ));
    }
    if !inline_records::entry(m, f.id) {
        return Err(error(
            f.header_span,
            "output entry may not have callers or unresolved tail calls",
        ));
    }
    Output(dst).body(&f.body)?;
    if !matches!(f.body.last(), Some(IrStmt::Return { value: Some(_), .. })) {
        return Err(error(
            f.header_span,
            "output entry requires an explicit final return",
        ));
    }
    for l in &f.locals {
        if !l.is_param
            && !(matches!(l.ty, Ty::Scalar(_))
                || matches!(l.ty,Ty::Record(r) if m.record(r).ownership==OwnershipKind::Copy))
        {
            return Err(error(
                l.span,
                "only scalar or Copy record temporaries are supported",
            ));
        }
    }
    Ok(dst)
}

/// Only for the isolated native build path after normal verification. The
/// CLI supplies a fresh namespace bound to the source and compiler identity.
pub fn emit_output_prefix(
    m: &IrModule,
    name: &str,
    opts: EmitOptions,
    inline: bool,
    ranges: bool,
) -> Result<(EmittedBundle, Vec<String>), String> {
    emit_output_prefix_located(m, name, opts, inline, ranges).map_err(|e| e.to_string())
}

pub fn emit_output_prefix_located(
    m: &IrModule,
    name: &str,
    opts: EmitOptions,
    inline: bool,
    ranges: bool,
) -> Result<(EmittedBundle, Vec<String>), OutputError> {
    emit(m, None, name, opts, inline, ranges)
}

/// Only the immutable module borrowed for the fresh witness can be emitted.
pub fn emit_checked_output_prefix(
    proof: &CheckedModule<'_>,
    name: &str,
    opts: EmitOptions,
    inline: bool,
    ranges: bool,
) -> Result<(EmittedBundle, Vec<String>), OutputError> {
    if !proof.failures().is_empty() {
        return Err(OutputError {
            span: None,
            reason: "Lean certification failed".into(),
        });
    }
    emit(proof.module(), Some(proof), name, opts, inline, ranges)
}

fn emit(
    m: &IrModule,
    proof: Option<&CheckedModule<'_>>,
    name: &str,
    opts: EmitOptions,
    inline: bool,
    ranges: bool,
) -> Result<(EmittedBundle, Vec<String>), OutputError> {
    if !opts.static_internal
        || opts.header_inline
        || opts.guard_loops
        || opts.guard_sums
        || opts.audit_deleted_checks
        || !opts.symbol_prefix.starts_with("laser_prefix_v1_")
    {
        return Err(OutputError {
            span: None,
            reason: "unsupported output profile".into(),
        });
    }
    let f = m
        .functions
        .iter()
        .find(|f| f.name == name)
        .ok_or_else(|| OutputError {
            span: None,
            reason: format!("unknown output entry {name}"),
        })?;
    let id = validate(m, f, proof)?;
    let pfx = opts.symbol_prefix.clone();
    let mut emitter = CEmitter::new(m, opts);
    emitter.prefix_output = Some((f.id, id));
    emitter.guard_ranges = ranges && !emitter.opts.force_all_checks;
    let names = if inline {
        inline_records::apply(&mut emitter)
    } else {
        vec![]
    };
    let mut bundle = emitter.finish();
    let input = f.params.len() == 2;
    // @ref LLP 0036.003#host-allocation — Exact3 can provide alloc without std.
    bundle.rust_ffi.push_str("\nextern crate alloc as __laser_prefix_alloc;\n");
    append(&mut bundle.rust_ffi, &pfx, name, input, false);
    if !input {
        append(&mut bundle.rust_ffi, &pfx, name, false, true);
    }
    Ok((bundle, names))
}

// @ref LLP 0036.004#revised-trial — lend the existing allocation. The host
// keeps its Vec even when the target cannot use the native-word overload.
fn append(code: &mut String, pfx: &str, name: &str, input: bool, words: bool) {
    let (suffix, ty) = if words {
        ("_usize", "usize")
    } else {
        ("", "u64")
    };
    if words {
        code.push_str(
            r#"
#[cfg(target_pointer_width = "64")]
const _: () = {
    assert!(::core::mem::size_of::<usize>() == ::core::mem::size_of::<u64>());
    assert!(::core::mem::align_of::<usize>() == ::core::mem::align_of::<u64>());
};
#[cfg(target_pointer_width = "64")]
"#,
        );
    }
    let (arg, len, src) = if input {
        (
            "input: &[u8], ",
            "let len = u32::try_from(input.len()).map_err(|_| LaserError::OverflowTrap)?;",
            "ffi::LaserSlice { ptr: input.as_ptr(), len },",
        )
    } else {
        ("", "", "")
    };
    let _ = writeln!(
        code,
        r#"
/// Append the checked prefix without reserving. Ok(0) publishes nothing.
/// On error the original elements and length are unchanged. Spare bytes may be dirty.
#[inline]
pub fn {name}_append{suffix}({arg}out: &mut __laser_prefix_alloc::vec::Vec<{ty}>, limit: usize)
    -> ::core::result::Result<usize, ffi::LaserError> {{
    use ffi::LaserError;
    {len}
    let cap = u32::try_from(limit).map_err(|_| LaserError::OverflowTrap)?;
    let base = out.len();
    let spare = out.spare_capacity_mut().get_mut(..limit).ok_or(LaserError::BoundsTrap)?;
    let mut count = 0u32;
    // SAFETY: the matching native entry can only store successive u64 values.
    // The exclusive loan and any disjoint input stay live for the call.
    // A 64-bit usize has the checked u64 layout and accepts every bit
    // pattern. No initialized reference or ownership cast spans the call.
    let status = unsafe {{ ffi::{pfx}{name}(
        {src}
        ffi::LaserMutSlice {{ ptr: spare.as_mut_ptr().cast::<u64>(), len: cap }},
        &mut count,
    ) }};
    LaserError::from_status(status)?;
    let n = count as usize;
    if n > limit {{ return Err(LaserError::ContractViolation); }}
    let end = base.checked_add(n).ok_or(LaserError::OverflowTrap)?;
    if end > out.capacity() {{ return Err(LaserError::BoundsTrap); }}
    // SAFETY: the successful entry checked n against its independent
    // completed-store count. Only the initialized prefix becomes visible.
    unsafe {{ out.set_len(end); }}
    Ok(n)
}}"#
    );
}
