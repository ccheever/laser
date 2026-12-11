//! Lean 4 Edge-2 Runner (`laser-lean-check`), JSON Mask Parser, and Fail-Closed `SiteId`-Bijection
//! Mask Applicator (`LLP 0018.000 §1.3`, `Opus Pass 2 #2`).
//!
//! Split out of `witness.rs` to stay cleanly under the 1,500-LOC source cap.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use laser_ir::*;
use laser_syntax::{BinOp, UnaryOp};

/// Output of `laser-lean-check` for one function.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LeanFnMask {
    pub fn_id: u32,
    pub cutpoints_ok: bool,
    pub approved_sites: Vec<u32>,
    pub certified_ens: Vec<u32>,
}

/// Complete module verdict returned by `laser-lean-check`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LeanCheckMask {
    pub fn_masks: Vec<LeanFnMask>,
    pub total_sites: u32,
    pub approved_sites: u32,
}

/// Locate the compiled `laser-lean-check` binary (via `LASER_LEAN_CHECK` env var or repo `lean/LaserCheck/.lake/build/bin/laser-lean-check`).
pub fn find_lean_check_bin() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("LASER_LEAN_CHECK") {
        let pb = PathBuf::from(p);
        if pb.is_file() {
            return Some(pb);
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        for anc in cwd.ancestors() {
            let cand = anc.join("lean/LaserCheck/.lake/build/bin/laser-lean-check");
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    None
}

/// Parse the JSON output of `laser-lean-check` cleanly with zero external crates.
fn parse_mask_json(json: &str, total_sites: u32) -> Result<LeanCheckMask, String> {
    let mut masks = Vec::new();
    let mut approved_total = 0u32;
    let mut rest = json;
    while let Some(pos) = rest.find("\"fn_id\":") {
        rest = &rest[pos + 8..];
        let fn_id = parse_leading_u32(rest).ok_or("bad fn_id")?;
        let cut_pos = rest.find("\"cutpoints_ok\":").ok_or("missing cutpoints_ok")?;
        let cutpoints_ok = rest[cut_pos + 15..].trim_start().starts_with("true");
        let app_pos = rest.find("\"approved_sites\":[").ok_or("missing approved_sites")?;
        let app_tail = &rest[app_pos + 18..];
        let app_end = app_tail.find(']').ok_or("unclosed approved_sites")?;
        let approved_sites = parse_u32_csv(&app_tail[..app_end]);
        approved_total += approved_sites.len() as u32;
        let ens_pos = rest.find("\"certified_ens\":[").ok_or("missing certified_ens")?;
        let ens_tail = &rest[ens_pos + 17..];
        let ens_end = ens_tail.find(']').ok_or("unclosed certified_ens")?;
        let certified_ens = parse_u32_csv(&ens_tail[..ens_end]);
        masks.push(LeanFnMask {
            fn_id,
            cutpoints_ok,
            approved_sites,
            certified_ens,
        });
        rest = &ens_tail[ens_end + 1..];
    }
    Ok(LeanCheckMask {
        fn_masks: masks,
        total_sites,
        approved_sites: approved_total,
    })
}

fn parse_leading_u32(s: &str) -> Option<u32> {
    let trimmed = s.trim_start();
    let end = trimmed
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(trimmed.len());
    trimmed[..end].parse::<u32>().ok()
}

fn parse_u32_csv(s: &str) -> Vec<u32> {
    s.split(',')
        .filter_map(|part| part.trim().parse::<u32>().ok())
        .collect()
}

/// Run `laser-lean-check` on `lsrw_path` (optionally also emitting a `--emit-kernel` `.lean` file!).
pub fn run_lean_check(
    bin: &Path,
    lsrw_path: &Path,
    total_sites: u32,
    emit_kernel_out: Option<&Path>,
) -> Result<LeanCheckMask, String> {
    let mut cmd = Command::new(bin);
    cmd.arg(lsrw_path);
    if let Some(ko) = emit_kernel_out {
        cmd.arg("--emit-kernel").arg(ko);
    }
    let out = cmd
        .output()
        .map_err(|e| format!("failed to spawn laser-lean-check: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "laser-lean-check failed ({}): {}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    let stdout = String::from_utf8_lossy(&out.stdout);
    parse_mask_json(&stdout, total_sites)
}

/// Fail-closed mask application (`Opus Pass 2 #2`):
/// 1. Clears EVERY `unchecked` flag on `module` to `false` first!
/// 2. Walks `module` in exact deterministic `SiteId` order matching `build_module_lsrw`,
///    verifies the 1-to-1 `SiteId` bijection (`assigned == mask.total_sites`), and sets
///    `unchecked = true` ONLY for `SiteId`s approved by `laser-lean-check`!
pub fn apply_lean_mask_fail_closed(module: &mut IrModule, mask: &LeanCheckMask) -> Result<(), String> {
    let mut total_applied_sites = 0u32;
    for f in &mut module.functions {
        let approved: BTreeSet<u32> = mask
            .fn_masks
            .iter()
            .find(|fm| fm.fn_id == f.id.0 && fm.cutpoints_ok)
            .map(|fm| fm.approved_sites.iter().copied().collect())
            .unwrap_or_default();
        let mut next_site = 0u32;
        apply_stmts_mask(&mut f.body, &approved, &mut next_site);
        total_applied_sites += next_site;
    }
    if total_applied_sites != mask.total_sites {
        return Err(format!(
            "SiteId bijection mismatch between CheckIr ({}) and IrModule ({total_applied_sites})",
            mask.total_sites
        ));
    }
    Ok(())
}

fn apply_expr_mask(e: &mut PureExpr, approved: &BTreeSet<u32>, next_site: &mut u32) {
    match e {
        PureExpr::Cast { expr, .. } => apply_expr_mask(expr, approved, next_site),
        PureExpr::Unary { op: UnaryOp::Neg, expr, ty, unchecked, .. } => {
            apply_expr_mask(expr, approved, next_site);
            if matches!(ty, Ty::Scalar(ScalarTy::I32 | ScalarTy::I64)) {
                let sid = *next_site;
                *next_site += 1;
                *unchecked = approved.contains(&sid);
            }
        }
        PureExpr::Unary { expr, .. } => apply_expr_mask(expr, approved, next_site),
        PureExpr::Binary { op, lhs, rhs, ty, unchecked, .. } => {
            apply_expr_mask(lhs, approved, next_site);
            apply_expr_mask(rhs, approved, next_site);
            if matches!(op, BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem) && ty.is_int() {
                let sid = *next_site;
                *next_site += 1;
                *unchecked = approved.contains(&sid);
            }
        }
        PureExpr::FieldGet { base, .. } => apply_expr_mask(base, approved, next_site),
        PureExpr::RecordLit { fields, .. } | PureExpr::SumLit { fields, .. } => {
            for fe in fields {
                apply_expr_mask(fe, approved, next_site);
            }
        }
        PureExpr::WhenIs { scrutinee, body, .. } => {
            apply_expr_mask(scrutinee, approved, next_site);
            apply_expr_mask(body, approved, next_site);
        }
        PureExpr::Forall { guard, body, .. } => {
            apply_expr_mask(guard, approved, next_site);
            apply_expr_mask(body, approved, next_site);
        }
        PureExpr::ErrorWrap { inner, .. } => apply_expr_mask(inner, approved, next_site),
        PureExpr::Int(_, _, _)
        | PureExpr::Float(_, _, _)
        | PureExpr::Bool(_, _)
        | PureExpr::Byte(_, _)
        | PureExpr::ByteStr(_, _)
        | PureExpr::RomRef { .. }
        | PureExpr::Local(_, _, _)
        | PureExpr::SliceLen { .. }
        | PureExpr::ContainerLen { .. }
        | PureExpr::ResultVal(_, _)
        | PureExpr::FixedZero { .. }
        | PureExpr::Hole { .. } => {}
    }
}

fn apply_stmts_mask(stmts: &mut [IrStmt], approved: &BTreeSet<u32>, next_site: &mut u32) {
    for s in stmts {
        match s {
            IrStmt::Let { value, .. } | IrStmt::Assign { value, .. } => {
                apply_expr_mask(value, approved, next_site);
            }
            IrStmt::SliceLoad { index, unchecked, .. }
            | IrStmt::SliceEqAt { index, unchecked, .. }
            | IrStmt::SliceReadLe { index, unchecked, .. }
            | IrStmt::V128LoadU { index, unchecked, .. }
            | IrStmt::ArenaGet { index, unchecked, .. } => {
                let sid = *next_site;
                *next_site += 1;
                apply_expr_mask(index, approved, next_site);
                *unchecked = approved.contains(&sid);
            }
            IrStmt::SliceStore { index, value, unchecked, .. }
            | IrStmt::ArenaSet { index, value, unchecked, .. } => {
                let sid = *next_site;
                *next_site += 1;
                apply_expr_mask(index, approved, next_site);
                apply_expr_mask(value, approved, next_site);
                *unchecked = approved.contains(&sid);
            }
            IrStmt::SliceTail { off, unchecked, .. } => {
                let sid = *next_site;
                *next_site += 1;
                apply_expr_mask(off, approved, next_site);
                *unchecked = approved.contains(&sid);
            }
            IrStmt::SliceTake { len, unchecked, .. } => {
                let sid = *next_site;
                *next_site += 1;
                apply_expr_mask(len, approved, next_site);
                *unchecked = approved.contains(&sid);
            }
            IrStmt::If { cond, then_body, else_body, .. } => {
                apply_expr_mask(cond, approved, next_site);
                apply_stmts_mask(then_body, approved, next_site);
                apply_stmts_mask(else_body, approved, next_site);
            }
            IrStmt::ForCounted { start, end, body, .. } => {
                apply_expr_mask(start, approved, next_site);
                apply_expr_mask(end, approved, next_site);
                apply_stmts_mask(body, approved, next_site);
            }
            IrStmt::While { cond, body, .. } => {
                apply_expr_mask(cond, approved, next_site);
                apply_stmts_mask(body, approved, next_site);
            }
            IrStmt::Call { args, requires_unchecked, .. } => {
                let sid = *next_site;
                *next_site += 1;
                for (_, a) in args {
                    apply_expr_mask(a, approved, next_site);
                }
                *requires_unchecked = approved.contains(&sid);
            }
            IrStmt::Return { value, .. } => {
                if let Some(v) = value {
                    apply_expr_mask(v, approved, next_site);
                }
            }
            IrStmt::WithLock { body, .. } => {
                apply_stmts_mask(body, approved, next_site);
            }
            IrStmt::CageLoad { unchecked, .. } | IrStmt::CageStoreBarrier { unchecked, .. } => {
                *unchecked = false;
            }
            IrStmt::BuiltinCall { requires_unchecked, .. } => {
                *requires_unchecked = false;
            }
            IrStmt::FixedAsSlice { .. }
            | IrStmt::FieldAssign { .. }
            | IrStmt::V128Or { .. }
            | IrStmt::V128AllAscii { .. }
            | IrStmt::ArenaNew { .. }
            | IrStmt::ArenaPush { .. }
            | IrStmt::PoolNew { .. }
            | IrStmt::PoolInsert { .. }
            | IrStmt::PoolGet { .. }
            | IrStmt::PoolUpdate { .. }
            | IrStmt::PoolRemove { .. }
            | IrStmt::PoolIsLive { .. }
            | IrStmt::Tailcall { .. }
            | IrStmt::Match { .. }
            | IrStmt::SwitchInt { .. }
            | IrStmt::Give { .. }
            | IrStmt::Fail { .. }
            | IrStmt::DropLocal { .. }
            | IrStmt::Break(_)
            | IrStmt::Continue(_) => {}
        }
    }
}
