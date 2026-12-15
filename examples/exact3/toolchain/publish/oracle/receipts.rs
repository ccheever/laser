use super::*;
fn test(
    prior: &OriginCheckpoint,
    new: Option<&OriginCheckpoint>,
    old: &[u8],
    current: Option<&[u8]>,
    change: usize,
    emit: bool,
) -> bool {
    let encoded = receipt(prior, old);
    assert_eq!(encoded, driver::receipt(prior, old));
    let mut data = encoded.to_vec();
    match change {
        0..=224 => data[change] ^= 1,
        225 => data[128] = 2,
        226 => {
            data.pop();
        }
        227 => data.push(0),
        228 => data.clear(),
        _ => {}
    }
    let want = covered(data.clone(), new, current).map_err(error);
    assert_eq!(driver::covered(&data, new, current).map_err(error), want);
    if emit {
        let wire = |c: &OriginCheckpoint| {
            let mut hashes = Vec::from(c.root_sha256);
            hashes.extend(c.targets_sha256);
            if let Some(h) = c.timestamp_sha256 {
                hashes.extend(h);
            }
            json!([
                [
                    c.root_version,
                    c.targets_seq,
                    c.timestamp_seq_floor,
                    c.time_floor
                ],
                domain_channel_sha256(&c.domain, &c.channel),
                hashes
            ])
        };
        let tag = match &want {
            Ok(false) => 0,
            Ok(true) => 1,
            Err(("toolchain.backup-pending", _, _)) => 2,
            Err(("toolchain.ledger-behind", _, _)) => 3,
            _ => unreachable!(),
        };
        println!(
            "{}",
            json!([
                "receipt",
                wire(prior),
                old,
                encoded.as_slice(),
                data,
                new.zip(current).map(|(c, b)| (wire(c), b)),
                tag,
                want.as_ref().err()
            ])
        );
    }
    want.is_ok()
}
pub fn vectors() {
    let raw = b"trust\n";
    for stamp in [false, true] {
        let cp = checkpoint(
            [0x0102030405060708, 1, 0x9876543210fedcba, u64::MAX - 1],
            [1, 2, 3],
            stamp,
        );
        for bit in [
            0, 7, 8, 15, 16, 23, 24, 31, 32, 63, 64, 95, 96, 127, 128, 129, 160, 161, 224, 225,
            226, 227, 228, 229,
        ] {
            test(&cp, Some(&cp), raw, Some(raw), bit, true);
        }
        test(&cp, None, raw, Some(raw), 229, true);
        test(&cp, Some(&cp), raw, None, 229, true);
        test(&cp, None, raw, None, 225, true);
        test(&cp, Some(&cp), raw, Some(b"trust"), 229, true);
        for j in 0..12 {
            let mut new = cp.clone();
            match j {
                0 => new.root_version += 1,
                1 => new.targets_seq += 1,
                2 => new.timestamp_seq_floor += 1,
                3 => new.time_floor += 1,
                4 => new.domain.push('x'),
                5 => new.channel.clear(),
                6 => new.timestamp_sha256 = None,
                7 => new.timestamp_sha256 = Some([8; 32]),
                8 => new.root_sha256[31] = 7,
                9 => new.targets_sha256[8] = 0,
                10 => {
                    new.root_version += 1;
                    new.targets_seq = 0;
                }
                _ => {
                    new.root_version += 1;
                    new.root_sha256 = [7; 32];
                }
            }
            test(&cp, Some(&new), raw, Some(raw), 229, true);
        }
    }
}
pub fn generated(i: u64, n: u64, t: u64) -> bool {
    let cp = checkpoint(
        [n, t, n.swap_bytes(), t.swap_bytes()],
        [n as u8, t as u8, 3],
        t & 4 != 0,
    );
    let mut new = cp.clone();
    let raw = n.to_ne_bytes();
    match i % 5 {
        0 => new.time_floor = new.time_floor.wrapping_add(1),
        1 => new.targets_seq = new.targets_seq.wrapping_sub(1),
        2 => new.timestamp_sha256 = None,
        _ => {}
    }
    test(
        &cp,
        Some(&new),
        &raw,
        Some(&raw),
        if i % 2 == 0 { (n % 230) as usize } else { 229 },
        false,
    )
}
