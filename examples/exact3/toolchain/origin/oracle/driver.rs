use crate::trust_publish_origin::OriginFloorState;
use crate::{refuse, xtc, Result};

pub(crate) type Timestamp = Option<(u64, Option<[u8; 32]>)>;

pub(crate) fn merge(
    current: &mut Timestamp,
    timestamp: bool,
    seq: u64,
    hash: Option<[u8; 32]>,
) -> Result<()> {
    let mut digest = [0; 32];
    let mut words = [0; 2];
    if let Some((n, h)) = *current {
        words = [1, n];
        if let Some(bytes) = h {
            words[0] = 2;
            digest = bytes;
        }
    }
    let mut text = [0; 64];
    let result = xtc::xtc_origin_merge(
        timestamp,
        seq,
        hash.as_slice().as_flattened(),
        &mut words,
        &mut digest,
        &mut text,
    )
    .unwrap();
    assert_ne!(result, 255);
    if result != 0 {
        return Err(refuse(
            "toolchain.immutable-conflict",
            std::str::from_utf8(&text[..result as usize]).unwrap(),
        ));
    }
    *current = match words[0] {
        0 => None,
        1 => Some((words[1], None)),
        2 => Some((words[1], Some(digest))),
        _ => unreachable!(),
    };
    Ok(())
}

pub(crate) fn targets(
    current: &mut Option<(u64, [u8; 32])>,
    seq: u64,
    hash: [u8; 32],
) -> Result<()> {
    let mut tmp = current.map(|(s, h)| (s, Some(h)));
    merge(&mut tmp, false, seq, Some(hash))?;
    *current = tmp.map(|(s, h)| (s, h.unwrap()));
    Ok(())
}
pub(crate) fn clock(
    head: u64,
    now: u64,
    prior: Option<u64>,
    time_floor: u64,
    live: bool,
) -> Result<OriginFloorState> {
    let mut words = [0; 3];
    let mut text = [0; 32];
    let result = xtc::xtc_origin_clock(
        head,
        now,
        prior.unwrap_or_default(),
        time_floor,
        prior.is_some(),
        live,
        &mut words,
        &mut text,
    )
    .unwrap();
    assert_ne!(result, 255);
    if result != 0 {
        return Err(refuse(
            "toolchain.trust-refused",
            std::str::from_utf8(&text[..result as usize]).unwrap(),
        ));
    }
    Ok(OriginFloorState {
        next_timestamp_seq: words[0],
        prior_timestamp_seq_floor: words[1],
        effective_now: words[2],
    })
}
pub(crate) fn marker(kind: u32, version: u64) -> String {
    let mut text = [0; 48];
    let len = xtc::xtc_origin_marker(kind, version, &mut text).unwrap();
    assert_ne!(len, 0);
    std::str::from_utf8(&text[..len as usize]).unwrap().into()
}

pub(crate) fn root_digest(
    roots: &[[u8; 32]],
    exists: bool,
    previous: bool,
    version: u64,
) -> Option<[u8; 32]> {
    let mut digest = [0; 32];
    xtc::xtc_origin_digest(exists, previous, roots.as_flattened(), version, &mut digest)
        .unwrap()
        .then_some(digest)
}
