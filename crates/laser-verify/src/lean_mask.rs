//! Lean 4 Edge-2 Runner (`laser-lean-check`), JSON Mask Parser, and Intrinsic-`SiteId`
//! Fail-Closed Mask Applicator (`LLP 0019.000 §1.1 Stage 5.0a`).
//!
//! Reads module-unique intrinsic `site_id`s directly off `TypedIR` nodes (assigned once by
//! `laser_ir::assign_site_ids`), NEVER parallel positional recounting! Verifies strict 1-to-1
//! `SiteId` bijection (`emitted_sites == module_sites`) and sets `unchecked = true` ONLY for
//! `SiteId`s returned in Lean's `approved_sites` (when `cutpoints_ok == true`).
//!
//! @ref LLP 0019.000#11-step-50--oracle-indexed-big-step-soundness-over-checkir--co-evolved-checkerproducer — lean_mask.rs

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use laser_ir::*;
use laser_syntax::{BinOp, UnaryOp};

use crate::cert_extract::ProofCert;
use crate::farkas::LinIneq;

pub(crate) fn scalar_tag_lean(s: ScalarTy) -> &'static str {
    match s {
        ScalarTy::U8 => "u8",
        ScalarTy::U32 => "u32",
        ScalarTy::I32 => "i32",
        ScalarTy::U64 | ScalarTy::Usize => "u64",
        ScalarTy::I64 => "i64",
        _ => "u32",
    }
}

pub(crate) fn binop_tag_lean(op: BinOp) -> &'static str {
    match op {
        BinOp::Add => "add",
        BinOp::Sub => "sub",
        BinOp::Mul => "mul",
        BinOp::Div => "div",
        BinOp::Rem => "rem",
        BinOp::WrapAdd => "wadd",
        BinOp::WrapSub => "wsub",
        BinOp::WrapMul => "wmul",
        BinOp::Eq => "eq",
        BinOp::Ne => "ne",
        BinOp::Lt => "lt",
        BinOp::Le => "le",
        BinOp::Gt => "gt",
        BinOp::Ge => "ge",
        BinOp::BitAnd => "band",
        BinOp::BitOr => "bor",
        BinOp::BitXor => "bxor",
        BinOp::Shl => "shl",
        BinOp::Shr => "shr",
        BinOp::And | BinOp::Or => "band",
    }
}

pub(crate) fn fmt_ineq(h: &LinIneq) -> String {
    let mut s = String::from("(le (");
    for (i, (&v, &c)) in h.coeffs.iter().enumerate() {
        if i > 0 {
            s.push(' ');
        }
        let _ = write!(s, "({v} {c})");
    }
    let _ = write!(s, ") {})", h.rhs);
    s
}

pub(crate) fn fmt_cert(c: &ProofCert) -> String {
    match c {
        ProofCert::Trivial => "triv".to_string(),
        ProofCert::Contradiction(pf) => format!("(bot {})", fmt_cert(pf)),
        ProofCert::HaveCut { lemma, pf, rest } => {
            format!("(have {} {} {})", fmt_ineq(lemma), fmt_cert(pf), fmt_cert(rest))
        }
        ProofCert::FarkasCG { mults, div } => {
            let mut s = String::from("(fcg (");
            for (i, &(idx, k)) in mults.iter().enumerate() {
                if i > 0 {
                    s.push(' ');
                }
                let _ = write!(s, "({idx} {k})");
            }
            let _ = write!(s, ") {div})");
            s
        }
    }
}

pub(crate) fn mentions_var(v: usize, h: &LinIneq) -> bool {
    h.coeffs.get(&v).copied().unwrap_or(0) != 0
}

pub(crate) fn drop_var(v: usize, hyps: &[LinIneq]) -> Vec<LinIneq> {
    hyps.iter().filter(|h| !mentions_var(v, h)).cloned().collect()
}

pub(crate) fn shift_var_in_ineq(v: usize, delta: i128, h: &LinIneq) -> LinIneq {
    let cv = h.coeffs.get(&v).copied().unwrap_or(0);
    if cv == 0 {
        h.clone()
    } else {
        LinIneq {
            coeffs: h.coeffs.clone(),
            rhs: h.rhs.saturating_add(cv.saturating_mul(delta)),
        }
    }
}

pub(crate) fn var_range_hyps(v: usize, ty: ScalarTy) -> Vec<LinIneq> {
    let (lo, hi) = ty.bounds().unwrap_or((0, u32::MAX as i128));
    vec![
        LinIneq::from_terms([(v, -1)], -lo),
        LinIneq::from_terms([(v, 1)], hi),
    ]
}

pub(crate) fn len_range_hyps(v: usize, max_len: i128) -> Vec<LinIneq> {
    vec![
        LinIneq::from_terms([(v, -1)], 0),
        LinIneq::from_terms([(v, 1)], max_len),
    ]
}

pub(crate) fn range_hyps(v: usize, lo: i128, hi: i128) -> Vec<LinIneq> {
    if lo <= hi {
        vec![
            LinIneq::from_terms([(v, -1)], -lo),
            LinIneq::from_terms([(v, 1)], hi),
        ]
    } else {
        vec![]
    }
}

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

/// Locate the compiled `laser-lean-check` binary.
///
/// **Fail-closed `LASER_LEAN_CHECK` contract (`LLP 0034.000` Step 19.0):**
/// When `LASER_LEAN_CHECK` is present in the environment, it is strictly authoritative:
/// if it is empty or does not point to an existing regular file, return `None` immediately
/// without silently falling through to sibling/`PATH`/`$HOME`/ancestor binaries!
/// When `LASER_LEAN_CHECK` is unset, search: sibling to `current_exe()`, `PATH`,
/// `~/.cache/laser/bin/laser-lean-check`, and ancestor `lean/LaserCheck/.lake/build/bin/`.
pub fn find_lean_check_bin() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("LASER_LEAN_CHECK") {
        let pb = PathBuf::from(p);
        if pb.is_file() {
            return Some(pb);
        }
        return None;
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let sibling = dir.join("laser-lean-check");
            if sibling.is_file() {
                return Some(sibling);
            }
        }
    }
    if let Ok(path_env) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_env) {
            let cand = dir.join("laser-lean-check");
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let cached = PathBuf::from(home).join(".cache/laser/bin/laser-lean-check");
        if cached.is_file() {
            return Some(cached);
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

/// Fail-closed mask application using module-unique intrinsic `SiteId`s (`LLP 0019.000 §1.1 Stage 5.0a`):
/// 1. Validates every `IrModule` intrinsic `site_id` is unique across the entire module AND
///    bijects 1-to-1 with the serialized `CheckIr` site count (`seen.len() == mask.total_sites`).
/// 2. Sets `unchecked = true` ONLY for `site_id`s approved by `laser-lean-check` in the owning
///    function's `approved_sites` (when `cutpoints_ok == true`), clearing EVERY other `unchecked`
///    flag to `false` (fail-closed!).
/// 3. Never approves `CageLoad`, `CageStoreBarrier`, or `BuiltinCall` (conservative runtime-checked).
pub fn apply_lean_mask_fail_closed(module: &mut IrModule, mask: &LeanCheckMask) -> Result<(), String> {
    let mut seen_sites = BTreeSet::new();
    for f in &mut module.functions {
        let approved: BTreeSet<u32> = mask
            .fn_masks
            .iter()
            .find(|fm| fm.fn_id == f.id.0 && fm.cutpoints_ok)
            .map(|fm| fm.approved_sites.iter().copied().collect())
            .unwrap_or_default();
        apply_stmts_mask(&mut f.body, &approved, &mut seen_sites)?;
    }
    if seen_sites.len() as u32 != mask.total_sites {
        return Err(format!(
            "SiteId bijection mismatch between CheckIr ({}) and IrModule ({})",
            mask.total_sites,
            seen_sites.len()
        ));
    }
    Ok(())
}

fn record_site(site_id: u32, seen: &mut BTreeSet<u32>) -> Result<(), String> {
    if !seen.insert(site_id) {
        return Err(format!("duplicate intrinsic SiteId {site_id} in IrModule"));
    }
    Ok(())
}

fn apply_expr_mask(
    e: &mut PureExpr,
    approved: &BTreeSet<u32>,
    seen: &mut BTreeSet<u32>,
) -> Result<(), String> {
    match e {
        PureExpr::Cast { expr, .. } => apply_expr_mask(expr, approved, seen),
        PureExpr::Unary { op: UnaryOp::Neg, expr, ty, unchecked, site_id, .. } => {
            apply_expr_mask(expr, approved, seen)?;
            if matches!(ty, Ty::Scalar(ScalarTy::I32 | ScalarTy::I64)) {
                record_site(*site_id, seen)?;
                *unchecked = approved.contains(site_id);
            } else {
                *unchecked = false;
            }
            Ok(())
        }
        PureExpr::Unary { expr, unchecked, .. } => {
            *unchecked = false;
            apply_expr_mask(expr, approved, seen)
        }
        PureExpr::Binary { op, lhs, rhs, ty, unchecked, site_id, .. } => {
            apply_expr_mask(lhs, approved, seen)?;
            apply_expr_mask(rhs, approved, seen)?;
            if matches!(op, BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem) && ty.is_int() {
                record_site(*site_id, seen)?;
                *unchecked = approved.contains(site_id);
            } else {
                *unchecked = false;
            }
            Ok(())
        }
        PureExpr::FieldGet { base, .. } => apply_expr_mask(base, approved, seen),
        PureExpr::RecordLit { fields, .. } | PureExpr::SumLit { fields, .. } => {
            for fe in fields {
                apply_expr_mask(fe, approved, seen)?;
            }
            Ok(())
        }
        PureExpr::WhenIs { scrutinee, body, .. } => {
            apply_expr_mask(scrutinee, approved, seen)?;
            apply_expr_mask(body, approved, seen)
        }
        PureExpr::Forall { guard, body, .. } => {
            apply_expr_mask(guard, approved, seen)?;
            apply_expr_mask(body, approved, seen)
        }
        PureExpr::ErrorWrap { inner, .. } => apply_expr_mask(inner, approved, seen),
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
        | PureExpr::Hole { .. } => Ok(()),
    }
}

fn apply_stmts_mask(
    stmts: &mut [IrStmt],
    approved: &BTreeSet<u32>,
    seen: &mut BTreeSet<u32>,
) -> Result<(), String> {
    for s in stmts {
        match s {
            IrStmt::Let { value, .. }
            | IrStmt::Assign { value, .. }
            | IrStmt::FieldAssign { value, .. }
            | IrStmt::Give { value, .. }
            | IrStmt::Fail { value, .. }
            | IrStmt::ArenaPush { value, .. }
            | IrStmt::PoolInsert { value, .. } => {
                apply_expr_mask(value, approved, seen)?;
            }
            IrStmt::ArenaClear { .. } => {}
            IrStmt::ArenaFill { count, value, .. } => {
                apply_expr_mask(count, approved, seen)?;
                apply_expr_mask(value, approved, seen)?;
            }
            IrStmt::SliceLoad { index, unchecked, site_id, .. }
            | IrStmt::SliceEqAt { index, unchecked, site_id, .. }
            | IrStmt::SliceReadLe { index, unchecked, site_id, .. }
            | IrStmt::V128LoadU { index, unchecked, site_id, .. }
            | IrStmt::ArenaGet { index, unchecked, site_id, .. } => {
                record_site(*site_id, seen)?;
                apply_expr_mask(index, approved, seen)?;
                *unchecked = approved.contains(site_id);
            }
            IrStmt::SliceStore { index, value, unchecked, site_id, .. }
            | IrStmt::ArenaSet { index, value, unchecked, site_id, .. } => {
                record_site(*site_id, seen)?;
                apply_expr_mask(index, approved, seen)?;
                apply_expr_mask(value, approved, seen)?;
                *unchecked = approved.contains(site_id);
            }
            IrStmt::SliceTail { off, unchecked, site_id, .. } => {
                record_site(*site_id, seen)?;
                apply_expr_mask(off, approved, seen)?;
                *unchecked = approved.contains(site_id);
            }
            IrStmt::SliceTake { len, unchecked, site_id, .. } => {
                record_site(*site_id, seen)?;
                apply_expr_mask(len, approved, seen)?;
                *unchecked = approved.contains(site_id);
            }
            IrStmt::CageLoad { offset, unchecked, site_id, .. } => {
                record_site(*site_id, seen)?;
                apply_expr_mask(offset, approved, seen)?;
                *unchecked = false;
            }
            IrStmt::CageStoreBarrier { offset, value, unchecked, site_id, .. } => {
                record_site(*site_id, seen)?;
                apply_expr_mask(offset, approved, seen)?;
                apply_expr_mask(value, approved, seen)?;
                *unchecked = false;
            }
            IrStmt::Call { args, requires_unchecked, site_id, .. } => {
                record_site(*site_id, seen)?;
                for (_, a) in args {
                    apply_expr_mask(a, approved, seen)?;
                }
                *requires_unchecked = approved.contains(site_id);
            }
            IrStmt::BuiltinCall { args, requires_unchecked, .. } => {
                for (_, a) in args {
                    apply_expr_mask(a, approved, seen)?;
                }
                *requires_unchecked = false;
            }
            IrStmt::Tailcall { args, .. } => {
                for (_, a) in args {
                    apply_expr_mask(a, approved, seen)?;
                }
            }
            IrStmt::Return { value, .. } => {
                if let Some(v) = value {
                    apply_expr_mask(v, approved, seen)?;
                }
            }
            IrStmt::If { cond, then_body, else_body, .. } => {
                apply_expr_mask(cond, approved, seen)?;
                apply_stmts_mask(then_body, approved, seen)?;
                apply_stmts_mask(else_body, approved, seen)?;
            }
            IrStmt::ForCounted { start, end, body, .. } => {
                apply_expr_mask(start, approved, seen)?;
                apply_expr_mask(end, approved, seen)?;
                apply_stmts_mask(body, approved, seen)?;
            }
            IrStmt::While { cond, body, .. } => {
                apply_expr_mask(cond, approved, seen)?;
                apply_stmts_mask(body, approved, seen)?;
            }
            IrStmt::WithLock { init_call, body, .. } => {
                if let Some(ic) = init_call {
                    apply_stmts_mask(std::slice::from_mut(ic.as_mut()), approved, seen)?;
                }
                apply_stmts_mask(body, approved, seen)?;
            }
            IrStmt::Match { scrutinee, arms, .. } => {
                apply_expr_mask(scrutinee, approved, seen)?;
                for arm in arms {
                    apply_stmts_mask(&mut arm.body, approved, seen)?;
                }
            }
            IrStmt::SwitchInt { scrutinee, arms, default, .. } => {
                apply_expr_mask(scrutinee, approved, seen)?;
                for arm in arms {
                    apply_stmts_mask(&mut arm.body, approved, seen)?;
                }
                apply_stmts_mask(default, approved, seen)?;
            }
            IrStmt::V128Or { lhs, rhs, .. } => {
                apply_expr_mask(lhs, approved, seen)?;
                apply_expr_mask(rhs, approved, seen)?;
            }
            IrStmt::V128AllAscii { val, .. } => apply_expr_mask(val, approved, seen)?,
            IrStmt::ArenaNew { budget_bytes, .. } => apply_expr_mask(budget_bytes, approved, seen)?,
            IrStmt::PoolNew { cap, .. } => apply_expr_mask(cap, approved, seen)?,
            IrStmt::PoolGet { handle, .. }
            | IrStmt::PoolRemove { handle, .. }
            | IrStmt::PoolIsLive { handle, .. } => apply_expr_mask(handle, approved, seen)?,
            IrStmt::PoolUpdate { handle, value, .. } => {
                apply_expr_mask(handle, approved, seen)?;
                apply_expr_mask(value, approved, seen)?;
            }
            IrStmt::FixedAsSlice { .. }
            | IrStmt::DropLocal { .. }
            | IrStmt::Break(_)
            | IrStmt::Continue(_) => {}
        }
    }
    Ok(())
}
