use super::*;
use exact_module_schema::{
    support::{DeclaredSupportStatus, HostSupportTable},
    ReceiptClass,
};

pub fn put(v: &mut Vec<u8>, fields: &[&str]) {
    for f in fields {
        v.extend(u32::try_from(f.len()).unwrap().to_le_bytes());
        v.extend(f.as_bytes());
    }
}
pub fn bar(v: &mut Vec<u8>, r: &SliceReceipt) {
    bar_fields(v, r, &r.key.target_schema_digest, &r.key.target_impl_digest);
}
pub fn bar_page(v: &mut Vec<u8>, r: &SliceReceipt) {
    let prefix = |s: &String| s.floor_char_boundary(512);
    bar_fields(
        v,
        r,
        &r.key.target_schema_digest[..prefix(&r.key.target_schema_digest)],
        &r.key.target_impl_digest[..prefix(&r.key.target_impl_digest)],
    );
}
fn bar_fields(v: &mut Vec<u8>, r: &SliceReceipt, schema: &str, implementation: &str) {
    let mask = r.passed as u8
        | (r.baked_release_driven_externally as u8) << 1
        | (r.destroy_verified as u8) << 2
        | (r.two_session_isolated as u8) << 3
        | (r.trace_parity_passed as u8) << 4;
    put(
        v,
        &[
            std::str::from_utf8(&[mask]).unwrap(),
            schema,
            implementation,
        ],
    );
}
pub fn class(c: ReceiptClass) -> &'static str {
    match c {
        ReceiptClass::Attended => "Attended",
        ReceiptClass::Unattended => "Unattended",
        ReceiptClass::PeripheralRig => "PeripheralRig",
    }
}
pub fn evidence(
    table: &HostSupportTable,
    e: &HourlyModuleEvidence,
    shipped: Option<&[&str]>,
    cells: &[RequiredSliceCell],
) -> Vec<u8> {
    let mut v = vec![];
    put(&mut v, &[if e.single_signer_verified { "1" } else { "0" }]);
    if let Some(pkgs) = shipped {
        for p in pkgs {
            put(&mut v, &["P", p]);
        }
    } else {
        put(&mut v, &[&e.record_sha256]);
    }
    for row in &table.rows {
        let (flag, msg) = match &row.status {
            DeclaredSupportStatus::Supported { .. } => ("1", ""),
            DeclaredSupportStatus::DeclaredRefusal { reason } => ("0", reason.as_str()),
        };
        if shipped.is_some() {
            put(&mut v, &["S", &row.package_id, row.target.as_str(), flag]);
        } else {
            put(
                &mut v,
                &[
                    "S",
                    &row.package_id,
                    &row.provider,
                    &row.slice,
                    row.target.as_str(),
                    class(row.receipt_class),
                    &row.target_schema_digest,
                    flag,
                    msg,
                ],
            );
        }
    }
    for (pool, rs) in [
        ("U", &e.unattended_receipts),
        ("A", &e.verified_attestations),
    ] {
        for r in rs {
            let k = &r.key;
            if shipped.is_some() {
                put(&mut v, &["R", &r.package_id, k.target.as_str()]);
            } else {
                put(
                    &mut v,
                    &[
                        "R",
                        &r.package_id,
                        &k.provider,
                        &k.capability_slice,
                        k.target.as_str(),
                        class(k.receipt_class),
                        pool,
                    ],
                );
            }
            bar(&mut v, r);
        }
    }
    for c in cells {
        put(
            &mut v,
            &[
                "C",
                &c.package_id,
                &c.provider,
                &c.slice,
                c.target.as_str(),
                &c.expected_impl_digest,
            ],
        );
    }
    v
}
pub fn scan(s: &[&str], a: &[&str]) -> Vec<u8> {
    let mut v = vec![];
    for (tag, items) in [("S", s), ("A", a)] {
        for x in items {
            put(&mut v, &[tag, x]);
        }
    }
    v
}
