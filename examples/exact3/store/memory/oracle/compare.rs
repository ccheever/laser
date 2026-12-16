use exact_store_api::*;
use exact_store_memory::{Directories, Memory};
use std::path::Path;
const CAP: usize = 262144;
const WORK: usize = 8192;
const ROUNDS: usize = 50;
fn cases(bench: bool) -> Vec<u8> {
    let mut v = vec![];
    if !bench {
        // A root differs from an empty path. Only a non-leading single dot
        // disappears, while a parent component remains part of the identity.
        for path in ["", "/", "//", "/.", ".", "./.", "./..", ".//../.", "a", "a/.", "a/.."] {
            frame(&mut v, 2, 0, 0, path.as_bytes(), b"");
            frame(&mut v, 3, 0, 0, b"", b"");
        }
        // Each admission trace corresponds to an inline registry test.
        frame(&mut v, 20, 0, 0, b"a", b"b");
        frame(&mut v, 20, 1, 0, b"a", b"competitor");
        frame(&mut v, 20, 2, 0, b"a", b"");
        frame(&mut v, 1, 0, 0, b"dir", &u64::MAX.to_le_bytes());
        frame(&mut v, 2, 1, 0, b"dir/", b"");
        frame(&mut v, 4, 0, 0, b"dir/.", b"");
        frame(&mut v, 3, 0, 0, b"", b"");
        frame(&mut v, 2, 1, 0, b"dir", b"");
        frame(&mut v, 4, 0, 0, b"dir", b"");
        frame(&mut v, 5, 0, 2, b"dir", b"first");
        frame(&mut v, 1, 1, 0, b"dir", &2u64.to_le_bytes());
        frame(&mut v, 3, 0, 0, b"", b"");
        for decision in [0, 1, 2] {
            frame(&mut v, 5, 0, decision, b"dir", b"admitted");
            if decision != 0 {
                frame(&mut v, 3, 0, 0, b"", b"");
            }
        }
        frame(&mut v, 1, 1, 0, b"dir", &0u64.to_le_bytes());
        frame(&mut v, 4, 0, 0, b"dir", b"");
    }
    for i in 0..2 {
        frame(&mut v, 1, i, 0, b"dir/./sub", &1u64.to_le_bytes());
    }
    frame(&mut v, 1, 2, 0, b"dir//sub/", &2u64.to_le_bytes());
    frame(&mut v, 6, 0, 0, b"z", b"stale");
    frame(&mut v, 10, 0, 0, b"", b"");
    let mut seed = 706;
    for j in 0..64 {
        for _ in 0..1 + random(&mut seed) % 5 {
            let k = [(random(&mut seed) % 8) as u8];
            let bytes = vec![j; random(&mut seed) as usize % 12];
            frame(
                &mut v,
                if random(&mut seed) % 4 == 0 { 7 } else { 6 },
                0,
                0,
                &k,
                &bytes,
            );
        }
        frame(&mut v, 10, 2, j as u32 % 2, b"", b"");
        frame(
            &mut v,
            8,
            0,
            random(&mut seed) % 288,
            &[(random(&mut seed) % 5) as u8],
            &[(random(&mut seed) % 9) as u8],
        );
        let mut keys = vec![];
        for k in [1, 2, 100, 1] {
            word(&mut keys, 1);
            keys.push(k);
        }
        frame(&mut v, 9, 1, 0, &keys, b"");
        frame(&mut v, 11, 2, 0, &[j % 8], b"");
    }
    frame(&mut v, 8, 1, 0, b"", b"");
    frame(&mut v, 8, 1, 1, b"", b"x");
    frame(&mut v, 11, 1, 0, RESERVED_PREFIX, b"");
    frame(&mut v, 9, 1, 0, &[0; 4], b"");
    for i in 0..3 {
        frame(&mut v, 3, i, 0, b"", b"");
    }
    frame(&mut v, 4, 0, 0, b"dir/sub", b"");
    frame(&mut v, 2, 0, 0, b"dir/sub", b"");
    frame(&mut v, 3, 0, 0, b"", b"");
    v
}
fn put(v: &[u8]) -> OpenDecision {
    OpenDecision::Commit(Batch::new([Operation::Put(b"k".to_vec(), v.to_vec())]).unwrap())
}
fn value(out: &mut Vec<u8>, v: Option<Vec<u8>>) {
    word(out, v.as_ref().map_or(u32::MAX, |b| b.len() as u32));
    out.extend(v.unwrap_or_default());
}
fn error(out: &mut Vec<u8>, e: Refusal) {
    word(
        out,
        match e {
            Refusal::KeyOutOfBounds { .. } => 1,
            Refusal::ReservedKey => 2,
            Refusal::Superseded { .. } => 4,
            Refusal::Busy => 5,
            Refusal::CannotRecover(_) => 13,
            _ => panic!("{e:?}"),
        },
    );
    match e {
        Refusal::KeyOutOfBounds { bytes } => word(out, bytes as u32),
        Refusal::Superseded {
            requested,
            recorded,
        } => {
            out.extend(requested.to_le_bytes());
            out.extend(recorded.to_le_bytes());
        }
        Refusal::CannotRecover(msg) => out.extend(msg.bytes()),
        _ => {}
    }
}
fn replay(input: &[u8], out: &mut Vec<u8>) {
    let dirs = Directories::default().with_opened_durable(true);
    let mut handles: [Option<Memory>; 3] = [None, None, None];
    let mut ops = vec![];
    for (op, a, b, x, y) in frames(input) {
        let slot = &mut handles[a as usize];
        let path = || Path::new(std::str::from_utf8(x).unwrap());
        match op {
            20 => {
                let mut inner = None;
                let mut first = true;
                let h = dirs
                    .open_next_when(path(), &mut |reader| {
                        value(out, reader.read(b"k").unwrap());
                        if a == 2 {
                            return OpenDecision::Reject;
                        }
                        if !first {
                            return OpenDecision::Accept;
                        }
                        first = false;
                        let other = if a == 0 { Path::new("b") } else { path() };
                        let (saved, epoch) = dirs
                            .open_next_when(other, &mut |_| put(y))
                            .unwrap()
                            .unwrap();
                        out.extend(epoch.to_le_bytes());
                        if a == 0 {
                            inner = Some(saved);
                            put(x)
                        } else {
                            OpenDecision::Reject
                        }
                    })
                    .unwrap();
                if let Some((outer, epoch)) = h {
                    out.extend(epoch.to_le_bytes());
                    value(out, outer.get(b"k").unwrap());
                } else {
                    out.extend(0u64.to_le_bytes());
                }
                if let Some(nested) = inner {
                    value(out, nested.get(b"k").unwrap());
                }
                dirs.destroy(path()).unwrap();
                dirs.destroy(Path::new("b")).unwrap();
            }
            1 | 2 | 5 => {
                let result = match op {
                    1 => {
                        let e = u64::from_le_bytes(y.try_into().unwrap());
                        dirs.open(path(), e).map(|s| Some((s, e)))
                    }
                    2 => dirs.open_next(path()).map(Some),
                    _ => dirs.open_next_when(path(), &mut |s| {
                        value(out, s.read(b"k").unwrap());
                        match b {
                            0 => OpenDecision::Reject,
                            1 => OpenDecision::Accept,
                            _ => put(y),
                        }
                    }),
                };
                match result {
                    Ok(Some((s, e))) => {
                        word(out, 0);
                        out.extend(e.to_le_bytes());
                        out.push(s.opened_durable() as u8);
                        assert_eq!(s.space(), Ok(Space::default()));
                        *slot = Some(s);
                    }
                    Ok(None) => word(out, 99),
                    Err(e) => error(out, e),
                }
            }
            3 => {
                let mut s = slot.take().unwrap();
                out.push(s.maintain().unwrap() as u8);
                dirs.close(s).unwrap();
            }
            4 => match dirs.destroy(path()) {
                Ok(()) => word(out, 0),
                Err(e) => error(out, e),
            },
            6 => ops.push(Operation::Put(x.to_vec(), y.to_vec())),
            7 => ops.push(Operation::Delete(x.to_vec())),
            10 => {
                let batch = Batch::new(std::mem::take(&mut ops)).unwrap();
                let d = if b == 0 {
                    Durability::Strict
                } else {
                    Durability::Relaxed
                };
                match slot.as_mut().unwrap().commit(&batch, d) {
                    Ok(()) => word(out, 0),
                    Err(e) => error(out, e),
                }
            }
            8 => {
                let s = slot.as_ref().unwrap();
                let bound = |t, k| match t {
                    0 => Bound::Unbounded,
                    1 => Bound::Included(k),
                    _ => Bound::Excluded(k),
                };
                let r = Range {
                    lo: bound(b % 3, x),
                    hi: bound((b / 3) % 3, y),
                    limit: (b / 36) as usize,
                    reverse: b / 9 % 2 == 1,
                };
                let result = s.range(r, &mut |key, bytes| {
                    word(out, key.len() as u32);
                    out.extend(key);
                    value(out, Some(bytes.to_vec()));
                    value(out, s.get(key).unwrap());
                    b / 18 % 2 == 0
                });
                word(out, 0);
                match result {
                    Ok(()) => word(out, 0),
                    Err(e) => error(out, e),
                }
            }
            9 | 11 => {
                let s = slot.as_ref().unwrap();
                let answer = if op == 9 {
                    let keys = x.chunks(5).map(|r| &r[4..]).collect::<Vec<_>>();
                    s.get_many(&keys)
                } else {
                    s.get(x).map(|v| vec![v])
                };
                match answer {
                    Ok(values) => {
                        word(out, 0);
                        for v in values {
                            value(out, v);
                        }
                    }
                    Err(e) => error(out, e),
                }
            }
            _ => unreachable!(),
        }
    }
}
