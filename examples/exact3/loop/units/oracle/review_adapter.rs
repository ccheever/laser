fn lo_review(unit: &Unit, command: Result<(), String>) -> Vec<String> {
    #[cfg(test)]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("violations") {
        return Vec::new();
    }
    let failure = command.err().unwrap_or_default();
    let emit = |bytes: &mut [u8]| {
        super::lo_port::ffi::lo_units_violations(
            failure.as_bytes(),
            unit.id.as_bytes(),
            unit.prepare.is_some(),
            unit.prepare.as_deref().unwrap_or("").as_bytes(),
            unit.measured_ms.is_some(),
            unit.measured_ms.unwrap_or_default(),
            bytes,
        )
        .unwrap()
    };
    let n = emit(&mut []);
    let mut bytes = vec![0; n as usize];
    if n != 0 {
        assert_eq!(emit(&mut bytes), n);
    }
    let mut tail = bytes.as_slice();
    let mut output = Vec::new();
    while !tail.is_empty() {
        let n = u32::from_le_bytes(tail[..4].try_into().unwrap()) as usize;
        output.push(String::from_utf8(tail[4..4 + n].to_vec()).unwrap());
        tail = &tail[4 + n..];
    }
    output
}

#[cfg(test)]
pub(super) fn lo_review_contract() {
    let u = Unit {
        id: "x".into(),
        prepare: Some("bad".into()),
        measured_ms: Some(3501),
        ..Unit::default()
    };
    let errors = lo_review(&u, Err("blocked".into()));
    assert_eq!(errors.len(), 3);
    assert_eq!(errors[0], "blocked");
    assert!(errors[1].contains("read-only"));
    assert_eq!(errors[2], "blocking measured_ms is 3501 ms, over 3500 ms");
}
