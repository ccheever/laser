use exact_module_receipts::*;
use exact_module_schema::{support::*, ReceiptClass, Target};
use std::cell::Cell;
mod cases;
#[path = "packing.rs"]
mod packing;
use packing::*;
thread_local! {static COUNT:Cell<usize>=const {Cell::new(0)};}
fn lit(bytes: &[u8]) -> String {
    format!(
        "b\"{}\"",
        bytes
            .iter()
            .map(|b| format!("\\x{b:02x}"))
            .collect::<String>()
    )
}
fn emit(op: u32, input: Vec<u8>, output: Vec<u8>) {
    let i = COUNT.with(|c| {
        c.set(c.get() + 1);
        c.get()
    });
    println!("pub fn test_rc_{op}_{i}() -> bool:\n  var dst: FixedArray[u8, {}]=fixed_new()\n  let n=rc_run(op: {op}, s: {}, edit dst: dst.as_mut_slice())\n  return n=={} and base_compare(a: dst.as_slice().take({}), b: {})==0",output.len().max(1)+if op==2 {input.len()*2+32} else {0},lit(&input),output.len(),output.len(),lit(&output));
}
fn record_verify_decentralized_digest_pin(
    pin: &ExternalPackagePin,
    actual: &str,
) -> Result<(), String> {
    let r = verify_decentralized_digest_pin(pin, actual);
    let mut v = vec![];
    put(&mut v, &[&pin.package_id, &pin.pinned_sha256, actual]);
    emit(0, v, r.clone().err().unwrap_or_default().into_bytes());
    r
}
fn record_verify_beta_roster(
    shipped: &[&str],
    t: &HostSupportTable,
    e: &HourlyModuleEvidence,
) -> BetaRosterVerdict {
    let r = verify_beta_roster(shipped, t, e);
    let mut v = vec![r.qualified as u8];
    for (kind, items) in [
        ("M", &r.missing_packages),
        ("E", &r.unwaived_extra_packages),
        ("F", &r.failures),
    ] {
        for x in items {
            put(&mut v, &[kind, x]);
        }
    }
    emit(5, evidence(t, e, Some(shipped), &[]), v);
    r
}
fn record_verify_b1_promotion(
    t: &HostSupportTable,
    c: &[RequiredSliceCell],
    e: &HourlyModuleEvidence,
) -> PromotionVerdict {
    let r = verify_b1_promotion(t, c, e);
    let mut v = vec![r.admit_head_advance as u8];
    let mut errors = r.failures.iter();
    if let Some(msg) = errors.clone().next().filter(|s| s.starts_with("hourly ")) {
        put(&mut v, &["F", msg]);
        errors.next();
    }
    // A final map lookup loses overwritten statuses. Ask stock Rust
    // about each occurrence, then verify the final map independently.
    let mut folded = std::collections::BTreeMap::new();
    for cell in c {
        let id = format!(
            "{}:{}:{}:{}",
            cell.package_id,
            cell.provider,
            cell.slice,
            cell.target.as_str()
        );
        let single = verify_b1_promotion(t, std::slice::from_ref(cell), e);
        let status = &single.statuses[&id];
        folded.insert(id.clone(), status.clone());
        match status {
            SliceQualificationStatus::Qualified { receipt_class } => {
                put(&mut v, &["Q", &id, class(*receipt_class)]);
                continue;
            }
            SliceQualificationStatus::DeclaredOnly { reason } => put(&mut v, &["D", &id, reason]),
            SliceQualificationStatus::DeclaredRefusal { reason } => {
                put(&mut v, &["R", &id, reason])
            }
        };
        put(&mut v, &["F", errors.next().unwrap()]);
    }
    assert_eq!(folded, r.statuses);
    assert!(errors.next().is_none());
    emit(2, evidence(t, e, None, c), v);
    for a in e.unattended_receipts.iter().chain(&e.verified_attestations) {
        let mut b = vec![];
        bar(&mut b, a);
        emit(1, b, vec![a.satisfies_bar() as u8]);
    }
    r
}
fn record_scan_release_artifacts(s: &[&str], a: &[&str]) -> Result<(), Vec<ReleaseLeak>> {
    let r = scan_release_artifacts(s, a);
    let mut v = vec![];
    if let Err(leaks) = &r {
        for l in leaks {
            put(&mut v, &[l.kind, &l.item, &l.fix]);
        }
    }
    emit(3, scan(s, a), v);
    r
}
fn main() {
    cases::run();
    let mut a = SliceReceipt {
        package_id: "x".into(),
        key: QualificationKey {
            target_schema_digest: "a".repeat(64),
            target_impl_digest: "f".repeat(64),
            provider: "p".into(),
            capability_slice: "c".into(),
            target: Target::Web,
            os_version: "".into(),
            suite_version: "".into(),
            receipt_class: ReceiptClass::PeripheralRig,
        },
        passed: true,
        baked_release_driven_externally: true,
        destroy_verified: true,
        two_session_isolated: true,
        trace_parity_passed: true,
    };
    for i in 0..8 {
        let mut sample = a.clone();
        match i {
            0 => sample.passed = false,
            1 => sample.baked_release_driven_externally = false,
            2 => sample.destroy_verified = false,
            3 => sample.two_session_isolated = false,
            4 => sample.trace_parity_passed = false,
            5 => sample.key.target_schema_digest = "A".repeat(64),
            6 => sample.key.target_impl_digest = "0".repeat(63),
            _ => {}
        }
        let mut bytes = vec![];
        bar(&mut bytes, &sample);
        emit(1, bytes, vec![sample.satisfies_bar() as u8]);
    }
    let mut mixed = HourlyModuleEvidence {
        commit: "".into(),
        record_sha256: "0".repeat(64),
        single_signer_verified: true,
        unattended_receipts: vec![a.clone()],
        verified_attestations: vec![],
    };
    let req = [RequiredSliceCell {
        package_id: "x".into(),
        provider: "p".into(),
        slice: "c".into(),
        target: Target::Web,
        expected_impl_digest: "f".repeat(64),
    }];
    let tables = HostSupportTable {
        rows: vec![SupportRow {
            package_id: "x".into(),
            provider: "p".into(),
            slice: "c".into(),
            target: Target::Web,
            min_os: None,
            status: DeclaredSupportStatus::Supported { binding: "".into() },
            predicates: vec![],
            receipt_class: ReceiptClass::PeripheralRig,
            target_schema_digest: "a".repeat(64),
        }],
    };
    record_verify_b1_promotion(&tables, &req, &mixed);
    mixed.verified_attestations.push(a.clone());
    record_verify_b1_promotion(&tables, &req, &mixed);
    a.passed = false;
    mixed.verified_attestations.insert(0, a);
    record_verify_b1_promotion(&tables, &req, &mixed);
    let mut roster = vec![];
    for p in BETA_ROSTER {
        put(
            &mut roster,
            &[
                p.package_id,
                class(p.receipt_class),
                &format!("{:?}", p.web_policy),
            ],
        );
    }
    emit(4, vec![], roster);
    let mut seed = 213u32;
    for n in [0, 63, 64, 65, 64, 64, 64, 64] {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut s = "f".repeat(n);
        if n > 0 {
            let i = seed as usize % n;
            s.replace_range(i..=i, ["A", "g", "0", "9", "a", "f"][seed as usize % 6]);
        }
        let pin = ExternalPackagePin {
            package_id: "λ".into(),
            source_registry: "npm".into(),
            pinned_sha256: s.clone(),
            publisher_signature: None,
        };
        let _ = record_verify_decentralized_digest_pin(&pin, &s);
    }
    for last in [b'/', b'0', b'9', b':', 0x60, b'a', b'f', b'g'] {
        let digest = format!(
            "{}0123456789abcde{}",
            "0123456789abcdef".repeat(3),
            char::from(last)
        );
        let pin = ExternalPackagePin {
            package_id: "pkg".into(),
            source_registry: String::new(),
            pinned_sha256: digest.clone(),
            publisher_signature: None,
        };
        let _ = record_verify_decentralized_digest_pin(&pin, &digest);
    }
    let _ = record_scan_release_artifacts(
        &["x.fixture.y", "AgentClip", "x.fixture.y", "AgentClip"],
        &["AgentClip", "x.fixture.y", "x.fixture.y"],
    );
    let _ = record_scan_release_artifacts(
        &[
            "L0InterpreterL1SessionHostAgentClip_fixture_edge",
            "AgentCalendar",
            "AgentContacts",
            "AgentAgeRange",
            "AgentAttestation",
            "AgentLibrary",
            "L1SessionHost",
            "AgentClip",
            "AgentClip",
        ],
        &["a.fixture.b", "agent-fixtures/", "a.fixture.b"],
    );
    let mut e = HourlyModuleEvidence {
        commit: "".into(),
        record_sha256: "A".repeat(64),
        single_signer_verified: true,
        unattended_receipts: vec![],
        verified_attestations: vec![],
    };
    let mut t = HostSupportTable::default();
    let c = RequiredSliceCell {
        package_id: "a".into(),
        provider: "p".into(),
        slice: "s".into(),
        target: Target::Web,
        expected_impl_digest: "abc".into(),
    };
    record_verify_b1_promotion(&t, std::slice::from_ref(&c), &e);
    t.rows.push(SupportRow {
        package_id: "a".into(),
        provider: "p".into(),
        slice: "s".into(),
        target: Target::Web,
        min_os: None,
        status: DeclaredSupportStatus::DeclaredRefusal {
            reason: "unsupported".into(),
        },
        predicates: vec![],
        receipt_class: ReceiptClass::PeripheralRig,
        target_schema_digest: "b".repeat(64),
    });
    record_verify_b1_promotion(&t, std::slice::from_ref(&c), &e);
    t.rows[0].status = DeclaredSupportStatus::Supported {
        binding: "x".into(),
    };
    record_verify_b1_promotion(&t, std::slice::from_ref(&c), &e);
    let mut cell = c.clone();
    for digest in ["0123456789é", "012345678901é", "0123456789012"] {
        cell.expected_impl_digest = digest.into();
        record_verify_b1_promotion(&t, std::slice::from_ref(&cell), &e);
    }
    cell.expected_impl_digest = "01234567890é".into();
    for both in [false, true] {
        if both {
            t.rows[0].target_schema_digest = "abcdefghijk雪".into();
        }
        let cells = std::slice::from_ref(&cell);
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let failed = std::panic::catch_unwind(|| verify_b1_promotion(&t, cells, &e));

        let err = failed.unwrap_err();
        let offending = if both {
            &t.rows[0].target_schema_digest
        } else {
            &cell.expected_impl_digest
        };
        let expected = std::panic::catch_unwind(|| &offending[..12]).unwrap_err();
        std::panic::set_hook(hook);
        assert_eq!(
            err.downcast_ref::<String>().unwrap(),
            expected.downcast_ref::<String>().unwrap()
        );
        let input = evidence(&t, &e, None, cells);
        let mut output = Vec::new();
        put(&mut output, &[offending]);
        println!("pub fn test_rc_digest_panic_{}() -> bool:\n  var dst: FixedArray[u8, 256]=fixed_new()\n  let code=rc_run(op: 2, s: {}, edit dst: dst.as_mut_slice())\n  return code==-3 and base_compare(a: dst.as_slice().take({}), b: {})==0",both,lit(&input),output.len(),lit(&output));
    }
    t.rows[0].status = DeclaredSupportStatus::DeclaredRefusal {
        reason: "refused".into(),
    };
    record_verify_b1_promotion(&t, &[cell], &e);
    e.single_signer_verified = false;
    record_verify_beta_roster(&["z", "z", "a"], &t, &e);
    repeated_promotion();
}
use std::collections::BTreeSet;

// Audit B1. The OAuth key occurs four times with different expected
// digests. The public map retains just the final write.
fn repeated_promotion() {
    let digest = "a".repeat(64);
    let row = |name: &str, target: Target, status| SupportRow {
        package_id: name.into(),
        provider: "pv".into(),
        slice: "s".into(),
        target,
        min_os: None,
        predicates: vec![],
        receipt_class: ReceiptClass::Unattended,
        target_schema_digest: digest.clone(),
        status,
    };
    let supported = || DeclaredSupportStatus::Supported {
        binding: "x".into(),
    };
    let table = HostSupportTable {
        rows: vec![
            row("@exact/device", Target::Ios, supported()),
            row("@exact/oauth", Target::Ios, supported()),
            row(
                "@exact/oauth",
                Target::Web,
                DeclaredSupportStatus::DeclaredRefusal {
                    reason: "no web".into(),
                },
            ),
        ],
    };
    let receipt = |name: &str, passed| SliceReceipt {
        package_id: name.into(),
        passed,
        baked_release_driven_externally: true,
        destroy_verified: true,
        two_session_isolated: true,
        trace_parity_passed: true,
        key: QualificationKey {
            target_schema_digest: digest.clone(),
            target_impl_digest: digest.clone(),
            provider: "pv".into(),
            capability_slice: "s".into(),
            target: Target::Ios,
            os_version: String::new(),
            suite_version: String::new(),
            receipt_class: ReceiptClass::Unattended,
        },
    };
    let e = HourlyModuleEvidence {
        commit: String::new(),
        record_sha256: "A".repeat(64),
        single_signer_verified: true,
        unattended_receipts: vec![
            receipt("@exact/device", true),
            receipt("@exact/oauth", false),
        ],
        verified_attestations: vec![],
    };
    let cell = |name: &str, target: Target, expected: &str| RequiredSliceCell {
        package_id: name.into(),
        provider: "pv".into(),
        slice: "s".into(),
        target,
        expected_impl_digest: expected.into(),
    };
    let mut cells = vec![
        cell("@exact/device", Target::Ios, &digest),
        cell("@exact/unknown", Target::Ios, "missing"),
        cell("@exact/oauth", Target::Web, &digest),
        cell("@exact/unknown", Target::Ios, &digest),
    ];
    for key in [&digest[..], "short", "0123456789abcdef", &digest[..]] {
        cells.push(cell("@exact/oauth", Target::Ios, key));
    }
    let verdict = record_verify_b1_promotion(&table, &cells, &e);
    assert_eq!(verdict.statuses.len(), 4);
    assert_eq!(verdict.failures.len(), 8);
    // Check both orders when an overwritten cell was qualified.
    cells[1] = cell("@exact/device", Target::Ios, "missing");
    record_verify_b1_promotion(&table, &cells[..2], &e);
    cells.swap(0, 1);
    record_verify_b1_promotion(&table, &cells[..2], &e);
}
