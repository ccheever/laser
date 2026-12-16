// Token one is the only candidate in this synchronous open. Keep the
// actual retain here until K accepts it or the loan ends on a miss.
fn cached_open<T>(opened: Result<Result<T, String>, String>) -> Option<T> {
    let status = match &opened {
        Ok(Ok(_)) => 0,
        Ok(Err(_)) => 1,
        Err(_) => 2,
    };
    match gm_callbacks::gm_open_cached(status, 1).unwrap() {
        0 => None,
        1 => Some(opened.unwrap().unwrap()),
        _ => unreachable!(),
    }
}

// The host has already attempted the write probe. Its diagnostic and the
// serializer's text must survive a failed save without another SDK call.
fn serialized_result(report: Result<(), (String, bool, bool)>) -> Result<(), Unsaved> {
    let status = u32::from(report.is_err());
    let (text, probe_ok, consumed) = report.err().unwrap_or_default();
    match gm_callbacks::gm_serialized(status, probe_ok, consumed).unwrap() {
        0 => Ok(()),
        1 => Err(Unsaved::Refused(text)),
        2 => Err(Unsaved::Failed(text)),
        _ => unreachable!(),
    }
}
