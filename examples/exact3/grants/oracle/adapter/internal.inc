// The adapter redirects these crate-private methods too. Exercise them
// independently of the higher-level K routines that normally bypass them.
#[test]
fn integrated_helpers() {
    assert!(Grant::EnvRead("X".into()).admits(&Operation::EnvRead { name: "X".into() }));
    assert!(is_scheme_source("http:"));
    assert!(!is_scheme_source("https://example.test"));
    assert!(subsumes::host_has_empty_label("a..b"));
    assert!(subsumes::host_strictly_under("a.b.c", "b.c"));
    let mut state = sha256::Sha256::new();
    state.update_str("abc");
    state.update_u64(10);
    let input = [
        3_u64.to_le_bytes().as_slice(),
        b"abc",
        &10_u64.to_le_bytes(),
    ]
    .concat();
    assert_eq!(state.finalize(), sha256::sha256(&input));
}

#[test]
fn adapter_entry_edges() {
    for (index, value) in Policy::ALL.into_iter().enumerate() {
        assert_eq!(Policy::from_word(value.word()), Some(value));
        assert_eq!(value.may_use_biometry(), index != 3);
    }
    assert!(WindowsPath::validate_component("name").is_ok());
    let w = WindowsPath::parse("C:/x", true).unwrap();
    assert_eq!(w.spelling(), "C:/x");
    let p = policy::AppGrantPolicy::empty()
        .resolve(&Default::default())
        .unwrap();
    assert!(p.app_budget("net.fetch").is_none());
    assert!(p.package_budget("x", "net.fetch").is_none());
    assert!(p.grants_for_principal("app").is_empty());
    assert!(policy::CarrierBudgetSpec::default().is_within_ceiling(&Default::default()));
    assert_eq!(HttpMethod::parse("GET").unwrap().as_str(), "GET");
    assert!(valid_name("safe-name"));
    assert!(presence_words(&["user-presence"]).unwrap().is_some());
    assert!(namespace_refusal("fs.write", &PathPrefix::new("bundle:/x").unwrap()).is_err());
    assert_eq!(Grant::EnvRead("X".into()).family_name(), "env.read");
    assert!(is_cloud_metadata("169.254.169.254"));
}
