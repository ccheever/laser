use exact_sdui_server::PushHub;
fn hub_cases() {
    // The fresh channels have no skeleton and are observable by membership.
    let names = ["", "alpha", "alpha/b", "α", "alpha", "", "α", "a", "a"];
    let hub = PushHub::with_epoch(9);
    let mut subs = vec![];
    let mut keys = vec![];
    for (i, key) in names.into_iter().enumerate() {
        let prev = hub.subscriber_count(key);
        subs.push(hub.subscribe(key, None, None, 0));
        keys.extend(key.as_bytes());
        let n = hub.subscriber_count(key);
        let ends: Vec<_> = names[..=i].iter().map(|s| s.len() as u8).collect();
        let counts: Vec<_> = names[..=i]
            .iter()
            .map(|s| hub.subscriber_count(s) as u8)
            .collect();
        test(
            "directory",
            i,
            format!(
                "ss_check_directory(keys: {},lengths: {},counts: {},before: {prev},after: {n})",
                bytes(&keys),
                bytes(&ends),
                bytes(&counts)
            ),
        );
    }
    for (i, (n, dropped, pings)) in [
        (0, 0, 1),
        (1, 1, 1),
        (4, 5, 1),
        (6, 10, 32),
        (3, 0, 33),
        (5, 12, 33),
        (5, 12, 34),
    ]
    .into_iter()
    .enumerate()
    {
        let hub = PushHub::with_epoch(13);
        let receivers: Vec<_> = (0..n)
            .map(|j| {
                let sub = hub.subscribe("q", None, None, 0);
                if dropped & (1 << j) != 0 {
                    None
                } else {
                    Some(sub.rx)
                }
            })
            .collect();
        let mut counts = vec![];
        for _ in 0..pings {
            hub.send_keepalive("q");
            counts.push(hub.subscriber_count("q") as u8);
        }
        let got: Vec<_> = receivers
            .iter()
            .map(|r| r.as_ref().map_or(0, |x| x.try_iter().count() as u8))
            .collect();
        test(
            "fanout",
            i,
            format!(
                "ss_check_fanout(n: {n},dropped: {dropped},counts: {},got: {})",
                bytes(&counts),
                bytes(&got)
            ),
        );
    }
}
