fn lo_declared(catalog: &Units, path: &str, prose: &impl Fn(&str) -> bool) -> bool {
    use lo_port::ffi::lo_units_declared;
    #[cfg(test)]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("declared") {
        return true;
    }
    let step = lo_units_declared(0, false, path.as_bytes(), &[], &[], &[], &[], &[]).unwrap();
    if step == 0 {
        return false;
    }
    assert_eq!(step, 1);
    let owner = catalog.owner(path);
    let (keys, packages, split, text) = lo_declaration_data(catalog);
    let step = lo_units_declared(
        1,
        owner.is_some(),
        path.as_bytes(),
        owner.unwrap_or("").as_bytes(),
        &keys[..packages],
        &keys[packages..split],
        &keys[split..],
        text.as_bytes(),
    )
    .unwrap();
    if step == 0 {
        return false;
    }
    assert_eq!(step, 2);
    match lo_units_declared(2, prose(path), path.as_bytes(), &[], &[], &[], &[], &[]).unwrap() {
        0 => false,
        3 => true,
        step => panic!("unexpected declaration reply {step}"),
    }
}

#[cfg(test)]
fn lo_declared_contract() {
    let mut catalog = budget::lo_empty();
    catalog.units.push(Unit {
        paths: vec!["a".into(), ".".into()],
        ..Default::default()
    });
    let never = |_: &str| panic!("unrequested prose classification");
    assert!(!lo_declared(&catalog, "a/b", &never));
    assert!(!lo_declared(&catalog, "Cargo.lock", &never));
    assert!(lo_declared(&catalog, "unknown", &|_| false));
    assert!(!lo_declared(&catalog, "unknown", &|_| true));
}
