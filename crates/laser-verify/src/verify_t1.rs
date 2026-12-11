//! Tier-1 relational abstract interpreter (`verify_t1`), check deletion, priority-ordered
//! `RepairPacket`, and `--spec-lock` / `--spec-audit` anti-reward-hacking ratchet.
//!
//! @ref LLP 0011.000#5-verification-engine-spec-verify_t0-verify_t1-verify_t2--anti-reward-hacking — verify_t1

use std::collections::BTreeMap;

use laser_ir::*;
use laser_syntax::{BinOp, Span};

use crate::domain_ops::{
    assume_cond, assume_lt_expr, collect_modified_vars, eval_interval, eval_linear_form,
    eval_var_plus_const, expr_as_var, line_starts, offset_to_line, reseed_var_type_bounds, VarMap,
};
use crate::farkas::{prove_farkas, FarkasCert, LinIneq};
use crate::octagon::{ClosedOctagon, UnclosedOctagon};

/// AutoVerus-style priority classes (`type -> bounds/overflow -> loop-entry -> preservation -> post`).
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum FailurePriority {
    TypeOrOwnership = 1,
    BoundsOrOverflow = 2,
    LoopEntry = 3,
    LoopPreservation = 4,
    Postcondition = 5,
}

#[derive(Clone, Debug)]
pub struct ResidualObligation {
    pub fn_name: String,
    pub priority: FailurePriority,
    pub kind: &'static str,
    pub span: Span,
    pub detail: String,
    pub known_facts: Vec<String>,
    pub hint: String,
}

#[derive(Clone, Debug)]
pub struct FnVerifyReport {
    pub fn_name: String,
    pub checks_total: u32,
    pub checks_deleted: u32,
    pub farkas_certs: usize,
    pub residuals: Vec<ResidualObligation>,
    pub certified_bounds_eliminated: bool,
    pub certified_no_trap: bool,
    pub certified_no_alloc: bool,
    pub certify_ok: bool,
    pub facts_by_line: BTreeMap<u32, Vec<String>>,
}

/// Complete verification + priority-ordered `RepairPacket` output for a module.
#[derive(Clone, Debug)]
pub struct VerifyReport {
    pub functions: Vec<FnVerifyReport>,
    pub verified_fns: u32,
    pub total_errors: u32,
    pub total_warnings: u32,
    pub certify_ok: bool,
    pub repair_queue: Vec<ResidualObligation>,
}

impl VerifyReport {
    /// AlphaVerus REBASE scalar score: `(V - 0.1*E - 0.03*W) / max(1, total_fns)`.
    pub fn progress_score(&self) -> f64 {
        let denom = self.functions.len().max(1) as f64;
        (self.verified_fns as f64
            - 0.1 * (self.total_errors as f64)
            - 0.03 * (self.total_warnings as f64))
            / denom
    }
}

/// Run Tier-1 Octagon + Farkas verification over `module`, mutating `unchecked = true` on every
/// proven-safe slice/arena load/store/eq_at/read_le and checked arithmetic op, and computing
/// obligation-specific `certify:` verdicts including callee trap/alloc propagation (`LLP 0015.002 §2`).
pub fn verify_module(module: &mut IrModule) -> VerifyReport {
    let mut reports = Vec::new();
    let mut all_residuals = Vec::new();
    let mut verified_fns = 0u32;

    let src_lines = line_starts(&module.source);

    // Pass 1: run per-function Tier-1 verification and collect local residuals + call/alloc effects.
    let mut fn_local_no_trap = Vec::with_capacity(module.functions.len());
    let mut fn_local_no_alloc = Vec::with_capacity(module.functions.len());
    let mut fn_calls_local: Vec<Vec<FnId>> = Vec::with_capacity(module.functions.len());
    let mut fn_calls_imported: Vec<Vec<String>> = Vec::with_capacity(module.functions.len());

    for f in &mut module.functions {
        let rep = verify_function(f, &src_lines);
        let mut local_calls = Vec::new();
        let mut imp_calls = Vec::new();
        let mut has_alloc = false;
        let mut has_pool_trap = false;
        collect_fn_effects(&f.body, &mut local_calls, &mut imp_calls, &mut has_alloc, &mut has_pool_trap);
        let local_trap_free = rep.residuals.is_empty() && !has_pool_trap;
        fn_local_no_trap.push(local_trap_free);
        fn_local_no_alloc.push(!has_alloc);
        fn_calls_local.push(local_calls);
        fn_calls_imported.push(imp_calls);
        reports.push(rep);
    }

    // Pass 2: monotone fixpoint computing transitive `no_trap` and `no_alloc` across local & imported callees!
    let imported_map: BTreeMap<&str, CertifySet> = module
        .imported_fns
        .iter()
        .map(|im| (im.name.as_str(), im.certify))
        .collect();
    let mut trans_no_trap = fn_local_no_trap.clone();
    let mut trans_no_alloc = fn_local_no_alloc.clone();
    for i in 0..module.functions.len() {
        for imp_name in &fn_calls_imported[i] {
            let imp_cert = imported_map.get(imp_name.as_str()).copied().unwrap_or_default();
            if !imp_cert.no_trap {
                trans_no_trap[i] = false;
            }
            if !imp_cert.no_alloc {
                trans_no_alloc[i] = false;
            }
        }
    }
    let mut changed = true;
    while changed {
        changed = false;
        for i in 0..module.functions.len() {
            for &cid in &fn_calls_local[i] {
                let ci = cid.0 as usize;
                if trans_no_trap[i] && !trans_no_trap[ci] {
                    trans_no_trap[i] = false;
                    changed = true;
                }
                if trans_no_alloc[i] && !trans_no_alloc[ci] {
                    trans_no_alloc[i] = false;
                    changed = true;
                }
            }
        }
    }

    // Pass 3: finalize obligation-specific `certify_ok` per function!
    let mut module_certify_ok = true;
    for (i, rep) in reports.iter_mut().enumerate() {
        let cert = module.functions[i].certify;
        let bounds_ok = !rep.residuals.iter().any(|r| r.kind == "bounds_check");
        rep.certified_bounds_eliminated = bounds_ok;
        rep.certified_no_trap = trans_no_trap[i];
        rep.certified_no_alloc = trans_no_alloc[i];
        let fn_cert_ok = (!cert.bounds_eliminated || rep.certified_bounds_eliminated)
            && (!cert.no_trap || rep.certified_no_trap)
            && (!cert.no_alloc || rep.certified_no_alloc);
        rep.certify_ok = fn_cert_ok;
        if !fn_cert_ok {
            module_certify_ok = false;
        }
        if rep.residuals.is_empty() && fn_cert_ok {
            verified_fns += 1;
        }
        all_residuals.extend(rep.residuals.clone());
    }

    // Strict AutoVerus priority sort (`LLP 0013.007 §3`).
    all_residuals.sort_by_key(|r| (r.priority, r.span.start));

    let total_errors = module
        .diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .count() as u32
        + all_residuals.len() as u32;
    let total_warnings = module
        .diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Warning)
        .count() as u32;

    VerifyReport {
        functions: reports,
        verified_fns,
        total_errors,
        total_warnings,
        certify_ok: module_certify_ok,
        repair_queue: all_residuals,
    }
}

fn collect_fn_effects(
    stmts: &[IrStmt],
    local_calls: &mut Vec<FnId>,
    imp_calls: &mut Vec<String>,
    has_alloc: &mut bool,
    has_pool_trap: &mut bool,
) {
    for s in stmts {
        match s {
            IrStmt::ArenaNew { .. } | IrStmt::PoolNew { .. } => {
                *has_alloc = true;
            }
            IrStmt::PoolGet { .. } | IrStmt::PoolUpdate { .. } => {
                *has_pool_trap = true;
            }
            IrStmt::Call { callee, .. } => {
                if !local_calls.contains(callee) {
                    local_calls.push(*callee);
                }
            }
            IrStmt::BuiltinCall { name, .. } => {
                if let Some(target) = name.strip_prefix("__modcall_") {
                    imp_calls.push(target.to_string());
                }
            }
            IrStmt::If {
                then_body,
                else_body,
                ..
            } => {
                collect_fn_effects(then_body, local_calls, imp_calls, has_alloc, has_pool_trap);
                collect_fn_effects(else_body, local_calls, imp_calls, has_alloc, has_pool_trap);
            }
            IrStmt::ForCounted { body, .. }
            | IrStmt::While { body, .. }
            | IrStmt::WithLock { body, .. } => {
                collect_fn_effects(body, local_calls, imp_calls, has_alloc, has_pool_trap);
            }
            IrStmt::Match { arms, .. } => {
                for a in arms {
                    collect_fn_effects(&a.body, local_calls, imp_calls, has_alloc, has_pool_trap);
                }
            }
            IrStmt::SwitchInt { arms, default, .. } => {
                for a in arms {
                    collect_fn_effects(&a.body, local_calls, imp_calls, has_alloc, has_pool_trap);
                }
                collect_fn_effects(default, local_calls, imp_calls, has_alloc, has_pool_trap);
            }
            _ => {}
        }
    }
}

struct FnVerifier<'a> {
    fn_name: String,
    locals: &'a [LocalDecl],
    vmap: VarMap,
    src_lines: &'a [u32],
    checks_total: u32,
    checks_deleted: u32,
    farkas_certs: Vec<FarkasCert>,
    residuals: Vec<ResidualObligation>,
    facts_by_line: BTreeMap<u32, Vec<String>>,
}

fn verify_function(f: &mut IrFunction, src_lines: &[u32]) -> FnVerifyReport {
    let vmap = VarMap::build(f);
    let mut oct = ClosedOctagon::top(vmap.n());

    // Seed type ranges for parameters & non-negative slice lengths (`0 <= len <= i32::MAX`).
    for &pid in &f.params {
        let l = &f.locals[pid.0 as usize];
        if let Some(&v) = vmap.local_var.get(&pid) {
            if let Ty::Scalar(s) = l.ty {
                if let Some((lo, hi)) = s.bounds() {
                    oct.add_range(v, lo, hi);
                }
            }
        }
        if let Some(&lv) = vmap.len_var.get(&pid) {
            if let Ty::FixedArray { len, .. } = l.ty {
                oct.add_range(lv, len as i128, len as i128);
            } else {
                oct.add_range(lv, 0, i32::MAX as i128);
            }
        }
    }
    // Seed exact compile-time lengths for all local `FixedArray[T, N]` variables!
    for l in &f.locals {
        if let Ty::FixedArray { len, .. } = l.ty {
            if let Some(&lv) = vmap.len_var.get(&l.id) {
                oct.add_range(lv, len as i128, len as i128);
            }
        }
    }

    // Assume `requires:` preconditions.
    for req in &f.requires {
        assume_cond(&mut oct, req, true, &vmap);
    }

    let mut verifier = FnVerifier {
        fn_name: f.name.clone(),
        locals: &f.locals,
        vmap,
        src_lines,
        checks_total: 0,
        checks_deleted: 0,
        farkas_certs: Vec::new(),
        residuals: Vec::new(),
        facts_by_line: BTreeMap::new(),
    };

    verifier.exec_stmts(&mut f.body, &mut oct);

    let all_deleted = verifier.residuals.is_empty();
    let bounds_ok = !verifier.residuals.iter().any(|r| r.kind == "bounds_check");
    FnVerifyReport {
        fn_name: verifier.fn_name,
        checks_total: verifier.checks_total,
        checks_deleted: verifier.checks_deleted,
        farkas_certs: verifier.farkas_certs.len(),
        residuals: verifier.residuals,
        certified_bounds_eliminated: bounds_ok,
        certified_no_trap: all_deleted,
        certified_no_alloc: true,
        certify_ok: all_deleted,
        facts_by_line: verifier.facts_by_line,
    }
}

impl<'a> FnVerifier<'a> {
    fn record_line(&mut self, span: Span, oct: &ClosedOctagon) {
        let line = offset_to_line(self.src_lines, span.start);
        self.facts_by_line.insert(line, self.vmap.format_facts(oct));
    }

    fn exec_stmts(&mut self, stmts: &mut [IrStmt], oct: &mut ClosedOctagon) {
        let mut breaks = Vec::new();
        let mut continues = Vec::new();
        self.exec_stmts_flow(stmts, oct, &mut breaks, &mut continues);
    }

    fn exec_stmts_flow(
        &mut self,
        stmts: &mut [IrStmt],
        oct: &mut ClosedOctagon,
        break_states: &mut Vec<ClosedOctagon>,
        cont_states: &mut Vec<ClosedOctagon>,
    ) {
        for s in stmts.iter_mut() {
            if oct.is_bottom() {
                break;
            }
            match s {
                IrStmt::Let { dst, value, span } | IrStmt::Assign { dst, value, span } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(value, oct);
                    if let Some(&v) = self.vmap.local_var.get(dst) {
                        self.apply_var_assign(v, value, oct);
                    }
                    // Seed exact constant length for `Slice[u8]` locals initialized from a ROM
                    // byte slice (`const OPCODE_ROM: Slice[u8] = b"..."`), `ByteStr` literal,
                    // or another `Slice` local (e.g. `let t = rx.tail(off)` -> temp local copy)!
                    if let Some(&lv) = self.vmap.len_var.get(dst) {
                        match value {
                            PureExpr::RomRef { len, .. } => {
                                oct.forget(lv);
                                oct.add_range(lv, *len as i128, *len as i128);
                            }
                            PureExpr::ByteStr(bs, _) => {
                                oct.forget(lv);
                                let n = bs.len() as i128;
                                oct.add_range(lv, n, n);
                            }
                            PureExpr::Local(src, _, _) => {
                                if let Some(&slv) = self.vmap.len_var.get(src) {
                                    oct.forget(lv);
                                    oct.add_diff(lv, slv, 0);
                                    oct.add_diff(slv, lv, 0);
                                }
                            }
                            _ => {}
                        }
                    }
                }
                IrStmt::FieldAssign { value, span, .. } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(value, oct);
                }
                IrStmt::SliceLoad {
                    dst,
                    slice,
                    index,
                    unchecked,
                    span,
                } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(index, oct);
                    if self.prove_in_bounds(*slice, index, 1, oct, *span, "slice.at") {
                        *unchecked = true;
                    }
                    if let Some(&v) = self.vmap.local_var.get(dst) {
                        oct.forget(v);
                        if let Ty::Scalar(sc) = self.locals[dst.0 as usize].ty {
                            if let Some((lo, hi)) = sc.bounds() {
                                oct.add_range(v, lo, hi);
                            }
                        }
                    }
                }
                IrStmt::SliceStore {
                    slice,
                    index,
                    value,
                    unchecked,
                    span,
                } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(index, oct);
                    self.check_pure_expr(value, oct);
                    if self.prove_in_bounds(*slice, index, 1, oct, *span, "slice.set") {
                        *unchecked = true;
                    }
                }
                IrStmt::SliceEqAt {
                    slice,
                    index,
                    needle,
                    unchecked,
                    span,
                    ..
                } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(index, oct);
                    let width = needle.len().max(1) as i128;
                    if self.prove_in_bounds(*slice, index, width, oct, *span, "slice.eq_at") {
                        *unchecked = true;
                    }
                }
                IrStmt::SliceTail {
                    dst,
                    slice,
                    off,
                    unchecked,
                    span,
                    ..
                } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(off, oct);
                    // 2-variable Octagon obligation: `0 <= off && off <= slice.len`!
                    if self.prove_in_bounds(*slice, off, 0, oct, *span, "slice.tail") {
                        *unchecked = true;
                    }
                    if let Some(&dlv) = self.vmap.len_var.get(dst) {
                        oct.forget(dlv);
                        oct.add_range(dlv, 0, i32::MAX as i128);
                        if let Some(&slv) = self.vmap.len_var.get(slice) {
                            if let PureExpr::Int(k, _, _) = off {
                                // Exact relation `dst.len == slice.len - k`!
                                oct.add_diff(dlv, slv, -*k);
                                oct.add_diff(slv, dlv, *k);
                            } else {
                                oct.add_diff(dlv, slv, 0); // dst.len <= slice.len
                                if let Some((Some(olo), Some(ohi))) = eval_interval(off, oct, &self.vmap) {
                                    oct.add_diff(dlv, slv, -olo);
                                    oct.add_diff(slv, dlv, ohi);
                                }
                            }
                        }
                    }
                }
                IrStmt::SliceTake {
                    dst,
                    slice,
                    len,
                    unchecked,
                    span,
                    ..
                } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(len, oct);
                    // 2-variable Octagon obligation: `0 <= len && len <= slice.len`!
                    if self.prove_in_bounds(*slice, len, 0, oct, *span, "slice.take") {
                        *unchecked = true;
                    }
                    if let Some(&dlv) = self.vmap.len_var.get(dst) {
                        oct.forget(dlv);
                        if let PureExpr::Int(k, _, _) = len {
                            oct.add_range(dlv, *k, *k);
                        } else if let PureExpr::Local(llid, _, _) = len {
                            if let Some(&v) = self.vmap.local_var.get(llid) {
                                oct.add_diff(dlv, v, 0);
                                oct.add_diff(v, dlv, 0);
                            } else {
                                oct.add_range(dlv, 0, i32::MAX as i128);
                            }
                        } else {
                            oct.add_range(dlv, 0, i32::MAX as i128);
                        }
                    }
                }
                IrStmt::FixedAsSlice { dst, array, span, .. } => {
                    self.record_line(*span, oct);
                    if let (Ty::FixedArray { len, .. }, Some(&dlv)) =
                        (self.locals[array.0 as usize].ty, self.vmap.len_var.get(dst))
                    {
                        oct.forget(dlv);
                        oct.add_range(dlv, len as i128, len as i128);
                    }
                }
                IrStmt::SliceReadLe {
                    dst,
                    slice,
                    index,
                    width,
                    unchecked,
                    span,
                    ..
                } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(index, oct);
                    if self.prove_in_bounds(*slice, index, *width as i128, oct, *span, "slice.read_le") {
                        *unchecked = true;
                    }
                    if let Some(&v) = self.vmap.local_var.get(dst) {
                        oct.forget(v);
                        if let Ty::Scalar(sc) = self.locals[dst.0 as usize].ty {
                            if let Some((lo, hi)) = sc.bounds() {
                                oct.add_range(v, lo, hi);
                            }
                        }
                    }
                }
                IrStmt::V128LoadU {
                    slice,
                    index,
                    unchecked,
                    span,
                    ..
                } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(index, oct);
                    if self.prove_in_bounds(*slice, index, 16, oct, *span, "v128_load_u") {
                        *unchecked = true;
                    }
                }
                IrStmt::V128Or { lhs, rhs, span, .. } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(lhs, oct);
                    self.check_pure_expr(rhs, oct);
                }
                IrStmt::V128AllAscii { val, span, .. } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(val, oct);
                }
                IrStmt::ArenaNew { dst, budget_bytes, span, .. } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(budget_bytes, oct);
                    if let Some(&lv) = self.vmap.len_var.get(dst) {
                        oct.forget(lv);
                        oct.add_range(lv, 0, 0);
                    }
                }
                IrStmt::ArenaPush { arena, value, span, .. } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(value, oct);
                    if let Some(&lv) = self.vmap.len_var.get(arena) {
                        oct.forget(lv);
                        // Runtime invariant (`rt_h.rs`): `LaserArena.len <= INT32_MAX`!
                        oct.add_range(lv, 0, i32::MAX as i128);
                    }
                }
                IrStmt::ArenaGet { dst, arena, index, unchecked, span } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(index, oct);
                    if self.prove_in_bounds(*arena, index, 1, oct, *span, "arena.get") {
                        *unchecked = true;
                    }
                    if let Some(&v) = self.vmap.local_var.get(dst) {
                        oct.forget(v);
                        if let Ty::Scalar(sc) = self.locals[dst.0 as usize].ty {
                            if let Some((lo, hi)) = sc.bounds() {
                                oct.add_range(v, lo, hi);
                            }
                        }
                    }
                }
                IrStmt::ArenaSet { arena, index, value, unchecked, span } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(index, oct);
                    self.check_pure_expr(value, oct);
                    if self.prove_in_bounds(*arena, index, 1, oct, *span, "arena.set") {
                        *unchecked = true;
                    }
                }
                IrStmt::PoolNew { dst, cap, span, .. } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(cap, oct);
                    if let Some(&lv) = self.vmap.len_var.get(dst) {
                        oct.forget(lv);
                        oct.add_range(lv, 0, 0);
                    }
                }
                IrStmt::PoolInsert { pool, value, span, .. } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(value, oct);
                    if let Some(&lv) = self.vmap.len_var.get(pool) {
                        oct.forget(lv);
                        // Runtime invariant (`rt_h.rs`): `LaserPool.cap <= INT32_MAX`!
                        oct.add_range(lv, 0, i32::MAX as i128);
                    }
                }
                IrStmt::PoolGet { handle, span, .. }
                | IrStmt::PoolIsLive { handle, span, .. }
                | IrStmt::PoolRemove { handle, span, .. } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(handle, oct);
                }
                IrStmt::PoolUpdate { handle, value, span, .. } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(handle, oct);
                    self.check_pure_expr(value, oct);
                }
                IrStmt::CageLoad { dst, offset, span, .. } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(offset, oct);
                    if let Some(&v) = self.vmap.local_var.get(dst) {
                        oct.forget(v);
                    }
                }
                IrStmt::CageStoreBarrier {
                    offset, value, span, ..
                } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(offset, oct);
                    self.check_pure_expr(value, oct);
                }
                IrStmt::Call { dst, args, span, .. }
                | IrStmt::BuiltinCall { dst, args, span, .. } => {
                    self.record_line(*span, oct);
                    for (mode, a) in args.iter_mut() {
                        self.check_pure_expr(a, oct);
                        // Sound havoc of any scalar OR container passed `out`/`inout`/`move` to a callee!
                        if matches!(
                            mode,
                            laser_syntax::ParamMode::Out
                                | laser_syntax::ParamMode::InOut
                                | laser_syntax::ParamMode::Move
                        ) {
                            if let PureExpr::Local(lid, _, _) = a {
                                if let Some(&v) = self.vmap.local_var.get(lid) {
                                    oct.forget(v);
                                    reseed_var_type_bounds(oct, v, self.locals, &self.vmap);
                                }
                                if let Some(&lv) = self.vmap.len_var.get(lid) {
                                    oct.forget(lv);
                                    if let Ty::FixedArray { len, .. } = self.locals[lid.0 as usize].ty {
                                        oct.add_range(lv, len as i128, len as i128);
                                    } else {
                                        oct.add_range(lv, 0, i32::MAX as i128);
                                    }
                                }
                            }
                        }
                    }
                    if let Some(d) = dst {
                        if let Some(&v) = self.vmap.local_var.get(d) {
                            oct.forget(v);
                            reseed_var_type_bounds(oct, v, self.locals, &self.vmap);
                        }
                        if let Some(&lv) = self.vmap.len_var.get(d) {
                            oct.forget(lv);
                            if let Ty::FixedArray { len, .. } = self.locals[d.0 as usize].ty {
                                oct.add_range(lv, len as i128, len as i128);
                            } else {
                                oct.add_range(lv, 0, i32::MAX as i128);
                            }
                        }
                    }
                }
                IrStmt::Tailcall { args, span, .. } => {
                    self.record_line(*span, oct);
                    for (_, a) in args.iter_mut() {
                        self.check_pure_expr(a, oct);
                    }
                    *oct = ClosedOctagon::bottom(self.vmap.n());
                }
                IrStmt::If {
                    cond,
                    then_body,
                    else_body,
                    span,
                } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(cond, oct);
                    let mut then_oct = oct.clone();
                    let mut else_oct = oct.clone();
                    assume_cond(&mut then_oct, cond, true, &self.vmap);
                    assume_cond(&mut else_oct, cond, false, &self.vmap);
                    self.exec_stmts_flow(then_body, &mut then_oct, break_states, cont_states);
                    self.exec_stmts_flow(else_body, &mut else_oct, break_states, cont_states);
                    *oct = then_oct.join(&else_oct);
                }
                IrStmt::ForCounted {
                    iv,
                    start,
                    end,
                    invariants,
                    body,
                    span,
                } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(start, oct);
                    self.check_pure_expr(end, oct);
                    let modified_vars = collect_modified_vars(body, &self.vmap);
                    let Some(&iv_v) = self.vmap.local_var.get(iv) else {
                        for &mv in &modified_vars {
                            oct.forget(mv);
                        }
                        self.exec_stmts(body, oct);
                        continue;
                    };

                    // Initialize loop induction variable `iv = start`.
                    let mut entry = oct.clone();
                    self.apply_var_assign(iv_v, start, &mut entry);

                    // Check invariants hold on loop entry (`LoopEntry` priority!).
                    let mut entry_invs_ok = true;
                    for inv in invariants.iter() {
                        if !self.entails_cond(&entry, inv) {
                            entry_invs_ok = false;
                            self.residuals.push(ResidualObligation {
                                fn_name: self.fn_name.clone(),
                                priority: FailurePriority::LoopEntry,
                                kind: "loop_invariant_entry",
                                span: inv.span(),
                                detail: "loop invariant not proved on entry".into(),
                                known_facts: self.vmap.format_facts(&entry),
                                hint: "Ensure outer variables satisfy the invariant before the loop.".into(),
                            });
                        }
                    }

                    // Sound fixpoint iteration using `UnclosedOctagon` (Miné Thm 8.2).
                    let mut widened = UnclosedOctagon::from_closed(entry.clone());
                    let mut loop_head = entry.clone();
                    let mut converged = false;
                    let mut loop_breaks: Vec<ClosedOctagon> = Vec::new();
                    for iter in 0..8 {
                        let mut body_state = loop_head.clone();
                        assume_lt_expr(&mut body_state, iv_v, end, &self.vmap);
                        if entry_invs_ok {
                            for inv in invariants.iter() {
                                assume_cond(&mut body_state, inv, true, &self.vmap);
                            }
                        }
                        let mut dry = body.clone();
                        let saved_tot = self.checks_total;
                        let saved_del = self.checks_deleted;
                        let saved_res = self.residuals.len();
                        let mut iter_breaks = Vec::new();
                        let mut iter_conts = Vec::new();
                        self.exec_stmts_flow(&mut dry, &mut body_state, &mut iter_breaks, &mut iter_conts);
                        self.checks_total = saved_tot;
                        self.checks_deleted = saved_del;
                        self.residuals.truncate(saved_res);

                        for cs in iter_conts {
                            body_state = body_state.join(&cs);
                        }
                        body_state.assign_increment(iv_v, 1);
                        let joined = loop_head.join(&body_state);
                        if joined.is_included_in(&loop_head) {
                            converged = true;
                            loop_breaks = iter_breaks;
                            break;
                        }
                        if iter < 2 {
                            loop_head = joined;
                            widened = UnclosedOctagon::from_closed(loop_head.clone());
                        } else {
                            widened = widened.widen(&joined);
                            loop_head = widened.close_copy();
                            if let Some((Some(slo), _)) = eval_interval(start, oct, &self.vmap) {
                                loop_head.add_lower(iv_v, slo);
                            }
                            // Only apply `iv <= end` threshold if entry satisfied `start <= end`!
                            if let Some(ev) = expr_as_var(end, &self.vmap) {
                                if entry.diff_upper(iv_v, ev).is_some_and(|d| d <= 0) {
                                    loop_head.add_diff(iv_v, ev, 0);
                                }
                            }
                        }
                    }

                    // Sound fallback if widening did not stabilize in 8 iterations: havoc all
                    // loop-modified variables (keeping `iv >= start` & type ranges).
                    if !converged {
                        loop_head = entry.clone();
                        for &mv in &modified_vars {
                            loop_head.forget(mv);
                            reseed_var_type_bounds(&mut loop_head, mv, self.locals, &self.vmap);
                        }
                        loop_head.forget(iv_v);
                        reseed_var_type_bounds(&mut loop_head, iv_v, self.locals, &self.vmap);
                        if let Some((Some(slo), _)) = eval_interval(start, oct, &self.vmap) {
                            loop_head.add_lower(iv_v, slo);
                        }
                    }

                    // First check invariant preservation on a dry clone BEFORE allowing `unchecked = true`!
                    let mut invs_sound = entry_invs_ok;
                    if entry_invs_ok && !invariants.is_empty() {
                        let mut check_oct = loop_head.clone();
                        assume_lt_expr(&mut check_oct, iv_v, end, &self.vmap);
                        for inv in invariants.iter() {
                            assume_cond(&mut check_oct, inv, true, &self.vmap);
                        }
                        let mut dry = body.clone();
                        let saved_tot = self.checks_total;
                        let saved_del = self.checks_deleted;
                        let saved_res = self.residuals.len();
                        let mut br = Vec::new();
                        let mut cn = Vec::new();
                        self.exec_stmts_flow(&mut dry, &mut check_oct, &mut br, &mut cn);
                        self.checks_total = saved_tot;
                        self.checks_deleted = saved_del;
                        self.residuals.truncate(saved_res);
                        for cs in cn {
                            check_oct = check_oct.join(&cs);
                        }
                        check_oct.assign_increment(iv_v, 1);
                        for inv in invariants.iter() {
                            if !self.entails_cond(&check_oct, inv) {
                                invs_sound = false;
                                self.residuals.push(ResidualObligation {
                                    fn_name: self.fn_name.clone(),
                                    priority: FailurePriority::LoopPreservation,
                                    kind: "loop_invariant_preservation",
                                    span: inv.span(),
                                    detail: "loop invariant not preserved at back-edge".into(),
                                    known_facts: self.vmap.format_facts(&check_oct),
                                    hint: "Strengthen invariant or check counter increment.".into(),
                                });
                            }
                        }
                    }

                    // Final check pass on real `body` — ONLY assumes proved-sound invariants!
                    let mut body_oct = loop_head.clone();
                    assume_lt_expr(&mut body_oct, iv_v, end, &self.vmap);
                    if invs_sound {
                        for inv in invariants.iter() {
                            assume_cond(&mut body_oct, inv, true, &self.vmap);
                        }
                    }
                    let mut final_breaks = Vec::new();
                    let mut final_conts = Vec::new();
                    self.exec_stmts_flow(body, &mut body_oct, &mut final_breaks, &mut final_conts);
                    loop_breaks.extend(final_breaks);

                    // Sound loop exit state = normal exit (`iv >= end`) JOIN all `break` states!
                    let mut normal_exit = loop_head;
                    if let Some(ev) = expr_as_var(end, &self.vmap) {
                        normal_exit.add_diff(ev, iv_v, 0);
                    } else if let Some((Some(elo), _)) = eval_interval(end, oct, &self.vmap) {
                        normal_exit.add_lower(iv_v, elo);
                    }
                    for bs in loop_breaks {
                        normal_exit = normal_exit.join(&bs);
                    }
                    *oct = normal_exit;
                }
                IrStmt::While {
                    cond,
                    invariants,
                    body,
                    span,
                    ..
                } => {
                    self.record_line(*span, oct);
                    let modified_vars = collect_modified_vars(body, &self.vmap);

                    // Check invariants on entry.
                    let mut entry_invs_ok = true;
                    for inv in invariants.iter() {
                        if !self.entails_cond(oct, inv) {
                            entry_invs_ok = false;
                            self.residuals.push(ResidualObligation {
                                fn_name: self.fn_name.clone(),
                                priority: FailurePriority::LoopEntry,
                                kind: "loop_invariant_entry",
                                span: inv.span(),
                                detail: "while invariant not proved on entry".into(),
                                known_facts: self.vmap.format_facts(oct),
                                hint: "Ensure entry state establishes the loop invariant.".into(),
                            });
                        }
                    }

                    // Sound widening fixpoint for `while` loops!
                    let entry = oct.clone();
                    let mut widened = UnclosedOctagon::from_closed(entry.clone());
                    let mut loop_head = entry.clone();
                    let mut converged = false;
                    for iter in 0..8 {
                        let mut body_state = loop_head.clone();
                        assume_cond(&mut body_state, cond, true, &self.vmap);
                        if entry_invs_ok {
                            for inv in invariants.iter() {
                                assume_cond(&mut body_state, inv, true, &self.vmap);
                            }
                        }
                        let mut dry = body.clone();
                        let saved_tot = self.checks_total;
                        let saved_del = self.checks_deleted;
                        let saved_res = self.residuals.len();
                        let mut br = Vec::new();
                        let mut cn = Vec::new();
                        self.exec_stmts_flow(&mut dry, &mut body_state, &mut br, &mut cn);
                        self.checks_total = saved_tot;
                        self.checks_deleted = saved_del;
                        self.residuals.truncate(saved_res);
                        for cs in cn {
                            body_state = body_state.join(&cs);
                        }
                        let joined = loop_head.join(&body_state);
                        if joined.is_included_in(&loop_head) {
                            converged = true;
                            break;
                        }
                        if iter < 2 {
                            loop_head = joined;
                            widened = UnclosedOctagon::from_closed(loop_head.clone());
                        } else {
                            widened = widened.widen(&joined);
                            loop_head = widened.close_copy();
                        }
                    }
                    if !converged {
                        loop_head = entry;
                        for &mv in &modified_vars {
                            loop_head.forget(mv);
                            reseed_var_type_bounds(&mut loop_head, mv, self.locals, &self.vmap);
                        }
                    }

                    // Verify `cond` at the converged `loop_head` and run final body pass.
                    self.check_pure_expr(cond, &loop_head);
                    let mut body_oct = loop_head.clone();
                    assume_cond(&mut body_oct, cond, true, &self.vmap);
                    let mut final_breaks = Vec::new();
                    let mut final_conts = Vec::new();
                    self.exec_stmts_flow(body, &mut body_oct, &mut final_breaks, &mut final_conts);
                    let mut exit = loop_head;
                    assume_cond(&mut exit, cond, false, &self.vmap);
                    for bs in final_breaks {
                        exit = exit.join(&bs);
                    }
                    *oct = exit;
                }
                IrStmt::WithLock { body, span, .. } => {
                    self.record_line(*span, oct);
                    self.exec_stmts_flow(body, oct, break_states, cont_states);
                }
                IrStmt::Match {
                    scrutinee,
                    arms,
                    span,
                    ..
                } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(scrutinee, oct);
                    let mut exit = ClosedOctagon::bottom(self.vmap.n());
                    for arm in arms.iter_mut() {
                        let mut ao = oct.clone();
                        self.exec_stmts_flow(&mut arm.body, &mut ao, break_states, cont_states);
                        exit = exit.join(&ao);
                    }
                    *oct = exit;
                }
                IrStmt::SwitchInt {
                    scrutinee,
                    arms,
                    default,
                    span,
                } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(scrutinee, oct);
                    let mut exit = ClosedOctagon::bottom(self.vmap.n());
                    let sv = expr_as_var(scrutinee, &self.vmap);
                    for arm in arms.iter_mut() {
                        let mut ao = oct.clone();
                        if let (Some(v), [val]) = (sv, arm.values.as_slice()) {
                            ao.add_range(v, *val, *val);
                        }
                        self.exec_stmts_flow(&mut arm.body, &mut ao, break_states, cont_states);
                        exit = exit.join(&ao);
                    }
                    let mut def_o = oct.clone();
                    self.exec_stmts_flow(default, &mut def_o, break_states, cont_states);
                    exit = exit.join(&def_o);
                    *oct = exit;
                }
                IrStmt::Return { value, span } => {
                    self.record_line(*span, oct);
                    if let Some(v) = value {
                        self.check_pure_expr(v, oct);
                    }
                    *oct = ClosedOctagon::bottom(self.vmap.n());
                }
                IrStmt::Give { value, span } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(value, oct);
                }
                IrStmt::Fail { value, span } => {
                    self.record_line(*span, oct);
                    self.check_pure_expr(value, oct);
                    *oct = ClosedOctagon::bottom(self.vmap.n());
                }
                IrStmt::DropLocal { span, .. } => {
                    self.record_line(*span, oct);
                }
                IrStmt::Break(_) => {
                    break_states.push(oct.clone());
                    *oct = ClosedOctagon::bottom(self.vmap.n());
                }
                IrStmt::Continue(_) => {
                    cont_states.push(oct.clone());
                    *oct = ClosedOctagon::bottom(self.vmap.n());
                }
            }
        }
    }

    fn check_pure_expr(&mut self, expr: &mut PureExpr, oct: &ClosedOctagon) {
        match expr {
            PureExpr::Binary {
                op,
                lhs,
                rhs,
                ty,
                unchecked,
                span,
            } => {
                if *op == BinOp::And {
                    self.check_pure_expr(lhs, oct);
                    let mut rhs_oct = oct.clone();
                    assume_cond(&mut rhs_oct, lhs, true, &self.vmap);
                    if !rhs_oct.is_bottom() {
                        self.check_pure_expr(rhs, &rhs_oct);
                    }
                    return;
                }
                if *op == BinOp::Or {
                    self.check_pure_expr(lhs, oct);
                    let mut rhs_oct = oct.clone();
                    assume_cond(&mut rhs_oct, lhs, false, &self.vmap);
                    if !rhs_oct.is_bottom() {
                        self.check_pure_expr(rhs, &rhs_oct);
                    }
                    return;
                }
                self.check_pure_expr(lhs, oct);
                self.check_pure_expr(rhs, oct);
                let is_trapping_arith = matches!(
                    op,
                    BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem
                );
                if is_trapping_arith && ty.is_int() {
                    self.checks_total += 1;
                    if self.prove_arith_no_trap(*op, lhs, rhs, *ty, oct) {
                        *unchecked = true;
                        self.checks_deleted += 1;
                    } else {
                        self.residuals.push(ResidualObligation {
                            fn_name: self.fn_name.clone(),
                            priority: FailurePriority::BoundsOrOverflow,
                            kind: "arith_overflow",
                            span: *span,
                            detail: format!("cannot prove `{op:?}` does not overflow/trap on `{ty:?}`"),
                            known_facts: self.vmap.format_facts(oct),
                            hint: "Add an upper/lower bound in `requires:`/`invariant`, or use explicit wrapping (`+%`, `-%`, `*%`).".into(),
                        });
                    }
                }
            }
            PureExpr::Unary { expr: inner, .. } => self.check_pure_expr(inner, oct),
            PureExpr::FieldGet { base, .. } => self.check_pure_expr(base, oct),
            PureExpr::RecordLit { fields, .. } | PureExpr::SumLit { fields, .. } => {
                for fe in fields {
                    self.check_pure_expr(fe, oct);
                }
            }
            _ => {}
        }
    }

    fn prove_arith_no_trap(
        &mut self,
        op: BinOp,
        lhs: &PureExpr,
        rhs: &PureExpr,
        ty: Ty,
        oct: &ClosedOctagon,
    ) -> bool {
        let Ty::Scalar(s) = ty else { return false };
        let Some((tlo, thi)) = s.bounds() else {
            return false;
        };
        let (Some((Some(alo), Some(ahi))), Some((Some(blo), Some(bhi)))) = (
            eval_interval(lhs, oct, &self.vmap),
            eval_interval(rhs, oct, &self.vmap),
        ) else {
            return false;
        };
        match op {
            BinOp::Add => alo.checked_add(blo).is_some_and(|v| v >= tlo)
                && ahi.checked_add(bhi).is_some_and(|v| v <= thi),
            BinOp::Sub => {
                // Also handle relational `a >= b` for unsigned `a - b`!
                if alo.checked_sub(bhi).is_some_and(|v| v >= tlo)
                    && ahi.checked_sub(blo).is_some_and(|v| v <= thi)
                {
                    return true;
                }
                if !s.is_signed() {
                    if let (Some(av), Some(bv)) = (expr_as_var(lhs, &self.vmap), expr_as_var(rhs, &self.vmap)) {
                        if oct.diff_upper(bv, av).is_some_and(|d| d <= 0) && ahi <= thi {
                            return true;
                        }
                    }
                }
                false
            }
            BinOp::Mul => {
                let prods = [
                    alo.checked_mul(blo),
                    alo.checked_mul(bhi),
                    ahi.checked_mul(blo),
                    ahi.checked_mul(bhi),
                ];
                prods
                    .iter()
                    .all(|p| p.is_some_and(|v| v >= tlo && v <= thi))
            }
            BinOp::Div | BinOp::Rem => {
                let nonzero = blo > 0 || bhi < 0;
                let no_min_div_neg1 = !s.is_signed() || alo > tlo || blo > -1 || bhi < -1;
                nonzero && no_min_div_neg1
            }
            _ => true,
        }
    }

    fn prove_in_bounds(
        &mut self,
        slice: LocalId,
        index: &PureExpr,
        width: i128,
        oct: &ClosedOctagon,
        span: Span,
        op_name: &str,
    ) -> bool {
        self.checks_total += 1;
        let Some(&len_v) = self.vmap.len_var.get(&slice) else {
            self.residuals.push(ResidualObligation {
                fn_name: self.fn_name.clone(),
                priority: FailurePriority::BoundsOrOverflow,
                kind: "bounds_check",
                span,
                detail: format!("{op_name}: slice length not tracked in octagon pack"),
                known_facts: self.vmap.format_facts(oct),
                hint: "Keep hot slices within the first 24 variables or hoist length.".into(),
            });
            return false;
        };

        // 1. Direct octagon check for `idx` = `var + c`: prove `var + c >= 0` and `var - len <= -(c + width)`.
        if let Some((iv, c)) = eval_var_plus_const(index, &self.vmap) {
            let nonneg = oct.bounds(iv).0.is_some_and(|lo| lo + c >= 0);
            let upper = oct.diff_upper(iv, len_v).is_some_and(|d| d <= -(c + width));
            if nonneg && upper {
                self.checks_deleted += 1;
                return true;
            }
        }
        // 1b. Handle wrapping `var +% c` when `var >= 0` and `var <= len - (c + width)` (no u32 wrap!).
        if let PureExpr::Binary {
            op: BinOp::WrapAdd,
            lhs,
            rhs,
            ..
        } = index
        {
            if let (Some(iv), PureExpr::Int(c, _, _)) = (expr_as_var(lhs, &self.vmap), rhs.as_ref())
            {
                let nonneg = oct.bounds(iv).0.is_some_and(|lo| lo >= 0) && *c >= 0;
                let upper = oct.diff_upper(iv, len_v).is_some_and(|d| d <= -(*c + width));
                if nonneg && upper {
                    self.checks_deleted += 1;
                    return true;
                }
            }
        }
        // 2. Constant index check `0 <= k` and `k + width <= len`.
        if let Some((Some(lo), Some(hi))) = eval_interval(index, oct, &self.vmap) {
            if lo >= 0 {
                if let Some(len_lo) = oct.bounds(len_v).0 {
                    if hi + width <= len_lo {
                        self.checks_deleted += 1;
                        return true;
                    }
                }
            }
        }
        // 3. Farkas linear-combination fallback (`sum(c_i * x_i) - len <= -width`).
        if let Some((terms, c)) = eval_linear_form(index, &self.vmap) {
            let mut goal_terms = terms;
            goal_terms.push((len_v, -1));
            let goal = LinIneq::from_terms(goal_terms, -(c + width));
            let hyps = self.vmap.collect_lin_hyps(oct);
            if let Some(cert) = prove_farkas(&hyps, &goal) {
                let nonneg = eval_interval(index, oct, &self.vmap)
                    .and_then(|(lo, _)| lo)
                    .is_some_and(|lo| lo >= 0);
                if nonneg {
                    self.farkas_certs.push(cert);
                    self.checks_deleted += 1;
                    return true;
                }
            }
        }

        let sname = &self.locals[slice.0 as usize].name;
        self.residuals.push(ResidualObligation {
            fn_name: self.fn_name.clone(),
            priority: FailurePriority::BoundsOrOverflow,
            kind: "bounds_check",
            span,
            detail: format!("{op_name}: could not prove `0 <= idx` and `idx + {width} <= {sname}.len`"),
            known_facts: self.vmap.format_facts(oct),
            hint: format!("Add `requires: {sname}.len >= ...` or a loop `invariant` bounding the index."),
        });
        false
    }

    fn apply_var_assign(&self, dst_v: usize, value: &PureExpr, oct: &mut ClosedOctagon) {
        // Fast path: invertible `x <- x + c` preserves tight closure in `O(N)`!
        if let Some((v, c)) = eval_var_plus_const(value, &self.vmap) {
            if v == dst_v {
                oct.assign_increment(dst_v, c);
                return;
            }
            // Non-invertible `x <- y + c`: `oct` is already tightly closed, so forget then relate.
            oct.forget(dst_v);
            oct.add_eq_offset(dst_v, v, c);
            return;
        }
        // Constant or general interval assignment — clamp to declared scalar type bounds!
        let iv = eval_interval(value, oct, &self.vmap);
        oct.forget(dst_v);
        reseed_var_type_bounds(oct, dst_v, self.locals, &self.vmap);
        if let Some((lo, hi)) = iv {
            if let Some(l) = lo {
                oct.add_lower(dst_v, l);
            }
            if let Some(h) = hi {
                oct.add_upper(dst_v, h);
            }
        }
    }

    fn entails_cond(&self, oct: &ClosedOctagon, cond: &PureExpr) -> bool {
        match cond {
            PureExpr::Binary {
                op: BinOp::And,
                lhs,
                rhs,
                ..
            } => self.entails_cond(oct, lhs) && self.entails_cond(oct, rhs),
            _ => {
                let mut neg = oct.clone();
                assume_cond(&mut neg, cond, false, &self.vmap);
                neg.is_bottom()
            }
        }
    }
}

