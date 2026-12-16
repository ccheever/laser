#[test]
fn access_publication_probe() {
    let path = root().join("apple/tool/tests/alerts/alert_action_duplicates.contract");
    let p = contract::compile_path(&path).unwrap();
    assert!(selection::alerts(&p));
    assert!(selection::test_identifiers(&p));
    assert!(admit::check_ios_plan(&p, path.parent().unwrap(), false, true).is_ok());
    let name = b"alerts.json";
    let mut buf = [0; 16];
    let n = at_bridge::at_simulator_tree(name, 0, &mut buf).unwrap();
    assert_eq!(&buf[..n as usize], name);
}
