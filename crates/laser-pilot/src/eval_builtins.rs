//! Builtin and user-function call execution (`IrStmt::BuiltinCall` and `IrStmt::Call`)
//! for `laser-pilot`, including pure typed builtin evaluation (`ctz*`, `v128_*`, `v256_*`, `f64_*`).
//!
//! @ref LLP 0031.000#summary — Step 16.0 laser-pilot modularization

use laser_ir::*;

use crate::{ExecOutcome, Flow, PilotState, PilotTrap, Val, ViewAliasMap};

// @ref LLP 0043.017#revised-comparison — every occurrence carries a
// module-local tag, even two identical children of a single value.
pub(super) fn cross_record(
    value: &mut Val,
    from: &IrModule,
    from_ty: Ty,
    to: &IrModule,
    to_ty: Ty,
) -> Result<(), PilotTrap> {
    if !from.closed_calls || !to.closed_calls {
        return Ok(());
    }
    let invalid = || PilotTrap::Unsupported("inconsistent imported record".into());
    // @ref LLP 0043.021#separate-decisions — translate only the private
    // argument copy, including every element retained on a false return.
    match (from_ty, to_ty) {
        // @ref LLP 0043.025.003#across-a-call — an edit carries all
        // initialized rows, including the suffix untouched by the callee.
        (Ty::RowEdit(a), Ty::RowEdit(b)) => {
            // Only an exclusive parameter or the owned buffer of a
            // direct fixed-row edit can enter here, never a shared view.
            let Val::Slice(items) = value else { return Err(invalid()) };
            check_row(from, a, to, b)?;
            // @ref LLP 0043.025.004#validation — each successful row
            // drains this stack. A failed row abandons the entire call.
            let mut todo = Vec::new();
            for item in items {
                translate_fields(item, from, Ty::Record(a), to, Ty::Record(b), &mut todo)?;
            }
            return Ok(());
        }
        (Ty::SlabView(_) | Ty::RowEdit(_), _) | (_, Ty::SlabView(_) | Ty::RowEdit(_)) => {
            return Err(invalid());
        }
        (Ty::Arena(a), Ty::Arena(b)) => {
            let Val::Arena { items, elem_bytes, .. } = value else { return Err(invalid()) };
            let x = RecordDef::resolved(&from.records, a).ok_or_else(invalid)?;
            let y = RecordDef::resolved(&to.records, b).ok_or_else(invalid)?;
            if x.origin(&from.name) != y.origin(&to.name) || x.name != y.name
                || x.size != y.size || x.align != y.align || x.size as usize != *elem_bytes
            {
                return Err(invalid());
            }
            for item in items {
                cross_record(item, from, Ty::Record(a), to, Ty::Record(b))?;
            }
            return Ok(());
        }
        (Ty::ArenaScalar(a), Ty::ArenaScalar(b)) if a == b => {
            return match value {
                Val::Arena { elem_bytes, .. } if *elem_bytes == a.size_align().0 as usize => Ok(()),
                _ => Err(invalid()),
            };
        }
        (Ty::Arena(_) | Ty::ArenaScalar(_), _) | (_, Ty::Arena(_) | Ty::ArenaScalar(_)) => {
            return Err(invalid());
        }
        (Ty::Record(_), _) | (_, Ty::Record(_)) => {}
        _ => return Ok(()),
    }
    translate_fields(value, from, from_ty, to, to_ty, &mut Vec::new())
}

fn translate_fields<'v>(
    value: &'v mut Val,
    from: &IrModule,
    from_ty: Ty,
    to: &IrModule,
    to_ty: Ty,
    todo: &mut Vec<(&'v mut Val, Ty, Ty)>,
) -> Result<(), PilotTrap> {
    let invalid = || PilotTrap::Unsupported("inconsistent imported record".into());
    let mut next = Some((value, from_ty, to_ty));
    while let Some((value, src, dst)) = next {
        let (Ty::Record(a), Ty::Record(b)) = (src, dst) else { return Err(invalid()) };
        let Val::Record(tag, fields) = value else { return Err(invalid()) };
        let x = RecordDef::resolved(&from.records, a).ok_or_else(invalid)?;
        let y = RecordDef::resolved(&to.records, b).ok_or_else(invalid)?;
        if *tag != a || x.origin(&from.name) != y.origin(&to.name)
            || x.name != y.name || x.size != y.size || x.align != y.align
            || fields.len() != x.fields.len() || x.fields.len() != y.fields.len()
        {
            return Err(invalid());
        }
        for ((u, v), item) in x.fields.iter().zip(&y.fields).zip(fields) {
            if u.name != v.name || u.offset != v.offset {
                return Err(invalid());
            }
            match (u.ty, v.ty) {
                (Ty::Record(_), Ty::Record(_)) => todo.push((item, u.ty, v.ty)),
                (Ty::Scalar(a), Ty::Scalar(b)) if a == b && match a {
                    ScalarTy::Bool => matches!(item, Val::Bool(_)),
                    ScalarTy::F32 | ScalarTy::F64 => matches!(item, Val::Float(_)),
                    _ => matches!(item, Val::Int(_)),
                } => {}
                _ => return Err(invalid()),
            }
        }
        *tag = b;
        next = todo.pop();
    }
    Ok(())
}

// Check the descriptor even for empty loans. The type checker has
// compared the declaration graph. Each accessed value checks its tags.
fn check_row(from: &IrModule, a: RecordId, to: &IrModule, b: RecordId) -> Result<(), PilotTrap> {
    let invalid = || PilotTrap::Unsupported("inconsistent imported row".into());
    let x = RecordDef::resolved(&from.records, a).ok_or_else(invalid)?;
    let y = RecordDef::resolved(&to.records, b).ok_or_else(invalid)?;
    if x.origin(&from.name) != y.origin(&to.name)
        || x.name != y.name || x.size != y.size || x.align != y.align
    {
        return Err(invalid());
    }
    Ok(())
}

/// Evaluate a pure typed `IrStmt::BuiltinCall` on already-evaluated operand values.
pub(crate) fn eval_pure_builtin(name: &str, vals: &[Val]) -> Option<Val> {
    match (name, vals) {
        ("$equal_bytes", [a, b]) => Some(Val::Bool(a.bytes()? == b.bytes()?)),
        ("popcnt32", [Val::Int(n)]) => Some(Val::Int((*n as u32).count_ones() as i128)),
        ("u8x8_popcnt", [Val::Int(n)]) => {
            let bytes = (*n as u64).to_le_bytes().map(|b| b.count_ones() as u8);
            Some(Val::Int(u64::from_le_bytes(bytes) as i128))
        }
        ("u8x8_add_wrap", [Val::Int(a), Val::Int(b)]) => {
            let mut bytes = (*a as u64).to_le_bytes();
            for (x, y) in bytes.iter_mut().zip((*b as u64).to_le_bytes()) {
                *x = x.wrapping_add(y);
            }
            Some(Val::Int(u64::from_le_bytes(bytes) as i128))
        }
        ("u8x8_sum", [Val::Int(n)]) => Some(Val::Int(
            (*n as u64).to_le_bytes().into_iter().map(i128::from).sum(),
        )),
        // @ref LLP 0049.013.000#revision — each pair widens before summing.
        ("u8x8_pair_sum" | "u16x4_pair_sum", [Val::Int(n)]) => {
            let width = if name == "u8x8_pair_sum" { 8 } else { 16 };
            let mask = (1u64 << width) - 1;
            let mut out = 0;
            for i in (0..64).step_by(2 * width) {
                let pair = (*n as u64) >> i;
                out |= ((pair & mask) + ((pair >> width) & mask)) << i;
            }
            Some(Val::Int(out as i128))
        }
        ("u16x4_add_wrap" | "u32x2_add_wrap", [Val::Int(a), Val::Int(b)]) => {
            let width = if name == "u16x4_add_wrap" { 16 } else { 32 };
            let mask = (1u64 << width) - 1;
            let mut out = 0;
            for i in (0..64).step_by(width) {
                let sum = (((*a as u64) >> i) & mask) + (((*b as u64) >> i) & mask);
                out |= (sum & mask) << i;
            }
            Some(Val::Int(out as i128))
        }
        ("u16x4_sum" | "u32x2_sum", [Val::Int(n)]) => {
            let width = if name == "u16x4_sum" { 16 } else { 32 };
            let mask = (1i128 << width) - 1;
            Some(Val::Int(
                (0..64).step_by(width).map(|i| (*n >> i) & mask).sum(),
            ))
        }
        ("popcnt64", [Val::Int(n)]) => Some(Val::Int((*n as u64).count_ones() as i128)),
        ("ctz32", [Val::Int(n)]) => Some(Val::Int((*n as u32).trailing_zeros() as i128)),
        ("ctz64", [Val::Int(n)]) => Some(Val::Int((*n as u64).trailing_zeros() as i128)),
        ("clz32", [Val::Int(n)]) => Some(Val::Int((*n as u32).leading_zeros() as i128)),
        ("clz64", [Val::Int(n)]) => Some(Val::Int((*n as u64).leading_zeros() as i128)),
        ("v128_splat_u8", [Val::Int(b)]) => Some(Val::V128([*b as u8; 16])),
        ("v128_splat_u16_le", [Val::Int(u)]) => {
            let [lo, hi] = (*u as u16).to_le_bytes();
            let mut out = [0u8; 16];
            for i in 0..8 {
                out[i * 2] = lo;
                out[i * 2 + 1] = hi;
            }
            Some(Val::V128(out))
        }
        ("v128_and", [Val::V128(a), Val::V128(b)]) => {
            let mut out = [0u8; 16];
            for i in 0..16 {
                out[i] = a[i] & b[i];
            }
            Some(Val::V128(out))
        }
        ("v128_cmpeq_u8", [Val::V128(a), Val::V128(b)]) => {
            let mut out = [0u8; 16];
            for i in 0..16 {
                out[i] = if a[i] == b[i] { 0xFF } else { 0x00 };
            }
            Some(Val::V128(out))
        }
        ("v128_cmpeq_u16_le", [Val::V128(a), Val::V128(b)]) => {
            let mut out = [0u8; 16];
            for i in 0..8 {
                let eq = a[i * 2] == b[i * 2] && a[i * 2 + 1] == b[i * 2 + 1];
                let fill = if eq { 0xFF } else { 0x00 };
                out[i * 2] = fill;
                out[i * 2 + 1] = fill;
            }
            Some(Val::V128(out))
        }
        ("v128_le_u8", [Val::V128(a), Val::V128(b)]) => {
            let mut out = [0u8; 16];
            for i in 0..16 {
                out[i] = if a[i] <= b[i] { 0xFF } else { 0x00 };
            }
            Some(Val::V128(out))
        }
        ("v128_zext_lo_u8_u16", [Val::V128(a)]) => {
            let mut out = [0u8; 16];
            for i in 0..8 {
                out[i * 2] = a[i];
                out[i * 2 + 1] = 0;
            }
            Some(Val::V128(out))
        }
        ("v128_zext_hi_u8_u16", [Val::V128(a)]) => {
            let mut out = [0u8; 16];
            for i in 0..8 {
                out[i * 2] = a[8 + i];
                out[i * 2 + 1] = 0;
            }
            Some(Val::V128(out))
        }
        ("v128_all_highbit", [Val::V128(a)]) => Some(Val::Bool(a.iter().all(|&b| (b & 0x80) != 0))),
        ("v128_first_msb_u8", [Val::V128(a)]) => {
            let idx = a.iter().position(|&b| (b & 0x80) != 0).unwrap_or(16);
            Some(Val::Int(idx as i128))
        }
        ("v128_movemask_msb", [Val::V128(a)]) => {
            let mut m = 0u32;
            for (i, &b) in a.iter().enumerate() {
                if (b & 0x80) != 0 {
                    m |= 1u32 << i;
                }
            }
            Some(Val::Int(m as i128))
        }
        ("v256_splat_u8", [Val::Int(b)]) => Some(Val::V256([*b as u8; 32])),
        ("v256_splat_u16_le", [Val::Int(u)]) => {
            let [lo, hi] = (*u as u16).to_le_bytes();
            let mut out = [0u8; 32];
            for i in 0..16 {
                out[i * 2] = lo;
                out[i * 2 + 1] = hi;
            }
            Some(Val::V256(out))
        }
        ("v256_or", [Val::V256(a), Val::V256(b)]) => {
            let mut out = [0u8; 32];
            for i in 0..32 {
                out[i] = a[i] | b[i];
            }
            Some(Val::V256(out))
        }
        ("v256_and", [Val::V256(a), Val::V256(b)]) => {
            let mut out = [0u8; 32];
            for i in 0..32 {
                out[i] = a[i] & b[i];
            }
            Some(Val::V256(out))
        }
        ("v256_cmpeq_u8", [Val::V256(a), Val::V256(b)]) => {
            let mut out = [0u8; 32];
            for i in 0..32 {
                out[i] = if a[i] == b[i] { 0xFF } else { 0x00 };
            }
            Some(Val::V256(out))
        }
        ("v256_cmpeq_u16_le", [Val::V256(a), Val::V256(b)]) => {
            let mut out = [0u8; 32];
            for i in 0..16 {
                let eq = a[i * 2] == b[i * 2] && a[i * 2 + 1] == b[i * 2 + 1];
                let fill = if eq { 0xFF } else { 0x00 };
                out[i * 2] = fill;
                out[i * 2 + 1] = fill;
            }
            Some(Val::V256(out))
        }
        ("v256_le_u8", [Val::V256(a), Val::V256(b)]) => {
            let mut out = [0u8; 32];
            for i in 0..32 {
                out[i] = if a[i] <= b[i] { 0xFF } else { 0x00 };
            }
            Some(Val::V256(out))
        }
        ("v256_all_ascii", [Val::V256(a)]) => Some(Val::Bool(a.iter().all(|&b| (b & 0x80) == 0))),
        ("v256_all_highbit", [Val::V256(a)]) => Some(Val::Bool(a.iter().all(|&b| (b & 0x80) != 0))),
        ("v256_zext_u8_u16", [Val::V128(a)]) => {
            let mut out = [0u8; 32];
            for i in 0..16 {
                out[i * 2] = a[i];
                out[i * 2 + 1] = 0;
            }
            Some(Val::V256(out))
        }
        ("v256_first_msb_u8", [Val::V256(a)]) => {
            let idx = a.iter().position(|&b| (b & 0x80) != 0).unwrap_or(32);
            Some(Val::Int(idx as i128))
        }
        ("v256_movemask_msb", [Val::V256(a)]) => {
            let mut m = 0u32;
            for (i, &b) in a.iter().enumerate() {
                if (b & 0x80) != 0 {
                    m |= 1u32 << i;
                }
            }
            Some(Val::Int(m as i128))
        }
        ("f32_to_bits", [Val::Float(v)]) => {
            let n = *v as f32;
            let bits = if n.is_nan() { 0x7fc0_0000 } else { n.to_bits() };
            Some(Val::Int(bits as i128))
        }
        ("f32_from_bits", [Val::Int(b)]) => Some(Val::Float(f64::from(f32::from_bits(*b as u32)))),
        ("f32_sqrt", [Val::Float(x)]) => Some(Val::Float(f64::from((*x as f32).sqrt()))),
        ("f64_to_bits", [Val::Float(v)]) => {
            let bits = if v.is_nan() {
                0x7ff8_0000_0000_0000u64
            } else {
                v.to_bits()
            };
            Some(Val::Int(bits as i128))
        }
        ("f64_from_bits", [Val::Int(b)]) => Some(Val::Float(f64::from_bits(*b as u64))),
        ("f64_to_f32", [Val::Float(n)]) => Some(Val::Float(f64::from(*n as f32))),
        // Pilot stores both widths in Val::Float. Restore the source width first.
        ("f32_to_f64", [Val::Float(n)]) => Some(Val::Float(f64::from(*n as f32))),
        ("i32_to_f64", [Val::Int(n)]) => Some(Val::Float((*n as i32) as f64)),
        ("u32_to_f64", [Val::Int(n)]) => Some(Val::Float((*n as u32) as f64)),
        ("i64_to_f64", [Val::Int(n)]) => Some(Val::Float((*n as i64) as f64)),
        ("f64_to_i32_sat", [Val::Float(x)]) => Some(Val::Int((*x as i32) as i128)),
        ("f64_to_i64_sat", [Val::Float(x)]) => Some(Val::Int((*x as i64) as i128)),
        ("f64_floor", [Val::Float(x)]) => Some(Val::Float(x.floor())),
        ("f64_trunc", [Val::Float(x)]) => Some(Val::Float(x.trunc())),
        ("f64_round", [Val::Float(x)]) => Some(Val::Float(x.round())),
        ("f64_sqrt", [Val::Float(x)]) => Some(Val::Float(x.sqrt())),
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
    }
}

// @ref LLP 0043.025.005#one-suspended-local — suspend one exclusive
// parameter only across a suffix whose evaluation AND translation are total.
// In particular a later length must still observe the original argument.
fn transferable(
    i: usize,
    local: LocalId,
    args: &[(laser_syntax::ParamMode, PureExpr)],
    caller: &IrFunction,
    import: &ImportedFnMeta,
    callee: &IrFunction,
) -> bool {
    use laser_syntax::ParamMode::{In, InOut};
    let source = &caller.locals[local.0 as usize];
    if !source.is_param || source.mode != InOut || source.is_project {
        return false;
    }
    for (j, (mode, actual)) in args.iter().enumerate() {
        let (_, expected, ty, projected) = &import.params[j];
        let target = &callee.locals[callee.params[j].0 as usize];
        if *projected || target.is_project || mode != expected || *mode != target.mode {
            return false;
        }
        if i == j {
            if *mode != InOut || *ty != source.ty || *ty != actual.ty()
                || !matches!(target.ty, Ty::RowEdit(_))
            {
                return false;
            }
            continue;
        }
        if *mode != In || matches!(actual, PureExpr::Local(id, _, _) if *id == local) {
            return false;
        }
        if j > i && (!matches!(ty, Ty::Scalar(_)) || *ty != target.ty || *ty != actual.ty()
            || !matches!(actual, PureExpr::Local(..) | PureExpr::Int(..) | PureExpr::Float(..)
                | PureExpr::Byte(..) | PureExpr::Bool(..) | PureExpr::SliceLen { .. }))
        {
            return false;
        }
    }
    true
}

impl<'a> PilotState<'a> {
    pub(crate) fn exec_builtin_call(
        &mut self,
        dst: &Option<LocalId>,
        name: &str,
        args: &[(laser_syntax::ParamMode, PureExpr)],
        on_err_drops: &[LocalId],
        f: &IrFunction,
        env: &mut [Val],
        aliases: &ViewAliasMap,
    ) -> Result<Flow, PilotTrap> {
        crate::slice_views::share_inputs(args, env);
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
            if target_fn.params.len() != args.len() || imp.params.len() != args.len() {
                return Err(PilotTrap::Unsupported(format!(
                    "inconsistent arity for {target_name}"
                )));
            }
            let mut cvals = Vec::with_capacity(args.len());
            let mut moved = None;
            for (i, (_, a)) in args.iter().enumerate() {
                if let PureExpr::Local(id, Ty::RowEdit(_), _) = a
                    && self.trace.is_none() && self.module.closed_calls && target_mod.closed_calls
                    && matches!(env[id.0 as usize], Val::Slice(_)) && !aliases.contains_key(id)
                    && transferable(i, *id, args, f, imp, target_fn)
                {
                    moved = Some((i, *id));
                    cvals.push(Val::Unit);
                    continue;
                }
                let mut v = self.eval_pure(a, f, env, None)?;
                let parameter = &target_fn.locals[target_fn.params[i].0 as usize];
                let ty = imp.params[i].2;
                if let (Ty::SlabView(src), Ty::SlabView(dst)) = (ty, parameter.ty)
                    && self.module.closed_calls && target_mod.closed_calls
                {
                    check_row(self.module, src, target_mod, dst)?;
                    v.forward_rows(src, || mods.iter().position(|m| m.name == self.module.name))?;
                } else {
                    cross_record(&mut v, self.module, ty, target_mod, parameter.ty)?;
                }
                cvals.push(v);
            }
            // The public entry owns a private copy. Every trap, including
            // a translation error, unwinds through that entry without
            // resuming the suspended caller or publishing its edits.
            if let Some((i, id)) = moved {
                std::mem::swap(&mut cvals[i], &mut env[id.0 as usize]);
                let target = &target_fn.locals[target_fn.params[i].0 as usize];
                cross_record(&mut cvals[i], self.module, imp.params[i].2, target_mod, target.ty)?;
            }
            let mut outcome = self.run_frame(target_mod, target_fn.id, &mut cvals, moved.as_slice());
            if let ExecOutcome::Return(rv) = &mut outcome {
                cross_record(rv, target_mod, target_fn.ret_ty, self.module, imp.ret_ty)?;
            }
            // @ref LLP 0043.019#revised-writeback — restore all caller
            // identities before publishing the first edit. Traps unwind.
            if !matches!(outcome, ExecOutcome::Trap(_)) {
                let edits = args.iter().enumerate().filter(|(_, (mode, _))| {
                    matches!(mode, laser_syntax::ParamMode::InOut | laser_syntax::ParamMode::Out)
                });
                for (i, (_, arg)) in edits.clone() {
                    if self.module.closed_calls && !matches!(arg, PureExpr::Local(..)) {
                        return Err(PilotTrap::Unsupported(format!("missing edit place for {target_name}")));
                    }
                    let param = &target_fn.locals[target_fn.params[i].0 as usize];
                    cross_record(&mut cvals[i], target_mod, param.ty, self.module, imp.params[i].2)?;
                }
                for (i, (_, arg)) in edits {
                    if let PureExpr::Local(lid, ..) = arg {
                        env[lid.0 as usize] = std::mem::replace(&mut cvals[i], Val::Unit);
                        crate::slice_views::writeback(*lid, f, env, aliases, None)?;
                    }
                }
            }
            match outcome {
                ExecOutcome::Return(rv) => {
                    if let Some(d) = dst {
                        env[d.0 as usize] = rv;
                    }
                }
                ExecOutcome::Fail(ev) => {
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
                if self.trace.is_some() && crate::trace_sched::expr_has_trap_site(a) {
                    vals.push(self.eval_pure_traced(a, f, env)?);
                } else {
                    vals.push(self.eval_pure(a, f, env, None)?);
                }
            }
            let res = eval_pure_builtin(name, vals.as_slice());
            if (self.module.closed_calls || name == "$equal_bytes") && res.is_none() {
                return Err(PilotTrap::Unsupported(format!("unimplemented or malformed operation {name}")));
            }
            if let (Some(d), Some(v)) = (dst, res) {
                env[d.0 as usize] = v;
            }
            // Mirror `witness_stmt.rs:517–548` `(havoc ...)` oracle reads in exact order
            // for 4th-arm `--eval-trace` replay!
            if self.trace.is_some() {
                for (m, a) in args {
                    if matches!(
                        m,
                        laser_syntax::ParamMode::InOut
                            | laser_syntax::ParamMode::Out
                            | laser_syntax::ParamMode::Move
                    ) {
                        if let PureExpr::Local(lid, _, _) = a {
                            if self.is_tracked_local(f, *lid) {
                                let n = Self::val_to_trace_int(&env[lid.0 as usize]);
                                self.record_int(n);
                            }
                            if self.is_tracked_len(f, *lid) {
                                let n = Self::val_to_trace_int(&env[lid.0 as usize]);
                                self.record_int(n);
                            }
                        }
                    }
                }
                if let Some(d) = dst {
                    if self.is_tracked_local(f, *d) {
                        let n = Self::val_to_trace_int(&env[d.0 as usize]);
                        self.record_int(n);
                    }
                    if self.is_tracked_len(f, *d) {
                        let n = Self::val_to_trace_int(&env[d.0 as usize]);
                        self.record_int(n);
                    }
                }
            }
        }
        Ok(Flow::Next)
    }

    pub(crate) fn exec_user_call(
        &mut self,
        dst: &Option<LocalId>,
        callee: FnId,
        args: &[(laser_syntax::ParamMode, PureExpr)],
        on_err_drops: &[LocalId],
        site_id: u32,
        f: &IrFunction,
        env: &mut [Val],
        aliases: &ViewAliasMap,
    ) -> Result<Flow, PilotTrap> {
        self.charge_fuel()?;
        crate::slice_views::share_inputs(args, env);
        let mut cvals = Vec::with_capacity(args.len());
        let mut borrowed = Vec::new();
        for (i, (mode, a)) in args.iter().enumerate() {
            // No side effect or trace entry is due for a plain owner
            // argument. Leave it in place until later arguments (such
            // as a.len) have been evaluated. Copy repeated occurrences.
            if let PureExpr::Local(id, ty, _) = a {
                use laser_syntax::ParamMode::{In, InOut};
                let container = matches!(
                    ty,
                    Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_) | Ty::Pool(_)
                );
                let editable = matches!(ty, Ty::Slice { .. } | Ty::RowEdit(_)) && *mode == InOut;
                if ((container && matches!(mode, In | InOut)) || editable)
                    && !borrowed.iter().any(|&(_, prior)| prior == *id)
                    && (self.trace.is_none() || self.is_tracked_len(f, *id))
                {
                    borrowed.push((i, *id));
                    cvals.push(Val::Unit);
                    continue;
                }
            }
            // In `witness_stmt.rs`, a slice/container arg lowers to `(var lv u32)` (no opaque),
            // while other args lower through `ser_cexpr`!
            let is_tracked_len_arg =
                matches!(a, PureExpr::Local(lid, _, _) if self.is_tracked_len(f, *lid));
            if self.trace.is_some() && !is_tracked_len_arg && a.constant_slice_len().is_none() {
                if let Some(plan) = self.projected_arg(f.id, site_id, callee, i) {
                    if !plan.accepts(a) {
                        return Err(PilotTrap::Unsupported("mismatched call schedule".into()));
                    }
                    cvals.push(self.trace_record_arg(a, f, env)?);
                } else {
                    cvals.push(self.eval_pure_traced(a, f, env)?);
                }
            } else {
                cvals.push(self.eval_pure(a, f, env, None)?);
            }
        }
        let prev_site = self.last_trap_site;
        for &(i, id) in &borrowed {
            std::mem::swap(&mut cvals[i], &mut env[id.0 as usize]);
        }
        // @ref LLP 0046.044.004#proposal — observe before moving edits
        // into the callee and after writeback, before restoring loans.
        let call = if let Some(log) = self.region_calls.as_mut() {
            Some(log.enter(&self.module.functions[callee.0 as usize], args, &cvals)?)
        } else {
            None
        };
        let outcome = self.run_frame(self.module, callee, &mut cvals, &borrowed);
        if let (Some(log), Some(call)) = (self.region_calls.as_mut(), call) {
            log.leave(call, args, &cvals, &outcome)?;
        }
        for &(i, id) in &borrowed {
            if args[i].0 == laser_syntax::ParamMode::In {
                std::mem::swap(&mut cvals[i], &mut env[id.0 as usize]);
            }
        }
        match outcome {
            ExecOutcome::Return(rv) => {
                // Propagate mutated `out`/`inout` args back into caller locals & view roots.
                for (i, (m, a)) in args.iter().enumerate() {
                    if matches!(
                        m,
                        laser_syntax::ParamMode::InOut
                            | laser_syntax::ParamMode::Out
                            | laser_syntax::ParamMode::Move
                    ) {
                        if let PureExpr::Local(lid, _, _) = a {
                            if self.is_tracked_local(f, *lid) {
                                if let Val::Int(n) = &cvals[i] {
                                    self.record_int(*n);
                                }
                            }
                            if self.is_tracked_len(f, *lid) {
                                match &cvals[i] {
                                    Val::View(v) => self.record_int(v.len() as i128),
                                    Val::Bytes(b) => self.record_int(b.len() as i128),
                                    Val::Slice(s) => self.record_int(s.len() as i128),
                                    Val::Arena { items, .. } => {
                                        self.record_int(items.len() as i128)
                                    }
                                    Val::Pool { len, .. } => self.record_int(*len as i128),
                                    _ => self.record_int(0),
                                }
                            }
                            if matches!(
                                m,
                                laser_syntax::ParamMode::InOut | laser_syntax::ParamMode::Out
                            ) {
                                env[lid.0 as usize] = std::mem::replace(&mut cvals[i], Val::Unit);
                                crate::slice_views::writeback(*lid, f, env, aliases, None)?;
                            }
                        }
                    }
                }
                if let Some(d) = dst {
                    let returned_len = self.trace_schedule.as_ref().and_then(|s| s.get(&f.id))
                        .is_some_and(|s| s.length_calls.contains(&site_id));
                    if !returned_len && !self.is_tracked_local(f, *d) && self.is_tracked_len(f, *d) {
                        match &rv {
                            Val::View(v) => self.record_int(v.len() as i128),
                            Val::Bytes(b) => self.record_int(b.len() as i128),
                            Val::Slice(s) => self.record_int(s.len() as i128),
                            Val::Arena { items, .. } => self.record_int(items.len() as i128),
                            Val::Pool { len, .. } => self.record_int(*len as i128),
                            _ => self.record_int(0),
                        }
                    }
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
                            env[lid.0 as usize] = std::mem::replace(&mut cvals[i], Val::Unit);
                            crate::slice_views::writeback(*lid, f, env, aliases, None)?;
                        }
                    }
                }
                for &lid in on_err_drops {
                    env[lid.0 as usize] = Val::Unit;
                }
                return Ok(Flow::Fail(ev));
            }
            ExecOutcome::Trap(t) => {
                if matches!(t, PilotTrap::ContractViolation { kind: "requires", .. })
                    && self.last_trap_site == prev_site
                {
                    self.last_trap_site = Some(site_id);
                }
                for &lid in on_err_drops {
                    env[lid.0 as usize] = Val::Unit;
                }
                return Err(t);
            }
        }
        Ok(Flow::Next)
    }
}
