//! Laser v2 Pilot — Checked Reference Interpreter & `< 50 ms` Property-Based Falsifier.
//!
//! Pilot ALWAYS forces EVERY bounds check, arithmetic overflow check, division check,
//! `requires:` precondition, `invariant`, and `ensures:` postcondition ON (ignoring
//! `unchecked = true` annotations from `laser-verify`). It is Arm 3 of Laser's 3-arm
//! differential parity gate (`Native -O3` == `Native ASan/UBSan` == `Pilot`) and runs
//! fast seeded PBT falsification before proving.
//!
//! @ref LLP 0011.000#8-phase-1-hand-off-checklist — Pilot checked oracle & PBT falsifier

mod eval_pure;

use std::collections::BTreeMap;

use laser_ir::*;

pub use eval_pure::{falsify_scalar_fn, FalsifyCounterexample};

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

enum Flow {
    Next,
    Return(Val),
    Give(Val),
    Fail(Val),
    Break,
    Continue,
}

pub struct PilotState<'a> {
    module: &'a IrModule,
    /// Optional multi-module set (`ProgramIr.modules`) for cross-module `__modcall_*` execution.
    program_modules: Option<&'a [IrModule]>,
    fuel_left: u64,
    /// Optional Lean `Oracle` trace recorder (`I <int>` / `B 0|1` lines matching `Semantics.lean`
    /// opaque loads, opaque branches, and havocked post-states for `--eval-trace` 4th-arm parity!).
    trace: Option<Vec<String>>,
}

/// Mutable view alias provenance (`derived_local -> (root_local, byte/elem offset, len)`).
type ViewAliasMap = BTreeMap<LocalId, (LocalId, usize, usize)>;

impl<'a> PilotState<'a> {
    pub fn new(module: &'a IrModule, fuel_budget: u64) -> Self {
        Self {
            module,
            program_modules: None,
            fuel_left: fuel_budget,
            trace: None,
        }
    }

    pub fn new_program(module: &'a IrModule, modules: &'a [IrModule], fuel_budget: u64) -> Self {
        Self {
            module,
            program_modules: Some(modules),
            fuel_left: fuel_budget,
            trace: None,
        }
    }

    /// Execute `fn_name` while recording an `Oracle` trace (`I <int>` / `B 0|1` lines) that
    /// `laser-lean-check --eval-trace` replays to assert 4th-arm parity on real slice/container/branch
    /// programs (`LLP 0019.000 §1.1 Stage 5.0c`).
    pub fn eval_fn_with_trace(&mut self, fn_name: &str, args: &mut [Val]) -> (ExecOutcome, String) {
        self.trace = Some(Vec::new());
        let out = self.eval_fn(fn_name, args);
        let lines = self.trace.take().unwrap_or_default();
        (out, lines.join("\n"))
    }

    fn record_int(&mut self, v: i128) {
        if let Some(t) = &mut self.trace {
            t.push(format!("I {v}"));
        }
    }

    fn record_bool(&mut self, b: bool) {
        if let Some(t) = &mut self.trace {
            t.push(if b { "B 1".into() } else { "B 0".into() });
        }
    }

    fn cond_is_opaque_in_check_ir(c: &PureExpr) -> bool {
        match c {
            PureExpr::Bool(_, _) => false,
            PureExpr::Unary { op: laser_syntax::UnaryOp::Not, expr, .. } => {
                Self::cond_is_opaque_in_check_ir(expr)
            }
            PureExpr::Binary {
                op: laser_syntax::BinOp::And | laser_syntax::BinOp::Or,
                lhs,
                rhs,
                ..
            } => Self::cond_is_opaque_in_check_ir(lhs) || Self::cond_is_opaque_in_check_ir(rhs),
            PureExpr::Binary {
                op:
                    laser_syntax::BinOp::Le
                    | laser_syntax::BinOp::Lt
                    | laser_syntax::BinOp::Ge
                    | laser_syntax::BinOp::Gt
                    | laser_syntax::BinOp::Eq
                    | laser_syntax::BinOp::Ne,
                lhs,
                rhs,
                ..
            } => {
                !lhs.ty().is_int() || !rhs.ty().is_int()
            }
            _ => true,
        }
    }

    fn record_cond_trace(&mut self, cond: &PureExpr, f: &IrFunction, env: &[Val]) -> Result<bool, PilotTrap> {
        match cond {
            PureExpr::Unary { op: laser_syntax::UnaryOp::Not, expr, .. } => {
                Ok(!self.record_cond_trace(expr, f, env)?)
            }
            PureExpr::Binary { op: laser_syntax::BinOp::And, lhs, rhs, .. } => {
                let l = self.record_cond_trace(lhs, f, env)?;
                if !l {
                    return Ok(false);
                }
                self.record_cond_trace(rhs, f, env)
            }
            PureExpr::Binary { op: laser_syntax::BinOp::Or, lhs, rhs, .. } => {
                let l = self.record_cond_trace(lhs, f, env)?;
                if l {
                    return Ok(true);
                }
                self.record_cond_trace(rhs, f, env)
            }
            PureExpr::Binary {
                op:
                    laser_syntax::BinOp::Le
                    | laser_syntax::BinOp::Lt
                    | laser_syntax::BinOp::Ge
                    | laser_syntax::BinOp::Gt
                    | laser_syntax::BinOp::Eq
                    | laser_syntax::BinOp::Ne,
                lhs,
                rhs,
                ..
            } => {
                let lv = self.eval_pure(lhs, f, env, None)?;
                let rv = self.eval_pure(rhs, f, env, None)?;
                let res = matches!(self.eval_pure(cond, f, env, None)?, Val::Bool(true));
                // In `witness.rs`, `FieldGet` or float operands become `(opaque ty)` in `CheckIr`!
                // Record exact operand values if either side lowers to `(opaque ...)`:
                if self.trace.is_some() {
                    let record_side = |e: &PureExpr, v: &Val, t: &mut Vec<String>| {
                        if matches!(e, PureExpr::FieldGet { .. } | PureExpr::Float(_, _, _)) {
                            match v {
                                Val::Int(n) => t.push(format!("I {n}")),
                                Val::Float(x) => t.push(format!("I {}", x.to_bits() as i128)),
                                _ => t.push("I 0".into()),
                            }
                        } else if let PureExpr::Local(_, ty, _) = e {
                            if !ty.is_int() {
                                match v {
                                    Val::Float(x) => t.push(format!("I {}", x.to_bits() as i128)),
                                    _ => t.push("I 0".into()),
                                }
                            }
                        }
                    };
                    if let Some(t) = &mut self.trace {
                        // Note `Ge` / `Gt` swap `lhs` and `rhs` in `ser_cond`!
                        if matches!(
                            cond,
                            PureExpr::Binary {
                                op: laser_syntax::BinOp::Ge | laser_syntax::BinOp::Gt,
                                ..
                            }
                        ) {
                            record_side(rhs, &rv, t);
                            record_side(lhs, &lv, t);
                        } else {
                            record_side(lhs, &lv, t);
                            record_side(rhs, &rv, t);
                        }
                    }
                }
                Ok(res)
            }
            _ => {
                let res = matches!(self.eval_pure(cond, f, env, None)?, Val::Bool(true));
                if Self::cond_is_opaque_in_check_ir(cond) {
                    self.record_bool(res);
                }
                Ok(res)
            }
        }
    }

    pub fn eval_fn(&mut self, fn_name: &str, args: &mut [Val]) -> ExecOutcome {
        let Some(f) = self.module.functions.iter().find(|f| f.name == fn_name) else {
            return ExecOutcome::Trap(PilotTrap::Unsupported(format!("unknown fn `{fn_name}`")));
        };
        self.eval_fn_in_module(self.module, f.id, args)
    }

    pub(crate) fn eval_fn_id(&mut self, fn_id: FnId, args: &mut [Val]) -> ExecOutcome {
        self.eval_fn_in_module(self.module, fn_id, args)
    }

    fn eval_fn_in_module(
        &mut self,
        cur_mod: &'a IrModule,
        fn_id: FnId,
        args: &mut [Val],
    ) -> ExecOutcome {
        let prev_mod = self.module;
        self.module = cur_mod;
        let f = &cur_mod.functions[fn_id.0 as usize];
        let mut env: Vec<Val> = vec![Val::Unit; f.locals.len()];
        let mut aliases: ViewAliasMap = BTreeMap::new();
        for (i, &pid) in f.params.iter().enumerate() {
            let l = &f.locals[pid.0 as usize];
            if l.mode == laser_syntax::ParamMode::Out
                && !matches!(l.ty, Ty::Slice { .. } | Ty::SlabView(_))
            {
                env[pid.0 as usize] = self.default_val_for_ty(l.ty);
            } else if let Some(a) = args.get(i) {
                env[pid.0 as usize] = a.clone();
            }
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

        // Write back ONLY `out`/`inout` params on non-trap exits (step-terminal trap semantics,
        // `LLP 0017.000 §1.1`).
        if !matches!(res, ExecOutcome::Trap(_)) {
            for (i, &pid) in f.params.iter().enumerate() {
                let mode = f.locals[pid.0 as usize].mode;
                if matches!(mode, laser_syntax::ParamMode::InOut | laser_syntax::ParamMode::Out)
                    && i < args.len()
                {
                    args[i] = env[pid.0 as usize].clone();
                }
            }
        }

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
        self.module = prev_mod;
        res
    }

    /// Write back mutations from a derived mutable view `view_lid` into its ancestor chain in `env`.
    fn sync_view_to_root(view_lid: LocalId, env: &mut [Val], aliases: &ViewAliasMap) {
        let mut cur = view_lid;
        while let Some(&(parent, off, len)) = aliases.get(&cur) {
            let child_val = env[cur.0 as usize].clone();
            match (&mut env[parent.0 as usize], child_val) {
                (Val::Bytes(pb), Val::Bytes(cb)) if off + len <= pb.len() && cb.len() == len => {
                    pb[off..off + len].copy_from_slice(&cb);
                }
                (Val::Slice(pv), Val::Slice(cv)) if off + len <= pv.len() && cv.len() == len => {
                    for (i, item) in cv.into_iter().enumerate() {
                        pv[off + i] = item;
                    }
                }
                _ => break,
            }
            cur = parent;
        }
    }

    fn charge_fuel(&mut self) -> Result<(), PilotTrap> {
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
                    let val = self.eval_pure(value, f, env, None)?;
                    if let Val::Int(n) = &val {
                        let rhs_is_untracked_tmp = matches!(
                            value,
                            PureExpr::Local(src, _, _) if f.locals[src.0 as usize].name.starts_with("__t")
                        );
                        if (matches!(value, PureExpr::FieldGet { .. }) || rhs_is_untracked_tmp)
                            && f.locals[dst.0 as usize].ty.is_int()
                            && !f.locals[dst.0 as usize].name.starts_with("__t")
                        {
                            self.record_int(*n);
                        }
                    }
                    env[dst.0 as usize] = val;
                    if let PureExpr::Local(src, Ty::Slice { writable: true, .. }, _) = value {
                        if let Some(&alias) = aliases.get(src) {
                            aliases.insert(*dst, alias);
                        } else {
                            let slen = match &env[dst.0 as usize] {
                                Val::Bytes(b) => b.len(),
                                Val::Slice(v) => v.len(),
                                _ => 0,
                            };
                            aliases.insert(*dst, (*src, 0, slen));
                        }
                    } else {
                        aliases.remove(dst);
                    }
                }
                IrStmt::FieldAssign {
                    base,
                    field_idx,
                    value,
                    ..
                } => {
                    let v = self.eval_pure(value, f, env, None)?;
                    if let Val::Record(_, fields) = &mut env[base.0 as usize] {
                        if let Some(slot) = fields.get_mut(*field_idx as usize) {
                            *slot = v;
                        }
                    }
                }
                IrStmt::SliceLoad {
                    dst, slice, index, ..
                } => {
                    // ALWAYS check bounds regardless of `unchecked` flag!
                    let idx = self.eval_int(index, f, env)?;
                    let val = match &env[slice.0 as usize] {
                        Val::Slice(v) => {
                            if idx < 0 || (idx as usize) >= v.len() {
                                return Err(PilotTrap::Bounds {
                                    detail: format!("slice.at({idx}) out of bounds (len={})", v.len()),
                                });
                            }
                            v[idx as usize].clone()
                        }
                        Val::Bytes(b) => {
                            if idx < 0 || (idx as usize) >= b.len() {
                                return Err(PilotTrap::Bounds {
                                    detail: format!("bytes.at({idx}) out of bounds (len={})", b.len()),
                                });
                            }
                            Val::Int(b[idx as usize] as i128)
                        }
                        other => {
                            return Err(PilotTrap::Unsupported(format!("slice load on {other:?}")));
                        }
                    };
                    if let Val::Int(n) = &val {
                        let dst_name = &f.locals[dst.0 as usize].name;
                        if f.locals[dst.0 as usize].ty.is_int() && !dst_name.starts_with("__t") {
                            self.record_int(*n);
                        }
                    }
                    env[dst.0 as usize] = val;
                }
                IrStmt::SliceStore {
                    slice,
                    index,
                    value,
                    ..
                } => {
                    let idx = self.eval_int(index, f, env)?;
                    let v = self.eval_pure(value, f, env, None)?;
                    match &mut env[slice.0 as usize] {
                        Val::Slice(arr) => {
                            if idx < 0 || (idx as usize) >= arr.len() {
                                return Err(PilotTrap::Bounds {
                                    detail: format!("slice.set({idx}) out of bounds (len={})", arr.len()),
                                });
                            }
                            arr[idx as usize] = v;
                        }
                        Val::Bytes(arr) => {
                            if idx < 0 || (idx as usize) >= arr.len() {
                                return Err(PilotTrap::Bounds {
                                    detail: format!("bytes.set({idx}) out of bounds (len={})", arr.len()),
                                });
                            }
                            if let Val::Int(n) = v {
                                arr[idx as usize] = n as u8;
                            }
                        }
                        other => {
                            return Err(PilotTrap::Unsupported(format!("slice store on {other:?}")));
                        }
                    }
                    Self::sync_view_to_root(*slice, env, aliases);
                }
                IrStmt::SliceTail {
                    dst,
                    slice,
                    off,
                    writable,
                    ..
                } => {
                    let o = self.eval_int(off, f, env)?;
                    let (sub, new_len) = match &env[slice.0 as usize] {
                        Val::Bytes(b) => {
                            if o < 0 || (o as usize) > b.len() {
                                return Err(PilotTrap::Bounds {
                                    detail: format!("slice.tail({o}) out of bounds (len={})", b.len()),
                                });
                            }
                            let sl = b[o as usize..].to_vec();
                            let nl = sl.len();
                            (Val::Bytes(sl), nl)
                        }
                        Val::Slice(v) => {
                            if o < 0 || (o as usize) > v.len() {
                                return Err(PilotTrap::Bounds {
                                    detail: format!("slice.tail({o}) out of bounds (len={})", v.len()),
                                });
                            }
                            let sl = v[o as usize..].to_vec();
                            let nl = sl.len();
                            (Val::Slice(sl), nl)
                        }
                        other => return Err(PilotTrap::Unsupported(format!("slice.tail on {other:?}"))),
                    };
                    env[dst.0 as usize] = sub;
                    if *writable {
                        aliases.insert(*dst, (*slice, o as usize, new_len));
                    } else {
                        aliases.remove(dst);
                    }
                }
                IrStmt::SliceTake {
                    dst,
                    slice,
                    len,
                    writable,
                    ..
                } => {
                    let l = self.eval_int(len, f, env)?;
                    let sub = match &env[slice.0 as usize] {
                        Val::Bytes(b) => {
                            if l < 0 || (l as usize) > b.len() {
                                return Err(PilotTrap::Bounds {
                                    detail: format!("slice.take({l}) out of bounds (len={})", b.len()),
                                });
                            }
                            Val::Bytes(b[..l as usize].to_vec())
                        }
                        Val::Slice(v) => {
                            if l < 0 || (l as usize) > v.len() {
                                return Err(PilotTrap::Bounds {
                                    detail: format!("slice.take({l}) out of bounds (len={})", v.len()),
                                });
                            }
                            Val::Slice(v[..l as usize].to_vec())
                        }
                        other => return Err(PilotTrap::Unsupported(format!("slice.take on {other:?}"))),
                    };
                    env[dst.0 as usize] = sub;
                    if *writable {
                        aliases.insert(*dst, (*slice, 0, l as usize));
                    } else {
                        aliases.remove(dst);
                    }
                }
                IrStmt::FixedAsSlice {
                    dst,
                    array,
                    writable,
                    ..
                } => {
                    let v = env[array.0 as usize].clone();
                    let len = match &v {
                        Val::Bytes(b) => b.len(),
                        Val::Slice(s) => s.len(),
                        _ => 0,
                    };
                    env[dst.0 as usize] = v;
                    if *writable {
                        aliases.insert(*dst, (*array, 0, len));
                    } else {
                        aliases.remove(dst);
                    }
                }
                IrStmt::SliceEqAt {
                    dst,
                    slice,
                    index,
                    needle,
                    ..
                } => {
                    let idx = self.eval_int(index, f, env)?;
                    let eq = match &env[slice.0 as usize] {
                        Val::Bytes(b) => {
                            let end = idx.checked_add(needle.len() as i128).unwrap_or(i128::MAX);
                            if idx < 0 || end > b.len() as i128 {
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
                        _ => false,
                    };
                    env[dst.0 as usize] = Val::Bool(eq);
                }
                IrStmt::If {
                    cond,
                    then_body,
                    else_body,
                    ..
                } => {
                    let b = if self.trace.is_some() {
                        self.record_cond_trace(cond, f, env)?
                    } else {
                        matches!(self.eval_pure(cond, f, env, None)?, Val::Bool(true))
                    };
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
                    let s_val = self.eval_int(start, f, env)?;
                    let e_val = self.eval_int(end, f, env)?;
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
                    invariants,
                    body,
                    ..
                } => {
                    loop {
                        let b = if self.trace.is_some() {
                            self.record_cond_trace(cond, f, env)?
                        } else {
                            matches!(self.eval_pure(cond, f, env, None)?, Val::Bool(true))
                        };
                        if !b {
                            break;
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
                IrStmt::WithLock {
                    out_dst, body, ..
                } => match self.exec_stmts(body, f, env, aliases)? {
                    Flow::Give(v) => {
                        if let Some(d) = out_dst {
                            env[d.0 as usize] = v;
                        }
                    }
                    Flow::Next => {}
                    other => return Ok(other),
                },
                IrStmt::Match {
                    scrutinee, arms, ..
                } => {
                    let sv = self.eval_pure(scrutinee, f, env, None)?;
                    for arm in arms {
                        let matched = match (&sv, arm.variant) {
                            (_, None) => true,
                            (Val::Sum(_, tag, fields), Some(vt)) if *tag == vt => {
                                for (i, &bid) in arm.bindings.iter().enumerate() {
                                    if let Some(fv) = fields.get(i) {
                                        env[bid.0 as usize] = fv.clone();
                                    }
                                }
                                true
                            }
                            _ => false,
                        };
                        if matched {
                            let flow = self.exec_stmts(&arm.body, f, env, aliases)?;
                            if !matches!(flow, Flow::Next) {
                                return Ok(flow);
                            }
                            break;
                        }
                    }
                }
                IrStmt::SwitchInt {
                    scrutinee,
                    arms,
                    default,
                    ..
                } => {
                    let sv = self.eval_int(scrutinee, f, env)?;
                    let mut matched = false;
                    for arm in arms {
                        let is_match = arm.values.contains(&sv);
                        if arm.values.len() != 1 {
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
                    if let Some(target_name) = name.strip_prefix("__modcall_") {
                        self.charge_fuel()?;
                        let Some(mods) = self.program_modules else {
                            return Err(PilotTrap::Unsupported(format!(
                                "cross-module call `{target_name}` requires PilotState::new_program"
                            )));
                        };
                        let imp = self
                            .module
                            .imported_fns
                            .iter()
                            .find(|im| im.name == target_name)
                            .ok_or_else(|| {
                                PilotTrap::Unsupported(format!("missing imported fn `{target_name}`"))
                            })?;
                        let target_mod = mods
                            .iter()
                            .find(|m| m.name == imp.module)
                            .ok_or_else(|| {
                                PilotTrap::Unsupported(format!("missing module `{}`", imp.module))
                            })?;
                        let target_fn = target_mod
                            .functions
                            .iter()
                            .find(|tf| tf.name == target_name)
                            .ok_or_else(|| {
                                PilotTrap::Unsupported(format!(
                                    "missing fn `{target_name}` in module `{}`",
                                    imp.module
                                ))
                            })?;
                        let mut cvals = Vec::with_capacity(args.len());
                        for (_, a) in args {
                            cvals.push(self.eval_pure(a, f, env, None)?);
                        }
                        match self.eval_fn_in_module(target_mod, target_fn.id, &mut cvals) {
                            ExecOutcome::Return(rv) => {
                                for (i, (m, a)) in args.iter().enumerate() {
                                    if matches!(
                                        m,
                                        laser_syntax::ParamMode::InOut | laser_syntax::ParamMode::Out
                                    ) {
                                        if let PureExpr::Local(lid, _, _) = a {
                                            env[lid.0 as usize] = cvals[i].clone();
                                            Self::sync_view_to_root(*lid, env, aliases);
                                        }
                                    }
                                }
                                if let Some(d) = dst {
                                    env[d.0 as usize] = rv;
                                }
                            }
                            ExecOutcome::Fail(ev) => {
                                for (i, (m, a)) in args.iter().enumerate() {
                                    if matches!(
                                        m,
                                        laser_syntax::ParamMode::InOut | laser_syntax::ParamMode::Out
                                    ) {
                                        if let PureExpr::Local(lid, _, _) = a {
                                            env[lid.0 as usize] = cvals[i].clone();
                                            Self::sync_view_to_root(*lid, env, aliases);
                                        }
                                    }
                                }
                                for &lid in on_err_drops {
                                    env[lid.0 as usize] = Val::Unit;
                                }
                                return Ok(Flow::Fail(ev));
                            }
                            ExecOutcome::Trap(t) => {
                                for &lid in on_err_drops {
                                    env[lid.0 as usize] = Val::Unit;
                                }
                                return Err(t);
                            }
                        }
                    } else {
                        let mut vals = Vec::with_capacity(args.len());
                        for (_, a) in args {
                            vals.push(self.eval_pure(a, f, env, None)?);
                        }
                        let res = match (name.as_str(), vals.as_slice()) {
                            ("f64_to_bits", [Val::Float(v)]) => {
                                let bits = if v.is_nan() {
                                    0x7ff8_0000_0000_0000u64
                                } else {
                                    v.to_bits()
                                };
                                Some(Val::Int(bits as i128))
                            }
                            ("f64_from_bits", [Val::Int(b)]) => {
                                Some(Val::Float(f64::from_bits(*b as u64)))
                            }
                            ("i32_to_f64", [Val::Int(n)]) => Some(Val::Float((*n as i32) as f64)),
                            ("u32_to_f64", [Val::Int(n)]) => Some(Val::Float((*n as u32) as f64)),
                            ("f64_fmod", [Val::Float(a), Val::Float(b)]) => {
                                Some(Val::Float(*a % *b))
                            }
                            ("f64_to_js_i32", [Val::Float(d)]) => {
                                let i = if *d >= -2147483648.0 && *d <= 2147483647.0 {
                                    *d as i32
                                } else if !d.is_finite() || *d == 0.0 {
                                    0i32
                                } else {
                                    let t = d.trunc();
                                    let mut m = t % 4294967296.0;
                                    if m < 0.0 {
                                        m += 4294967296.0;
                                    }
                                    (m as u32) as i32
                                };
                                Some(Val::Int(i as i128))
                            }
                            _ => None,
                        };
                        if let (Some(d), Some(v)) = (dst, res) {
                            env[d.0 as usize] = v;
                        }
                    }
                }
                IrStmt::Call {
                    dst,
                    callee,
                    args,
                    on_err_drops,
                    ..
                } => {
                    self.charge_fuel()?;
                    let mut cvals = Vec::with_capacity(args.len());
                    for (_, a) in args {
                        cvals.push(self.eval_pure(a, f, env, None)?);
                    }
                    match self.eval_fn_id(*callee, &mut cvals) {
                        ExecOutcome::Return(rv) => {
                            // Propagate mutated `out`/`inout` args back into caller locals & view roots.
                            for (i, (m, a)) in args.iter().enumerate() {
                                if matches!(m, laser_syntax::ParamMode::InOut | laser_syntax::ParamMode::Out) {
                                    if let PureExpr::Local(lid, _, _) = a {
                                        env[lid.0 as usize] = cvals[i].clone();
                                        Self::sync_view_to_root(*lid, env, aliases);
                                        match &cvals[i] {
                                            Val::Int(n) => self.record_int(*n),
                                            Val::Bytes(b) => self.record_int(b.len() as i128),
                                            Val::Slice(s) => self.record_int(s.len() as i128),
                                            Val::Arena { items, .. } => self.record_int(items.len() as i128),
                                            Val::Pool { len, .. } => self.record_int(*len as i128),
                                            _ => {}
                                        }
                                    }
                                }
                            }
                            if let Some(d) = dst {
                                env[d.0 as usize] = rv;
                            }
                        }
                        ExecOutcome::Fail(ev) => {
                            for (i, (m, a)) in args.iter().enumerate() {
                                if matches!(m, laser_syntax::ParamMode::InOut | laser_syntax::ParamMode::Out) {
                                    if let PureExpr::Local(lid, _, _) = a {
                                        env[lid.0 as usize] = cvals[i].clone();
                                        Self::sync_view_to_root(*lid, env, aliases);
                                    }
                                }
                            }
                            for &lid in on_err_drops {
                                env[lid.0 as usize] = Val::Unit;
                            }
                            return Ok(Flow::Fail(ev));
                        }
                        ExecOutcome::Trap(t) => {
                            for &lid in on_err_drops {
                                env[lid.0 as usize] = Val::Unit;
                            }
                            return Err(t);
                        }
                    }
                }
                IrStmt::Return { value, .. } => {
                    let v = match value {
                        Some(e) => self.eval_pure(e, f, env, None)?,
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
                    ..
                } => {
                    let idx = self.eval_int(index, f, env)?;
                    let w = *width as i128;
                    let val = match &env[slice.0 as usize] {
                        Val::Bytes(b) => {
                            let end = idx.checked_add(w).unwrap_or(i128::MAX);
                            if idx < 0 || end > b.len() as i128 {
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
                    if f.locals[dst.0 as usize].ty.is_int() && !f.locals[dst.0 as usize].name.starts_with("__t") {
                        self.record_int(val);
                    }
                    env[dst.0 as usize] = Val::Int(val);
                }
                IrStmt::V128LoadU {
                    dst, slice, index, ..
                } => {
                    let idx = self.eval_int(index, f, env)?;
                    let vec16 = match &env[slice.0 as usize] {
                        Val::Bytes(b) => {
                            let end = idx.checked_add(16).unwrap_or(i128::MAX);
                            if idx < 0 || end > b.len() as i128 {
                                return Err(PilotTrap::Bounds {
                                    detail: format!(
                                        "v128_load_u({idx}) out of bounds (len={})",
                                        b.len()
                                    ),
                                });
                            }
                            let mut arr = [0u8; 16];
                            arr.copy_from_slice(&b[idx as usize..end as usize]);
                            arr
                        }
                        other => {
                            return Err(PilotTrap::Unsupported(format!(
                                "v128_load_u on {other:?}"
                            )));
                        }
                    };
                    env[dst.0 as usize] = Val::V128(vec16);
                }
                IrStmt::V128Or { dst, lhs, rhs, .. } => {
                    let lv = self.eval_pure(lhs, f, env, None)?;
                    let rv = self.eval_pure(rhs, f, env, None)?;
                    match (lv, rv) {
                        (Val::V128(a), Val::V128(b)) => {
                            let mut out = [0u8; 16];
                            for i in 0..16 {
                                out[i] = a[i] | b[i];
                            }
                            env[dst.0 as usize] = Val::V128(out);
                        }
                        _ => return Err(PilotTrap::Unsupported("v128_or type mismatch".into())),
                    }
                }
                IrStmt::V128AllAscii { dst, val, .. } => {
                    let vv = self.eval_pure(val, f, env, None)?;
                    match vv {
                        Val::V128(a) => {
                            let all = a.iter().all(|&b| b < 0x80);
                            env[dst.0 as usize] = Val::Bool(all);
                        }
                        _ => return Err(PilotTrap::Unsupported("v128_all_ascii type mismatch".into())),
                    }
                }
                IrStmt::ArenaNew {
                    dst,
                    elem,
                    budget_bytes,
                    ..
                } => {
                    let budget = self.eval_int(budget_bytes, f, env)?.max(0) as usize;
                    let (sz, _) = ty_size_align(*elem, &self.module.records);
                    env[dst.0 as usize] = Val::Arena {
                        items: Vec::new(),
                        budget_bytes: budget,
                        elem_bytes: (sz as usize).max(1),
                    };
                }
                IrStmt::ArenaPush {
                    dst, arena, value, ..
                } => {
                    let v = self.eval_pure(value, f, env, None)?;
                    let mut new_arena_len = None;
                    let ok = match &mut env[arena.0 as usize] {
                        Val::Arena {
                            items,
                            budget_bytes,
                            elem_bytes,
                        } => {
                            let next_len = items.len() + 1;
                            if next_len > (i32::MAX as usize)
                                || (*budget_bytes != 0 && next_len * *elem_bytes > *budget_bytes)
                            {
                                new_arena_len = Some(items.len() as i128);
                                false
                            } else {
                                items.push(v);
                                new_arena_len = Some(items.len() as i128);
                                true
                            }
                        }
                        _ => false,
                    };
                    if let Some(nl) = new_arena_len {
                        self.record_int(nl);
                    }
                    if let Some(d) = dst {
                        env[d.0 as usize] = Val::Bool(ok);
                    }
                }
                IrStmt::ArenaGet {
                    dst, arena, index, ..
                } => {
                    let idx = self.eval_int(index, f, env)?;
                    let v = match &env[arena.0 as usize] {
                        Val::Arena { items, .. } => {
                            if idx < 0 || (idx as usize) >= items.len() {
                                return Err(PilotTrap::Bounds {
                                    detail: format!("arena.get({idx}) out of bounds (len={})", items.len()),
                                });
                            }
                            items[idx as usize].clone()
                        }
                        _ => return Err(PilotTrap::Unsupported("arena.get on non-arena".into())),
                    };
                    if let Val::Int(n) = &v {
                        if f.locals[dst.0 as usize].ty.is_int() {
                            self.record_int(*n);
                        }
                    }
                    env[dst.0 as usize] = v;
                }
                IrStmt::ArenaSet {
                    arena,
                    index,
                    value,
                    ..
                } => {
                    let idx = self.eval_int(index, f, env)?;
                    let v = self.eval_pure(value, f, env, None)?;
                    match &mut env[arena.0 as usize] {
                        Val::Arena { items, .. } => {
                            if idx < 0 || (idx as usize) >= items.len() {
                                return Err(PilotTrap::Bounds {
                                    detail: format!("arena.set({idx}) out of bounds (len={})", items.len()),
                                });
                            }
                            items[idx as usize] = v;
                        }
                        _ => return Err(PilotTrap::Unsupported("arena.set on non-arena".into())),
                    }
                }
                IrStmt::PoolNew { dst, cap, .. } => {
                    let raw_c = self.eval_int(cap, f, env)?.max(0);
                    let c = if raw_c > i32::MAX as i128 { 0usize } else { raw_c as usize };
                    let mut free_stack = Vec::with_capacity(c);
                    for i in 0..c {
                        free_stack.push((c - 1 - i) as u32);
                    }
                    env[dst.0 as usize] = Val::Pool {
                        slots: vec![None; c],
                        gens: vec![1u32; c],
                        free_stack,
                        len: 0,
                    };
                }
                IrStmt::PoolInsert {
                    dst, pool, value, ..
                } => {
                    let v = self.eval_pure(value, f, env, None)?;
                    let h = match &mut env[pool.0 as usize] {
                        Val::Pool {
                            slots,
                            gens,
                            free_stack,
                            len,
                        } => {
                            if let Some(idx) = free_stack.pop() {
                                slots[idx as usize] = Some(v);
                                *len += 1;
                                Val::Handle {
                                    idx,
                                    generation: gens[idx as usize],
                                }
                            } else {
                                Val::Handle { idx: u32::MAX, generation: 0 }
                            }
                        }
                        _ => return Err(PilotTrap::Unsupported("pool.insert on non-pool".into())),
                    };
                    env[dst.0 as usize] = h;
                }
                IrStmt::PoolGet {
                    dst, pool, handle, ..
                } => {
                    let hv = self.eval_pure(handle, f, env, None)?;
                    let Val::Handle { idx, generation } = hv else {
                        return Err(PilotTrap::Bounds {
                            detail: "pool.get invalid handle".into(),
                        });
                    };
                    let v = match &env[pool.0 as usize] {
                        Val::Pool { slots, gens, .. } => {
                            if (idx as usize) >= slots.len() || gens[idx as usize] != generation {
                                return Err(PilotTrap::Bounds {
                                    detail: format!("pool.get stale handle ({idx}, gen={generation})"),
                                });
                            }
                            match &slots[idx as usize] {
                                Some(val) => val.clone(),
                                None => {
                                    return Err(PilotTrap::Bounds {
                                        detail: format!("pool.get freed slot ({idx})"),
                                    });
                                }
                            }
                        }
                        _ => return Err(PilotTrap::Unsupported("pool.get on non-pool".into())),
                    };
                    if let Val::Int(n) = &v {
                        if f.locals[dst.0 as usize].ty.is_int() {
                            self.record_int(*n);
                        }
                    }
                    env[dst.0 as usize] = v;
                }
                IrStmt::PoolUpdate {
                    pool,
                    handle,
                    value,
                    ..
                } => {
                    let hv = self.eval_pure(handle, f, env, None)?;
                    let v = self.eval_pure(value, f, env, None)?;
                    let Val::Handle { idx, generation } = hv else {
                        return Err(PilotTrap::Bounds {
                            detail: "pool.update invalid handle".into(),
                        });
                    };
                    match &mut env[pool.0 as usize] {
                        Val::Pool { slots, gens, .. } => {
                            if (idx as usize) >= slots.len()
                                || gens[idx as usize] != generation
                                || slots[idx as usize].is_none()
                            {
                                return Err(PilotTrap::Bounds {
                                    detail: format!("pool.update stale handle ({idx}, gen={generation})"),
                                });
                            }
                            slots[idx as usize] = Some(v);
                        }
                        _ => return Err(PilotTrap::Unsupported("pool.update on non-pool".into())),
                    }
                }
                IrStmt::PoolRemove {
                    dst, pool, handle, ..
                } => {
                    let hv = self.eval_pure(handle, f, env, None)?;
                    let ok = match (hv, &mut env[pool.0 as usize]) {
                        (
                            Val::Handle { idx, generation },
                            Val::Pool {
                                slots,
                                gens,
                                free_stack,
                                len,
                            },
                        ) => {
                            if (idx as usize) < slots.len()
                                && gens[idx as usize] == generation
                                && slots[idx as usize].is_some()
                            {
                                slots[idx as usize] = None;
                                gens[idx as usize] = gens[idx as usize].wrapping_add(1).max(1);
                                free_stack.push(idx);
                                *len -= 1;
                                true
                            } else {
                                false
                            }
                        }
                        _ => false,
                    };
                    if let Some(d) = dst {
                        env[d.0 as usize] = Val::Bool(ok);
                    }
                }
                IrStmt::PoolIsLive {
                    dst, pool, handle, ..
                } => {
                    let hv = self.eval_pure(handle, f, env, None)?;
                    let live = match (hv, &env[pool.0 as usize]) {
                        (Val::Handle { idx, generation }, Val::Pool { slots, gens, .. }) => {
                            (idx as usize) < slots.len()
                                && gens[idx as usize] == generation
                                && slots[idx as usize].is_some()
                        }
                        _ => false,
                    };
                    env[dst.0 as usize] = Val::Bool(live);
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

    fn default_val_for_ty(&self, ty: Ty) -> Val {
        match ty {
            Ty::Scalar(ScalarTy::Bool) => Val::Bool(false),
            Ty::Scalar(ScalarTy::F32 | ScalarTy::F64) => Val::Float(0.0),
            Ty::Scalar(ScalarTy::Unit) => Val::Unit,
            Ty::Scalar(_) => Val::Int(0),
            Ty::Record(rid) => {
                let r = self.module.record(rid);
                Val::Record(
                    rid,
                    r.fields.iter().map(|f| self.default_val_for_ty(f.ty)).collect(),
                )
            }
            Ty::FixedArray { elem, len } => {
                if elem == ScalarTy::U8 {
                    Val::Bytes(vec![0u8; len as usize])
                } else {
                    Val::Slice(vec![self.default_val_for_ty(Ty::Scalar(elem)); len as usize])
                }
            }
            _ => Val::Unit,
        }
    }

    fn eval_int(&self, expr: &PureExpr, f: &IrFunction, env: &[Val]) -> Result<i128, PilotTrap> {
        match self.eval_pure(expr, f, env, None)? {
            Val::Int(n) => Ok(n),
            other => Err(PilotTrap::Unsupported(format!("expected int, got {other:?}"))),
        }
    }

    fn eval_pure(
        &self,
        expr: &PureExpr,
        f: &IrFunction,
        env: &[Val],
        result_val: Option<&Val>,
    ) -> Result<Val, PilotTrap> {
        eval_pure::eval_pure_expr(self.module, expr, f, env, result_val)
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
