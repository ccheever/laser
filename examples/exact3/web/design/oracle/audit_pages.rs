// Compare the same public operations through tiny and ordinary loans.
#[test]
fn audit_script_pages() {
    let file = "file💡".repeat(20);
    let a = "aα🌿".repeat(28);
    let b = "b🌿".repeat(20);
    let mut s = EditScripts::default();
    s.route_with_limit("b", ["x", "", "", "", ""], None, 64);
    let early = s.clone();
    let mut next = early.against();
    next.route_with_limit("b", ["x", "", "", "", ""], None, 64);
    next.route_with_limit("b", [&a, "", "", "", ""], None, 64);
    assert!(!early.matches(&next));
    next.route_with_limit("b", ["x", "", "", "", ""], None, 64);
    assert!(early.matches(&next));
    assert_eq!(next.work(), (1, 2 + a.len(), 0));
    s.route_with_limit(&file, [&a, &b, "", "", ""], Some(true), 64);
    s.route_with_limit(&file, [&b, "", "", "", ""], Some(false), 64);
    assert_eq!(s.work(), (2, b.len() + 1, b.len() + 1));
    let mut cmp = s.against();
    cmp.route_with_limit("b", ["x", "", "", "", ""], None, 64);
    cmp.route_with_limit(&file, [&b, "", "", "", ""], Some(true), 64);
    assert!(!s.matches(&cmp));
    cmp.route_with_limit(&file, [&b, "", "", "", ""], Some(false), 64);
    assert!(s.matches(&cmp));
    assert_eq!(cmp.work(), (2, 2 * b.len() + 1, 0));
    assert!(s.matches(&s.clone()));
    assert!(!s.matches(&early));
}

#[test]
fn audit_value_pages() {
    let s = "é\n\t🦀\"".repeat(120);
    let styles = BTreeMap::from([(usize::MAX, s.clone()), (2, String::new())]);
    let labels = [(12, s.as_str())];
    let sites = vec![serde_json::json!({s.clone():[null,0.25,-0.0,3e-120,s.clone(),false,{}]})];
    let wanted = serde_json::json!({"styles":styles,"dial_sites":labels,"sites":sites,"inputs_sha256":s,"edit_css":s});
    for width in [4, 7, 32, 8192, 1 << 20] {
        let got = table_bounded(&styles, &sites, &s, &labels, Some(&s), width);
        assert_eq!(got, wanted);
        assert_eq!(
            got["sites"][0][&s][2].as_f64().unwrap().to_bits(),
            (-0.0f64).to_bits()
        );
    }
}
