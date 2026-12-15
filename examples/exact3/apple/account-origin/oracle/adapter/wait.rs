pub fn wait_ns(settled: bool, deadline: Option<Instant>, now: Instant) -> u64 {
    let at = deadline.unwrap_or(now);
    crate::k::ao_wait(
        settled,
        deadline.is_some(),
        at.saturating_duration_since(now).as_nanos() as u64,
        now.saturating_duration_since(at).as_nanos() as u64,
    )
    .unwrap()
}
