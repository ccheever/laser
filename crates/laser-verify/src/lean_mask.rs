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
        ScalarTy::U32 | ScalarTy::Usize(laser_ir::PointerWidth::W32) => "u32",
        ScalarTy::I32 => "i32",
        ScalarTy::U64 | ScalarTy::Usize(laser_ir::PointerWidth::W64) => "u64",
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
    for &v in &h.cancelled {
        let _ = write!(s, " ({v} 1) ({v} -1)");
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
    h.coeffs.contains_key(&v) || h.cancelled.contains(&v)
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
            cancelled: h.cancelled.clone(),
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
    /// Wire order, which may differ from IR order. Identify rows by `fn_id`.
    pub fn_masks: Vec<LeanFnMask>,
    pub total_sites: u32,
    pub approved_sites: u32,
}

/// Locate the compiled `laser-lean-check` binary.
///
/// **Fail-closed `LASER_LEAN_CHECK` contract (`Beam cb0d3ba4 Phase 19` Step 19.0):**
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
// Consume the exact wire format of formatMaskJson in lean/LaserCheck/Main.lean.
// Skipping unrecognized fragments can turn a truncated reply into an approval.
fn parse_mask_json(json: &str, total_sites: u32) -> Result<LeanCheckMask, String> {
    fn number(s: &str) -> Result<u32, String> {
        if !s.bytes().all(|b| b.is_ascii_digit()) || (s.starts_with('0') && s.len() > 1) {
            return Err("invalid Lean index".into());
        }
        s.parse().map_err(|_| "invalid Lean index".into())
    }
    fn indices(s: &str) -> Result<Vec<u32>, String> {
        if s.is_empty() {
            return Ok(vec![]);
        }
        s.split(',').map(number).collect()
    }
    let bad = "invalid laser-lean-check response";
    let body = json
        .trim()
        .strip_prefix(r#"{"fn_masks":["#)
        .and_then(|s| s.strip_suffix("]}"))
        .ok_or(bad)?;
    let mut fn_masks = Vec::new();
    let mut approved_sites = 0u32;
    if !body.is_empty() {
        let items = body
            .strip_prefix('{')
            .and_then(|s| s.strip_suffix('}'))
            .ok_or(bad)?;
        for item in items.split("},{") {
            let rest = item.strip_prefix(r#""fn_id":"#).ok_or(bad)?;
            let (id, rest) = rest.split_once(r#","cutpoints_ok":"#).ok_or(bad)?;
            let (ok, rest) = rest.split_once(r#","approved_sites":["#).ok_or(bad)?;
            let (sites, rest) = rest.split_once(r#"],"certified_ens":["#).ok_or(bad)?;
            let mask = LeanFnMask {
                fn_id: number(id)?,
                cutpoints_ok: ok.parse().map_err(|_| bad)?,
                approved_sites: indices(sites)?,
                certified_ens: indices(rest.strip_suffix(']').ok_or(bad)?)?,
            };
            approved_sites = approved_sites
                .checked_add(u32::try_from(mask.approved_sites.len()).map_err(|_| bad)?)
                .ok_or(bad)?;
            fn_masks.push(mask);
        }
    }
    Ok(LeanCheckMask {
        fn_masks,
        total_sites,
        approved_sites,
    })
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
    let stdout = checker_stdout(cmd)?;
    parse_mask_json(&stdout, total_sites)
}

fn checker_stdout(mut cmd: Command) -> Result<String, String> {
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
    String::from_utf8(out.stdout).map_err(|_| "invalid laser-lean-check output encoding".into())
}

/// @ref LLP 0034.004#bounded-replay — an intrinsic SiteId is unique only inside its
/// module. Match the actual input consumed by Lean, including the proof and IR,
/// before accepting the corresponding JSON. A failed process has no usable prefix.
pub struct LeanInput {
    pub path: PathBuf,
    pub witness: String,
    pub total_sites: u32,
}

pub fn run_lean_batch(bin: &Path, inputs: &[LeanInput]) -> Result<Vec<LeanCheckMask>, String> {
    if inputs.is_empty() {
        return Err("empty Lean batch".into());
    }
    let mut cmd = Command::new(bin);
    cmd.arg("--check-batch").args(inputs.iter().map(|i| &i.path));
    parse_batch(&checker_stdout(cmd)?, inputs)
}

/// @ref LLP 0046.023#revision — fresh regular files avoid waiting for
/// inherited pipe handles after a launcher exits. Only stop the process
/// created here. The caller owns the temporary tree and every file in it.
pub fn bounded_replay(
    cmd: &mut Command,
    output: &Path,
    limit: u64,
    seconds: u64,
) -> Result<String, String> {
    use std::io::{Read, Seek};
    use std::time::{Duration, Instant};
    let io = |e: std::io::Error| e.to_string();
    let mut file = std::fs::File::options()
        .create_new(true)
        .read(true)
        .write(true)
        .open(output)
        .map_err(io)?;
    cmd.stdout(file.try_clone().map_err(io)?)
        .stderr(file.try_clone().map_err(io)?);
    let start = Instant::now();
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("could not start Lean: {e}"))?;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None)
                if start.elapsed() < Duration::from_secs(seconds)
                    && file.metadata().is_ok_and(|m| m.len() <= limit) =>
            {
                std::thread::sleep(Duration::from_millis(5))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("Lean replay stopped or exceeded time or output limit".into());
            }
        }
    };
    file.rewind().map_err(io)?;
    let mut text = String::new();
    file.take(limit + 1).read_to_string(&mut text).map_err(io)?;
    if !status.success() || text.len() as u64 > limit {
        return Err(format!(
            "Lean replay failed ({status}): {}",
            text.chars().take(1200).collect::<String>()
        ));
    }
    Ok(text)
}

pub(crate) fn bound_mask(
    module: &mut IrModule,
    bin: &Path,
    input: LeanInput,
) -> Result<(LeanCheckMask, String, String), String> {
    let mut cmd = Command::new(bin);
    cmd.arg("--check-batch")
        .arg(&input.path)
        .stdin(std::process::Stdio::null());
    let limit = input.witness.len() as u64 * 2 + (1 << 20);
    let reply = bounded_replay(&mut cmd, &input.path.with_extension("reply"), limit, 12)?;
    let mask = parse_batch(&reply, std::slice::from_ref(&input))?
        .pop()
        .ok_or("missing mask")?;
    apply_sites(module, &mask)?;
    let json = reply[input.witness.len() + 1..].to_owned();
    Ok((mask, input.witness, json))
}

fn parse_batch(mut reply: &str, inputs: &[LeanInput]) -> Result<Vec<LeanCheckMask>, String> {
    let mut masks = Vec::with_capacity(inputs.len());
    for (idx, input) in inputs.iter().enumerate() {
        // No delimiter search inside a witness. Its full bytes and extent are known.
        let (json, rest) = reply
            .strip_prefix(input.witness.as_str())
            .and_then(|s| s.strip_prefix('\n'))
            .and_then(|s| s.split_once('\n'))
            .ok_or_else(|| format!("missing or mismatched Lean batch input {idx}"))?;
        if json.trim() != json {
            return Err(format!("malformed Lean batch mask {idx}"));
        }
        masks.push(parse_mask_json(json, input.total_sites)?);
        reply = rest;
    }
    if !reply.is_empty() {
        return Err("unexpected bytes after Lean batch".into());
    }
    Ok(masks)
}

/// @ref LLP 0041.004#artifact-identity — site numbers repeat at each
/// width. Only accept a reply echoing this exact module's fresh witness.
/// No detached verdict can cross the gap between checking and application.
pub fn replay_sized(
    module: &mut IrModule,
    bin: &Path,
    path: &Path,
    ir_hash: &str,
    spec_hash: &str,
) -> Result<LeanCheckMask, String> {
    replay_sized_with_counts(module, bin, path, ir_hash, spec_hash).map(|(mask, _)| mask)
}

/// Count sites in the same walk that applies the witness-bound verdict.
pub fn replay_sized_with_counts(
    module: &mut IrModule,
    bin: &Path,
    path: &Path,
    ir_hash: &str,
    spec_hash: &str,
) -> Result<(LeanCheckMask, Vec<LeanFunctionCounts>), String> {
    if module.pointer_width.is_none() || module.has_errors() {
        return Err("expected an elaborated target-sized module".into());
    }
    let (witness, total_sites) = crate::build_module_lsrw(module, ir_hash, spec_hash);
    let input = LeanInput { path: path.into(), witness, total_sites };
    let mut masks = run_lean_batch(bin, &[input])?;
    let mask = masks.pop().ok_or("missing single-module mask")?;
    let counts = apply_sites(module, &mask)?;
    Ok((mask, counts))
}

/// Fail-closed mask application using module-unique intrinsic `SiteId`s (`LLP 0019.000 §1.1 Stage 5.0a`):
/// 1. Validates every `IrModule` intrinsic `site_id` is unique across the entire module AND
///    bijects 1-to-1 with the serialized `CheckIr` site count (`seen.len() == mask.total_sites`).
/// 2. Sets `unchecked = true` ONLY for `site_id`s approved by `laser-lean-check` in the owning
///    function's `approved_sites` (when `cutpoints_ok == true`), clearing EVERY other `unchecked`
///    flag to `false` (fail-closed!).
/// 3. Never approves `CageLoad`, `CageStoreBarrier`, or `BuiltinCall` (conservative runtime-checked).
pub fn apply_lean_mask_fail_closed(module: &mut IrModule, mask: &LeanCheckMask) -> Result<(), String> {
    if module.pointer_width.is_some() {
        return Err("target-sized code requires witness-bound replay".into());
    }
    // Existing detached callers can permute the functions and masks
    // independently. Identify them by ID without interpreting wire order.
    apply_by_id(module, mask).map(drop)
}

#[derive(Debug, PartialEq, Eq)]
pub struct LeanFunctionCounts {
    pub fn_id: u32,
    pub cutpoints_ok: bool,
    pub approved_sites: u32,
    pub total_sites: u32,
}

pub fn apply_lean_mask_counted(
    module: &mut IrModule,
    mask: &LeanCheckMask,
) -> Result<Vec<LeanFunctionCounts>, String> {
    if module.pointer_width.is_some() {
        return Err("target-sized code requires witness-bound replay".into());
    }
    apply_sites(module, mask)
}

// @ref LLP 0043.029.001#replay-identity — even a zero-site row must
// match the sent order. Apply by original ID only after checking every row.
fn apply_sites(module: &mut IrModule, mask: &LeanCheckMask) -> Result<Vec<LeanFunctionCounts>, String> {
    if module.functions.len() != mask.fn_masks.len() {
        return Err("Lean function count mismatch".into());
    }
    let order = crate::proof_order::positions(module)?;
    for (i, fm) in order.into_iter().zip(&mask.fn_masks) {
        let f = &module.functions[i];
        if f.id.0 as usize != i || fm.fn_id != f.id.0 {
            return Err(format!("Lean function identity mismatch at {}", f.name));
        }
    }
    apply_by_id(module, mask)
}

fn apply_by_id(module: &mut IrModule, mask: &LeanCheckMask) -> Result<Vec<LeanFunctionCounts>, String> {
    let mut by_id = std::collections::BTreeMap::new();
    for fm in &mask.fn_masks {
        if by_id.insert(fm.fn_id, fm).is_some() {
            return Err(format!("duplicate Lean function {}", fm.fn_id));
        }
    }
    let mut pending = Vec::new();
    let mut counts = Vec::with_capacity(module.functions.len());
    let mut seen_sites = BTreeSet::new();
    let mut approvals = 0usize;
    for f in &mut module.functions {
        let fm = by_id.remove(&f.id.0).ok_or_else(|| format!("missing Lean function {}", f.name))?;
        let approved: BTreeSet<_> = fm.approved_sites.iter().copied().collect();
        if approved.len() != fm.approved_sites.len() || (!fm.cutpoints_ok && !approved.is_empty()) {
            return Err(format!("invalid Lean site approvals for {}", f.name));
        }
        let mut owned = BTreeSet::new();
        apply_stmts_mask(&mut f.body, &approved, &mut owned, &mut pending)?;
        if !approved.is_subset(&owned) {
            return Err(format!("Lean approved a site outside {}", f.name));
        }
        approvals += approved.len();
        counts.push(LeanFunctionCounts {
            fn_id: fm.fn_id,
            cutpoints_ok: fm.cutpoints_ok,
            approved_sites: approved.len() as u32,
            total_sites: owned.len() as u32,
        });
        for site in owned {
            record_site(site, &mut seen_sites)?;
        }
    }
    if !by_id.is_empty() {
        return Err("unexpected Lean function".into());
    }
    if approvals != mask.approved_sites as usize {
        return Err("Lean approval count mismatch".into());
    }
    if seen_sites.len() != mask.total_sites as usize {
        return Err(format!(
            "SiteId bijection mismatch between CheckIr ({}) and IrModule ({})",
            mask.total_sites,
            seen_sites.len()
        ));
    }
    for (flag, value) in pending {
        *flag = value;
    }
    Ok(counts)
}

fn record_site(site_id: u32, seen: &mut BTreeSet<u32>) -> Result<(), String> {
    if !seen.insert(site_id) {
        return Err(format!("duplicate intrinsic SiteId {site_id} in IrModule"));
    }
    Ok(())
}

fn apply_expr_mask<'a>(
    e: &'a mut PureExpr,
    approved: &BTreeSet<u32>,
    seen: &mut BTreeSet<u32>,
    pending: &mut Vec<(&'a mut bool, bool)>,
) -> Result<(), String> {
    match e {
        PureExpr::Cast { expr, .. } => apply_expr_mask(expr, approved, seen, pending),
        PureExpr::Unary { op: UnaryOp::Neg, expr, ty, unchecked, site_id, .. } => {
            apply_expr_mask(expr, approved, seen, pending)?;
            if matches!(ty, Ty::Scalar(ScalarTy::I32 | ScalarTy::I64)) {
                record_site(*site_id, seen)?;
                pending.push((unchecked, approved.contains(site_id)));
            } else {
                pending.push((unchecked, false));
            }
            Ok(())
        }
        PureExpr::Unary { expr, unchecked, .. } => {
            pending.push((unchecked, false));
            apply_expr_mask(expr, approved, seen, pending)
        }
        PureExpr::Binary { op, lhs, rhs, ty, unchecked, site_id, .. } => {
            apply_expr_mask(lhs, approved, seen, pending)?;
            apply_expr_mask(rhs, approved, seen, pending)?;
            if matches!(op, BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem) && ty.is_int() {
                record_site(*site_id, seen)?;
                pending.push((unchecked, approved.contains(site_id)));
            } else {
                pending.push((unchecked, false));
            }
            Ok(())
        }
        PureExpr::FieldGet { base, .. } => apply_expr_mask(base, approved, seen, pending),
        PureExpr::RecordLit { fields, .. } | PureExpr::SumLit { fields, .. } => {
            for fe in fields {
                apply_expr_mask(fe, approved, seen, pending)?;
            }
            Ok(())
        }
        PureExpr::WhenIs { scrutinee, body, .. } => {
            apply_expr_mask(scrutinee, approved, seen, pending)?;
            apply_expr_mask(body, approved, seen, pending)
        }
        PureExpr::Forall { guard, body, .. } => {
            apply_expr_mask(guard, approved, seen, pending)?;
            apply_expr_mask(body, approved, seen, pending)
        }
        PureExpr::ErrorWrap { inner, .. } => apply_expr_mask(inner, approved, seen, pending),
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

fn apply_stmts_mask<'a>(
    stmts: &'a mut [IrStmt],
    approved: &BTreeSet<u32>,
    seen: &mut BTreeSet<u32>,
    pending: &mut Vec<(&'a mut bool, bool)>,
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
                apply_expr_mask(value, approved, seen, pending)?;
            }
            IrStmt::ArenaPop { .. } | IrStmt::ArenaClear { .. } => {}
            IrStmt::ArenaFill { count, value, .. } => {
                apply_expr_mask(count, approved, seen, pending)?;
                apply_expr_mask(value, approved, seen, pending)?;
            }
            IrStmt::SliceLoad { index, unchecked, site_id, .. }
            | IrStmt::SliceEqAt { index, unchecked, site_id, .. }
            | IrStmt::SliceReadLe { index, unchecked, site_id, .. }
            | IrStmt::V128LoadU { index, unchecked, site_id, .. }
            | IrStmt::ArenaGet { index, unchecked, site_id, .. } => {
                record_site(*site_id, seen)?;
                apply_expr_mask(index, approved, seen, pending)?;
                pending.push((unchecked, approved.contains(site_id)));
            }
            IrStmt::SliceStore { index, value, unchecked, site_id, .. }
            | IrStmt::ArenaSet { index, value, unchecked, site_id, .. } => {
                record_site(*site_id, seen)?;
                apply_expr_mask(index, approved, seen, pending)?;
                apply_expr_mask(value, approved, seen, pending)?;
                pending.push((unchecked, approved.contains(site_id)));
            }
            IrStmt::SliceTail { off, unchecked, site_id, .. } => {
                record_site(*site_id, seen)?;
                apply_expr_mask(off, approved, seen, pending)?;
                pending.push((unchecked, approved.contains(site_id)));
            }
            IrStmt::SliceTake { len, unchecked, site_id, .. } => {
                record_site(*site_id, seen)?;
                apply_expr_mask(len, approved, seen, pending)?;
                pending.push((unchecked, approved.contains(site_id)));
            }
            IrStmt::CageLoad { offset, unchecked, site_id, .. } => {
                if approved.contains(site_id) {
                    return Err(format!("Lean approved runtime-only site {site_id}"));
                }
                record_site(*site_id, seen)?;
                apply_expr_mask(offset, approved, seen, pending)?;
                pending.push((unchecked, false));
            }
            IrStmt::CageStoreBarrier { offset, value, unchecked, site_id, .. } => {
                if approved.contains(site_id) {
                    return Err(format!("Lean approved runtime-only site {site_id}"));
                }
                record_site(*site_id, seen)?;
                apply_expr_mask(offset, approved, seen, pending)?;
                apply_expr_mask(value, approved, seen, pending)?;
                pending.push((unchecked, false));
            }
            IrStmt::Call { args, requires_unchecked, site_id, .. } => {
                record_site(*site_id, seen)?;
                for (_, a) in args {
                    apply_expr_mask(a, approved, seen, pending)?;
                }
                pending.push((requires_unchecked, approved.contains(site_id)));
            }
            IrStmt::BuiltinCall { args, requires_unchecked, .. } => {
                for (_, a) in args {
                    apply_expr_mask(a, approved, seen, pending)?;
                }
                pending.push((requires_unchecked, false));
            }
            IrStmt::Tailcall { args, .. } => {
                for (_, a) in args {
                    apply_expr_mask(a, approved, seen, pending)?;
                }
            }
            IrStmt::Return { value, .. } => {
                if let Some(v) = value {
                    apply_expr_mask(v, approved, seen, pending)?;
                }
            }
            IrStmt::If { cond, then_body, else_body, .. } => {
                apply_expr_mask(cond, approved, seen, pending)?;
                apply_stmts_mask(then_body, approved, seen, pending)?;
                apply_stmts_mask(else_body, approved, seen, pending)?;
            }
            IrStmt::ForCounted { start, end, body, .. } => {
                apply_expr_mask(start, approved, seen, pending)?;
                apply_expr_mask(end, approved, seen, pending)?;
                apply_stmts_mask(body, approved, seen, pending)?;
            }
            IrStmt::While { cond, body, .. } => {
                apply_expr_mask(cond, approved, seen, pending)?;
                apply_stmts_mask(body, approved, seen, pending)?;
            }
            IrStmt::WithLock { init_call, body, .. } => {
                if let Some(ic) = init_call {
                    apply_stmts_mask(std::slice::from_mut(ic.as_mut()), approved, seen, pending)?;
                }
                apply_stmts_mask(body, approved, seen, pending)?;
            }
            IrStmt::Match { scrutinee, arms, .. } => {
                apply_expr_mask(scrutinee, approved, seen, pending)?;
                for arm in arms {
                    apply_stmts_mask(&mut arm.body, approved, seen, pending)?;
                }
            }
            IrStmt::SwitchInt { scrutinee, arms, default, .. } => {
                apply_expr_mask(scrutinee, approved, seen, pending)?;
                for arm in arms {
                    apply_stmts_mask(&mut arm.body, approved, seen, pending)?;
                }
                apply_stmts_mask(default, approved, seen, pending)?;
            }
            IrStmt::V128Or { lhs, rhs, .. } => {
                apply_expr_mask(lhs, approved, seen, pending)?;
                apply_expr_mask(rhs, approved, seen, pending)?;
            }
            IrStmt::V128AllAscii { val, .. } => apply_expr_mask(val, approved, seen, pending)?,
            IrStmt::ArenaNew { budget_bytes, .. } => apply_expr_mask(budget_bytes, approved, seen, pending)?,
            IrStmt::PoolNew { cap, .. } => apply_expr_mask(cap, approved, seen, pending)?,
            IrStmt::PoolGet { handle, .. }
            | IrStmt::PoolRemove { handle, .. }
            | IrStmt::PoolIsLive { handle, .. } => apply_expr_mask(handle, approved, seen, pending)?,
            IrStmt::PoolUpdate { handle, value, .. } => {
                apply_expr_mask(handle, approved, seen, pending)?;
                apply_expr_mask(value, approved, seen, pending)?;
            }
            IrStmt::ArenaAsSlice { .. }
            | IrStmt::FixedAsSlice { .. }
            | IrStmt::DropLocal { .. }
            | IrStmt::Break(_)
            | IrStmt::Continue(_) => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_requires_exact_ordered_inputs_and_complete_masks() {
        let inputs = ["mod a\nproof 1\n", "mod b\nproof 2\n"].map(|s| LeanInput {
            path: PathBuf::new(),
            witness: s.into(),
            total_sites: 1,
        });
        let mask = r#"{"fn_masks":[{"fn_id":0,"cutpoints_ok":true,"approved_sites":[0],"certified_ens":[]}]}"#;
        let a = format!("{}\n{mask}\n", inputs[0].witness);
        let b = format!("{}\n{}\n", inputs[1].witness, mask.replace("[0]", "[]"));
        let good = format!("{a}{b}");
        let masks = parse_batch(&good, &inputs).unwrap();
        assert_eq!(masks.len(), 2);
        assert_eq!((masks[0].approved_sites, masks[1].approved_sites), (1, 0));
        for n in 0..good.len() {
            assert!(parse_batch(&good[..n], &inputs).is_err());
        }
        for bad in [
            format!("{b}{a}"),
            format!("{a}{a}"),
            format!("{good}{b}"),
            format!("{good}\n"),
            good.replace("proof 1", "proof 2"),
            good.replace("[0]", "[0,]"),
            good.replace("true", "true "),
            format!("{a}{}\n", mask),
        ] {
            assert!(parse_batch(&bad, &inputs).is_err(), "{bad}");
        }
    }

    #[test]
    fn all_negative_reply_alone_cannot_diagnose_an_independent_loop() {
        let beam = laser_syntax::compact::lower(
            "fn a(x:u32)->u32:\n  return x\nfn b(x:u32)->u32:\n  return x\n",
        ).unwrap();
        let mut m = elaborate_k("independent", &beam, &[], None).0;
        assert!(!m.has_errors(), "{:?}", m.diagnostics);
        let (_, total_sites, table) = crate::build_module_lsrw_with_diags(&m, "x", "y");
        let mask = LeanCheckMask {
            fn_masks: (0..2).map(|fn_id| LeanFnMask {
                fn_id, cutpoints_ok: false, approved_sites: vec![], certified_ens: vec![],
            }).collect(),
            total_sites,
            approved_sites: 0,
        };
        apply_lean_mask_counted(&mut m, &mask).unwrap();
        let diags = crate::lean_diag::reconcile_lean_residuals(&m, &table, &mask);
        assert_eq!(diags.len(), 2);
        assert!(diags.iter().all(|d| d.reason == crate::LeanRejectReason::Indeterminate));
    }

    #[test]
    fn fresh_k_reply_checks_even_zero_site_rows_before_applying() {
        let beam = laser_syntax::compact::lower(
            "pub fn first(n:u32)->u32:\n  return last(n)\nfn middle()->u32:\n  return 1\nfn last(n:u32)->u32:\n  return n\n",
        ).unwrap();
        let mut m = elaborate_k("calls", &beam, &[], None).0;
        assert!(!m.has_errors(), "{:?}", m.diagnostics);
        let order = crate::proof_order::positions(&m).unwrap();
        assert!(order.iter().position(|i| *i == 2) < order.iter().position(|i| *i == 0));
        let mut reply = LeanCheckMask {
            fn_masks: order.iter().map(|&i| LeanFnMask {
                fn_id: i as u32, cutpoints_ok: true, certified_ens: vec![],
                approved_sites: if i == 0 { vec![0] } else { vec![] },
            }).collect(),
            total_sites: 1,
            approved_sites: 1,
        };
        let counts = apply_lean_mask_counted(&mut m, &reply).unwrap();
        assert_eq!(counts[0].fn_id, 0);
        assert_eq!(counts[0].approved_sites, 1);
        let before = format!("{:?}", m.functions);
        let zeros: Vec<_> = order.iter().enumerate().filter(|&(_, &i)| i != 0).map(|(p, _)| p).collect();
        let mut bad = reply.clone();
        bad.fn_masks.swap(zeros[0], zeros[1]);
        assert!(apply_lean_mask_counted(&mut m, &bad).is_err());
        assert_eq!(before, format!("{:?}", m.functions));
        apply_lean_mask_fail_closed(&mut m.clone(), &bad).unwrap();
        bad = reply.clone();
        bad.fn_masks[zeros[1]].approved_sites.push(0);
        bad.approved_sites += 1;
        assert!(apply_lean_mask_counted(&mut m, &bad).is_err());
        assert_eq!(before, format!("{:?}", m.functions));
        for row in &mut reply.fn_masks {
            row.approved_sites.clear();
            row.cutpoints_ok = false;
        }
        reply.approved_sites = 0;
        apply_lean_mask_counted(&mut m, &reply).unwrap();
        assert_ne!(before, format!("{:?}", m.functions));
        let mut invalid = m.clone();
        invalid.functions[2].id = FnId(1);
        assert!(crate::proof_order::positions(&invalid).is_err());
        m.functions.pop();
        assert!(crate::proof_order::positions(&m).is_err());
    }

    #[test]
    fn reject_partial_or_misassigned_lean_verdicts() {
        let item = r#"{"fn_id":0,"cutpoints_ok":true,"approved_sites":[0],"certified_ens":[]}"#;
        let good = format!(
            r#"{{"fn_masks":[{item},{}]}}"#,
            item.replace("id\":0", "id\":1").replace("[0]", "[]")
        );
        for bad in [
            format!("{good} extra"),
            good.replace("[0]", "[0,]"),
            good.replace("[0]", "[+0]"),
            good.replace("[0]", "[01]"),
            good.replace("true", "truee"),
            good.replace("[]", "[4294967296]"),
            good.replace("],\"certified_ens\":[", ""),
        ] {
            assert!(parse_mask_json(&bad, 1).is_err(), "{bad}");
        }
        let mut m = elaborate_source("m", "pub fn a(in n: u32) -> u32\n{\n  return n-1\n}\npub fn b(in n: u32) -> u32\n{\n  return n\n}\n");
        assert!(!m.has_errors(), "{:?}", m.diagnostics);
        let mask = parse_mask_json(&good, 1).unwrap();
        let baseline = format!("{:?}", m.functions);
        let mut late = mask.clone();
        late.fn_masks[1].approved_sites.push(0);
        late.approved_sites += 1;
        assert!(apply_sites(&mut m, &late).is_err());
        assert_eq!(baseline, format!("{:?}", m.functions));
        late = mask.clone();
        late.approved_sites = 0;
        assert!(apply_sites(&mut m, &late).is_err());
        assert_eq!(baseline, format!("{:?}", m.functions));
        late.fn_masks[0].approved_sites.clear();
        late.fn_masks[0].cutpoints_ok = false;
        late.fn_masks.swap(0, 1);
        assert!(apply_sites(&mut m, &late).is_err());
        let counts = apply_lean_mask_counted(&mut m, &mask).unwrap();
        assert_eq!(counts, [
            LeanFunctionCounts { fn_id: 0, cutpoints_ok: true, approved_sites: 1, total_sites: 1 },
            LeanFunctionCounts { fn_id: 1, cutpoints_ok: true, approved_sites: 0, total_sites: 0 },
        ]);
        assert_ne!(baseline, format!("{:?}", m.functions));
        for bad in [
            good.replace("id\":1", "id\":0"),
            good.replace("true", "false"),
            good.replace("[0]", "[0,0]"),
            good.replace("[0]", "[1]"),
            format!(r#"{{"fn_masks":[{item}]}}"#),
        ] {
            let mask = parse_mask_json(&bad, 1).unwrap();
            assert!(
                apply_lean_mask_fail_closed(&mut m.clone(), &mask).is_err(),
                "{bad}"
            );
        }
        let span = m.functions[0].span;
        let offset = PureExpr::Int(0, Ty::Scalar(ScalarTy::U32), span);
        for stmt in [
            IrStmt::CageLoad { dst: LocalId(0), cage: LocalId(0), offset: offset.clone(), unchecked: false, site_id: 0, span },
            IrStmt::CageStoreBarrier { cage: LocalId(0), offset: offset.clone(), value: PureExpr::Int(1, Ty::Scalar(ScalarTy::U64), span), unchecked: false, site_id: 0, span },
        ] {
            let mut runtime = m.clone();
            runtime.functions[0].body = vec![stmt];
            let before = format!("{:?}", runtime.functions);
            assert!(apply_lean_mask_counted(&mut runtime, &mask).is_err());
            assert_eq!(before, format!("{:?}", runtime.functions));
        }
        let mut swapped = mask;
        swapped.fn_masks[0].fn_id = 1;
        swapped.fn_masks[1].fn_id = 0;
        assert!(apply_lean_mask_fail_closed(&mut m, &swapped).is_err());
    }
}
