use crate::{trust_publish::OriginCheckpoint, xtc, Refusal, Result};

pub(crate) fn parse<'a>(
    s: &'a [u8],
    header: &str,
) -> Result<(&'a str, OriginCheckpoint, Vec<(String, [u8; 64])>)> {
    let mut m = [0; 27];
    let mut d = [0; 1120];
    let tag =
        xtc::xtc_trust_publish_parse_checkpoint(s, header.as_bytes(), &mut m, &mut d).unwrap();
    unpack(s, tag, &m, &d)
}

fn unpack<'a>(
    s: &'a [u8],
    tag: u32,
    m: &[u64],
    d: &[u8],
) -> Result<(&'a str, OriginCheckpoint, Vec<(String, [u8; 64])>)> {
    if tag != 0 {
        let mut reason = [0; 96];
        let n = xtc::xtc_trust_publish_checkpoint_error(tag, &mut reason).unwrap() as usize;
        assert!(n > 0 && n <= reason.len());
        return Err(Refusal::new(
            "toolchain.trust-refused",
            String::from_utf8(reason[..n].to_vec()).unwrap(),
        ));
    }
    let text = |a: u64, n: u64| std::str::from_utf8(&s[a as usize..(a + n) as usize]).unwrap();
    let row = OriginCheckpoint {
        domain: text(m[1], m[2]).to_owned(),
        channel: text(m[3], m[4]).to_owned(),
        root_version: m[5],
        root_sha256: d[..32].try_into().unwrap(),
        targets_seq: m[6],
        targets_sha256: d[32..64].try_into().unwrap(),
        timestamp_seq_floor: m[7],
        timestamp_sha256: (m[9] != 0).then(|| d[64..96].try_into().unwrap()),
        time_floor: m[8],
    };
    let signatures = (0..m[10] as usize)
        .map(|i| {
            let at = 96 + i * 64;
            (
                text(m[11 + i], 64).to_owned(),
                d[at..at + 64].try_into().unwrap(),
            )
        })
        .collect();
    Ok((text(0, m[0]), row, signatures))
}

pub(crate) fn format(header: &str, c: &OriginCheckpoint) -> String {
    let mut hashes = [0; 96];
    hashes[..32].copy_from_slice(&c.root_sha256);
    hashes[32..64].copy_from_slice(&c.targets_sha256);
    if let Some(ts) = c.timestamp_sha256 {
        hashes[64..].copy_from_slice(&ts);
    }
    let m = [
        0,
        0,
        0,
        0,
        0,
        c.root_version,
        c.targets_seq,
        c.timestamp_seq_floor,
        c.time_floor,
        c.timestamp_sha256.is_some() as u64,
    ];
    let mut dst = vec![0; header.len() + c.domain.len() + c.channel.len() + 448];
    let n = xtc::xtc_trust_publish_format_checkpoint(
        header.as_bytes(),
        c.domain.as_bytes(),
        c.channel.as_bytes(),
        &m,
        &hashes,
        &mut dst,
    )
    .unwrap() as usize;
    assert!(n > 0 && n <= dst.len());
    dst.truncate(n);
    String::from_utf8(dst).unwrap()
}

pub(crate) fn keys(role: &exact_trust::RoleKeys) -> Vec<u8> {
    let mut out = Vec::new();
    for k in &role.keys {
        out.extend_from_slice(&u32::try_from(k.key_id.len()).unwrap().to_le_bytes());
        out.extend_from_slice(k.key_id.as_bytes());
        out.extend_from_slice(&k.public_key);
    }
    out
}

pub(crate) fn rows(sigs: &[(String, [u8; 64])]) -> Vec<u8> {
    let mut out = Vec::with_capacity(sigs.len() * 128);
    for (id, sig) in sigs {
        assert_eq!(id.len(), 64);
        out.extend_from_slice(id.as_bytes());
        out.extend_from_slice(sig);
    }
    out
}

pub(crate) fn threshold(
    role: &exact_trust::RoleKeys,
    payload: &[u8],
    sigs: &[(String, [u8; 64])],
) -> bool {
    xtc::xtc_trust_publish_threshold(&keys(role), &rows(sigs), payload, role.threshold.into())
        .unwrap()
}

pub(crate) fn verify(
    root: &exact_trust::RootMetadata,
    digest: [u8; 32],
    bytes: &[u8],
) -> Result<OriginCheckpoint> {
    let mut m = [0; 27];
    let mut d = [0; 1120];
    let tag = xtc::xtc_trust_publish_verify_origin(
        bytes,
        root.domain.as_bytes(),
        root.channel.as_bytes(),
        &digest,
        &keys(&root.targets),
        root.version,
        matches!(
            root.freshness,
            exact_trust::FreshnessPolicy::Automated { .. }
        ),
        root.targets.threshold.into(),
        &mut m,
        &mut d,
    )
    .unwrap();
    Ok(unpack(bytes, tag, &m, &d)?.1)
}
