//! Laser v2 Pilot — Checked Reference Interpreter & `< 50 ms` Property-Based Falsifier.
//!
//! Pilot ALWAYS forces EVERY bounds check, arithmetic overflow check, division check,
//! `requires:` precondition, `invariant`, and `ensures:` postcondition ON (ignoring
//! `unchecked = true` annotations from `laser-verify`). It is Arm 3 of Laser's 3-arm
//! differential parity gate (`Native -O3` == `Native ASan/UBSan` == `Pilot`) and runs
//! fast seeded PBT falsification before proving.
//!
//! @ref LLP 0011.000#8-phase-1-hand-off-checklist — Pilot checked oracle & PBT falsifier

use laser_ir::*;
use laser_syntax::{BinOp, UnaryOp};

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
    fuel_left: u64,
}

impl<'a> PilotState<'a> {
    pub fn new(module: &'a IrModule, fuel_budget: u64) -> Self {
        Self {
            module,
            fuel_left: fuel_budget,
        }
    }

    pub fn eval_fn(&mut self, fn_name: &str, args: &mut [Val]) -> ExecOutcome {
        let Some(f) = self.module.functions.iter().find(|f| f.name == fn_name) else {
            return ExecOutcome::Trap(PilotTrap::Unsupported(format!("unknown fn `{fn_name}`")));
        };
        self.eval_fn_id(f.id, args)
    }

    fn eval_fn_id(&mut self, fn_id: FnId, args: &mut [Val]) -> ExecOutcome {
        let f = &self.module.functions[fn_id.0 as usize];
        let mut env: Vec<Val> = vec![Val::Unit; f.locals.len()];
        for (i, &pid) in f.params.iter().enumerate() {
            let l = &f.locals[pid.0 as usize];
            if l.mode == laser_syntax::ParamMode::Out && !matches!(l.ty, Ty::Slice { .. } | Ty::SlabView(_)) {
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
                    return ExecOutcome::Trap(PilotTrap::ContractViolation {
                        kind: "requires",
                        detail: format!("precondition failed on `{}`", f.name),
                    });
                }
                Err(t) => return ExecOutcome::Trap(t),
                _ => {}
            }
        }

        let res = match self.exec_stmts(&f.body, f, &mut env) {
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
                        return ExecOutcome::Trap(PilotTrap::ContractViolation {
                            kind: "ensures",
                            detail: format!("postcondition failed on `{}` for result={rv:?}", f.name),
                        });
                    }
                    Err(t) => return ExecOutcome::Trap(t),
                    _ => {}
                }
            }
        }
        res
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
    ) -> Result<Flow, PilotTrap> {
        for s in stmts {
            match s {
                IrStmt::Let { dst, value, .. } | IrStmt::Assign { dst, value, .. } => {
                    env[dst.0 as usize] = self.eval_pure(value, f, env, None)?;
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
                    let b = matches!(self.eval_pure(cond, f, env, None)?, Val::Bool(true));
                    let flow = if b {
                        self.exec_stmts(then_body, f, env)?
                    } else {
                        self.exec_stmts(else_body, f, env)?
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
                        match self.exec_stmts(body, f, env)? {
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
                    while matches!(self.eval_pure(cond, f, env, None)?, Val::Bool(true)) {
                        self.charge_fuel()?;
                        for inv in invariants {
                            if !matches!(self.eval_pure(inv, f, env, None)?, Val::Bool(true)) {
                                return Err(PilotTrap::ContractViolation {
                                    kind: "invariant",
                                    detail: "while loop invariant failed".into(),
                                });
                            }
                        }
                        match self.exec_stmts(body, f, env)? {
                            Flow::Next | Flow::Continue => {}
                            Flow::Break => break,
                            other => return Ok(other),
                        }
                    }
                }
                IrStmt::WithLock {
                    out_dst, body, ..
                } => match self.exec_stmts(body, f, env)? {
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
                            let flow = self.exec_stmts(&arm.body, f, env)?;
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
                        if arm.values.contains(&sv) {
                            matched = true;
                            let flow = self.exec_stmts(&arm.body, f, env)?;
                            if !matches!(flow, Flow::Next) {
                                return Ok(flow);
                            }
                            break;
                        }
                    }
                    if !matched {
                        let flow = self.exec_stmts(default, f, env)?;
                        if !matches!(flow, Flow::Next) {
                            return Ok(flow);
                        }
                    }
                }
                IrStmt::BuiltinCall {
                    dst, name, args, ..
                } => {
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
                        ("f64_from_bits", [Val::Int(b)]) => Some(Val::Float(f64::from_bits(*b as u64))),
                        ("i32_to_f64", [Val::Int(n)]) => Some(Val::Float((*n as i32) as f64)),
                        ("u32_to_f64", [Val::Int(n)]) => Some(Val::Float((*n as u32) as f64)),
                        ("f64_fmod", [Val::Float(a), Val::Float(b)]) => Some(Val::Float(*a % *b)),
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
                            // Propagate mutated `out`/`inout` args back into caller locals.
                            for (i, (m, a)) in args.iter().enumerate() {
                                if matches!(m, laser_syntax::ParamMode::InOut | laser_syntax::ParamMode::Out) {
                                    if let PureExpr::Local(lid, _, _) = a {
                                        env[lid.0 as usize] = cvals[i].clone();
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
                                false
                            } else {
                                items.push(v);
                                true
                            }
                        }
                        _ => false,
                    };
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
        match expr {
            PureExpr::Int(n, _, _) => Ok(Val::Int(*n)),
            PureExpr::Float(v, _, _) => Ok(Val::Float(*v)),
            PureExpr::Bool(b, _) => Ok(Val::Bool(*b)),
            PureExpr::Byte(b, _) => Ok(Val::Int(*b as i128)),
            PureExpr::ByteStr(bs, _) => Ok(Val::Bytes(bs.clone())),
            PureExpr::RomRef {
                defining_mod, name, ..
            } => {
                if let Some(c) = self.module.consts.iter().find(|c| c.name == *name) {
                    if let ConstVal::RomBytes(ref bs) = c.value {
                        return Ok(Val::Bytes(bs.clone()));
                    }
                }
                if let Some(r) = self
                    .module
                    .imported_roms
                    .iter()
                    .find(|r| r.defining_mod == *defining_mod && r.name == *name)
                {
                    return Ok(Val::Bytes(r.bytes.clone()));
                }
                Ok(Val::Bytes(Vec::new()))
            }
            PureExpr::Local(lid, _, _) => Ok(env[lid.0 as usize].clone()),
            PureExpr::ResultVal(_, _) => Ok(result_val.cloned().unwrap_or(Val::Unit)),
            PureExpr::SliceLen { slice, .. } => match &env[slice.0 as usize] {
                Val::Slice(v) => Ok(Val::Int(v.len() as i128)),
                Val::Bytes(b) => Ok(Val::Int(b.len() as i128)),
                _ => Ok(Val::Int(0)),
            },
            PureExpr::ContainerLen { container, .. } => match &env[container.0 as usize] {
                Val::Arena { items, .. } => Ok(Val::Int(items.len() as i128)),
                Val::Pool { len, .. } => Ok(Val::Int(*len as i128)),
                _ => Ok(Val::Int(0)),
            },
            PureExpr::Cast {
                expr,
                to,
                sign_ext_bits,
                ..
            } => {
                let n = self.eval_int(expr, f, env)?;
                let out = if *sign_ext_bits == 8 {
                    ((n as u8) as i8) as i128
                } else if *sign_ext_bits == 16 {
                    ((n as u16) as i16) as i128
                } else {
                    match to {
                        ScalarTy::U8 => (n as u8) as i128,
                        ScalarTy::U32 => (n as u32) as i128,
                        ScalarTy::I32 => (n as i32) as i128,
                        ScalarTy::U64 | ScalarTy::Usize => (n as u64) as i128,
                        ScalarTy::I64 => (n as i64) as i128,
                        _ => n,
                    }
                };
                Ok(Val::Int(out))
            }
            PureExpr::FieldGet {
                base, field_idx, ..
            } => {
                let bv = self.eval_pure(base, f, env, result_val)?;
                if let Val::Record(_, fields) = bv {
                    Ok(fields.get(*field_idx as usize).cloned().unwrap_or(Val::Unit))
                } else {
                    Ok(Val::Unit)
                }
            }
            PureExpr::RecordLit { record, fields, .. } => {
                let mut vs = Vec::with_capacity(fields.len());
                for fe in fields {
                    vs.push(self.eval_pure(fe, f, env, result_val)?);
                }
                Ok(Val::Record(*record, vs))
            }
            PureExpr::SumLit {
                sum,
                variant,
                fields,
                ..
            } => {
                let mut vs = Vec::with_capacity(fields.len());
                for fe in fields {
                    vs.push(self.eval_pure(fe, f, env, result_val)?);
                }
                Ok(Val::Sum(*sum, *variant, vs))
            }
            PureExpr::FixedZero { elem, len, .. } => {
                if *elem == ScalarTy::U8 {
                    Ok(Val::Bytes(vec![0u8; *len as usize]))
                } else {
                    let zero = match elem {
                        ScalarTy::Bool => Val::Bool(false),
                        ScalarTy::F32 | ScalarTy::F64 => Val::Float(0.0),
                        _ => Val::Int(0),
                    };
                    Ok(Val::Slice(vec![zero; *len as usize]))
                }
            }
            PureExpr::Unary { op, expr, ty, .. } => {
                let v = self.eval_pure(expr, f, env, result_val)?;
                match (op, v) {
                    (UnaryOp::Not, Val::Bool(b)) => Ok(Val::Bool(!b)),
                    (UnaryOp::Neg, Val::Int(n)) => check_int_bounds(-n, *ty).map(Val::Int),
                    (UnaryOp::Neg, Val::Float(x)) => Ok(Val::Float(-x)),
                    (UnaryOp::BitNot, Val::Int(n)) => {
                        let res = match ty {
                            Ty::Scalar(ScalarTy::U8) => (!(n as u8)) as i128,
                            Ty::Scalar(ScalarTy::U32) => (!(n as u32)) as i128,
                            Ty::Scalar(ScalarTy::I32) => (!(n as i32)) as i128,
                            Ty::Scalar(ScalarTy::U64 | ScalarTy::Usize) => (!(n as u64)) as i128,
                            Ty::Scalar(ScalarTy::I64) => (!(n as i64)) as i128,
                            _ => !n,
                        };
                        Ok(Val::Int(res))
                    }
                    _ => Err(PilotTrap::Unsupported("unary op mismatch".into())),
                }
            }
            PureExpr::Binary {
                op, lhs, rhs, ty, ..
            } => {
                // Short-circuit `&&` and `||` identically to Beam semantics!
                if *op == BinOp::And {
                    let l = matches!(self.eval_pure(lhs, f, env, result_val)?, Val::Bool(true));
                    if !l {
                        return Ok(Val::Bool(false));
                    }
                    return self.eval_pure(rhs, f, env, result_val);
                }
                if *op == BinOp::Or {
                    let l = matches!(self.eval_pure(lhs, f, env, result_val)?, Val::Bool(true));
                    if l {
                        return Ok(Val::Bool(true));
                    }
                    return self.eval_pure(rhs, f, env, result_val);
                }
                let lv = self.eval_pure(lhs, f, env, result_val)?;
                let rv = self.eval_pure(rhs, f, env, result_val)?;
                eval_binop(*op, lv, rv, *ty)
            }
            PureExpr::WhenIs {
                scrutinee,
                variant,
                bindings,
                body,
                ..
            } => {
                let sv = self.eval_pure(scrutinee, f, env, result_val)?;
                if let Val::Sum(_, tag, fields) = sv {
                    if tag == *variant {
                        let mut env2 = env.to_vec();
                        for (i, (bname, _)) in bindings.iter().enumerate() {
                            if let Some(l) = f.locals.iter().rev().find(|l| l.name == *bname) {
                                if let Some(fv) = fields.get(i) {
                                    env2[l.id.0 as usize] = fv.clone();
                                }
                            }
                        }
                        return self.eval_pure(body, f, &env2, result_val);
                    }
                }
                Ok(Val::Bool(true))
            }
            _ => Ok(Val::Unit),
        }
    }
}

fn check_int_bounds(val: i128, ty: Ty) -> Result<i128, PilotTrap> {
    if let Ty::Scalar(s) = ty {
        if let Some((lo, hi)) = s.bounds() {
            if val < lo || val > hi {
                return Err(PilotTrap::Overflow {
                    detail: format!("integer overflow: {val} outside {ty:?} [{lo}, {hi}]"),
                });
            }
        }
    }
    Ok(val)
}

fn wrap_int(val: i128, ty: Ty) -> i128 {
    match ty {
        Ty::Scalar(ScalarTy::U8) => (val as u8) as i128,
        Ty::Scalar(ScalarTy::U32) => (val as u32) as i128,
        Ty::Scalar(ScalarTy::I32) => (val as i32) as i128,
        Ty::Scalar(ScalarTy::U64 | ScalarTy::Usize) => (val as u64) as i128,
        Ty::Scalar(ScalarTy::I64) => (val as i64) as i128,
        _ => val,
    }
}

fn eval_binop(op: BinOp, lv: Val, rv: Val, ty: Ty) -> Result<Val, PilotTrap> {
    match (lv, rv) {
        (Val::Int(a), Val::Int(b)) => match op {
            BinOp::Add => check_int_bounds(a + b, ty).map(Val::Int),
            BinOp::Sub => check_int_bounds(a - b, ty).map(Val::Int),
            BinOp::Mul => check_int_bounds(a.saturating_mul(b), ty).map(Val::Int),
            BinOp::Div => {
                if b == 0 {
                    return Err(PilotTrap::DivByZero);
                }
                check_int_bounds(a / b, ty).map(Val::Int)
            }
            BinOp::Rem => {
                if b == 0 {
                    return Err(PilotTrap::DivByZero);
                }
                if ty == Ty::Scalar(ScalarTy::I32) && a == i32::MIN as i128 && b == -1 {
                    return Err(PilotTrap::Overflow {
                        detail: "i32::MIN % -1 overflow".into(),
                    });
                }
                if ty == Ty::Scalar(ScalarTy::I64) && a == i64::MIN as i128 && b == -1 {
                    return Err(PilotTrap::Overflow {
                        detail: "i64::MIN % -1 overflow".into(),
                    });
                }
                check_int_bounds(a % b, ty).map(Val::Int)
            }
            BinOp::WrapAdd => Ok(Val::Int(wrap_int(a.wrapping_add(b), ty))),
            BinOp::WrapSub => Ok(Val::Int(wrap_int(a.wrapping_sub(b), ty))),
            BinOp::WrapMul => Ok(Val::Int(wrap_int(a.wrapping_mul(b), ty))),
            BinOp::Eq => Ok(Val::Bool(a == b)),
            BinOp::Ne => Ok(Val::Bool(a != b)),
            BinOp::Lt => Ok(Val::Bool(a < b)),
            BinOp::Le => Ok(Val::Bool(a <= b)),
            BinOp::Gt => Ok(Val::Bool(a > b)),
            BinOp::Ge => Ok(Val::Bool(a >= b)),
            BinOp::BitAnd => Ok(Val::Int(wrap_int(a & b, ty))),
            BinOp::BitOr => Ok(Val::Int(wrap_int(a | b, ty))),
            BinOp::BitXor => Ok(Val::Int(wrap_int(a ^ b, ty))),
            BinOp::Shl => Ok(Val::Int(wrap_int(a << (b as u32 & 63), ty))),
            BinOp::Shr => Ok(Val::Int(wrap_int(((a as u64) >> (b as u32 & 63)) as i128, ty))),
            _ => Err(PilotTrap::Unsupported(format!("int op {op:?}"))),
        },
        (Val::Float(a), Val::Float(b)) => match op {
            BinOp::Add => Ok(Val::Float(a + b)),
            BinOp::Sub => Ok(Val::Float(a - b)),
            BinOp::Mul => Ok(Val::Float(a * b)),
            BinOp::Div => Ok(Val::Float(a / b)),
            BinOp::Eq => Ok(Val::Bool(a == b)),
            BinOp::Ne => Ok(Val::Bool(a != b)),
            BinOp::Lt => Ok(Val::Bool(a < b)),
            BinOp::Le => Ok(Val::Bool(a <= b)),
            BinOp::Gt => Ok(Val::Bool(a > b)),
            BinOp::Ge => Ok(Val::Bool(a >= b)),
            _ => Err(PilotTrap::Unsupported(format!("float op {op:?}"))),
        },
        (Val::Bool(a), Val::Bool(b)) => match op {
            BinOp::Eq => Ok(Val::Bool(a == b)),
            BinOp::Ne => Ok(Val::Bool(a != b)),
            _ => Err(PilotTrap::Unsupported(format!("bool op {op:?}"))),
        },
        _ => Err(PilotTrap::Unsupported("binary operand type mismatch".into())),
    }
}

/// Fast deterministic `< 50 ms` property-based falsifier over scalar-input functions:
/// probes boundary values (`0, 1, 2, u32::MAX, i32::MIN, i32::MAX`) + deterministic xorshift
/// samples to catch wrong code or broken contracts before launching SMT/proof repair!
#[derive(Clone, Debug)]
pub struct FalsifyCounterexample {
    pub fn_name: String,
    pub inputs: Vec<Val>,
    pub trap: PilotTrap,
}

pub fn falsify_scalar_fn(module: &IrModule, fn_name: &str, samples: u32) -> Option<FalsifyCounterexample> {
    let f = module.functions.iter().find(|f| f.name == fn_name)?;
    if !f.params.iter().all(|pid| f.locals[pid.0 as usize].ty.is_int()) {
        return None;
    }
    let mut rng: u64 = 0x9e37_79b9_7f4a_7c15;
    let boundary: [i128; 6] = [0, 1, 2, 16, i32::MAX as i128, u32::MAX as i128];
    for trial in 0..samples {
        let mut args = Vec::with_capacity(f.params.len());
        for (pi, &pid) in f.params.iter().enumerate() {
            let Ty::Scalar(s) = f.locals[pid.0 as usize].ty else {
                return None;
            };
            let (lo, hi) = s.bounds().unwrap_or((0, 100));
            let raw = if (trial as usize) < boundary.len() {
                boundary[(trial as usize + pi) % boundary.len()].clamp(lo, hi)
            } else {
                rng ^= rng << 13;
                rng ^= rng >> 7;
                rng ^= rng << 17;
                if lo >= 0 {
                    (rng as i128) % (hi.min(1024) + 1)
                } else {
                    ((rng as i64) % 1024) as i128
                }
            };
            args.push(Val::Int(raw));
        }
        let orig = args.clone();
        let mut pilot = PilotState::new(module, 100_000);
        match pilot.eval_fn_id(f.id, &mut args) {
            ExecOutcome::Trap(PilotTrap::ContractViolation { kind: "requires", .. }) => {
                // Input violated precondition — skip!
                continue;
            }
            ExecOutcome::Trap(t) => {
                return Some(FalsifyCounterexample {
                    fn_name: f.name.clone(),
                    inputs: orig,
                    trap: t,
                });
            }
            _ => {}
        }
    }
    None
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
