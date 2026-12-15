pub fn wait_ns(settled: bool, deadline: Option<Instant>, now: Instant) -> u64 {
    let delta = deadline.and_then(|at| at.checked_duration_since(now));
    let duration = delta.unwrap_or_default();
    crate::k::ao_delay(
        settled,
        deadline.is_some(),
        delta.is_some(),
        duration.as_secs(),
        duration.subsec_nanos(),
    )
    .unwrap()
}
