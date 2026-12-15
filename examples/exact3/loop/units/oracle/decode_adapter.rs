fn lo_decode_port(file: &str, text: &str) -> Result<(Unit, bool), String> {
    #[cfg(test)]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("decode") {
        return Ok((Unit::default(), false));
    }
    let n = text.len();
    let mut events = vec![0u32; 16 * (n + 2)];
    let mut bytes = vec![0u8; n];
    let mut rows = vec![0u32; 10 * (n + 64)];
    let mut dst = vec![0u8; 2 * n + file.len() + 4096];
    let mut words = vec![0u64; 34 + n];
    let result = loop {
        let result = lo_port::ffi::lo_units_decode(
            file.as_bytes(),
            text.as_bytes(),
            &mut events,
            &mut bytes,
            &mut rows,
            &mut dst,
            &mut words,
        )
        .unwrap();
        if result != 0 {
            break result;
        }
        // K asked for larger loans and published nothing.
        rows.resize(rows.len() * 2, 0);
        dst.resize(dst.len() * 2, 0);
        words.resize(words.len() * 2, 0);
    };
    assert_ne!(result, -9223372036854775807);
    if result < 0 {
        let n = result.unsigned_abs() as usize;
        return Err(String::from_utf8(dst[..n].to_vec()).unwrap());
    }
    Ok(lo_decode_unit(&words[..result as usize], &dst))
}

fn lo_decode_unit(w: &[u64], dst: &[u8]) -> (Unit, bool) {
    let has = |i: usize| w[1] >> i & 1 == 1;
    let text = |span: u64| {
        let start = (span >> 32) as usize;
        String::from_utf8(dst[start..start + span as u32 as usize].to_vec()).unwrap()
    };
    let opt = |i: usize| has(i).then(|| text(w[i]));
    let num = |i: usize| has(i).then_some(w[i]);
    let list = |i: usize| {
        let start = 26 + (w[i] >> 32) as usize;
        w[start..start + w[i] as u32 as usize].to_vec()
    };
    let strings = |i: usize| list(i).into_iter().map(text).collect::<Vec<_>>();
    let flag = |bit: u32| w[0] >> bit & 1 == 1;
    let unit = Unit {
        whole_tables: flag(0),
        cargo_inputs: flag(1),
        quiet: flag(2),
        daily: flag(3),
        warm: flag(4),
        block_on_dependency_change: flag(5),
        check: text(w[2]),
        prepare: opt(3),
        build_prepare: opt(4),
        tool_build: opt(5),
        hourly_seconds: num(6).map(f64::from_bits),
        budget_ms: num(7),
        linux_budget_ms: num(8),
        measured_ms: num(9),
        readings_ms: has(10).then(|| list(10).try_into().unwrap()),
        max_format_files: num(11).map(|v| v as usize),
        platform: num(12).map(|v| if v == 0 { Platform::Linux } else { Platform::Macos }),
        publishes: opt(13),
        simulator_slots: num(14).map(|v| v as usize),
        builds: opt(15),
        gate: num(16).map(|v| v == 1),
        unavailable_exit: num(17).map(|v| v as i64 as i32),
        awaited: has(18).then(|| Awaited {
            reason: text(w[18]),
            until: text(w[19]),
            diagnostic: opt(20),
        }),
        package: opt(21),
        exclusive: strings(22),
        prebuilt: strings(23),
        paths: strings(24),
        requires: strings(25),
        ..Unit::default()
    };
    (unit, flag(6))
}

#[cfg(test)]
fn lo_decode_contract() {
    let (unit, requires) = lo_decode_port("u.toml", "check = \"c\"\nrequires = []\n").unwrap();
    assert!(requires && unit.check == "c" && unit.requires.is_empty());
    let error = lo_decode_port("u.toml", "check = \"c\"\ntier = 1\n").unwrap_err();
    assert!(error.starts_with("table-schema: u.toml: TOML parse error at line 2, column 1\n"));
    assert!(error.ends_with("then the tables that use it."));
}
