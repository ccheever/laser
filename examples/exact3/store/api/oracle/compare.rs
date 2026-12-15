use exact_store_api::*;
const CAP: usize = 5 * 1024 * 1024;
const WORK: usize = MAX_BATCH_BYTES;
const ROUNDS: usize = 100;
fn cases(bench: bool) -> Vec<u8> {
    let mut v = vec![];
    if !bench {
        for a in 1..=13 {
            frame(
                &mut v,
                5,
                a,
                if a == 11 { 0 } else { u32::MAX },
                "Δ".as_bytes(),
                b"",
            );
        }
        for b in 1..=2 {
            frame(&mut v, 5, 11, b, b"", b"");
        }
        for k in [
            vec![],
            vec![1; 1025],
            vec![255; 1024],
            RESERVED_PREFIX.to_vec(),
            [RESERVED_PREFIX, b"x"].concat(),
        ] {
            frame(&mut v, 2, 0, 0, &k, b"");
            frame(&mut v, 3, 0, 0, b"", b"");
        }
        for diff in [7, 6, 14, 13] {
            let n = MAX_BATCH_BYTES - diff;
            if cfg!(harvest) {
                frame(&mut v, 7, n as u32, 0, &[1], b"");
            } else {
                frame(&mut v, 1, 0, 0, &[1], &vec![0; n]);
            }
            if diff > 7 {
                frame(&mut v, 2, 0, 0, &[1], b"");
            }
            frame(&mut v, 3, 0, 0, b"", b"");
        }
        for first in [1, 2] {
            frame(&mut v, first, 0, 0, &[1], b"");
            frame(&mut v, 3 - first, 0, 0, &[1], b"");
            frame(&mut v, 3, 0, 0, b"", b"");
        }
        for a in 0..9 {
            for b in [0, 1, u32::MAX] {
                for x in [b"".as_slice(), b"a", b"b", RESERVED_PREFIX] {
                    for y in [b"".as_slice(), b"a", b"aa", RESERVED_PREFIX] {
                        frame(&mut v, 4, a, b, x, y);
                    }
                }
            }
        }
        for n in [1023, 1024, 1025] {
            let key = vec![b'a'; n];
            let mut packed = Vec::new();
            for item in [b"ok".as_slice(), &key, b""] {
                word(&mut packed, item.len() as u32);
                packed.extend(item);
            }
            frame(&mut v, 6, 0, 0, &packed, b"");
            frame(&mut v, 8, 0, 0, &key, b"");
        }
        for last in [b"".as_slice(), b"k", RESERVED_PREFIX] {
            let mut keys = vec![1, 0, 0, 0, 5];
            word(&mut keys, last.len() as u32);
            keys.extend(last);
            frame(&mut v, 6, 0, 0, &keys, b"");
        }
    }
    let mut seed = 1172;
    for _ in 0..128 {
        for _ in 0..random(&mut seed) % 24 {
            let k = (random(&mut seed) % 10) as u8;
            let op = 1 + random(&mut seed) % 2;
            let data = vec![random(&mut seed) as u8; random(&mut seed) as usize % 32];
            frame(&mut v, op, 0, 0, &[k], &data);
        }
        frame(&mut v, 3, 0, 0, b"", b"");
    }
    v
}
fn err(e: Refusal) -> (u32, u32) {
    match e {
        Refusal::KeyOutOfBounds { bytes } => (1, bytes as u32),
        Refusal::ReservedKey => (2, 0),
        Refusal::BatchOutOfBounds => (3, 0),
        _ => unreachable!(),
    }
}
fn bound(t: u32, k: &[u8]) -> Bound<&[u8]> {
    match t {
        0 => Bound::Unbounded,
        1 => Bound::Included(k),
        _ => Bound::Excluded(k),
    }
}
fn replay(input: &[u8], out: &mut Vec<u8>) {
    let mut ops = vec![];
    for (op, a, b, x, y) in frames(input) {
        match op {
            7 => ops.push(Operation::Put(x.to_vec(), vec![0; a as usize])),
            1 => ops.push(Operation::Put(x.to_vec(), y.to_vec())),
            2 => ops.push(Operation::Delete(x.to_vec())),
            3 => match Batch::new(std::mem::take(&mut ops)) {
                Ok(batch) => {
                    word(out, 0);
                    word(out, 0);
                    let p = out.len();
                    word(out, 0);
                    for (k, v) in batch.entries() {
                        out.extend((k.len() as u16).to_le_bytes());
                        word(out, v.map_or(u32::MAX, |v| v.len() as u32));
                        out.extend(k);
                        let data = v.unwrap_or_default();
                        if cfg!(harvest) && data.len() > 8192 {
                            assert!(data.iter().all(|b| *b == 0));
                        } else {
                            out.extend(data);
                        }
                    }
                    let len = (out.len() - p - 4) as u32;
                    out[p..p + 4].copy_from_slice(&len.to_le_bytes());
                }
                Err(e) => {
                    let (s, n) = err(e);
                    word(out, s);
                    word(out, n);
                    word(out, 0);
                }
            },
            4 => {
                let r = Range {
                    lo: bound(a % 3, x),
                    hi: bound(a / 3, y),
                    limit: b as usize,
                    reverse: false,
                };
                let (s, n) = r.has_entries().map_or_else(err, |v| (0, v as u32));
                word(out, s);
                word(out, n);
                word(
                    out,
                    EmptyStore
                        .visit(r, &mut |_, _| unreachable!())
                        .map_or_else(|e| err(e).0, |_| 0),
                );
            }
            5 => {
                use Refusal::*;
                let msg = || String::from_utf8(x.to_vec()).unwrap();
                let error = match a {
                    1 => KeyOutOfBounds { bytes: b as usize },
                    2 => ReservedKey,
                    3 => BatchOutOfBounds,
                    4 => Superseded {
                        requested: b as u64,
                        recorded: u64::MAX,
                    },
                    5 => Busy,
                    6 => Full,
                    7 => HostFailure(msg()),
                    8 => AccessDenied(msg()),
                    9 => NotAByteStore,
                    10 => UnsupportedFormat { version: b },
                    11 => DifferentStoreKind {
                        found: [
                            StoreKind::NumberedFiles,
                            StoreKind::NativeFileDirectory,
                            StoreKind::Sqlite,
                        ][b as usize],
                    },
                    12 => DifferentPartition,
                    _ => CannotRecover(msg()),
                };
                out.extend(error.to_string().bytes());
            }
            6 | 8 => {
                let result = if op == 8 {
                    EmptyStore.read(x).map(|one| vec![one])
                } else {
                    let mut keys = Vec::new();
                    let mut rest = x;
                    while !rest.is_empty() {
                        let n = u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
                        keys.push(&rest[4..4 + n]);
                        rest = &rest[4 + n..];
                    }
                    EmptyStore.read_many(&keys)
                };
                match result {
                    Ok(v) => {
                        word(out, 0);
                        word(out, v.len() as u32);
                        for value in v {
                            assert!(value.is_none());
                            word(out, u32::MAX);
                        }
                    }
                    Err(e) => {
                        let (s, n) = err(e);
                        word(out, s);
                        word(out, n);
                    }
                }
            }
            _ => unreachable!(),
        }
    }
}
