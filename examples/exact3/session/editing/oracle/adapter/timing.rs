fn edit_timer_start(kind: u32, enabled: bool) -> Option<std::time::Instant> {
    match k::ses_edit_timing(kind, true, enabled, false, 0, &mut [], &mut []).unwrap() {
        0 => None,
        1 => exact_session_host::edit_timing::start(),
        _ => unreachable!(),
    }
}

fn edit_timer_end(kind: u32, clock: Option<std::time::Instant>, accepted: bool, source: &str) {
    let mut stage = [0; 32];
    let mut work = [0; 64];
    let code = k::ses_edit_timing(
        kind,
        false,
        clock.is_some(),
        accepted,
        source.len().try_into().unwrap(),
        &mut stage,
        &mut work,
    )
    .unwrap();
    if code != 0 {
        assert_ne!(code, u64::MAX);
        exact_session_host::edit_timing::finish(
            clock,
            std::str::from_utf8(&stage[..(code >> 32) as usize]).unwrap(),
            serde_json::from_slice(&work[..code as u32 as usize]).unwrap(),
        );
    }
}
