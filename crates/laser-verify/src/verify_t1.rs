//! Tier-1 relational abstract interpreter (`verify_t1`), check deletion, priority-ordered
//! `RepairPacket`, and `--spec-lock` / `--spec-audit` anti-reward-hacking ratchet.
//!
//! @ref LLP 0011.000#5-verification-engine-spec-verify_t0-verify_t1-verify_t2--anti-reward-hacking — verify_t1

use std::collections::BTreeMap;

use laser_ir::*;
use laser_syntax::{BinOp, Span};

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
    pub facts_by_line: BTreeMap<u32, Vec<String>>,
}

/// Complete verification + priority-ordered `RepairPacket` output for a module.
#[derive(Clone, Debug)]
pub struct VerifyReport {
    pub functions: Vec<FnVerifyReport>,
    pub verified_fns: u32,
    pub total_errors: u32,
    pub total_warnings: u32,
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
/// proven-safe slice load/store/eq_at and checked arithmetic op.
pub fn verify_module(module: &mut IrModule) -> VerifyReport {
    let mut reports = Vec::new();
    let mut all_residuals = Vec::new();
    let mut verified_fns = 0u32;

    let src_lines = line_starts(&module.source);

    for f in &mut module.functions {
        let rep = verify_function(f, &src_lines);
        if rep.residuals.is_empty() {
            verified_fns += 1;
        }
        all_residuals.extend(rep.residuals.clone());
        reports.push(rep);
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
        repair_queue: all_residuals,
    }
}

pub(crate) struct VarMap {
    /// Map `LocalId` (scalar integer) -> octagon var index.
    pub(crate) local_var: BTreeMap<LocalId, usize>,
    /// Map `LocalId` (slice/slab/frame) -> octagon var index for its `.len` / `.cap`.
    pub(crate) len_var: BTreeMap<LocalId, usize>,
    names: Vec<String>,
}

impl VarMap {
    pub(crate) fn build(f: &IrFunction) -> Self {
        let mut local_var = BTreeMap::new();
        let mut len_var = BTreeMap::new();
        let mut names = Vec::new();
        // Pack only slices/containers + user-named integer variables (skipping ephemeral `__t*`
        // ANF temporaries!) so octagon dimension stays tight (`k <= 24`, keeping closure < 1 ms!).
        const MAX_PACK: usize = 24;
        for l in &f.locals {
            if names.len() >= MAX_PACK {
                break;
            }
            if matches!(
                l.ty,
                Ty::Slice { .. }
                    | Ty::SlabView(_)
                    | Ty::FrameBuffer(_)
                    | Ty::Arena(_)
                    | Ty::ArenaScalar(_)
                    | Ty::ArenaHandle(_)
                    | Ty::Pool(_)
            ) {
                let idx = names.len();
                len_var.insert(l.id, idx);
                names.push(format!("{}.len", l.name));
            }
        }
        for l in &f.locals {
            if names.len() >= MAX_PACK {
                break;
            }
            if l.ty.is_int() && !l.name.starts_with("__t") {
                let idx = names.len();
                local_var.insert(l.id, idx);
                names.push(l.name.clone());
            }
        }
        Self {
            local_var,
            len_var,
            names,
        }
    }

    pub(crate) fn n(&self) -> usize {
        self.names.len()
    }

    fn format_facts(&self, oct: &ClosedOctagon) -> Vec<String> {
        let mut out = Vec::new();
        if oct.is_bottom() {
            out.push("unreachable (bottom)".into());
            return out;
        }
        for i in 0..self.n() {
            let (lo, hi) = oct.bounds(i);
            if lo.is_some() || hi.is_some() {
                let lo_s = lo.map(|v| v.to_string()).unwrap_or_else(|| "-inf".into());
                let hi_s = hi.map(|v| v.to_string()).unwrap_or_else(|| "+inf".into());
                out.push(format!("{} in [{lo_s}, {hi_s}]", self.names[i]));
            }
            for j in 0..self.n() {
                if i != j {
                    if let Some(d) = oct.diff_upper(i, j) {
                        if d.abs() <= 4 {
                            out.push(format!("{} - {} <= {d}", self.names[i], self.names[j]));
                        }
                    }
                }
            }
        }
        out
    }

    fn collect_lin_hyps(&self, oct: &ClosedOctagon) -> Vec<LinIneq> {
        let mut hyps = Vec::new();
        if oct.is_bottom() {
            return hyps;
        }
        for i in 0..self.n() {
            let (lo, hi) = oct.bounds(i);
            if let Some(h) = hi {
                hyps.push(LinIneq::from_terms([(i, 1)], h));
            }
            if let Some(l) = lo {
                hyps.push(LinIneq::from_terms([(i, -1)], -l));
            }
            for j in 0..self.n() {
                if i != j {
                    if let Some(d) = oct.diff_upper(i, j) {
                        hyps.push(LinIneq::from_terms([(i, 1), (j, -1)], d));
                    }
                    if let Some(s) = oct.sum_upper(i, j) {
                        hyps.push(LinIneq::from_terms([(i, 1), (j, 1)], s));
                    }
                }
            }
        }
        hyps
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
            oct.add_range(lv, 0, i32::MAX as i128);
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
    FnVerifyReport {
        fn_name: verifier.fn_name,
        checks_total: verifier.checks_total,
        checks_deleted: verifier.checks_deleted,
        farkas_certs: verifier.farkas_certs.len(),
        residuals: verifier.residuals,
        certified_bounds_eliminated: all_deleted,
        certified_no_trap: all_deleted,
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
                        oct.add_range(lv, 0, u32::MAX as i128);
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
                        oct.add_range(lv, 0, u32::MAX as i128);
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
                        // Sound havoc of any scalar passed `out`/`inout` to a callee!
                        if matches!(mode, laser_syntax::ParamMode::Out | laser_syntax::ParamMode::InOut) {
                            if let PureExpr::Local(lid, _, _) = a {
                                if let Some(&v) = self.vmap.local_var.get(lid) {
                                    oct.forget(v);
                                    if let Ty::Scalar(sc) = self.locals[lid.0 as usize].ty {
                                        if let Some((lo, hi)) = sc.bounds() {
                                            oct.add_range(v, lo, hi);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if let Some(d) = dst {
                        if let Some(&v) = self.vmap.local_var.get(d) {
                            oct.forget(v);
                            if let Ty::Scalar(sc) = self.locals[d.0 as usize].ty {
                                if let Some((lo, hi)) = sc.bounds() {
                                    oct.add_range(v, lo, hi);
                                }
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

fn collect_modified_vars(stmts: &[IrStmt], vmap: &VarMap) -> Vec<usize> {
    let mut out = Vec::new();
    fn walk(stmts: &[IrStmt], vmap: &VarMap, out: &mut Vec<usize>) {
        for s in stmts {
            match s {
                IrStmt::Let { dst, .. }
                | IrStmt::Assign { dst, .. }
                | IrStmt::SliceLoad { dst, .. }
                | IrStmt::SliceReadLe { dst, .. }
                | IrStmt::ArenaGet { dst, .. }
                | IrStmt::CageLoad { dst, .. } => {
                    if let Some(&v) = vmap.local_var.get(dst) {
                        if !out.contains(&v) {
                            out.push(v);
                        }
                    }
                }
                IrStmt::ArenaPush { arena, .. } => {
                    if let Some(&v) = vmap.len_var.get(arena) {
                        if !out.contains(&v) {
                            out.push(v);
                        }
                    }
                }
                IrStmt::PoolInsert { pool, .. } | IrStmt::PoolRemove { pool, .. } => {
                    if let Some(&v) = vmap.len_var.get(pool) {
                        if !out.contains(&v) {
                            out.push(v);
                        }
                    }
                }
                IrStmt::Call { dst, args, .. } | IrStmt::BuiltinCall { dst, args, .. } => {
                    if let Some(d) = dst {
                        if let Some(&v) = vmap.local_var.get(d) {
                            if !out.contains(&v) {
                                out.push(v);
                            }
                        }
                    }
                    for (m, a) in args {
                        if matches!(m, laser_syntax::ParamMode::Out | laser_syntax::ParamMode::InOut) {
                            if let PureExpr::Local(l, _, _) = a {
                                if let Some(&v) = vmap.local_var.get(l) {
                                    if !out.contains(&v) {
                                        out.push(v);
                                    }
                                }
                            }
                        }
                    }
                }
                IrStmt::If { then_body, else_body, .. } => {
                    walk(then_body, vmap, out);
                    walk(else_body, vmap, out);
                }
                IrStmt::ForCounted { iv, body, .. } => {
                    if let Some(&v) = vmap.local_var.get(iv) {
                        if !out.contains(&v) {
                            out.push(v);
                        }
                    }
                    walk(body, vmap, out);
                }
                IrStmt::While { body, .. } | IrStmt::WithLock { body, .. } => walk(body, vmap, out),
                IrStmt::Match { arms, .. } => {
                    for a in arms {
                        walk(&a.body, vmap, out);
                    }
                }
                _ => {}
            }
        }
    }
    walk(stmts, vmap, &mut out);
    out
}

fn reseed_var_type_bounds(oct: &mut ClosedOctagon, v: usize, locals: &[LocalDecl], vmap: &VarMap) {
    for (&lid, &idx) in &vmap.local_var {
        if idx == v {
            if let Ty::Scalar(s) = locals[lid.0 as usize].ty {
                if let Some((lo, hi)) = s.bounds() {
                    oct.add_range(v, lo, hi);
                }
            }
            break;
        }
    }
}

pub(crate) fn assume_cond(oct: &mut ClosedOctagon, cond: &PureExpr, want_true: bool, vmap: &VarMap) {
    match cond {
        PureExpr::Bool(b, _) => {
            if *b != want_true {
                *oct = ClosedOctagon::bottom(oct.vars());
            }
        }
        PureExpr::Unary {
            op: laser_syntax::UnaryOp::Not,
            expr,
            ..
        } => assume_cond(oct, expr, !want_true, vmap),
        PureExpr::Binary { op, lhs, rhs, .. } => match (op, want_true) {
            (BinOp::And, true) => {
                assume_cond(oct, lhs, true, vmap);
                assume_cond(oct, rhs, true, vmap);
            }
            (BinOp::Or, false) => {
                assume_cond(oct, lhs, false, vmap);
                assume_cond(oct, rhs, false, vmap);
            }
            (BinOp::Le, true) | (BinOp::Gt, false) => assume_le(oct, lhs, rhs, 0, vmap),
            (BinOp::Lt, true) | (BinOp::Ge, false) => assume_le(oct, lhs, rhs, -1, vmap),
            (BinOp::Ge, true) | (BinOp::Lt, false) => assume_le(oct, rhs, lhs, 0, vmap),
            (BinOp::Gt, true) | (BinOp::Le, false) => assume_le(oct, rhs, lhs, -1, vmap),
            (BinOp::Eq, true) | (BinOp::Ne, false) => {
                assume_le(oct, lhs, rhs, 0, vmap);
                assume_le(oct, rhs, lhs, 0, vmap);
            }
            (BinOp::Ne, true) | (BinOp::Eq, false) => {
                // Refine `x != c` when `c` equals the current lower or upper endpoint!
                if let (Some(v), Some((Some(c), Some(c2)))) =
                    (expr_as_var(lhs, vmap), eval_interval(rhs, oct, vmap))
                {
                    if c == c2 {
                        let (lo, hi) = oct.bounds(v);
                        if lo == Some(c) {
                            oct.add_lower(v, c + 1);
                        } else if hi == Some(c) {
                            oct.add_upper(v, c - 1);
                        }
                    }
                }
            }
            _ => {}
        },
        _ => {}
    }
}

/// Conjoin `lhs - rhs <= off` into `oct`.
fn assume_le(oct: &mut ClosedOctagon, lhs: &PureExpr, rhs: &PureExpr, off: i128, vmap: &VarMap) {
    match (eval_var_plus_const(lhs, vmap), eval_var_plus_const(rhs, vmap)) {
        (Some((lv, lc)), Some((rv, rc))) => {
            oct.add_diff(lv, rv, off + rc - lc);
        }
        (Some((lv, lc)), None) => {
            if let Some((_, Some(rhi))) = eval_interval(rhs, oct, vmap) {
                oct.add_upper(lv, rhi + off - lc);
            }
        }
        (None, Some((rv, rc))) => {
            if let Some((Some(llo), _)) = eval_interval(lhs, oct, vmap) {
                oct.add_lower(rv, llo - off - rc);
            }
        }
        (None, None) => {
            // Handle `a + b <= c` (sum upper bound!).
            if let PureExpr::Binary {
                op: BinOp::Add,
                lhs: a,
                rhs: b,
                ..
            } = lhs
            {
                if let (Some(av), Some(bv)) = (expr_as_var(a, vmap), expr_as_var(b, vmap)) {
                    if let Some((_, Some(rhi))) = eval_interval(rhs, oct, vmap) {
                        oct.add_sum_upper(av, bv, rhi + off);
                    }
                }
            }
        }
    }
    // Also propagate difference-vs-constant forms (`a - b <= c` and `c <= a - b`),
    // including wrapping `a -% b` when `b <= a` is already proved in `oct`!
    if let Some((av, bv, is_wrap)) = extract_var_diff(lhs, vmap) {
        if !is_wrap || oct.diff_upper(bv, av).is_some_and(|d| d <= 0) {
            if let Some((_, Some(rhi))) = eval_interval(rhs, oct, vmap) {
                oct.add_diff(av, bv, rhi + off);
            }
        }
    }
    if let Some((av, bv, is_wrap)) = extract_var_diff(rhs, vmap) {
        if !is_wrap || oct.diff_upper(bv, av).is_some_and(|d| d <= 0) {
            if let Some((Some(llo), _)) = eval_interval(lhs, oct, vmap) {
                oct.add_diff(bv, av, off - llo);
            }
        }
    }
}

fn extract_var_diff(expr: &PureExpr, vmap: &VarMap) -> Option<(usize, usize, bool)> {
    if let PureExpr::Binary { op, lhs, rhs, .. } = expr {
        if matches!(op, BinOp::Sub | BinOp::WrapSub) {
            if let (Some(av), Some(bv)) = (expr_as_var(lhs, vmap), expr_as_var(rhs, vmap)) {
                return Some((av, bv, *op == BinOp::WrapSub));
            }
        }
    }
    None
}

fn assume_lt_expr(oct: &mut ClosedOctagon, lhs_v: usize, rhs: &PureExpr, vmap: &VarMap) {
    if let Some((rv, rc)) = eval_var_plus_const(rhs, vmap) {
        oct.add_diff(lhs_v, rv, rc - 1);
    } else if let Some((_, Some(rhi))) = eval_interval(rhs, oct, vmap) {
        oct.add_upper(lhs_v, rhi - 1);
    }
}

fn expr_as_var(expr: &PureExpr, vmap: &VarMap) -> Option<usize> {
    match expr {
        PureExpr::Local(lid, _, _) => vmap.local_var.get(lid).copied(),
        PureExpr::SliceLen { slice, .. } => vmap.len_var.get(slice).copied(),
        PureExpr::ContainerLen { container, .. } => vmap.len_var.get(container).copied(),
        _ => None,
    }
}

fn eval_var_plus_const(expr: &PureExpr, vmap: &VarMap) -> Option<(usize, i128)> {
    if let Some(v) = expr_as_var(expr, vmap) {
        return Some((v, 0));
    }
    if let PureExpr::Binary { op, lhs, rhs, .. } = expr {
        match op {
            BinOp::Add => {
                if let (Some(v), PureExpr::Int(c, _, _)) = (expr_as_var(lhs, vmap), rhs.as_ref()) {
                    return Some((v, *c));
                }
                if let (PureExpr::Int(c, _, _), Some(v)) = (lhs.as_ref(), expr_as_var(rhs, vmap)) {
                    return Some((v, *c));
                }
            }
            BinOp::Sub => {
                if let (Some(v), PureExpr::Int(c, _, _)) = (expr_as_var(lhs, vmap), rhs.as_ref()) {
                    return Some((v, -*c));
                }
            }
            _ => {}
        }
    }
    None
}

fn eval_linear_form(expr: &PureExpr, vmap: &VarMap) -> Option<(Vec<(usize, i128)>, i128)> {
    match expr {
        PureExpr::Int(c, _, _) => Some((Vec::new(), *c)),
        _ if expr_as_var(expr, vmap).is_some() => Some((vec![(expr_as_var(expr, vmap)?, 1)], 0)),
        PureExpr::Binary {
            op: BinOp::Add,
            lhs,
            rhs,
            ..
        } => {
            let (mut lt, lc) = eval_linear_form(lhs, vmap)?;
            let (rt, rc) = eval_linear_form(rhs, vmap)?;
            lt.extend(rt);
            Some((lt, lc + rc))
        }
        PureExpr::Binary {
            op: BinOp::Sub,
            lhs,
            rhs,
            ..
        } => {
            let (mut lt, lc) = eval_linear_form(lhs, vmap)?;
            let (rt, rc) = eval_linear_form(rhs, vmap)?;
            for (v, c) in rt {
                lt.push((v, -c));
            }
            Some((lt, lc - rc))
        }
        _ => None,
    }
}

fn eval_interval(
    expr: &PureExpr,
    oct: &ClosedOctagon,
    vmap: &VarMap,
) -> Option<(Option<i128>, Option<i128>)> {
    match expr {
        PureExpr::Int(c, _, _) => Some((Some(*c), Some(*c))),
        PureExpr::Byte(b, _) => Some((Some(*b as i128), Some(*b as i128))),
        PureExpr::Local(lid, ty, _) => {
            if let Some(&v) = vmap.local_var.get(lid) {
                Some(oct.bounds(v))
            } else if let Ty::Scalar(s) = ty {
                s.bounds().map(|(lo, hi)| (Some(lo), Some(hi)))
            } else {
                None
            }
        }
        PureExpr::SliceLen { slice, .. } => vmap.len_var.get(slice).map(|&v| oct.bounds(v)),
        PureExpr::ContainerLen { container, .. } => {
            vmap.len_var.get(container).map(|&v| oct.bounds(v))
        }
        PureExpr::Cast { to, .. } => to.bounds().map(|(lo, hi)| (Some(lo), Some(hi))),
        PureExpr::Binary { op, lhs, rhs, .. } => {
            let (Some((alo, ahi)), Some((blo, bhi))) =
                (eval_interval(lhs, oct, vmap), eval_interval(rhs, oct, vmap))
            else {
                return None;
            };
            match op {
                BinOp::Add => Some((
                    alo.zip(blo).and_then(|(a, b)| a.checked_add(b)),
                    ahi.zip(bhi).and_then(|(a, b)| a.checked_add(b)),
                )),
                BinOp::Sub => Some((
                    alo.zip(bhi).and_then(|(a, b)| a.checked_sub(b)),
                    ahi.zip(blo).and_then(|(a, b)| a.checked_sub(b)),
                )),
                _ => None,
            }
        }
        _ => None,
    }
}

fn line_starts(src: &str) -> Vec<u32> {
    let mut starts = vec![0u32];
    for (i, b) in src.bytes().enumerate() {
        if b == b'\n' {
            starts.push((i + 1) as u32);
        }
    }
    starts
}

fn offset_to_line(starts: &[u32], off: u32) -> u32 {
    match starts.binary_search(&off) {
        Ok(i) => (i + 1) as u32,
        Err(i) => i.max(1) as u32,
    }
}
