//! Locked 13-package Public Beta roster verification and 1.0 decentralized package
//! SHA-256 digest pinning (`LLP 1209.003` D1, D3).

use crate::{HourlyModuleEvidence, SliceReceipt};
use exact_module_schema::support::{DeclaredSupportStatus, HostSupportTable};
use exact_module_schema::{ReceiptClass, Target};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Web target qualification requirement for a locked Beta package (`LLP 1209.003` D1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WebPolicy {
    /// Must pass an E7 qualification receipt on Web.
    E7Receipt,
    /// Must declare an explicit schema-level refusal on Web.
    SchemaDeclaredRefusal,
}

/// One row of the locked 13-package Public Beta roster (`LLP 1209.003` D1, amending `LLP 1207` D5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BetaPackageSpec {
    pub package_id: &'static str,
    pub receipt_class: ReceiptClass,
    pub web_policy: WebPolicy,
}

/// The exact 13 consumer-derived Beta packages (6 `Attended`, 7 `Unattended`).
pub const BETA_ROSTER: [BetaPackageSpec; 13] = [
    BetaPackageSpec {
        package_id: "@exact/auth-session",
        receipt_class: ReceiptClass::Attended,
        web_policy: WebPolicy::E7Receipt,
    },
    BetaPackageSpec {
        package_id: "@exact/oauth",
        receipt_class: ReceiptClass::Attended,
        web_policy: WebPolicy::E7Receipt,
    },
    BetaPackageSpec {
        package_id: "@exact/sign-in",
        receipt_class: ReceiptClass::Attended,
        web_policy: WebPolicy::E7Receipt,
    },
    BetaPackageSpec {
        package_id: "@exact/local-auth",
        receipt_class: ReceiptClass::Attended,
        web_policy: WebPolicy::SchemaDeclaredRefusal,
    },
    BetaPackageSpec {
        package_id: "@exact/local-server",
        receipt_class: ReceiptClass::Unattended,
        web_policy: WebPolicy::SchemaDeclaredRefusal,
    },
    BetaPackageSpec {
        package_id: "@exact/notifications",
        receipt_class: ReceiptClass::Unattended,
        web_policy: WebPolicy::E7Receipt,
    },
    BetaPackageSpec {
        package_id: "@exact/background",
        receipt_class: ReceiptClass::Unattended,
        web_policy: WebPolicy::SchemaDeclaredRefusal,
    },
    BetaPackageSpec {
        package_id: "@exact/webview",
        receipt_class: ReceiptClass::Unattended,
        web_policy: WebPolicy::E7Receipt,
    },
    BetaPackageSpec {
        package_id: "@exact/media",
        receipt_class: ReceiptClass::Attended,
        web_policy: WebPolicy::E7Receipt,
    },
    BetaPackageSpec {
        package_id: "@exact/photos",
        receipt_class: ReceiptClass::Attended,
        web_policy: WebPolicy::E7Receipt,
    },
    BetaPackageSpec {
        package_id: "@exact/clipboard",
        receipt_class: ReceiptClass::Unattended,
        web_policy: WebPolicy::E7Receipt,
    },
    BetaPackageSpec {
        package_id: "@exact/keyboard",
        receipt_class: ReceiptClass::Unattended,
        web_policy: WebPolicy::E7Receipt,
    },
    BetaPackageSpec {
        package_id: "@exact/device",
        receipt_class: ReceiptClass::Unattended,
        web_policy: WebPolicy::E7Receipt,
    },
];

/// Verdict of checking the Beta roster against declared support and E7 receipts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BetaRosterVerdict {
    pub qualified: bool,
    pub missing_packages: Vec<String>,
    pub unwaived_extra_packages: Vec<String>,
    pub failures: Vec<String>,
}
/// Decentralized external package pin (`LLP 1209.003` D3): mandatory app-pinned SHA-256
/// digest plus optional additive publisher signature.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalPackagePin {
    pub package_id: String,
    pub source_registry: String,
    pub pinned_sha256: String,
    pub publisher_signature: Option<String>,
}
#[cfg(test)]
#[path = "beta_roster_tests.rs"]
mod beta_roster_tests;

pub fn verify_beta_roster(
    shipped: &[&str],
    table: &HostSupportTable,
    e: &HourlyModuleEvidence,
) -> BetaRosterVerdict {
    if crate::pages::need_pages(table, e, &[], Some(shipped)) {
        return crate::pages::roster(shipped, table, e);
    }
    decode(&crate::run(
        5,
        crate::packing::evidence(table, e, Some(shipped), &[]),
    ))
}
pub(crate) fn decode(bytes: &[u8]) -> BetaRosterVerdict {
    let mut result = BetaRosterVerdict {
        qualified: bytes[0] != 0,
        missing_packages: vec![],
        unwaived_extra_packages: vec![],
        failures: vec![],
    };
    let mut iter = crate::fields(&bytes[1..]);
    while let Some(tag) = iter.next() {
        let list = match tag {
            "M" => &mut result.missing_packages,
            "E" => &mut result.unwaived_extra_packages,
            "F" => &mut result.failures,
            _ => unreachable!(),
        };
        list.push(iter.next().unwrap().into());
    }
    result
}
pub fn verify_decentralized_digest_pin(
    pin: &ExternalPackagePin,
    actual: &str,
) -> Result<(), String> {
    if crate::pages::large(
        [pin.package_id.as_str(), pin.pinned_sha256.as_str(), actual].into_iter(),
    ) {
        return crate::pages::pin(pin, actual);
    }
    let mut input = vec![];
    crate::packing::put(&mut input, &[&pin.package_id, &pin.pinned_sha256, actual]);
    let bytes = crate::run(0, input);
    if bytes.is_empty() {
        Ok(())
    } else {
        Err(String::from_utf8(bytes).unwrap())
    }
}
