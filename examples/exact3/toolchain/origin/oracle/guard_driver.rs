use crate::trust_publish::OriginCheckpoint;
use crate::{refuse, xtc, Result};
use exact_trust::{RootMetadata, TimestampMetadata};

fn result(tag: u64, bytes: &[u8]) -> Result<()> {
    if tag == 0 {
        return Ok(());
    }
    let code = match tag >> 32 {
        1 => "toolchain.trust-refused",
        2 => "toolchain.immutable-conflict",
        _ => unreachable!(),
    };
    Err(refuse(
        code,
        std::str::from_utf8(&bytes[..tag as u32 as usize]).unwrap(),
    ))
}

pub(crate) fn bound(
    ts: &TimestampMetadata,
    hash: [u8; 32],
    cp: &OriginCheckpoint,
    label: &str,
) -> Result<()> {
    let mut why = vec![0; 128 + label.len()];
    let tag = xtc::xtc_origin_bound(
        label.as_bytes(),
        &[
            ts.issued_at,
            cp.time_floor,
            ts.timestamp_seq,
            cp.timestamp_seq_floor,
            ts.targets_sequence,
            cp.targets_seq,
        ],
        &hash,
        cp.timestamp_sha256.as_slice().as_flattened(),
        &ts.targets_sha256,
        &cp.targets_sha256,
        &mut why,
    )
    .unwrap();
    result(tag, &why)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn signer(
    root: &RootMetadata,
    chain: Option<[u8; 32]>,
    migrated: bool,
    targets: &mut Option<(u64, [u8; 32])>,
    stamp: &mut Option<(u64, Option<[u8; 32]>)>,
    clock: &mut u64,
    floor: Option<&OriginCheckpoint>,
    mode: u32,
) -> Result<()> {
    let mut live = [0; 5];
    let mut target_hash = [0; 32];
    let mut stamp_hash = [0; 32];
    if let Some((n, h)) = *targets {
        live[0] = 2;
        live[1] = n;
        target_hash = h;
    }
    if let Some((n, h)) = *stamp {
        live[2] = 1 + u64::from(h.is_some());
        live[3] = n;
        stamp_hash = h.unwrap_or_default();
    }
    live[4] = *clock;
    let pin = floor.map(|f| {
        [
            f.root_version,
            f.targets_seq,
            f.timestamp_seq_floor,
            f.time_floor,
        ]
    });
    let mut why = [0; 160];
    let tag = xtc::xtc_origin_signer(
        mode,
        migrated,
        root.version,
        root.domain.as_bytes(),
        root.channel.as_bytes(),
        chain.as_slice().as_flattened(),
        floor.map_or(&[][..], |f| f.domain.as_bytes()),
        floor.map_or(&[][..], |f| f.channel.as_bytes()),
        pin.as_slice().as_flattened(),
        floor.map_or(&[][..], |f| &f.root_sha256[..]),
        floor.map_or(&[][..], |f| &f.targets_sha256[..]),
        floor
            .and_then(|f| f.timestamp_sha256.as_ref())
            .map_or(&[][..], |h| &h[..]),
        &mut live,
        &mut target_hash,
        &mut stamp_hash,
        &mut why,
    )
    .unwrap();
    *targets = (live[0] != 0).then_some((live[1], target_hash));
    *stamp = (live[2] != 0).then_some((live[3], (live[2] == 2).then_some(stamp_hash)));
    *clock = live[4];
    result(tag, &why)
}
