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
