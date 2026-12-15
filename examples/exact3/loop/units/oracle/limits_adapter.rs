fn lo_limits_port(settings: &Settings) -> Result<(u64, crate::hourly::schedule::Pools), String> {
    use crate::hourly::schedule::Pools;
    use lo_port::ffi;
    #[cfg(test)]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("limits") {
        return Ok((1, Pools::default()));
    }
    let (present, sim, web, margin) = lo_limits_data(settings);
    let mut out = [0; 4];
    let status = ffi::lo_units_limits(present, sim, web, margin, &mut out).unwrap();
    if status != 0 {
        let mut bytes = [0; 64];
        let n = ffi::lo_units_limit_message(status, &mut bytes).unwrap() as usize;
        assert!(n > 0);
        return Err(String::from_utf8(bytes[..n].to_vec()).unwrap());
    }
    Ok((
        out[2],
        Pools {
            simulator: out[0] as usize,
            browser: out[1] as usize,
            early_target: out[3] as usize,
        },
    ))
}

#[cfg(test)]
fn lo_limits_contract() {
    let settings = Settings {
        browser_limit: Some(0),
        ..Default::default()
    };
    assert_eq!(
        lo_limits_port(&settings).unwrap_err(),
        "settings.browser_limit must be positive"
    );
}
