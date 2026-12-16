use crate::{refusal, xtc};
use exact_toolchain::{trust_publish::OriginCheckpoint, Result};
use exact_trust::FreshnessPolicy;

pub fn next(n: u64) -> Result<u64> {
    match xtc::xtc_ledger_next(n).unwrap() {
        0 => Err(refusal(
            "toolchain.sequence-exhausted",
            "the signing sequence is exhausted; use a new stream",
        )),
        v => Ok(v),
    }
}
pub fn name(id: &[u8; 16]) -> String {
    let mut bytes = [0; 41];
    assert!(xtc::xtc_publish_name(id, &mut bytes).unwrap());
    String::from_utf8(bytes.to_vec()).unwrap()
}
pub fn backup(domain: &str, channel: &str) -> [u8; 32] {
    let mut scratch = vec![0; domain.len() + 1 + channel.len()];
    let mut out = [0; 32];
    assert!(xtc::xtc_publish_backup(
        domain.as_bytes(),
        channel.as_bytes(),
        &mut scratch,
        &mut out
    )
    .unwrap());
    out
}
pub fn freshness(raw: &str) -> Result<FreshnessPolicy> {
    let mut seconds = [0];
    let kind = xtc::xtc_publish_freshness(raw.as_bytes(), &mut seconds).unwrap();
    let max_age_secs = seconds[0];
    match (kind, max_age_secs) {
        (0, _) => Err(refusal(
            "toolchain.usage",
            "freshness must be automated:<secs> or signed-head:<secs>",
        )),
        (1, 0) => Err(refusal(
            "toolchain.usage",
            "invalid automated freshness seconds",
        )),
        (2, 0) => Err(refusal(
            "toolchain.usage",
            "invalid signed-head freshness seconds",
        )),
        (1, _) => Ok(FreshnessPolicy::Automated { max_age_secs }),
        (2, _) => Ok(FreshnessPolicy::SignedHead { max_age_secs }),
        _ => unreachable!(),
    }
}
pub fn action(args: &[String]) -> u32 {
    let mut bytes = Vec::new();
    let mut ends = Vec::with_capacity(args.len());
    for s in args {
        bytes.extend_from_slice(s.as_bytes());
        ends.push(bytes.len().try_into().unwrap());
    }
    xtc::xtc_publish_step(&bytes, &ends).unwrap()
}
fn counts(c: &OriginCheckpoint) -> [u64; 4] {
    [
        c.root_version,
        c.targets_seq,
        c.timestamp_seq_floor,
        c.time_floor,
    ]
}
fn hashes(c: &OriginCheckpoint) -> Vec<u8> {
    let mut out = Vec::with_capacity(96);
    out.extend_from_slice(&c.root_sha256);
    out.extend_from_slice(&c.targets_sha256);
    if let Some(h) = c.timestamp_sha256 {
        out.extend_from_slice(&h);
    }
    out
}
pub fn floor(prev: &OriginCheckpoint, next: &OriginCheckpoint) -> Result<()> {
    let rollback = |s: String| refusal("toolchain.trust-refused", s);
    let conflict = |s: String| refusal("toolchain.immutable-conflict", s);
    Err(
        match xtc::xtc_publish_floor(
            prev.domain.as_bytes(),
            prev.channel.as_bytes(),
            next.domain.as_bytes(),
            next.channel.as_bytes(),
            &counts(prev),
            &counts(next),
            &hashes(prev),
            &hashes(next),
        )
        .unwrap()
        {
            0 => return Ok(()),
            1 => rollback("signer trust floor domain/channel mismatch".into()),
            2 => rollback(format!(
                "refusing signer root_version rollback from v{} to v{}",
                prev.root_version, next.root_version
            )),
            3 => conflict(format!(
                "refusing signer root equivocation at version v{}",
                next.root_version
            )),
            4 => rollback(format!(
                "refusing signer targets_seq rollback from {} to {}",
                prev.targets_seq, next.targets_seq
            )),
            5 => conflict(format!(
                "refusing signer targets equivocation at seq {}",
                next.targets_seq
            )),
            6 => rollback(format!(
                "refusing signer timestamp_seq_floor rollback from {} to {}",
                prev.timestamp_seq_floor, next.timestamp_seq_floor
            )),
            7 => conflict(format!(
                "refusing signer timestamp equivocation at seq {}",
                next.timestamp_seq_floor
            )),
            8 => rollback(format!(
                "refusing signer time_floor rollback from {} to {}",
                prev.time_floor, next.time_floor
            )),
            _ => unreachable!(),
        },
    )
}
pub fn receipt(c: &OriginCheckpoint, raw: &[u8]) -> [u8; 225] {
    let mut buf = [0x5a; 225];
    assert!(xtc::xtc_publish_receipt(
        &counts(c),
        &backup(&c.domain, &c.channel),
        &hashes(c),
        raw,
        &mut buf
    )
    .unwrap());
    buf
}
pub fn covered(bytes: &[u8], floor: Option<&OriginCheckpoint>, raw: Option<&[u8]>) -> Result<bool> {
    let tag = match (floor, raw) {
        (Some(c), Some(data)) => xtc::xtc_publish_covered(
            bytes,
            &counts(c),
            &backup(&c.domain, &c.channel),
            &hashes(c),
            data,
        ),
        _ => xtc::xtc_publish_covered(bytes, &[], &[], &[], &[]),
    }
    .unwrap();
    match tag {
        0=>Ok(false),
        1=>Ok(true),
        2=>Err(refusal("toolchain.backup-pending","restore the trusted signer trust backup receipt before backing up or publishing")),
        3=>Err(refusal("toolchain.ledger-behind","restore a signer trust floor that extends the last backup receipt, or retire this key and start a new stream")),
        _=>unreachable!()
    }
}

pub fn ledger_receipt(raw: &[u8]) -> [u8; 72] {
    let mut dst = [0; 72];
    assert!(xtc::xtc_backup_receipt(raw, &mut dst).unwrap());
    dst
}

pub fn backed<'a>(
    mut event: u32,
    raw: &[u8],
    receipt: &[u8],
    rows: usize,
    signature: impl Fn(usize) -> &'a [u8],
    mut observe: impl FnMut(usize),
) -> Result<bool> {
    let mut job = [0; 2];
    let mut sig = &[][..];
    loop {
        event = xtc::xtc_backup_check(event, raw, receipt, sig, rows as u64, &mut job).unwrap();
        match event {
            0 | 1 => return Ok(event == 1),
            2 => return Err(refusal(
                "toolchain.backup-pending",
                "restore the trusted signer backup receipt before backing up or publishing",
            )),
            3 => return Err(refusal(
                "toolchain.ledger-behind",
                "restore a signer ledger that extends the last backup receipt, or retire this key and start a new stream",
            )),
            4 => sig = signature(job[1] as usize),
            5 => observe(job[1] as usize),
            _ => panic!("invalid signer ledger receipt response"),
        }
    }
}

pub fn ack(data: &[u8], hash: &str, truncated: bool) -> bool {
    xtc::xtc_backup_ack(data, hash.as_bytes(), truncated).unwrap()
}

pub fn record_path(root: &std::path::Path, hash: &str) -> std::path::PathBuf {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    let base = root.as_os_str().as_bytes();
    let size = xtc::xtc_record_path(base, hash.as_bytes(), &mut []).unwrap();
    let mut dst = vec![0; size as usize];
    assert_eq!(xtc::xtc_record_path(base, hash.as_bytes(), &mut dst).unwrap(),size);
    std::ffi::OsString::from_vec(dst).into()
}

pub fn current_digest(data: &[u8]) -> [u8; 64] {
    let mut digest = [0; 64];
    assert!(xtc::xtc_publish_record_hash(data, &mut digest).unwrap());
    digest
}

pub fn record_of(
    want: &str,
    current: &[u8; 64],
    pending: &[u8],
    stored: impl FnOnce() -> Result<Vec<u8>>,
) -> Result<Vec<u8>> {
    match xtc::xtc_publish_record_of(want.as_bytes(), current).unwrap() {
        1 => Ok(pending.to_vec()),
        2 => stored(),
        op => unreachable!("invalid record source {op}"),
    }
}
