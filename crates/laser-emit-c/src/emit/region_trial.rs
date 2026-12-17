//! @ref LLP 0046.044.004#proposal — private, checks-on C for one test
//! process. No target text or general-purpose replacement string enters C.
use super::{CEmitter, EmitOptions, c_ty, is_valid_symbol_prefix};
use crate::assembly::NativeBody;
use laser_ir::{IrFunction, IrModule, ScalarTy, Ty, columns};
use laser_syntax::ParamMode;
use std::fmt::Write;

fn check(f: &IrFunction) -> Result<(), String> {
    if !matches!(f.ret_ty, Ty::Scalar(ScalarTy::U32 | ScalarTy::U64))
        || !is_valid_symbol_prefix(&f.name)
        || f.params.len() > 64
    {
        return Err("unsupported region test signature".into());
    }
    for id in &f.params {
        let p = &f.locals[id.0 as usize];
        match (p.ty, p.mode) {
            (Ty::Scalar(ScalarTy::U32 | ScalarTy::U64), ParamMode::In) => {}
            (
                Ty::Slice {
                    elem: ScalarTy::U8 | ScalarTy::U32 | ScalarTy::U64,
                    writable,
                },
                mode,
            ) if mode
                == if writable {
                    ParamMode::InOut
                } else {
                    ParamMode::In
                } => {}
            _ => return Err("unsupported region test argument".into()),
        }
    }
    Ok(())
}

/// Use the ordinary call emitter and replace only the target definition.
/// The witness and driver are supplied separately by test-region.
pub fn emit_region_caller(module: &IrModule, caller: &str, region: &str) -> Result<String, String> {
    emit_field_caller(module, caller, region, None)
}

// @ref LLP 0046.044.007#revision — a checked private caller is the
// only consumer. Reconstruct the plan, including the ordered arguments.
pub fn emit_field_caller(
    module: &IrModule,
    caller: &str,
    region: &str,
    fields: Option<&columns::Plan>,
) -> Result<String, String> {
    if module.has_errors() || caller == region || !module.imported_fns.is_empty() {
        return Err("expected a checked local caller and region".into());
    }
    // The normal emitter names its functions. Check the bijection
    // before associating a name with the selected Pilot function.
    let mut names = std::collections::BTreeSet::new();
    for (i, f) in module.functions.iter().enumerate() {
        if f.id.0 as usize != i || !names.insert(&f.name) {
            return Err("ambiguous region test function".into());
        }
    }
    let find = |name: &str| {
        module
            .functions
            .iter()
            .find(|f| f.name == name)
            .ok_or_else(|| format!("unknown function {name}"))
    };
    let outer = find(caller)?;
    let inner = find(region)?;
    if !outer.validated.is_empty() {
        return Err("outer caller cannot itself require validation".into());
    }
    // Refuse even a dormant recursive edge through the selected
    // function. Traverse resolved local calls, including tail calls.
    let mut stack = vec![inner.id];
    let mut seen = std::collections::BTreeSet::new();
    while let Some(id) = stack.pop() {
        if seen.insert(id.0) {
            let f = module
                .functions
                .get(id.0 as usize)
                .ok_or("missing local callee")?;
            let effects = laser_verify::contracts::scan_fn_effects_exhaustive(f, module);
            if effects.local_calls.contains(&inner.id) {
                return Err("recursive region call".into());
            }
            stack.extend(effects.local_calls);
        }
    }
    check(outer)?;
    check(inner)?;
    let opts = EmitOptions {
        force_all_checks: true,
        symbol_prefix: "k_trial_".into(),
        ..Default::default()
    };
    let mut emitter = CEmitter::new(module, opts);
    emitter.private_host = true;
    emitter.trial_entry = Some(outer.id);
    if let Some(expected) = fields {
        let walk = columns::plan(module, inner)?;
        if &walk != expected {
            return Err("different validator or field selection in caller".into());
        }
        emitter.c.push_str(&walk.link_header());
        emitter.trial_walk = Some(walk);
    }
    // @ref LLP 0046.044.005#caller-storage — one slot per formal.
    // The no-argument case still needs valid C11 object declarations.
    let slots = inner.params.len().max(1);
    let mut body = format!("uint64_t values[{slots}]={{0}}; const void *ptr[{slots}]={{0}};\n");
    for (i, id) in inner.params.iter().enumerate() {
        let j = id.0;
        if matches!(inner.locals[j as usize].ty, Ty::Slice { .. }) {
            writeln!(body, "values[{i}]=l_{j}.len; ptr[{i}]=l_{j}.ptr;").unwrap();
        } else {
            writeln!(body, "values[{i}]=l_{j};").unwrap();
        }
    }
    body.push_str("*out_ret=laser_inner(values,ptr); return 0;\n");
    emitter.asm_bodies.insert(
        inner.name.clone(),
        NativeBody {
            reference: None,
            keep_bridge: false,
            body,
            prelude: "extern uint64_t laser_inner(const uint64_t *,const void *const *);\n".into(),
        },
    );
    emitter.emit_c_unit();
    emitter.check_bindings()?;
    let ty = c_ty(outer.ret_ty, module);
    let mut c = emitter.c;
    writeln!(
        c,
        "uint32_t laser_outer(const uint64_t *v,void *const *p,uint64_t *out) {{\n{ty} result=0;"
    )
    .unwrap();
    write!(c, "uint32_t status=k_trial_{caller}(").unwrap();
    for (i, id) in outer.params.iter().enumerate() {
        let ty = outer.locals[id.0 as usize].ty;
        if matches!(ty, Ty::Slice { .. }) {
            write!(c, "({}){{p[{i}],(uint32_t)v[{i}]}},", c_ty(ty, module)).unwrap();
        } else {
            write!(c, "({})v[{i}],", c_ty(ty, module)).unwrap();
        }
    }
    c.push_str("&result); *out=result; return status;\n}\n");
    Ok(c)
}

// @ref LLP 0046.044.007#revision — observe exactly the next group on
// the same immutable argument. Never use the classifier's local aliases
// to establish a predicate about the actual storage. A mismatch poisons
// progress permanently but must not preempt a later K false or trap.
impl CEmitter<'_> {
    pub(crate) fn walk_for(&self, f: &IrFunction) -> Option<&columns::Plan> {
        self.trial_walk.as_ref().filter(|w| w.validator == f.id)
    }

    pub(crate) fn observe_row(&mut self, f: &IrFunction, pad: &str) {
        let walk = self.walk_for(f).unwrap();
        let i = walk.cursor.0;
        let data = walk.slot.0;
        let stride = 1u32 << walk.bits;
        let mask = stride - 1;
        // The cursor is u32. Widen before addition and guard the actual
        // grouped read. UINT64_MAX can never equal the next cursor.
        // The extent test short-circuits. Once the group is known
        // readable, combine side-effect-free comparisons eagerly.
        // This lets Clang reuse the validator's successful tests.
        let mut bad = Vec::new();
        for lane in &walk.lanes {
            let x = format!("l_{data}.ptr[(uint64_t)l_{i} + {lane}u]");
            bad.push(format!(
                "(({x} != UINT32_MAX) & (({x} >= l_{data}.len) | (({x} & {mask}u) != 0)))"
            ));
        }
        let next = format!("(uint64_t)l_{i} + {stride}u");
        let invalid = bad.join(" | ");
        writeln!(
            self.c,
            "{pad}laser_covered = (laser_covered == l_{i} && {next} <= l_{data}.len && !({invalid})) ? {next} : UINT64_MAX;"
        )
        .unwrap();
    }
}
