//! @ref LLP 0036.002#revised-trial-without-syntax — constrain duplication in
//! this experiment. A hint changes neither the call ABI nor the check mask.
use crate::emit::{CEmitter, EmitOptions, EmittedBundle};
use laser_ir::*;

pub fn emit_inline_records(module: &IrModule, opts: EmitOptions) -> (EmittedBundle, Vec<String>) {
    let mut emitter = CEmitter::new(module, opts);
    let names = apply(&mut emitter);
    (emitter.finish(), names)
}

pub(crate) fn apply(emitter: &mut CEmitter<'_>) -> Vec<String> {
    let module = emitter.module;
    let mut names = Vec::new();
    if emitter.opts.static_internal
        && !emitter.opts.header_inline
        && module.externs.is_empty()
        && module.imported_fns.is_empty()
        && !emitter.opts.guard_loops
        && !emitter.opts.guard_sums
    {
        for id in select(module) {
            emitter.inline_records.insert(id);
            names.push(module.func(id).name.clone());
        }
    }
    names
}

#[derive(Default)]
struct Uses {
    outside_loop: bool,
    callers: Vec<FnId>,
}

// Count all incoming edges, even in helpers which could never be selected.
// Any cycle involving a candidate has a non-root caller on an incoming edge.
pub(super) enum CallTarget<'a> {
    Local(FnId),
    Imported(&'a str),
    Tail(&'a str),
}

pub(super) fn collect(
    stmts: &[IrStmt],
    in_loop: bool,
    visit: &mut impl FnMut(CallTarget<'_>, bool) -> Option<()>,
) -> Option<()> {
    use IrStmt::*;
    for st in stmts {
        match st {
            Call { callee, .. } => {
                visit(CallTarget::Local(*callee), in_loop)?;
            }
            BuiltinCall { name, .. } => {
                if let Some(symbol) = name.strip_prefix("__modcall_") {
                    visit(CallTarget::Imported(symbol), in_loop)?;
                }
            }
            Tailcall { callee_name, .. } => visit(CallTarget::Tail(callee_name), in_loop)?,
            ForCounted { body, .. } | While { body, .. } => collect(body, true, visit)?,
            If {
                then_body,
                else_body,
                ..
            } => {
                collect(then_body, in_loop, visit)?;
                collect(else_body, in_loop, visit)?;
            }
            WithLock {
                init_call, body, ..
            } => {
                if let Some(init) = init_call.as_deref() {
                    collect(std::slice::from_ref(init), in_loop, visit)?;
                }
                collect(body, in_loop, visit)?;
            }
            Match { arms, .. } => {
                for arm in arms {
                    collect(&arm.body, in_loop, visit)?;
                }
            }
            SwitchInt { arms, default, .. } => {
                for arm in arms {
                    collect(&arm.body, in_loop, visit)?;
                }
                collect(default, in_loop, visit)?;
            }
            Let { .. }
            | Assign { .. }
            | FieldAssign { .. }
            | SliceLoad { .. }
            | SliceStore { .. }
            | SliceEqAt { .. }
            | SliceTail { .. }
            | SliceTake { .. }
            | FixedAsSlice { .. }
            | ArenaAsSlice { .. }
            | SliceReadLe { .. }
            | V128LoadU { .. }
            | V128Or { .. }
            | V128AllAscii { .. }
            | ArenaNew { .. }
            | ArenaPush { .. }
            | ArenaPop { .. }
            | ArenaClear { .. }
            | ArenaFill { .. }
            | ArenaGet { .. }
            | ArenaSet { .. }
            | PoolNew { .. }
            | PoolInsert { .. }
            | PoolGet { .. }
            | PoolUpdate { .. }
            | PoolRemove { .. }
            | PoolIsLive { .. }
            | CageLoad { .. }
            | CageStoreBarrier { .. }
            | Return { .. }
            | Give { .. }
            | Fail { .. }
            | DropLocal { .. }
            | Break(_)
            | Continue(_) => {}
        }
    }
    Some(())
}

fn incoming(m: &IrModule) -> Option<Vec<Uses>> {
    let mut uses: Vec<_> = m.functions.iter().map(|_| Uses::default()).collect();
    for f in &m.functions {
        collect(&f.body, false, &mut |target, in_loop| {
            if matches!(target, CallTarget::Tail(_)) { return None; }
            if let CallTarget::Local(id) = target {
                let entry = uses.get_mut(id.0 as usize)?;
                entry.outside_loop |= !in_loop;
                entry.callers.push(f.id);
            }
            Some(())
        })?;
    }
    Some(uses)
}

pub(crate) fn entry(m: &IrModule, id: FnId) -> bool {
    incoming(m).is_some_and(|uses| uses[id.0 as usize].callers.is_empty())
}

fn select(m: &IrModule) -> Vec<FnId> {
    let Some(uses) = incoming(m) else {
        return vec![];
    };
    let mut sites = vec![0usize; uses.len()];
    let mut candidates = Vec::new();
    for f in &m.functions {
        let entry = &uses[f.id.0 as usize];
        if entry.outside_loop
            || !(1..=2).contains(&entry.callers.len())
            || !entry.callers.iter().all(|&id| {
                id != f.id && m.func(id).export_abi && uses[id.0 as usize].callers.is_empty()
            })
            || !small_helper(m, f)
        {
            continue;
        }
        for id in &entry.callers {
            sites[id.0 as usize] += 1;
        }
        candidates.push(f.id);
    }
    // Reject all contributors instead of making declaration order significant.
    candidates.retain(|id| {
        uses[id.0 as usize]
            .callers
            .iter()
            .all(|c| sites[c.0 as usize] <= 2)
    });
    candidates
}

// @ref LLP 0036.002#limits-fixed-before-the-compiler-comparison — cap IR work,
// including nested expressions. A single return can contain a large tree.
fn small_helper(m: &IrModule, f: &IrFunction) -> bool {
    let small = |r| {
        let record = m.record(r);
        record.ownership == OwnershipKind::Copy && record.size <= 16
    };
    !f.export_abi
        && !f.is_pub
        && f.facets.no_gc
        && !f.facets.may_gc
        && !f.facets.raw
        && !f.facets.must_tail
        && f.facets.fail_sum.is_none()
        && f.requires.is_empty()
        && f.ensures.is_empty()
        && matches!(f.ret_ty, Ty::Record(r) if small(r))
        && f.locals.len() <= 48
        && f.locals.iter().all(|l| match l.ty {
            Ty::Record(r) => small(r),
            Ty::Scalar(_)
            | Ty::Slice {
                writable: false, ..
            } => true,
            _ => false,
        })
        && Budget {
            stmts: 64,
            exprs: 256,
            calls: 1,
        }
        .block(m, &f.body)
        .is_some()
}

struct Budget {
    stmts: usize,
    exprs: usize,
    calls: usize,
}

impl Budget {
    fn block(&mut self, m: &IrModule, body: &[IrStmt]) -> Option<()> {
        self.stmts = self.stmts.checked_sub(body.len())?;
        for stmt in body {
            match stmt {
                IrStmt::Let { value, .. }
                | IrStmt::Assign { value, .. }
                | IrStmt::Return {
                    value: Some(value), ..
                } => self.expr(value)?,
                IrStmt::SliceLoad { index, .. } => self.expr(index)?,
                IrStmt::If {
                    cond,
                    then_body,
                    else_body,
                    ..
                } => {
                    self.expr(cond)?;
                    self.block(m, then_body)?;
                    self.block(m, else_body)?;
                }
                IrStmt::Call { callee, args, .. } => {
                    self.calls = self.calls.checked_sub(1)?;
                    let target = m.func(*callee);
                    if !matches!(target.ret_ty, Ty::Scalar(_)) || !target.requires.is_empty() {
                        return None;
                    }
                    for (_, arg) in args {
                        self.expr(arg)?;
                    }
                }
                _ => return None,
            }
        }
        Some(())
    }

    fn expr(&mut self, expr: &PureExpr) -> Option<()> {
        use PureExpr::*;
        self.exprs = self.exprs.checked_sub(1)?;
        match expr {
            Int(..) | Float(..) | Bool(..) | Byte(..) | Local(..) | SliceLen { .. } => {}
            Cast { expr, .. } | Unary { expr, .. } | FieldGet { base: expr, .. } => {
                self.expr(expr)?
            }
            Binary { lhs, rhs, .. } => {
                self.expr(lhs)?;
                self.expr(rhs)?;
            }
            RecordLit { fields, .. } => {
                for field in fields {
                    self.expr(field)?;
                }
            }
            _ => return None,
        }
        Some(())
    }
}

// @ref LLP 0046.010#revision — leave check masks and public linkage alone.
// A name selects every direct site in this module. Prove the selected
// function cannot reach itself by traversing the reverse call graph.
pub fn emit_named_record(
    m: &IrModule, name: &str, opts: EmitOptions,
) -> Result<EmittedBundle, String> {
    let mut emitter = CEmitter::new(m, opts);
    select_named(&mut emitter, name, true)?;
    emitter.try_finish(&[])
}

// @ref LLP 0046.021#revision — retain the stricter limits for native requests.
// A native entry controls its placement through its own declaration.
pub(crate) fn apply_named(emitter: &mut CEmitter<'_>, name: &str) -> Result<(), String> {
    select_named(emitter, name, false)
}

fn select_named(emitter: &mut CEmitter<'_>, name: &str, portable: bool) -> Result<(), String> {
    if emitter.asm_bodies.contains_key(name) {
        return Err(format!("cannot apply --inline-record to assembly function {name}"));
    }
    let m = emitter.module;
    let opts = &emitter.opts;
    if m.has_errors() || !opts.static_internal || opts.header_inline || opts.guard_sums
        || opts.guard_loops || !m.externs.is_empty() || !m.imported_fns.is_empty()
        || !m.imported_roms.is_empty()
    {
        return Err("named inlining requires an ordinary standalone module".into());
    }
    let f = m.functions.iter().find(|f| f.name == name)
        .ok_or_else(|| format!("no record function {name}"))?;
    if portable && !f.requires.is_empty() && private_minimum_lengths(f) {
        record_shape(m, f)?;
    } else {
        check_record(m, f)?;
    }
    let uses = incoming(m).ok_or("cannot analyze tail calls for named inlining")?;
    let mut stack = uses[f.id.0 as usize].callers.clone();
    if !(1..=8).contains(&stack.len()) {
        return Err("named inlining requires one to eight local calls".into());
    }
    let mut seen = vec![false; uses.len()];
    while let Some(caller) = stack.pop() {
        if caller == f.id { return Err("recursive inline request".into()); }
        let i = caller.0 as usize;
        if !seen[i] {
            seen[i] = true;
            stack.extend_from_slice(&uses[i].callers);
        }
    }
    emitter.inline_records.insert(f.id);
    emitter.c.push_str("#if !defined(__clang__) && !defined(__GNUC__)\n#error Named record inlining needs always_inline support\n#endif\n");
    Ok(())
}

// @ref LLP 0046.010.000#review-revision — placement only. Call
// lowering still tests every unproved requirement before entering
// the helper. Keep the old limits for cross-module and native requests.
fn private_minimum_lengths(f: &IrFunction) -> bool {
    use laser_syntax::{BinOp, ParamMode};
    !f.export_abi && !f.is_pub && f.facets.no_gc && !f.facets.may_gc
        && !f.facets.raw && f.facets.fail_sum.is_none()
        && f.requires.iter().all(|req| {
            let PureExpr::Binary { op: BinOp::Ge, lhs, rhs, .. } = req else { return false };
            let PureExpr::SliceLen { slice, .. } = **lhs else { return false };
            let input = &f.locals[slice.0 as usize];
            f.params.contains(&slice) && input.mode == ParamMode::In
                && matches!(input.ty, Ty::Slice { elem: ScalarTy::U8 | ScalarTy::U32 | ScalarTy::U64, writable: false })
                && matches!(**rhs, PureExpr::Int(n, Ty::Scalar(ScalarTy::U32), _) if u32::try_from(n).is_ok())
        })
}

pub(super) fn check_record(m: &IrModule, f: &IrFunction) -> Result<RecordId, String> {
    if !f.requires.is_empty() {
        return Err("expected an ordinary function returning a fixed scalar record up to 64 bytes".into());
    }
    record_shape(m, f)
}

fn record_shape(m: &IrModule, f: &IrFunction) -> Result<RecordId, String> {
    let Ty::Record(id) = f.ret_ty else { return Err("expected a record return".into()); };
    let r = m.record(id);
    if !f.ensures.is_empty() || f.locals.len() > 256
        || f.facets.must_tail || r.ownership != OwnershipKind::Copy || !(1..=64).contains(&r.size)
        || !r.fields.iter().all(|field| matches!(field.ty, Ty::Scalar(t)
            if !matches!(t, ScalarTy::Usize(_) | ScalarTy::Unit)))
    {
        return Err("expected an ordinary function returning a fixed scalar record up to 64 bytes".into());
    }
    Ok(id)
}
