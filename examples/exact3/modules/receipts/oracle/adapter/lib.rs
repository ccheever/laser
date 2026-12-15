//! Per-slice, per-target qualification receipts, LLP 1172.025.001 single-signer B1
//! promotion verification, and release link-map/asset scanning (LLP 1172.008 E7, E12).

pub mod beta_roster;
pub use beta_roster::{
    verify_beta_roster, verify_decentralized_digest_pin, BetaPackageSpec, BetaRosterVerdict,
    ExternalPackagePin, WebPolicy, BETA_ROSTER,
};

#[cfg(test)]
mod tests;

use exact_module_schema::support::{DeclaredSupportStatus, HostSupportTable};
use exact_module_schema::{ReceiptClass, Target};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Exact receipt identity tuple from LLP 1172.008 E7.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct QualificationKey {
    pub target_schema_digest: String,
    pub target_impl_digest: String,
    pub provider: String,
    pub capability_slice: String,
    pub target: Target,
    pub os_version: String,
    pub suite_version: String,
    pub receipt_class: ReceiptClass,
}

/// One passing or failing per-slice, per-target qualification receipt (LLP 1172.008 E7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SliceReceipt {
    pub package_id: String,
    pub key: QualificationKey,
    pub passed: bool,
    /// Must be true: verified on a baked release-linked conformance app driven from outside the process.
    pub baked_release_driven_externally: bool,
    pub destroy_verified: bool,
    pub two_session_isolated: bool,
    pub trace_parity_passed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HourlyModuleEvidence {
    pub commit: String,
    pub record_sha256: String,
    pub single_signer_verified: bool,
    /// Live unattended receipts emitted during the hourly CI run.
    pub unattended_receipts: Vec<SliceReceipt>,
    /// Pre-verified `attended` and `peripheral-rig` attestations checked against current digests.
    pub verified_attestations: Vec<SliceReceipt>,
}

/// One cell required by the B1 promotion matrix for advancing `head.json`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct RequiredSliceCell {
    pub package_id: String,
    pub provider: String,
    pub slice: String,
    pub target: Target,
    pub expected_impl_digest: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "kebab-case")]
pub enum SliceQualificationStatus {
    Qualified { receipt_class: ReceiptClass },
    DeclaredOnly { reason: String },
    DeclaredRefusal { reason: String },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromotionVerdict {
    pub admit_head_advance: bool,
    pub statuses: BTreeMap<String, SliceQualificationStatus>,
    pub failures: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseLeak {
    pub kind: &'static str,
    pub item: String,
    pub fix: String,
}
mod k;
mod packing;

fn run(op: u32, input: Vec<u8>) -> Vec<u8> {
    let mut dst = vec![0; input.len() + 256];
    loop {
        match k::rc_run(op, &input, &mut dst).unwrap() {
            -1 => dst.resize(dst.len().checked_mul(2).unwrap(), 0),
            -3 => {
                // K identified the exact digest and precedence. Reproduce
                // the public Rust str slicing panic and its diagnostic.
                let digest = fields(&dst).next().unwrap();
                let _ = &digest[..12];
                unreachable!("invalid digest boundary refusal");
            }
            n => {
                dst.truncate(usize::try_from(n).unwrap());
                return dst;
            }
        }
    }
}
fn fields(mut src: &[u8]) -> impl Iterator<Item = &str> {
    std::iter::from_fn(move || {
        if src.is_empty() {
            return None;
        }
        let len = usize::try_from(u32::from_le_bytes(src[..4].try_into().unwrap())).unwrap();
        let (field, tail) = src[4..].split_at(len);
        src = tail;
        Some(std::str::from_utf8(field).unwrap())
    })
}
impl SliceReceipt {
    pub fn satisfies_bar(&self) -> bool {
        let mut bytes = vec![];
        packing::bar(&mut bytes, self);
        run(1, bytes) == [1]
    }
}
pub fn verify_b1_promotion(
    table: &HostSupportTable,
    cells: &[RequiredSliceCell],
    e: &HourlyModuleEvidence,
) -> PromotionVerdict {
    let bytes = run(2, packing::evidence(table, e, None, cells));
    let mut verdict = PromotionVerdict {
        admit_head_advance: bytes[0] != 0,
        statuses: BTreeMap::new(),
        failures: vec![],
    };
    let mut iter = fields(&bytes[1..]);
    while let Some(tag) = iter.next() {
        let key = iter.next().unwrap().to_owned();
        if tag == "F" {
            verdict.failures.push(key);
            continue;
        }
        let data = iter.next().unwrap();
        let status = match tag {
            "D" => SliceQualificationStatus::DeclaredOnly {
                reason: data.into(),
            },
            "R" => SliceQualificationStatus::DeclaredRefusal {
                reason: data.into(),
            },
            "Q" => SliceQualificationStatus::Qualified {
                receipt_class: match data {
                    "Attended" => ReceiptClass::Attended,
                    "Unattended" => ReceiptClass::Unattended,
                    "PeripheralRig" => ReceiptClass::PeripheralRig,
                    _ => unreachable!(),
                },
            },
            _ => unreachable!(),
        };
        verdict.statuses.insert(key, status);
    }
    verdict
}
pub fn scan_release_artifacts(symbols: &[&str], assets: &[&str]) -> Result<(), Vec<ReleaseLeak>> {
    let bytes = run(3, packing::scan(symbols, assets));
    if bytes.is_empty() {
        return Ok(());
    }
    let mut iter = fields(&bytes);
    let mut leaks = vec![];
    while let Some(tag) = iter.next() {
        let kind = [
            "test-double",
            "fixture-adapter",
            "agent-simulator",
            "fixture-media",
        ]
        .into_iter()
        .find(|s| *s == tag)
        .unwrap();
        leaks.push(ReleaseLeak {
            kind,
            item: iter.next().unwrap().into(),
            fix: iter.next().unwrap().into(),
        });
    }
    Err(leaks)
}
