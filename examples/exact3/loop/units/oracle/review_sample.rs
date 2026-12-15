fn lo_review_inputs() -> Vec<(Unit, Result<(), String>)> {
    let mut cases = vec![];
    for measured_ms in [
        None,
        Some(0),
        Some(3499),
        Some(3500),
        Some(3501),
        Some(u64::MAX),
    ] {
        for prepare in [
            None,
            Some(""),
            Some("true"),
            Some("test -d /"),
            Some("test -f a\nb"),
            Some("cargo build"),
        ] {
            for id in ["", "a\0\n🎯"] {
                for refusal in ["", "blocked", "a\0é"] {
                    let unit = Unit {
                        id: id.into(),
                        prepare: prepare.map(String::from),
                        measured_ms,
                        ..Unit::default()
                    };
                    let result = if refusal.is_empty() {
                        Ok(())
                    } else {
                        Err(refusal.into())
                    };
                    cases.push((unit, result));
                }
            }
        }
    }
    for n in [127, 128, 255, 256, 257, 511] {
        cases.push((
            Unit {
                id: "x".repeat(n),
                ..Unit::default()
            },
            Err("a".repeat(n)),
        ));
    }
    cases
}
