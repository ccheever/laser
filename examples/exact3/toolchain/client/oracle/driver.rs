use crate::release::ReleaseHead;
use crate::{refuse, xtc, Result, Status, Update};
use exact_trust::TargetsMetadata;
pub(crate) fn text(r: &Update) -> String {
    let status = match r.status {
        Status::Current => 0,
        Status::Available => 1,
        Status::Updated => 2,
    };
    let mut buf = vec![0; r.previous.len() + r.toolchain.len() + 320];
    let n = xtc::xtc_update_text(
        status,
        r.previous.as_bytes(),
        r.toolchain.as_bytes(),
        r.head_age_seconds,
        r.head_future_seconds,
        r.head_age_warning,
        &mut buf,
    )
    .unwrap();
    assert_ne!(n, 0);
    buf.truncate(n as usize);
    String::from_utf8(buf).unwrap()
}
pub(crate) fn head(h: &ReleaseHead, t: &TargetsMetadata) -> Result<()> {
    if xtc::xtc_trust_bridge_head(
        h.sequence,
        t.sequence,
        h.commit.as_bytes(),
        t.commit.as_bytes(),
        h.target.as_bytes(),
        t.target.as_bytes(),
        h.record_sha256.as_bytes(),
        &t.manifest_sha256,
        h.core_sha256.as_bytes(),
        t.core_sha256.as_slice().as_flattened(),
    )
    .unwrap()
    {
        Ok(())
    } else {
        Err(refuse(
            "toolchain.trust-head-mismatch",
            "origin head.json disagrees with signed trust targets metadata",
        ))
    }
}
pub(crate) fn receipt(
    old: u64,
    hash: &str,
    date: Option<u64>,
    r: &crate::release::ReleaseReceipt,
) -> u32 {
    xtc::xtc_update_receipt(
        old,
        hash.as_bytes(),
        date.is_some(),
        date.unwrap_or_default(),
        r.sequence,
        r.signed_at,
        r.head_sha256.as_bytes(),
    )
    .unwrap()
}
pub(crate) fn age(
    now: u64,
    signed: u64,
    current: bool,
    prior: &str,
    core: &str,
) -> Option<(u64, u64, bool)> {
    let mut d = [0; 2];
    match xtc::xtc_update_age(
        now,
        signed,
        current,
        prior.as_bytes(),
        core.as_bytes(),
        &mut d,
    )
    .unwrap()
    {
        x @ 0..=1 => Some((d[0], d[1], x != 0)),
        2 => None,
        _ => unreachable!(),
    }
}

use exact_trust::TrustState;
pub(crate) fn decode(bytes: &[u8]) -> Result<TrustState> {
    let mut meta = [u64::MAX; 18];
    let mut hashes = [0; 64];
    let mut buf = vec![0; bytes.len()];
    let code = xtc::xtc_trust_bridge_decode(bytes, &mut buf, &mut meta, &mut hashes).unwrap();
    if code != 0 {
        return Err(state_failure(code));
    }
    let field = |i: usize| {
        let pos = meta[i] as usize;
        buf[pos..pos + meta[i + 1] as usize].to_vec()
    };
    let keys = (meta[11] != 0).then(|| {
        let start = meta[13] as usize;
        buf[start..start + 64 * meta[12] as usize]
            .chunks_exact(64)
            .map(|s| String::from_utf8(s.to_vec()).unwrap())
            .collect()
    });
    Ok(TrustState {
        domain: String::from_utf8(field(0)).unwrap(),
        channel: String::from_utf8(field(2)).unwrap(),
        root_version: meta[6],
        root_bytes: field(4),
        timestamp_seq_floor: meta[7],
        timestamp_sha256: (meta[10] != 0).then(|| hashes[..32].try_into().unwrap()),
        timestamp_floor_keys: keys,
        targets_seq_floor: meta[8],
        targets_sha256: hashes[32..].try_into().unwrap(),
        time_floor: meta[9],
    })
}
pub(crate) fn encode(s: &TrustState) -> Result<Vec<u8>> {
    let mut keys = Vec::new();
    let mut ends = Vec::new();
    for key in s.timestamp_floor_keys.iter().flatten() {
        keys.extend_from_slice(key.as_bytes());
        ends.push(keys.len().try_into().unwrap());
    }
    let write = |dst: &mut [u8]| {
        xtc::xtc_trust_bridge_encode(
            s.domain.as_bytes(),
            s.channel.as_bytes(),
            &s.root_bytes,
            &[
                s.root_version,
                s.timestamp_seq_floor,
                s.targets_seq_floor,
                s.time_floor,
            ],
            s.timestamp_sha256.as_slice().as_flattened(),
            &s.targets_sha256,
            s.timestamp_floor_keys.is_some(),
            &keys,
            &ends,
            dst,
        )
        .unwrap() as usize
    };
    let size = write(&mut []);
    if size == 0 {
        return Err(state_failure(5));
    }
    assert!(size > 1);
    let mut bytes = vec![0; size];
    let n = write(&mut bytes);
    assert!(n > 1 && n <= size);
    bytes.truncate(n);
    Ok(bytes)
}

fn state_failure(tag: u32) -> crate::Refusal {
    let mut text = [0; 80];
    let n = xtc::xtc_state_reason(tag, &mut text).unwrap() as usize;
    assert_ne!(n, 0);
    refuse(
        "toolchain.trust-state-invalid",
        std::str::from_utf8(&text[..n]).unwrap(),
    )
}

pub(crate) fn load(
    read: impl FnOnce(&std::path::Path, u64, &'static str) -> Result<Option<Vec<u8>>>,
) -> Result<Option<TrustState>> {
    let mut job = [0; 4];
    let mut text = [0; 64];
    assert_eq!(xtc::xtc_state_load(0, &mut job, &mut text).unwrap(), 1);
    let n = job[2] as usize;
    let path = std::str::from_utf8(&text[..n]).unwrap();
    let code = "toolchain.trust-state-invalid";
    assert_eq!(&text[n..n + job[3] as usize], code.as_bytes());
    let response = read(std::path::Path::new(path), job[1], code);
    let event = match &response {
        Ok(None) => 1,
        Err(_) => 2,
        Ok(Some(_)) => 3,
    };
    match xtc::xtc_state_load(event, &mut job, &mut text).unwrap() {
        0 => Ok(None),
        2 => Err(response.unwrap_err()),
        3 => decode(&response.unwrap().unwrap()).map(Some),
        _ => unreachable!(),
    }
}
