fn nanos(time: Duration) -> u64 {
    gn::gn_world_nanos(time.as_secs(),time.subsec_nanos()).unwrap()
}

fn next_deadline(previous: Option<Duration>, now: Duration, period: Duration) -> Duration {
    let last=previous.unwrap_or_default();
    let mut dst=[0;2];
    assert!(gn::gn_world_deadline(previous.is_some(),last.as_secs(),last.subsec_nanos(),
        now.as_secs(),now.subsec_nanos(),period.as_secs(),period.subsec_nanos(),&mut dst).unwrap());
    Duration::new(dst[0],u32::try_from(dst[1]).unwrap())
}
