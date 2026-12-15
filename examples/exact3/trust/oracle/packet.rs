// Host wire representation. Little-endian words and counted byte spans.
fn unhex(s: &str) -> Vec<u8> {
    s.as_bytes()
        .chunks_exact(2)
        .map(|b| u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16).unwrap())
        .collect()
}
fn pins(s: &TrustState) -> Vec<u8> {
    let mut v = s.timestamp_sha256.unwrap_or_default().to_vec();
    v.extend(s.targets_sha256);
    for id in s.timestamp_floor_keys.iter().flatten() {
        v.extend(unhex(id));
    }
    v.resize(1088, 0);
    v
}
fn packet(
    mode: u64,
    s: &TrustState,
    now: Option<u64>,
    chain: &[&[u8]],
    stamp: Option<&[u8]>,
    targets: &[u8],
    policy: VerifierPolicy,
    c: VerificationCounts,
) -> Vec<u8> {
    let mut w = vec![
        s.root_version,
        s.timestamp_seq_floor,
        s.targets_seq_floor,
        s.time_floor,
        s.timestamp_sha256.is_some() as u64,
        s.timestamp_floor_keys
            .as_ref()
            .map_or(33, |k| k.len() as u64),
        s.domain.len() as u64,
        s.channel.len() as u64,
        s.root_bytes.len() as u64,
        stamp.unwrap_or_default().len() as u64,
        targets.len() as u64,
        chain.len() as u64,
        now.is_some() as u64,
        now.unwrap_or_default(),
        policy.max_sig_checks_per_role as u64,
        stamp.is_some() as u64,
    ];
    for i in 0..16 {
        w.push(chain.get(i).map_or(0, |v| v.len() as u64));
    }
    w.extend([
        c.root_steps as u64,
        c.root_sig_checks as u64,
        c.total_sig_checks as u64,
        mode,
    ]);
    let mut data: Vec<_> = w.into_iter().flat_map(u64::to_le_bytes).collect();
    data.extend(pins(s));
    data.extend(s.domain.as_bytes());
    data.extend(s.channel.as_bytes());
    data.extend(&s.root_bytes);
    data.extend(stamp.unwrap_or_default());
    data.extend(targets);
    for root in chain.iter().take(16) {
        data.extend(*root)
    }
    data
}
