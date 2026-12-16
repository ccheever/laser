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
use std::collections::BTreeMap;
#[cfg(test)]
use std::collections::BTreeSet;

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
mod pages;

fn run(op: u32, bytes: impl AsRef<[u8]>) -> Vec<u8> {
    let input = bytes.as_ref();
    let limit = usize::try_from(u32::MAX - 1).unwrap();
    // Every extra is at most its P record. Allow space for the fixed
    // thirteen missing names, signer and thirty-nine support failures.
    let initial = if op == 5 {
        input.len().saturating_add(8192)
    } else {
        input.len().min(65536) + 256
    };
    let mut dst = vec![0; initial.min(limit)];
    loop {
        match k::rc_run(op, input, &mut dst).unwrap() {
            -1 if dst.len() < limit => dst.resize(dst.len().saturating_mul(2).min(limit), 0),
            -1 => panic!("receipt output exceeds the contiguous K buffer limit"),
            -4 => panic!("K receipt arena allocation failed"),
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
fn field<'a>(src: &mut &'a [u8]) -> &'a str {
    let len = usize::try_from(u32::from_le_bytes(src[..4].try_into().unwrap())).unwrap();
    let (value, tail) = src[4..].split_at(len);
    *src = tail;
    std::str::from_utf8(value).unwrap()
}
fn fields(mut src: &[u8]) -> impl Iterator<Item = &str> {
    std::iter::from_fn(move || (!src.is_empty()).then(|| field(&mut src)))
}
impl SliceReceipt {
    pub fn satisfies_bar(&self) -> bool {
        let mut bytes = vec![];
        packing::bar_page(&mut bytes, self);
        run(1, bytes) == [1]
    }
}
pub fn verify_b1_promotion(
    table: &HostSupportTable,
    cells: &[RequiredSliceCell],
    e: &HourlyModuleEvidence,
) -> PromotionVerdict {
    if pages::need_pages(table, e, cells, None) {
        return pages::promote(table, cells, e);
    }
    decode_promotion(
        &run(2, packing::evidence(table, e, None, cells)),
        str::to_owned,
    )
}
fn decode_promotion(bytes: &[u8], text: impl Fn(&str) -> String) -> PromotionVerdict {
    let mut verdict = PromotionVerdict {
        admit_head_advance: bytes[0] != 0,
        statuses: BTreeMap::new(),
        failures: vec![],
    };
    let mut iter = fields(&bytes[1..]);
    while let Some(tag) = iter.next() {
        let key = text(iter.next().unwrap());
        if tag == "F" {
            verdict.failures.push(key);
            continue;
        }
        let data = iter.next().unwrap();
        let status = match tag {
            "D" => SliceQualificationStatus::DeclaredOnly { reason: text(data) },
            "R" => SliceQualificationStatus::DeclaredRefusal { reason: text(data) },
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
    if pages::large(symbols.iter().chain(assets).copied()) {
        return pages::scan(symbols, assets);
    }
    let input = packing::scan(symbols, assets);
    let bytes = run(7, &input);
    if bytes.is_empty() {
        return Ok(());
    }
    let mut records = bytes.as_slice();
    let mut descriptions = [None; 15];
    let mut leaks = vec![];
    while !records.is_empty() {
        let offset = usize::try_from(u32::from_le_bytes(records[..4].try_into().unwrap())).unwrap();
        let pattern = usize::from(records[4]);
        records = &records[5..];
        let &(kind, fix) = &*descriptions[pattern].get_or_insert_with(|| {
            let tag = field(&mut records);
            let kind = [
                "test-double",
                "fixture-adapter",
                "agent-simulator",
                "fixture-media",
            ]
            .into_iter()
            .find(|s| *s == tag)
            .unwrap();
            (kind, field(&mut records))
        });
        leaks.push(ReleaseLeak {
            kind,
            item: field(&mut &input[offset..]).to_owned(),
            fix: fix.to_owned(),
        });
    }
    Err(leaks)
}
