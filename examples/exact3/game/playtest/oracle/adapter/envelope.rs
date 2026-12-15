fn envelope(
    ok: bool,
    id: Option<&str>,
    tick: u64,
    data: &str,
    code: &str,
    phase: &str,
    applied: bool,
    failed: Option<usize>,
) -> String {
    let id = id.unwrap_or_default();
    let mut dst = vec![0; id.len() + data.len() + code.len() + phase.len() + 192];
    let n = pt::pt_envelope(
        ok,
        id.as_bytes(),
        tick,
        data.as_bytes(),
        code.as_bytes(),
        phase.as_bytes(),
        applied,
        failed.map_or(u64::MAX, |v| v as u64),
        &mut dst,
    )
    .unwrap();
    assert_ne!(n, 0);
    dst.truncate(usize::try_from(n).unwrap());
    String::from_utf8(dst).unwrap()
}

pub(super) fn format_ok(id: Option<&str>, tick: u64, data: &str) -> String {
    envelope(true, id, tick, data, "", "", false, None)
}

pub(super) fn format_error(
    id: Option<&str>,
    tick: u64,
    err: &PlaytestError,
    phase: ErrorPhase,
    applied: bool,
    failed: Option<usize>,
) -> String {
    envelope(
        false,
        id,
        tick,
        &quote(&err.to_string()),
        err.code(),
        phase.as_str(),
        applied,
        failed,
    )
}
