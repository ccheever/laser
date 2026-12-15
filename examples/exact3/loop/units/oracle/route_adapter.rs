fn lo_route(
    gate: bool,
    source: bool,
    exempt: bool,
    prepare: bool,
    paths: &[String],
    package: Option<&String>,
    mut request: impl FnMut(u32) -> bool,
) -> bool {
    #[cfg(test)]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("route") {
        return false;
    }
    let (keys, text) = super::lo_spans(paths.iter().chain(package));
    let mut action = 0;
    for _ in 0..5 {
        let reply = super::lo_port::ffi::lo_units_route(
            action,
            gate,
            source,
            exempt,
            prepare,
            package.is_some(),
            &keys,
            &text,
        )
        .unwrap();
        match reply {
            0 => return false,
            1 => return true,
            2..=5 => action = if request(reply) { reply } else { 1 },
            _ => panic!("invalid K row request"),
        }
    }
    panic!("too many K row requests")
}

#[cfg(test)]
pub(super) fn lo_route_contract() {
    let mut steps = Vec::new();
    assert!(lo_route(
        true,
        true,
        true,
        true,
        &["bun.lock".into()],
        Some(&"gpu/a".into()),
        |step| {
            steps.push(step);
            true
        }
    ));
    assert_eq!(steps, [2, 3, 4, 5]);
    assert!(lo_route(
        true,
        true,
        false,
        false,
        &["other".into()],
        None,
        |_| panic!()
    ));
}
