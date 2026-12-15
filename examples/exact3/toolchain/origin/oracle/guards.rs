use super::*;
use exact_trust::{FreshnessPolicy, RoleKeys, RootMetadata, TimestampMetadata};

fn key(x: u64) -> [u8; 32] {
    let mut out = [1; 32];
    out[24..].copy_from_slice(&x.to_be_bytes());
    out
}

fn checkpoint(x: u64) -> OriginCheckpoint {
    OriginCheckpoint {
        domain: "domain".into(),
        channel: "β".into(),
        root_version: x,
        root_sha256: key(x),
        targets_seq: x,
        targets_sha256: key(x ^ 1),
        timestamp_seq_floor: x,
        timestamp_sha256: Some(key(x ^ 2)),
        time_floor: x,
    }
}

fn snapshot(
    input: (Option<(u64, [u8; 32])>, driver::Timestamp, u64),
) -> ([u64; 5], [u8; 32], [u8; 32]) {
    let (a, b, time) = input;
    let stamp = b.and_then(|row| row.1);
    (
        [
            2 * u64::from(a.is_some()),
            a.map_or(0, |row| row.0),
            u64::from(b.is_some()) + u64::from(stamp.is_some()),
            b.map_or(0, |row| row.0),
            time,
        ],
        a.map_or([0; 32], |row| row.1),
        stamp.unwrap_or_default(),
    )
}

pub fn signer(kind: usize, mode: u32, x: u64, emit: bool) -> bool {
    let mut cp = checkpoint(x);
    let role = RoleKeys {
        threshold: 1,
        keys: Vec::new(),
    };
    let mut root = RootMetadata {
        domain: cp.domain.clone(),
        channel: cp.channel.clone(),
        version: x,
        issued_at: 0,
        expires_at: u64::MAX,
        freshness: FreshnessPolicy::Automated { max_age_secs: 1 },
        max_targets_validity: 1,
        root: role.clone(),
        targets: role.clone(),
        timestamp: role,
    };
    let mut chain = Some(cp.root_sha256);
    let mut migrated = true;
    let mut before = (
        Some((x, cp.targets_sha256)),
        Some((x, cp.timestamp_sha256)),
        x,
    );
    let earlier = x.saturating_sub(1);
    let later = x.saturating_add(1);
    match kind {
        0 | 1 => {}
        2 => root.domain.push('a'),
        3 => root.channel = "γ".into(),
        4 => root.version = earlier,
        5 => chain = None,
        6 => chain = Some(key(x ^ 16)),
        7 => before.0 = None,
        8 => before.0 = Some((earlier, key(5))),
        9 => before.0 = Some((x, key(x ^ 16))),
        10 => before.1 = None,
        11 => before.1 = Some((earlier, Some(key(5)))),
        12 => before.1 = Some((x, Some(key(x ^ 16)))),
        13 => before.1 = Some((x, None)),
        14 => before.2 = earlier,
        15 => migrated = false,
        16 => {
            root.version = later;
            migrated = false;
        }
        17 => {
            before.0 = None;
            before.1 = None;
            before.2 = 0;
        }
        18 => {
            before.0 = None;
            before.1 = Some((x, Some(key(x ^ 16))));
            before.2 = 0;
        }
        19 => {
            cp.timestamp_sha256 = None;
            before.1 = Some((x, Some(key(x ^ 16))));
        }
        20 => {
            before.0 = Some((later, key(77)));
            before.1 = Some((later, Some(key(78))));
            before.2 = later;
        }
        21 => {
            root.version = 0;
            chain = None;
        }
        22 => {
            before.1 = None;
            cp.timestamp_sha256 = None;
        }
        23 => {
            cp.channel.push('a');
            chain = None;
            root.version = 0;
        }
        24 => {
            before.1 = Some((x, None));
            cp.timestamp_sha256 = None;
        }
        25 => root.domain = "Domain".into(),
        26 => root.channel.clear(),
        27 => {
            before.1 = Some((0, None));
            cp.timestamp_sha256 = None;
        }
        _ => unreachable!(),
    }
    let floor = (kind != 1).then_some(&cp);
    let mut expected = before;
    let answer = if mode == 0 {
        check_signer_root_header(&root, chain, &cp)
    } else {
        enforce_signer_floor(
            &root,
            chain,
            migrated,
            &mut expected.0,
            &mut expected.1,
            &mut expected.2,
            floor,
            mode == 2,
        )
    };
    let want = err(answer);
    let mut actual = before;
    let result = guard_driver::signer(
        &root,
        chain,
        migrated,
        &mut actual.0,
        &mut actual.1,
        &mut actual.2,
        floor,
        mode,
    );
    assert_eq!(
        (actual, err(result)),
        (expected, want.clone()),
        "signer {kind} mode {mode} pin {x}"
    );
    if emit {
        let pin = floor.map(|f| {
            [
                f.root_version,
                f.targets_seq,
                f.timestamp_seq_floor,
                f.time_floor,
            ]
        });
        println!(
            "{}",
            json!([
                "signer",
                mode,
                migrated,
                root.version,
                root.domain,
                root.channel,
                chain,
                cp.domain,
                cp.channel,
                pin,
                cp.root_sha256,
                cp.targets_sha256,
                cp.timestamp_sha256,
                snapshot(before),
                snapshot(expected),
                want
            ])
        );
    }
    want.is_none()
}

pub fn bound(kind: usize, x: u64, emit: bool) -> bool {
    let mut cp = checkpoint(x);
    let mut ts = TimestampMetadata {
        domain: cp.domain.clone(),
        channel: cp.channel.clone(),
        timestamp_seq: x,
        issued_at: x,
        expires_at: u64::MAX,
        targets_sequence: x,
        targets_sha256: cp.targets_sha256,
    };
    let mut hash = key(x ^ 2);
    let mut label = "staged β";
    let low = x.saturating_sub(1);
    let high = x.saturating_add(1);
    match kind {
        0 => {}
        1 => ts.issued_at = high,
        2 => ts.timestamp_seq = high,
        3 => hash = key(x ^ 16),
        4 => cp.timestamp_sha256 = None,
        5 => ts.targets_sequence = high,
        6 => ts.targets_sha256 = key(x ^ 16),
        7 => {
            ts.timestamp_seq = low;
            cp.timestamp_sha256 = None;
        }
        8 => {
            ts.targets_sequence = low;
            ts.targets_sha256 = key(x ^ 16);
        }
        9 => {
            ts.issued_at = high;
            ts.timestamp_seq = high;
            ts.targets_sequence = high;
        }
        10 => {
            cp.timestamp_sha256 = None;
            ts.targets_sequence = high;
        }
        11 => {
            ts.issued_at = u64::MAX;
            cp.time_floor = 0;
            label = "";
        }
        12 => {
            ts.timestamp_seq = u64::MAX;
            cp.timestamp_seq_floor = 0;
        }
        13 => {
            ts.targets_sequence = u64::MAX;
            cp.targets_seq = 0;
        }
        14 => {
            ts.issued_at = low;
            ts.timestamp_seq = low;
            ts.targets_sequence = low;
        }
        _ => unreachable!(),
    }
    let want = err(enforce_timestamp_within_checkpoint(&ts, hash, &cp, label));
    assert_eq!(
        err(guard_driver::bound(&ts, hash, &cp, label)),
        want,
        "bound {kind} pin {x}"
    );
    if emit {
        let values = [
            ts.issued_at,
            cp.time_floor,
            ts.timestamp_seq,
            cp.timestamp_seq_floor,
            ts.targets_sequence,
            cp.targets_seq,
        ];
        println!(
            "{}",
            json!([
                "bound",
                label,
                values,
                hash,
                cp.timestamp_sha256,
                ts.targets_sha256,
                cp.targets_sha256,
                want
            ])
        );
    }
    want.is_none()
}

pub fn fixed() {
    for x in [0, 17, u64::MAX] {
        for kind in 0..28 {
            for mode in 0..=2 {
                if mode == 0 && (kind == 1 || kind > 6) {
                    continue;
                }
                signer(kind, mode, x, true);
            }
        }
        for kind in 0..15 {
            bound(kind, x, true);
        }
    }
}
