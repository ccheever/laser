#[test]
fn qualified_bar() {
    let receipt = crate::SliceReceipt {
        package_id: "p".into(),
        key: crate::QualificationKey {
            target_schema_digest: "a".repeat(64),
            target_impl_digest: "b".repeat(64),
            provider: String::new(),
            capability_slice: String::new(),
            target: exact_module_schema::Target::Ios,
            os_version: String::new(),
            suite_version: String::new(),
            receipt_class: exact_module_schema::ReceiptClass::Unattended,
        },
        passed: true,
        baked_release_driven_externally: true,
        destroy_verified: true,
        two_session_isolated: true,
        trace_parity_passed: true,
    };
    assert!(receipt.satisfies_bar());
}

#[test]
fn promotion_panic_precedence() {
    use crate::*;
    use exact_module_schema::{support::*, ReceiptClass, Target};
    let e = HourlyModuleEvidence {
        commit: "".into(),
        record_sha256: "A".repeat(64),
        single_signer_verified: true,
        unattended_receipts: vec![],
        verified_attestations: vec![],
    };
    let mut t = HostSupportTable::default();
    let mut c = RequiredSliceCell {
        package_id: "a".into(),
        provider: "p".into(),
        slice: "s".into(),
        target: Target::Web,
        expected_impl_digest: "abc".into(),
    };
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
    t.rows[0].status = DeclaredSupportStatus::Supported {
        binding: "x".into(),
    };
    c.expected_impl_digest = "01234567890é".into();
    for both in [false, true] {
        if both {
            t.rows[0].target_schema_digest = "abcdefghijk雪".into();
        }
        let offending = if both {
            &t.rows[0].target_schema_digest
        } else {
            &c.expected_impl_digest
        };
        let fail =
            std::panic::catch_unwind(|| verify_b1_promotion(&t, std::slice::from_ref(&c), &e))
                .unwrap_err();
        let expected = std::panic::catch_unwind(|| &offending[..12]).unwrap_err();
        assert_eq!(
            fail.downcast_ref::<String>().unwrap(),
            expected.downcast_ref::<String>().unwrap()
        );
    }
}
