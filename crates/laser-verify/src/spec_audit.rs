//! Spec-lock hashing (`--spec-lock`) and vacuity auditing (`laser spec-audit`).
//!
//! Split from `verify_t1.rs` to stay cleanly under the 1,500-line source cap.
//!
//! @ref LLP 0011.000#5-verification-engine-spec-verify_t0-verify_t1-verify_t2--anti-reward-hacking — spec-lock & vacuity

use std::collections::BTreeMap;
use std::fmt::Write as _;

use laser_ir::*;

use crate::domain_ops::{assume_cond, VarMap};
use crate::octagon::ClosedOctagon;

/// Deterministic 256-bit hex hash of every function's public spec header
/// (`--spec-lock`, `LLP 0011.000 §5`) — strictly hashes everything above `{`.
pub fn compute_spec_lock(module: &IrModule) -> BTreeMap<String, String> {
    let mut locks = BTreeMap::new();
    for f in &module.functions {
        let mut canon = String::new();
        let _ = write!(canon, "fn {}(", f.name);
        for &pid in &f.params {
            let l = &f.locals[pid.0 as usize];
            let _ = write!(canon, "{:?}:{}:{:?},", l.mode, l.name, l.ty);
        }
        let _ = write!(
            canon,
            ")->{:?}|facets:{:?}|certify:{:?}|req:{}|ens:{}",
            f.ret_ty,
            f.facets,
            f.certify,
            f.requires.len(),
            f.ensures.len()
        );
        let s = f.header_span.start as usize;
        let e = (f.header_span.end as usize).min(module.source.len());
        if s <= e {
            for tok in module.source[s..e].split_whitespace() {
                canon.push('|');
                canon.push_str(tok);
            }
        }
        locks.insert(f.name.clone(), stable_hex_hash(canon.as_bytes()));
    }
    locks
}

/// Automated vacuity check (`laser spec-audit`): flags any function whose `requires:` clauses
/// collapse the entry octagon to `bottom` (impossible precondition = vacuous proof).
pub fn audit_spec_vacuity(module: &IrModule) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for f in &module.functions {
        if f.requires.is_empty() {
            continue;
        }
        let vmap = VarMap::build(f);
        let mut oct = ClosedOctagon::top(vmap.n());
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
                match l.ty {
                    Ty::FixedArray { len, .. } | Ty::FixedRows { len, .. } => {
                        oct.add_range(lv, len as i128, len as i128)
                    }
                    Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_) | Ty::Pool(_) => {
                        oct.add_range(lv, 0, i32::MAX as i128);
                    }
                    _ => oct.add_range(lv, 0, u32::MAX as i128),
                }
            }
        }
        for req in &f.requires {
            assume_cond(&mut oct, req, true, &vmap);
        }
        if oct.is_bottom() {
            out.push(Diagnostic {
                code: "LSR4002",
                severity: Severity::Error,
                span: f.header_span,
                message: format!(
                    "vacuous `requires:` on `{}`: preconditions are unsatisfiable (AlphaVerus anti-gaming check)",
                    f.name
                ),
                hint: Some("Relax contradictory `requires:` constraints so valid inputs exist.".into()),
            });
        }
    }
    out
}

pub fn stable_hex_hash(bytes: &[u8]) -> String {
    let mut h = [
        0x6a09e667f3bcc908u64,
        0xbb67ae8584caa73bu64,
        0x3c6ef372fe94f82bu64,
        0xa54ff53a5f1d36f1u64,
    ];
    for (i, &b) in bytes.iter().enumerate() {
        let lane = i & 3;
        h[lane] ^= b as u64;
        h[lane] = h[lane].wrapping_mul(0x100000001b3).rotate_left(13);
        h[(lane + 1) & 3] ^= h[lane].rotate_right(7);
    }
    for _ in 0..4 {
        for lane in 0..4 {
            h[lane] = h[lane].wrapping_add(h[(lane + 1) & 3]).rotate_left(17);
            h[lane] ^= h[(lane + 2) & 3].wrapping_mul(0x9e3779b97f4a7c15);
        }
    }
    format!("{:016x}{:016x}{:016x}{:016x}", h[0], h[1], h[2], h[3])
}
