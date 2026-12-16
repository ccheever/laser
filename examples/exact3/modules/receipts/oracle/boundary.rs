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

#[test]
fn page_order_and_overlap() {
    use crate::*;
    let a = "x".repeat((1 << 20) - 7) + "exact_module_doublesAgentStore";
    let b = "x".repeat((1 << 20) - 7) + "exact_module_doublesAgentClip";
    let syms = [
        a.as_str(),
        b.as_str(),
        &a,
        "L0Interpreter",
        "L0Interpreter",
        "AgentStore",
    ];
    let assets = [".fixture.", ".fixture.", "fixture-media/"];
    let answer = scan_release_artifacts(&syms, &assets);
    assert!(answer.is_err());
    assert_eq!(pages::scan(&syms, &assets), answer);

    let t = HostSupportTable::default();
    let e = HourlyModuleEvidence {
        commit: String::new(),
        single_signer_verified: true,
        record_sha256: "f".repeat(64),
        unattended_receipts: vec![],
        verified_attestations: vec![],
    };
    let shipped = [
        "@exact/oauth",
        &a,
        &b,
        "a",
        "zz",
        "z",
        "a",
        "@exact/oauth",
        "",
        "@exact/local-auth",
    ];
    assert_eq!(
        pages::roster(&shipped, &t, &e),
        verify_beta_roster(&shipped, &t, &e)
    );
    let pin = ExternalPackagePin {
        package_id: "\0".repeat(65),
        source_registry: String::new(),
        pinned_sha256: "f".repeat(64),
        publisher_signature: None,
    };
    for actual in [a.as_str(), &pin.pinned_sha256, "x", ""] {
        assert_eq!(
            pages::pin(&pin, actual),
            verify_decentralized_digest_pin(&pin, actual)
        );
    }
}

#[test]
fn paged_qualification() {
    use crate::*;
    use exact_module_schema::{support::*, ReceiptClass, Target};
    let package = "\0".repeat(16) + "0:雪";
    let mut t = HostSupportTable::default();
    let mut cell = RequiredSliceCell {
        package_id: package.clone(),
        provider: "x".repeat(700),
        slice: "s".into(),
        target: Target::Ios,
        expected_impl_digest: "a".repeat(700),
    };
    let mut e = HourlyModuleEvidence {
        commit: String::new(),
        single_signer_verified: false,
        record_sha256: "b".repeat(64),
        unattended_receipts: vec![],
        verified_attestations: vec![],
    };
    t.rows.push(SupportRow {
        package_id: package.clone(),
        provider: cell.provider.clone(),
        slice: "s".into(),
        target: cell.target,
        min_os: None,
        status: DeclaredSupportStatus::Supported {
            binding: "x".into(),
        },
        predicates: vec![],
        receipt_class: ReceiptClass::Unattended,
        target_schema_digest: "b".repeat(64),
    });
    e.unattended_receipts.push(SliceReceipt {
        package_id: package.clone(),
        passed: true,
        baked_release_driven_externally: true,
        destroy_verified: true,
        two_session_isolated: true,
        trace_parity_passed: true,
        key: QualificationKey {
            target_schema_digest: "b".repeat(64),
            target_impl_digest: cell.expected_impl_digest.clone(),
            provider: cell.provider.clone(),
            capability_slice: "s".into(),
            target: cell.target,
            os_version: String::new(),
            suite_version: String::new(),
            receipt_class: ReceiptClass::Unattended,
        },
    });
    for j in 0..5 {
        match j {
            1 => cell.expected_impl_digest.push('z'),
            2 => {
                t.rows[0].status = DeclaredSupportStatus::DeclaredRefusal {
                    reason: package.clone(),
                }
            }
            3 => cell.provider.push('q'),
            4 => e.single_signer_verified = true,
            _ => {}
        }
        let cells = [cell.clone(), cell.clone()];
        let normal = verify_b1_promotion(&t, &cells, &e);
        assert_eq!(pages::promote(&t, &cells, &e), normal);
        assert_eq!(normal.statuses.len(), 1);
    }
}
