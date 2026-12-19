//! Laser v2 Pilot — Checked Reference Interpreter & `< 50 ms` Property-Based Falsifier.
//!
//! Pilot ALWAYS forces EVERY bounds check, arithmetic overflow check, division check,
//! `requires:` precondition, `invariant`, and `ensures:` postcondition ON (ignoring
//! `unchecked = true` annotations from `laser-verify`). It is Arm 3 of Laser's 3-arm
//! differential parity gate (`Native -O3` == `Native ASan/UBSan` == `Pilot`) and runs
//! fast seeded PBT falsification before proving.
//!
//! @ref LLP 0011.000#8-phase-1-hand-off-checklist — Pilot checked oracle & PBT falsifier

pub mod region;
mod eval_builtins;
mod eval_pure;
mod exec_containers;
mod slice_views;
mod trace_sched;
use slice_views::SliceRef;
pub use slice_views::SliceView;

use std::collections::BTreeMap;

use laser_ir::*;

pub use eval_pure::{falsify_scalar_fn, FalsifyCounterexample};
pub use trace_sched::{PilotTraceFnSpec, PilotTraceSchedule};

#[derive(Clone, Debug, PartialEq)]
pub enum Val {
    Unit,
    Bool(bool),
    Int(i128),
    Float(f64),
    Record(RecordId, Vec<Val>),
    Sum(SumId, u32, Vec<Val>),
    Slice(Vec<Val>),
    Bytes(Vec<u8>),
    /// Internal shared backing for checked slices.
    View(SliceView),
    /// Tier-2 `Arena[T]` model (`items`, `budget_bytes`, `elem_bytes`).
    Arena {
        items: Vec<Val>,
        budget_bytes: usize,
        elem_bytes: usize,
    },
    /// Tier-2 generational `Pool[T]` model (`slots: Option<Val>`, `gens`, `free_stack`).
    Pool {
        slots: Vec<Option<Val>>,
        gens: Vec<u32>,
        free_stack: Vec<u32>,
        len: u32,
    },
    /// Tier-2 generational handle `(idx, generation)`.
    Handle { idx: u32, generation: u32 },
    /// Portable 128-bit SIMD vector (`v128` / `u8x16`).
    V128([u8; 16]),
    V256([u8; 32]),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PilotTrap {
    Bounds { detail: String },
    Overflow { detail: String },
    DivByZero,
    ContractViolation { kind: &'static str, detail: String },
    FuelExhausted,
    Unsupported(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExecOutcome {
    Return(Val),
    Fail(Val),
    Trap(PilotTrap),
}

pub(crate) enum Flow {
    Next,
    Return(Val),
    Give(Val),
    Fail(Val),
    Break,
    Continue,
}

pub struct PilotState<'a> {
    pub(crate) module: &'a IrModule,
    /// Optional multi-module set (`ProgramIr.modules`) for cross-module `__modcall_*` execution.
    pub(crate) program_modules: Option<&'a [IrModule]>,
    fuel_left: u64,
    #[cfg(test)]
    binding: Option<Box<slice_views::bindings::Replay>>,
    // @ref LLP 0046.044.004#proposal — present only in a private caller replay.
    region_calls: Option<Box<region::trial::Calls>>,
    /// Optional Lean `Oracle` trace recorder (`I <int>` / `B 0|1` lines matching `Semantics.lean`
    /// opaque loads, opaque branches, and havocked post-states for `--eval-trace` 4th-arm parity!).
    pub(crate) trace: Option<Vec<String>>,
    /// Optional `witness.rs`-computed tracked-variable schedule (`LLP 0020.000 §1.3`).
    pub(crate) trace_schedule: Option<PilotTraceSchedule>,
    /// Intrinsic `SiteId` of the last trapping check (when available), for Oracle B SiteId parity!
    pub(crate) last_trap_site: Option<u32>,
}

// @ref LLP 0043.014#execution-and-proof — a window points to its
// immediate parent. Only the final edge can project a record field.
#[derive(Clone, Copy)]
pub(crate) struct ViewParent {
    parent: LocalId,
    field: Option<u32>,
    offset: usize,
    len: usize,
}
pub(crate) type ViewAliasMap = BTreeMap<LocalId, ViewParent>;

impl<'a> PilotState<'a> {
    pub fn new(module: &'a IrModule, fuel_budget: u64) -> Self {
        Self {
            module,
            program_modules: None,
            fuel_left: fuel_budget,
            #[cfg(test)]
            binding: None,
            region_calls: None,
            trace: None,
            trace_schedule: None,
            last_trap_site: None,
        }
    }

    pub fn new_program(module: &'a IrModule, modules: &'a [IrModule], fuel_budget: u64) -> Self {
        Self {
            module,
            program_modules: Some(modules),
            fuel_left: fuel_budget,
            #[cfg(test)]
            binding: None,
            region_calls: None,
            trace: None,
            trace_schedule: None,
            last_trap_site: None,
        }
    }

    /// Execute `fn_name` while recording an `Oracle` trace (`I <int>` / `B 0|1` lines) that
    /// `laser-lean-check --eval-trace` replays to assert 4th-arm parity on real slice/container/branch
    /// programs (`LLP 0019.000 §1.1 Stage 5.0c`).
    pub fn eval_fn_with_trace(&mut self, fn_name: &str, args: &mut [Val]) -> (ExecOutcome, String) {
        self.trace = Some(Vec::new());
        self.last_trap_site = None;
        let out = self.eval_fn(fn_name, args);
        let lines = self.trace.take().unwrap_or_default();
        (out, lines.join("\n"))
    }

    /// Execute `fn_name` driven by `witness.rs`'s exact `VarMap` trace schedule (`LLP 0020.000 §1.3`).
    /// Returns `(ExecOutcome, trace_text, last_trap_site_id)`.
    pub fn eval_fn_with_schedule(
        &mut self,
        fn_name: &str,
        args: &mut [Val],
        schedule: PilotTraceSchedule,
    ) -> (ExecOutcome, String, Option<u32>) {
        self.trace_schedule = Some(schedule);
        self.trace = Some(Vec::new());
        self.last_trap_site = None;
        let out = self.eval_fn(fn_name, args);
        let lines = self.trace.take().unwrap_or_default();
        self.trace_schedule = None;
        (out, lines.join("\n"), self.last_trap_site)
    }

    pub fn last_trap_site(&self) -> Option<u32> {
        self.last_trap_site
    }

    pub(crate) fn record_int(&mut self, v: i128) {
        if let Some(t) = &mut self.trace {
            t.push(format!("I {v}"));
        }
    }

    pub(crate) fn record_bool(&mut self, b: bool) {
        if let Some(t) = &mut self.trace {
            t.push(if b { "B 1".into() } else { "B 0".into() });
        }
    }

    pub fn eval_fn(&mut self, fn_name: &str, args: &mut [Val]) -> ExecOutcome {
        let Some(f) = self.module.functions.iter().find(|f| f.name == fn_name) else {
            return ExecOutcome::Trap(PilotTrap::Unsupported(format!("unknown fn `{fn_name}`")));
        };
        // @ref LLP 0046.040.002.000#review-revision — a public
        // invocation has no calling branch to establish validation.
        if !f.validated.is_empty() {
            return ExecOutcome::Trap(PilotTrap::Unsupported(format!(
                "validated helper `{fn_name}` needs a checked K caller"
            )));
        }
        self.eval_owned(f.id, args)
    }

    fn eval_owned(&mut self, id: FnId, args: &mut [Val]) -> ExecOutcome {
        let mut outcome = self.eval_fn_in_module(self.module, id, args);
        for arg in args {
            arg.make_owned();
        }
        if let ExecOutcome::Return(v) | ExecOutcome::Fail(v) = &mut outcome {
            v.make_owned();
        }
        outcome
    }

    pub(crate) fn eval_fn_id(&mut self, fn_id: FnId, args: &mut [Val]) -> ExecOutcome {
        self.eval_fn_in_module(self.module, fn_id, args)
    }

    pub(crate) fn eval_fn_in_module(
        &mut self,
        cur_mod: &'a IrModule,
        fn_id: FnId,
        args: &mut [Val],
    ) -> ExecOutcome {
        self.run_frame(cur_mod, fn_id, args, &[])
    }

    // @ref LLP 0041#pilot-test-costs — the caller is suspended while
    // these whole locals occupy their parameter slots. A trap unwinds
    // the entire chain. The public entry always uses private copies.
    fn run_frame(
        &mut self,
        cur_mod: &'a IrModule,
        fn_id: FnId,
        args: &mut [Val],
        borrowed: &[(usize, LocalId)],
    ) -> ExecOutcome {
        let prev_mod = self.module;
        self.module = cur_mod;
        let f = &cur_mod.functions[fn_id.0 as usize];
        let mut env: Vec<Val> = vec![Val::Unit; f.locals.len()];
        let mut aliases: ViewAliasMap = BTreeMap::new();
        #[cfg(test)]
        if let Some(binding) = &mut self.binding {
            binding.perturb(f, args);
        }
        for (i, &pid) in f.params.iter().enumerate() {
            let l = &f.locals[pid.0 as usize];
            if l.mode == laser_syntax::ParamMode::Out
                && !matches!(l.ty, Ty::Slice { .. } | Ty::SlabView(_) | Ty::RowEdit(_))
            {
                env[pid.0 as usize] = eval_pure::default_val_for_ty(self.module, l.ty);
            } else if borrowed.iter().any(|&(slot, _)| slot == i) {
                env[pid.0 as usize] = std::mem::replace(&mut args[i], Val::Unit);
            } else if let Some(a) = args.get(i) {
                env[pid.0 as usize] = a.clone();
            }
        }

        // @ref LLP 0046.045.002#revision-after-panel-review — observe
        // actual parameters before the first read, only in unit trials.
        #[cfg(test)]
        if let Some(binding) = &mut self.binding {
            binding.visit(f, &env);
        }

        // Check every `requires:` precondition unconditionally!
        for req in &f.requires {
            match self.eval_pure(req, f, &env, None) {
                Ok(Val::Bool(true)) => {}
                Ok(Val::Bool(false)) => {
                    self.module = prev_mod;
                    return ExecOutcome::Trap(PilotTrap::ContractViolation {
                        kind: "requires",
                        detail: format!("precondition failed on `{}`", f.name),
                    });
                }
                Err(t) => {
                    self.module = prev_mod;
                    return ExecOutcome::Trap(t);
                }
                _ => {}
            }
        }

        let res = match self.exec_stmts(&f.body, f, &mut env, &mut aliases) {
            Ok(Flow::Return(v)) => ExecOutcome::Return(v),
            Ok(Flow::Fail(v)) => ExecOutcome::Fail(v),
            Ok(Flow::Next) => ExecOutcome::Return(Val::Unit),
            Ok(_) => ExecOutcome::Return(Val::Unit),
            Err(t) => ExecOutcome::Trap(t),
        };

        // Check every `ensures:` postcondition unconditionally on normal returns!
        if let ExecOutcome::Return(ref rv) = res {
            for ens in &f.ensures {
                match self.eval_pure(ens, f, &env, Some(rv)) {
                    Ok(Val::Bool(true)) => {}
                    Ok(Val::Bool(false)) => {
                        self.module = prev_mod;
                        return ExecOutcome::Trap(PilotTrap::ContractViolation {
                            kind: "ensures",
                            detail: format!("postcondition failed on `{}` for result={rv:?}", f.name),
                        });
                    }
                    Err(t) => {
                        self.module = prev_mod;
                        return ExecOutcome::Trap(t);
                    }
                    _ => {}
                }
            }
        }
        // Postcondition failure also counts as a trap. Delay all
        // writeback until the postconditions have succeeded.
        if !matches!(res, ExecOutcome::Trap(_)) {
            for (i, &pid) in f.params.iter().enumerate() {
                let mode = f.locals[pid.0 as usize].mode;
                if i < args.len()
                    && (matches!(
                        mode,
                        laser_syntax::ParamMode::InOut | laser_syntax::ParamMode::Out
                    ) || borrowed.iter().any(|&(slot, _)| slot == i))
                {
                    args[i] = std::mem::replace(&mut env[pid.0 as usize], Val::Unit);
                }
            }
        }
        self.module = prev_mod;
        res
    }

    pub(crate) fn charge_fuel(&mut self) -> Result<(), PilotTrap> {
        if self.fuel_left == 0 {
            return Err(PilotTrap::FuelExhausted);
        }
        self.fuel_left -= 1;
        Ok(())
    }

    fn exec_stmts(
        &mut self,
        stmts: &[IrStmt],
        f: &IrFunction,
        env: &mut [Val],
        aliases: &mut ViewAliasMap,
    ) -> Result<Flow, PilotTrap> {
        for s in stmts {
            match s {
                IrStmt::Let { dst, value, .. } | IrStmt::Assign { dst, value, .. } => {
                    if let PureExpr::Local(id, Ty::Slice { .. }, _) = value {
                        env[id.0 as usize].share();
                    }
                    let tracked_dst = self.is_tracked_local(f, *dst);
                    let tracked_len_dst = self.is_tracked_len(f, *dst);
                    let val = if self.trace.is_some()
                        && (tracked_dst || trace_sched::expr_has_trap_site(value))
                    {
                        self.eval_pure_traced(value, f, env)?
                    } else {
                        self.eval_pure(value, f, env, None)?
                    };
                    // Match `witness_stmt.rs`: when `dst` is a tracked len_var assigned from a
                    // non-Local/non-ROM/non-ByteStr/non-FixedZero or untracked Local, `witness_stmt.rs`
                    // emits `(havoc ((dlv lo hi)))` -> record its resulting length!
                    if self.trace.is_some() && !tracked_dst && tracked_len_dst {
                        let emits_havoc = match value {
                            PureExpr::RomRef { .. }
                            | PureExpr::ByteStr(_, _)
                            | PureExpr::FixedZero { .. } => false,
                            PureExpr::Local(src, _, _) => !self.is_tracked_len(f, *src),
                            _ => true,
                        };
                        if emits_havoc {
                            let n = match &val {
                                Val::View(v) => v.len() as i128,
                                Val::Bytes(b) => b.len() as i128,
                                Val::Slice(v) => v.len() as i128,
                                Val::Arena { items, .. } => items.len() as i128,
                                Val::Pool { len, .. } => *len as i128,
                                _ => 0,
                            };
                            self.record_int(n);
                        }
                    }
                    if let Some(log) = self.region_calls.as_mut() {
                        let src = match value {
                            PureExpr::Local(src, Ty::Slice { .. }, _) => Some(*src),
                            _ => None,
                        };
                        log.project(*dst, src, 0);
                    }
                    env[dst.0 as usize] = val;
                    if let PureExpr::Local(src, Ty::Slice { writable: true, .. }, _) = value {
                        if let Some(&alias) = aliases.get(src) {
                            aliases.insert(*dst, alias);
                        } else {
                            let slen = match &env[dst.0 as usize] {
                                Val::View(v) => v.len(),
                                Val::Bytes(b) => b.len(),
                                Val::Slice(v) => v.len(),
                                _ => 0,
                            };
                            aliases.insert(
                                *dst,
                                ViewParent {
                                    parent: *src,
                                    field: None,
                                    offset: 0,
                                    len: slen,
                                },
                            );
                        }
                    } else {
                        aliases.remove(dst);
                    }
                }
                IrStmt::FieldAssign {
                    base,
                    field_idx,
                    nested,
                    value,
                    ..
                } => {
                    let v = if self.trace.is_some() && trace_sched::expr_has_trap_site(value) {
                        self.eval_pure_traced(value, f, env)?
                    } else {
                        self.eval_pure(value, f, env, None)?
                    };
                    let mut slot = &mut env[base.0 as usize];
                    for &index in std::iter::once(field_idx).chain(nested.iter().map(|(_, i)| i)) {
                        let Val::Record(_, fields) = slot else {
                            return Err(PilotTrap::Unsupported(
                                "field assignment requires a record".into(),
                            ));
                        };
                        slot = fields
                            .get_mut(index as usize)
                            .ok_or_else(|| PilotTrap::Unsupported("invalid field path".into()))?;
                    }
                    *slot = v;
                }
                IrStmt::SliceLoad {
                    dst,
                    slice,
                    index,
                    site_id,
                    ..
                } => {
                    // ALWAYS check bounds regardless of `unchecked` flag!
                    let idx = self.eval_int_traced(index, f, env)?;
                    let val = match env[slice.0 as usize].slice() {
                        Some(SliceRef::Values(v)) => {
                            if idx < 0 || idx >= v.len() as i128 {
                                self.last_trap_site = Some(*site_id);
                                return Err(PilotTrap::Bounds {
                                    detail: format!("slice.at({idx}) out of bounds (len={})", v.len()),
                                });
                            }
                            let mut item = v[idx as usize].clone();
                            // @ref LLP 0043.025.003#across-a-call — translate a
                            // loaded copy directly from its original module.
                            if let Val::View(view) = &env[slice.0 as usize]
                                && let Some((home, row)) = view.row_origin
                            {
                                let origin = self.program_modules.and_then(|ms| ms.get(home))
                                    .ok_or_else(|| PilotTrap::Unsupported("missing row origin".into()))?;
                                eval_builtins::cross_record(
                                    &mut item, origin, Ty::Record(row),
                                    self.module, f.locals[dst.0 as usize].ty,
                                )?;
                            }
                            item
                        }
                        Some(SliceRef::Bytes(b)) => {
                            if idx < 0 || idx >= b.len() as i128 {
                                self.last_trap_site = Some(*site_id);
                                return Err(PilotTrap::Bounds {
                                    detail: format!("bytes.at({idx}) out of bounds (len={})", b.len()),
                                });
                            }
                            Val::Int(b[idx as usize] as i128)
                        }
                        None => {
                            return Err(PilotTrap::Unsupported("slice load on a non-slice".into()));
                        }
                    };
                    if self.is_tracked_local(f, *dst) {
                        if let Val::Int(n) = &val {
                            self.record_int(*n);
                        }
                    }
                    env[dst.0 as usize] = val;
                }
                IrStmt::SliceStore {
                    slice,
                    index,
                    value,
                    site_id,
                    ..
                } => {
                    let idx = self.eval_int_traced(index, f, env)?;
                    env[slice.0 as usize].make_owned();
                    match &env[slice.0 as usize] {
                        Val::Slice(arr) if idx < 0 || idx >= arr.len() as i128 => {
                            self.last_trap_site = Some(*site_id);
                            return Err(PilotTrap::Bounds {
                                detail: format!("slice.set({idx}) out of bounds (len={})", arr.len()),
                            });
                        }
                        Val::Bytes(arr) if idx < 0 || idx >= arr.len() as i128 => {
                            self.last_trap_site = Some(*site_id);
                            return Err(PilotTrap::Bounds {
                                detail: format!("bytes.set({idx}) out of bounds (len={})", arr.len()),
                            });
                        }
                        Val::Slice(_) | Val::Bytes(_) => {}
                        other => {
                            return Err(PilotTrap::Unsupported(format!("slice store on {other:?}")));
                        }
                    }
                    let v = if self.trace.is_some() && trace_sched::expr_has_trap_site(value) {
                        self.eval_pure_traced(value, f, env)?
                    } else {
                        self.eval_pure(value, f, env, None)?
                    };
                    match &mut env[slice.0 as usize] {
                        Val::Slice(arr) => arr[idx as usize] = v,
                        Val::Bytes(arr) => {
                            if let Val::Int(n) = v {
                                arr[idx as usize] = n as u8;
                            }
                        }
                        _ => unreachable!(),
                    }
                    slice_views::writeback(*slice, f, env, aliases, Some(idx as usize))?;
                }
                IrStmt::SliceTail {
                    dst,
                    slice,
                    off,
                    writable,
                    site_id,
                    ..
                }
                | IrStmt::SliceTake {
                    dst,
                    slice,
                    len: off,
                    writable,
                    site_id,
                    ..
                } => {
                    let at = self.eval_int_traced(off, f, env)?;
                    let tail = matches!(s, IrStmt::SliceTail { .. });
                    let value = env[slice.0 as usize].window(at, tail).map_err(|t| {
                        self.last_trap_site = Some(*site_id);
                        t
                    })?;
                    if let Some(log) = self.region_calls.as_mut() {
                        log.project(*dst, Some(*slice), if tail { at as usize } else { 0 });
                    }
                    if *writable {
                        let len = value.slice().unwrap().len();
                        aliases.insert(
                            *dst,
                            ViewParent {
                                parent: *slice,
                                field: None,
                                offset: if tail { at as usize } else { 0 },
                                len,
                            },
                        );
                    } else {
                        aliases.remove(dst);
                    }
                    env[dst.0 as usize] = value;
                }
                IrStmt::ArenaAsSlice {
                    dst,
                    arena,
                    writable,
                    ..
                } => {
                    if let Some(log) = self.region_calls.as_mut() {
                        log.project(*dst, None, 0);
                    }
                    let bytes = env[arena.0 as usize].arena_bytes()?;
                    let len = bytes.len();
                    if self.is_tracked_len(f, *dst) && !self.is_tracked_len(f, *arena) {
                        self.record_int(len as i128);
                    }
                    env[dst.0 as usize] = Val::Bytes(bytes);
                    if *writable {
                        aliases.insert(
                            *dst,
                            ViewParent {
                                parent: *arena,
                                field: None,
                                offset: 0,
                                len,
                            },
                        );
                    } else {
                        aliases.remove(dst);
                    }
                }
                IrStmt::FixedAsSlice {
                    dst,
                    array,
                    field,
                    writable,
                    ..
                } => {
                    if let Some(log) = self.region_calls.as_mut() {
                        log.project(*dst, None, 0);
                    }
                    let invalid =
                        || PilotTrap::Unsupported("invalid fixed array projection".into());
                    let len = s
                        .fixed_view_len(&f.locals, &self.module.records)
                        .ok_or_else(invalid)? as usize;
                    let value = slice_views::project(&mut env[array.0 as usize], *field)?;
                    if value.slice().is_none_or(|v| v.len() != len) {
                        return Err(invalid());
                    }
                    // @ref LLP 0043.025.011#after-review — row edits cross
                    // modules as owned buffers. A previous shared loan may
                    // still have a snapshot. Only writeback updates the root.
                    value.share();
                    let mut view = value.clone();
                    if *writable && matches!(f.locals[dst.0 as usize].ty, Ty::RowEdit(_)) {
                        view.make_owned();
                    }
                    env[dst.0 as usize] = view;
                    if *writable {
                        aliases.insert(
                            *dst,
                            ViewParent {
                                parent: *array,
                                field: *field,
                                offset: 0,
                                len,
                            },
                        );
                    } else {
                        aliases.remove(dst);
                    }
                }
                IrStmt::SliceEqAt {
                    dst,
                    slice,
                    index,
                    needle,
                    site_id,
                    ..
                } => {
                    let idx = self.eval_int_traced(index, f, env)?;
                    let eq = match env[slice.0 as usize].bytes() {
                        Some(b) => {
                            let end = idx.checked_add(needle.len() as i128).unwrap_or(i128::MAX);
                            if idx < 0 || end > b.len() as i128 {
                                self.last_trap_site = Some(*site_id);
                                return Err(PilotTrap::Bounds {
                                    detail: format!(
                                        "slice.eq_at({idx}, len={}) out of bounds (slice len={})",
                                        needle.len(),
                                        b.len()
                                    ),
                                });
                            }
                            &b[idx as usize..end as usize] == needle.as_slice()
                        }
                        _ => return Err(PilotTrap::Unsupported("eq_at requires bytes".into())),
                    };
                    env[dst.0 as usize] = Val::Bool(eq);
                }
                IrStmt::If {
                    cond,
                    then_body,
                    else_body,
                    ..
                } => {
                    let b = self.eval_cond_traced(cond, f, env)?;
                    let flow = if b {
                        self.exec_stmts(then_body, f, env, aliases)?
                    } else {
                        self.exec_stmts(else_body, f, env, aliases)?
                    };
                    if !matches!(flow, Flow::Next) {
                        return Ok(flow);
                    }
                }
                IrStmt::ForCounted {
                    iv,
                    start,
                    end,
                    invariants,
                    body,
                    ..
                } => {
                    let s_val = self.eval_int_traced(start, f, env)?;
                    let e_val = self.eval_int_traced(end, f, env)?;
                    let mut i = s_val;
                    while i < e_val {
                        self.charge_fuel()?;
                        env[iv.0 as usize] = Val::Int(i);
                        for inv in invariants {
                            if !matches!(self.eval_pure(inv, f, env, None)?, Val::Bool(true)) {
                                return Err(PilotTrap::ContractViolation {
                                    kind: "invariant",
                                    detail: format!("loop invariant failed at i={i}"),
                                });
                            }
                        }
                        match self.exec_stmts(body, f, env, aliases)? {
                            Flow::Next | Flow::Continue => {}
                            Flow::Break => break,
                            other => return Ok(other),
                        }
                        i += 1;
                    }
                }
                IrStmt::While {
                    cond,
                    guard_len,
                    invariants,
                    body,
                    ..
                } => {
                    // @ref LLP 0041#invariants-on-dynamic-loops — evaluate
                    // dynamic reads once and skip the check on a false guard.
                    let (guard, body) = body.split_at(*guard_len);
                    loop {
                        let b = self.eval_cond_traced(cond, f, env)?;
                        if !b {
                            break;
                        }
                        if !guard.is_empty() {
                            match self.exec_stmts(guard, f, env, aliases)? {
                                Flow::Next => {}
                                Flow::Break => break,
                                other => return Ok(other),
                            }
                        }
                        self.charge_fuel()?;
                        for inv in invariants {
                            if !matches!(self.eval_pure(inv, f, env, None)?, Val::Bool(true)) {
                                return Err(PilotTrap::ContractViolation {
                                    kind: "invariant",
                                    detail: "while loop invariant failed".into(),
                                });
                            }
                        }
                        match self.exec_stmts(body, f, env, aliases)? {
                            Flow::Next | Flow::Continue => {}
                            Flow::Break => break,
                            other => return Ok(other),
                        }
                    }
                }
                IrStmt::WithLock { binding, init_call, out_dst, body, .. } => {
                    // @ref LLP 0043.043.000#explicit-root — the lexical
                    // binding receives the projected value before use.
                    if let Some(init) = init_call.as_deref()
                        && matches!(f.locals[binding.0 as usize].ty, Ty::Slice { .. })
                    {
                        let flow = self.exec_stmts(std::slice::from_ref(init), f, env, aliases)?;
                        if !matches!(flow, Flow::Next) {
                            return Ok(flow);
                        }
                    }
                    match self.exec_stmts(body, f, env, aliases)? {
                        Flow::Give(v) => {
                            if let Some(d) = out_dst {
                                env[d.0 as usize] = v;
                            }
                        }
                        Flow::Next => {}
                        other => return Ok(other),
                    }
                }
                IrStmt::Match {
                    scrutinee,
                    sum,
                    arms,
                    ..
                } => {
                    // @ref LLP 0043.012#second-revision — same invalid-tag trap as
                    // the C switch, and one oracle choice per tested arm.
                    let sv = if self.trace.is_some() && trace_sched::expr_has_trap_site(scrutinee) {
                        self.eval_pure_traced(scrutinee, f, env)?
                    } else {
                        self.eval_pure(scrutinee, f, env, None)?
                    };
                    let invalid = || PilotTrap::ContractViolation {
                        kind: "match",
                        detail: "invalid sum value or missing case".into(),
                    };
                    let Val::Sum(id, tag, fields) = sv else {
                        return Err(invalid());
                    };
                    // Beam module-local IDs can be renumbered across an import.
                    if self.module.closed_calls && id != *sum {
                        return Err(invalid());
                    }
                    let arm = arms
                        .iter()
                        .find(|arm| {
                            let matched = arm.variant.is_none_or(|expected| expected == tag);
                            self.record_bool(matched);
                            matched
                        })
                        .ok_or_else(invalid)?;
                    if arm.variant.is_some() {
                        let variant = self
                            .module
                            .sum(*sum)
                            .variants
                            .get(tag as usize)
                            .ok_or_else(invalid)?;
                        if fields.len() != variant.fields.len() || arm.bindings.len() > fields.len()
                        {
                            return Err(invalid());
                        }
                    }
                    for (&bid, field) in arm.bindings.iter().zip(fields) {
                        let slot = env.get_mut(bid.0 as usize).ok_or_else(invalid)?;
                        if self.trace.is_some() && self.is_tracked_local(f, bid) {
                            self.record_int(Self::val_to_trace_int(&field));
                        }
                        *slot = field;
                    }
                    let flow = self.exec_stmts(&arm.body, f, env, aliases)?;
                    if !matches!(flow, Flow::Next) {
                        return Ok(flow);
                    }
                }
                IrStmt::SwitchInt {
                    scrutinee,
                    arms,
                    default,
                    ..
                } => {
                    let scrut_has_sites = trace_sched::expr_has_trap_site(scrutinee);
                    let sv = if self.trace.is_some() && scrut_has_sites {
                        match self.eval_pure_traced(scrutinee, f, env)? {
                            Val::Int(n) => n,
                            other => return Err(PilotTrap::Unsupported(format!("expected int, got {other:?}"))),
                        }
                    } else {
                        self.eval_int(scrutinee, f, env)?
                    };
                    let mut matched = false;
                    for arm in arms {
                        let is_match = arm.values.contains(&sv);
                        if !scrut_has_sites && arm.values.len() == 1 {
                            // `witness_stmt.rs` emits `(eq <ser_cexpr(scrutinee)> (lit val ty))`!
                            if self.trace.is_some() {
                                let _ = self.eval_pure_traced(scrutinee, f, env)?;
                            }
                        } else {
                            self.record_bool(is_match);
                        }
                        if is_match {
                            matched = true;
                            let flow = self.exec_stmts(&arm.body, f, env, aliases)?;
                            if !matches!(flow, Flow::Next) {
                                return Ok(flow);
                            }
                            break;
                        }
                    }
                    if !matched {
                        let flow = self.exec_stmts(default, f, env, aliases)?;
                        if !matches!(flow, Flow::Next) {
                            return Ok(flow);
                        }
                    }
                }
                IrStmt::BuiltinCall {
                    dst,
                    name,
                    args,
                    on_err_drops,
                    ..
                } => {
                    if let (Some(log), Some(id)) = (&mut self.region_calls, dst) {
                        log.project(*id, None, 0);
                    }
                    let flow = self.exec_builtin_call(
                        dst,
                        name,
                        args,
                        on_err_drops,
                        f,
                        env,
                        aliases,
                    )?;
                    if !matches!(flow, Flow::Next) {
                        return Ok(flow);
                    }
                }
                IrStmt::Call {
                    dst,
                    callee,
                    args,
                    on_err_drops,
                    site_id,
                    ..
                } => {
                    if let (Some(log), Some(id)) = (&mut self.region_calls, dst) {
                        log.project(*id, None, 0);
                    }
                    let flow = self.exec_user_call(
                        dst,
                        *callee,
                        args,
                        on_err_drops,
                        *site_id,
                        f,
                        env,
                        aliases,
                    )?;
                    if !matches!(flow, Flow::Next) {
                        return Ok(flow);
                    }
                }
                IrStmt::Return { value, .. } => {
                    let v = match value {
                        Some(PureExpr::Local(id, Ty::Slice { .. }, span))
                            if self.trace.is_some() && f.returns_window() =>
                        {
                            let len = PureExpr::SliceLen { slice: *id, span: *span };
                            self.eval_pure_traced(&len, f, env)?;
                            env[id.0 as usize].clone()
                        }
                        Some(PureExpr::RecordLit { record, fields, .. })
                            if self.trace.is_some() && self.trace_schedule.as_ref()
                                .and_then(|s| s.get(&f.id)?.record_result) == Some(*record) =>
                        {
                            let [field] = fields.as_slice() else {
                                return Err(PilotTrap::Unsupported("mismatched result schedule".into()));
                            };
                            Val::Record(*record, vec![self.eval_pure_traced(field, f, env)?])
                        }
                        Some(e) => self.eval_pure_traced(e, f, env)?,
                        None => Val::Unit,
                    };
                    return Ok(Flow::Return(v));
                }
                IrStmt::Give { value, .. } => {
                    return Ok(Flow::Give(self.eval_pure(value, f, env, None)?));
                }
                IrStmt::Fail { value, .. } => {
                    return Ok(Flow::Fail(self.eval_pure(value, f, env, None)?));
                }
                IrStmt::SliceReadLe {
                    dst,
                    slice,
                    index,
                    width,
                    signed,
                    site_id,
                    ..
                } => {
                    let idx = self.eval_int_traced(index, f, env)?;
                    let w = *width as i128;
                    let val = match env[slice.0 as usize].bytes() {
                        Some(b) => {
                            let end = idx.checked_add(w).unwrap_or(i128::MAX);
                            if idx < 0 || end > b.len() as i128 {
                                self.last_trap_site = Some(*site_id);
                                return Err(PilotTrap::Bounds {
                                    detail: format!(
                                        "slice.read_le({idx}, w={width}) out of bounds (len={})",
                                        b.len()
                                    ),
                                });
                            }
                            let s = &b[idx as usize..end as usize];
                            match (*width, *signed) {
                                (2, false) => u16::from_le_bytes([s[0], s[1]]) as i128,
                                (2, true) => i16::from_le_bytes([s[0], s[1]]) as i128,
                                (4, false) => u32::from_le_bytes([s[0], s[1], s[2], s[3]]) as i128,
                                (4, true) => i32::from_le_bytes([s[0], s[1], s[2], s[3]]) as i128,
                                (8, false) => u64::from_le_bytes([
                                    s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7],
                                ]) as i128,
                                _ => 0,
                            }
                        }
                        other => {
                            return Err(PilotTrap::Unsupported(format!(
                                "slice.read_le on {other:?}"
                            )));
                        }
                    };
                    if self.is_tracked_local(f, *dst) {
                        self.record_int(val);
                    }
                    env[dst.0 as usize] = Val::Int(val);
                }
                IrStmt::V128LoadU { .. }
                | IrStmt::V128Or { .. }
                | IrStmt::V128AllAscii { .. }
                | IrStmt::ArenaNew { .. }
                | IrStmt::ArenaPush { .. }
                | IrStmt::ArenaPop { .. } | IrStmt::ArenaClear { .. }
                | IrStmt::ArenaFill { .. }
                | IrStmt::ArenaGet { .. }
                | IrStmt::ArenaSet { .. }
                | IrStmt::PoolNew { .. }
                | IrStmt::PoolInsert { .. }
                | IrStmt::PoolGet { .. }
                | IrStmt::PoolUpdate { .. }
                | IrStmt::PoolRemove { .. }
                | IrStmt::PoolIsLive { .. } => {
                    let _ = self.exec_container_or_simd_stmt(s, f, env)?;
                }
                IrStmt::DropLocal { local, .. } => {
                    env[local.0 as usize] = Val::Unit;
                }
                IrStmt::Break(_) => return Ok(Flow::Break),
                IrStmt::Continue(_) => return Ok(Flow::Continue),
                _ => {}
            }
        }
        Ok(Flow::Next)
    }

    pub(crate) fn eval_int(&mut self, expr: &PureExpr, f: &IrFunction, env: &[Val]) -> Result<i128, PilotTrap> {
        match self.eval_pure(expr, f, env, None)? {
            Val::Int(n) => Ok(n),
            other => Err(PilotTrap::Unsupported(format!("expected int, got {other:?}"))),
        }
    }

    pub(crate) fn eval_int_traced(
        &mut self,
        expr: &PureExpr,
        f: &IrFunction,
        env: &[Val],
    ) -> Result<i128, PilotTrap> {
        match self.eval_pure_traced(expr, f, env)? {
            Val::Int(n) => Ok(n),
            other => Err(PilotTrap::Unsupported(format!("expected int, got {other:?}"))),
        }
    }

    pub(crate) fn eval_pure(
        &mut self,
        expr: &PureExpr,
        f: &IrFunction,
        env: &[Val],
        result_val: Option<&Val>,
    ) -> Result<Val, PilotTrap> {
        let mut trap_site = None;
        let res = eval_pure::eval_pure_expr_with_site(
            self.module,
            expr,
            f,
            env,
            result_val,
            &mut trap_site,
        );
        if trap_site.is_some() {
            self.last_trap_site = trap_site;
        }
        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use laser_ir::elaborate_source;

    #[test]
    fn pilot_executes_slab_scan_and_catches_overflow_via_pbt_falsifier() {
        let src = r#"slab MessageRow {
  id: u64
  channel_id: u32
  score: f64
}

pub fn filter_messages(
  in slab: SlabView[MessageRow],
  in channel: u32,
  in min_score: f64,
  out out_ids: Slice[u64],
) -> u32
  facets: fuel, no_gc
  requires: out_ids.len >= slab.len
  ensures: result <= slab.len
{
  var count: u32 = 0
  for i in 0 .. slab.len {
    invariant count <= i
    let row = slab.at(i)
    if (row.channel_id == channel) && (row.score >= min_score) {
      out_ids.set(count, row.id)
      count += 1
    }
  }
  return count
}

fn buggy_add(in a: u32, in b: u32) -> u32 {
  return a + b
}
"#;
        let m = elaborate_source("pilot_test", src);
        assert!(!m.has_errors(), "{:?}", m.diagnostics);
        let rid = m.records[0].id;
        let rows = Val::Slice(vec![
            Val::Record(rid, vec![Val::Int(101), Val::Int(7), Val::Float(0.9)]),
            Val::Record(rid, vec![Val::Int(102), Val::Int(3), Val::Float(0.95)]),
            Val::Record(rid, vec![Val::Int(103), Val::Int(7), Val::Float(0.8)]),
        ]);
        let mut args = vec![
            rows,
            Val::Int(7),
            Val::Float(0.5),
            Val::Slice(vec![Val::Int(0); 3]),
        ];
        let mut pilot = PilotState::new(&m, 10_000);
        let out = pilot.eval_fn("filter_messages", &mut args);
        assert_eq!(out, ExecOutcome::Return(Val::Int(2)));
        assert_eq!(
            args[3],
            Val::Slice(vec![Val::Int(101), Val::Int(103), Val::Int(0)])
        );

        let cex = falsify_scalar_fn(&m, "buggy_add", 64).expect("must falsify u32 overflow");
        assert!(matches!(cex.trap, PilotTrap::Overflow { .. }));
    }
}
