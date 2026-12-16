use exact_store_api::{validate_key, Bound, Epoch, Range, Refusal, RESERVED_PREFIX};
use exact_store_api::{Batch, Operation};
use sq_k::*;
use std::io::Read;

fn read<const N: usize>(file: &mut &[u8]) -> std::io::Result<Option<[u8; N]>> {
    let mut b = [0; N];
    Ok(file.read_exact(&mut b).ok().map(|_| b))
}
fn status(r: Result<bool, Refusal>) -> u32 {
    match r {
        Ok(true) => 0,
        Ok(false) => 3,
        Err(Refusal::ReservedKey) => 2,
        Err(Refusal::KeyOutOfBounds { .. }) => 1,
        other => panic!("{other:?}"),
    }
}
fn bound(tag: u32, k: &[u8]) -> Bound<&[u8]> {
    match tag {
        0 => Bound::Unbounded,
        1 => Bound::Included(k),
        _ => Bound::Excluded(k),
    }
}
fn main() {
    let seed = 0x5eedab12u64;
    let mut state = seed;
    let mut count = 0u64;
    for i in 0..1_000_000usize {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let x = (state >> 16) as usize;
        macro_rules! compare {
            ($input:expr, $k:expr, $rust:expr) => {
                assert_eq!($k, $rust, "seed {seed} case {i} input {:?}", $input)
            };
        }
        let mut b = [0; 100];
        for (j, a) in b.iter_mut().enumerate() {
            *a = state.rotate_right(u32::try_from(j).unwrap()).to_le_bytes()[0];
        }
        let tag = i.to_le_bytes()[0];
        let mut name = format!("{:032x}", state);
        if x & 1 != 0 {
            name.push_str(STAGE_SUFFIX);
        }
        let mut name = name.into_bytes();
        match (x >> 1) % 9 {
            0 => name.truncate((x >> 8) % 39),
            1 => name = b"selector".to_vec(),
            2 => name = b"selector.stage".to_vec(),
            3 => name = vec![b'0' + tag % 2],
            4 => name.push(tag),
            5 => (),
            _ => {
                let j = (x >> 8) % name.len();
                name[j] = tag;
            }
        }
        let expected = match std::str::from_utf8(&name).unwrap_or("") {
            SELECTOR => 1,
            SLOTS => 2,
            SECOND_NUMBERED => 3,
            STAGED_SELECTOR => 4,
            text if incarnation_name(text) => 5,
            _ => 0,
        };
        let mut s = [12, 0, 0, 0, 0, 0];
        compare!(
            &name,
            sq_kind(&mut s, 0, &name).unwrap(),
            match expected {
                0 => 12,
                1 => 2,
                _ => 16,
            }
        );
        compare!(&name, s[4], expected);
        let n = match x % 6 {
            0 => 4294967294u64 + ((x >> 12) % 4) as u64,
            _ => state >> 31,
        };
        let mut log = format!("l{n}").into_bytes();
        match (x >> 3) % 6 {
            0 => log.insert(1, b'0'),
            1 => log.push(tag),
            2 => log.truncate((x >> 8) % 12),
            3 => {
                let j = (x >> 8) % log.len();
                log[j] = tag;
            }
            _ => (),
        }
        let text = std::str::from_utf8(&log).unwrap_or("");
        let mut s = [15, 0, 1, 0, 0, 0];
        let marker = if text == SLOTS {
            2
        } else if log_name(text) {
            6
        } else {
            0
        };
        compare!(
            &log,
            sq_kind(&mut s, 0, &log).unwrap(),
            if marker == 0 { 15 } else { 16 }
        );
        compare!(&log, s[4], marker);

        b[..8].copy_from_slice(b"ExBS\r\n\x1a\0");
        b[8..12].copy_from_slice(&[2, 0, 4, 0]);
        b[48..60].fill(0);
        b[48] = 2;
        match x % 8 {
            0 => b[8] = tag % 7,
            1 => b[10] = tag,
            2 => b[(x >> 8) % 60] = tag,
            3 => b[52 + (x >> 8) % 8] = tag,
            4 => b[9] = tag,
            _ => (),
        }
        let crc1 = crc(&b[..12], 0x82f63b78);
        b[12..16].copy_from_slice(&crc1);
        if x % 13 == 0 {
            b[12] ^= 1;
        }
        let crc2 = crc(&b[..60], 0xedb88320);
        b[60..64].copy_from_slice(&crc2);
        if x % 11 == 0 {
            b[61] ^= 1;
        }
        let len = if x % 5 == 1 { (x >> 9) % 66 } else { 64 };
        let mut s = [19, 0, 0, 0, 3, 0];
        let v = if len < 16 {
            None
        } else {
            version(b[..16].try_into().unwrap())
        };
        compare!(
            &b[..len],
            sq_kind(&mut s, 0, &b[..len.min(16)]).unwrap(),
            match v {
                Some(1) => 1,
                Some(2..=4) => 2,
                _ => 12,
            }
        );
        let mut s = [20, 0, 0, 0, 4, 0];
        let op = sq_kind(&mut s, 0, &b[..len.min(64)]).unwrap();
        let k = op == 21 && sq_kind(&mut s, if len == 64 { 5 } else { 0 }, &[]).unwrap() == 2;
        compare!(
            &b[..len],
            k,
            len >= 64 && selector(b[..64].try_into().unwrap(), &b[64..len]).unwrap()
        );

        let size = if x % 3 == 0 { 100 } else { (x >> 12) % 101 };
        b[60..64].copy_from_slice(&state.to_le_bytes()[..4]);
        if x & 1 == 0 {
            b[68..72].copy_from_slice(b"EXST");
        }
        match (x >> 1) % 4 {
            0 => b[..8].fill(0),
            1 => b[..8].copy_from_slice(&JOURNAL_MAGIC),
            2 => b[..16].copy_from_slice(b"SQLite format 3\0"),
            _ => (),
        }
        if x & 16 != 0 {
            b[20..24].copy_from_slice(&(1u32 << (tag % 32)).to_be_bytes());
        }
        let bytes = &b[..size];
        let mut ver = [0];
        let answer = match store_version(bytes) {
            Ok(Some(n)) => (0, n),
            Err(Refusal::NotAByteStore) => (9, 0),
            Err(Refusal::CannotRecover(_)) => (13, 0),
            other => panic!("{other:?}"),
        };
        compare!(bytes, (sq_header(bytes, &mut ver).unwrap(), ver[0]), answer);
        let journal = x & 8 != 0;
        compare!(
            bytes,
            sq_staged(bytes, journal).unwrap(),
            staged(bytes, if journal { STAGED_JOURNAL } else { "db" }).is_ok()
        );
        let mode: &[u8] = match x % 5 {
            0 => b"wal",
            1 => b"delete",
            _ => bytes,
        };
        compare!(
            mode,
            sq_journal(journal, mode).unwrap(),
            mode == if journal { &b"wal"[..] } else { b"delete" }
        );

        b[..8].copy_from_slice(&state.to_be_bytes());
        b[8] = if x % 3 == 0 { tag } else { tag % 2 };
        let bytes = &b[..if x & 4 == 0 { x % 16 } else { 9 }];
        let mut epoch = [0];
        let stamp = sq_read_epoch(bytes, &mut epoch).unwrap();
        compare!(
            bytes,
            (stamp, epoch[0]),
            match read_epoch(Some(bytes.to_vec())) {
                Ok((n, s)) => (u32::from(s), n),
                Err(Refusal::CannotRecover(_)) => (2, 0),
                other => panic!("{other:?}"),
            }
        );

        let mut key = [tag; 1025];
        if x & 64 != 0 {
            key[..RESERVED_PREFIX.len()].copy_from_slice(RESERVED_PREFIX);
        }
        let lo = &key[..match x % 6 {
            0 => 0,
            1 => 1024,
            2 => 1025,
            _ => (x >> 4) % 1025,
        }];
        let hi = match (x >> 8) % 4 {
            0 => lo,
            1 => RESERVED_PREFIX,
            2 => bytes,
            _ => &key[..(x >> 10) % 1026],
        };
        compare!(
            lo,
            sq_key(lo).unwrap(),
            status(validate_key(lo).map(|_| true))
        );
        let (a, d) = ((x % 3) as u32, ((x >> 4) % 3) as u32);
        let r = Range {
            lo: bound(a, lo),
            hi: bound(d, hi),
            reverse: false,
            limit: i % 2,
        };
        compare!(
            r,
            sq_range(lo, hi, a, d, r.limit > 0).unwrap(),
            status(r.has_entries())
        );
        // Compare the same sorted, deduplicated batch seen by SQLite.
        // Include deletes, overwritten keys, zero values and each limit.
        let n = match i % 128 {
            0 => 32,
            1 => 33,
            _ => x % 6,
        };
        let batch = Batch::new((0..n).map(|k| {
            let key = if n < 32 && x & 256 != 0 { k / 2 } else { k };
            let key = vec![key as u8 + 1];
            if x.wrapping_add(k) % 4 == 0 && n < 32 {
                Operation::Delete(key)
            } else {
                let size = match (n, k) {
                    (32, 31) => 2046 + (x % 3),
                    (32, _) => 2047,
                    (_, 0) if i % 127 == 0 => 65534 + (x % 3),
                    _ => (x >> 12) % 64,
                };
                Operation::Put(key, vec![tag; size])
            }
        }))
        .unwrap();
        let rows: Vec<_> = batch
            .entries()
            .map(|(k, v)| SqEdit {
                key: k.len() as u32,
                value: v.map_or(0, |v| v.len() as u32),
            })
            .collect();
        compare!(
            &rows,
            sq_credit(2, 1, 2, true, &rows).unwrap(),
            if small_edit(&batch) { 0 } else { 2 }
        );
        count += 1;
    }
    println!(
        r#"{{"seed":{seed},"cases_per_entry":{count},"entries":["marker","log","version","selector","header","staging","journal","epoch","key","range","small_edit"]}}"#
    );
}
