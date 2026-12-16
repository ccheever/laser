include!("original.rs");
include!("stream_cases.rs");
#[allow(dead_code, unused_imports)]
mod candidate {
    include!("abi/gm_archive.rs");
}

mod streamed {
    mod gm_digest {
        include!("abi/digest.rs");
    }
    include!("wide.rs");
}
fn literal(bytes: &[u8]) -> String {
    let mut out = String::from("b\"");
    for x in bytes {
        out.push_str(&format!("\\x{x:02x}"))
    }
    out.push('"');
    out
}

fn main() {
    if std::env::args().nth(1).is_some() {
        return generate();
    }
    io_cases();
    revisions();
    stream_cases();
    // A valid checksum cannot repair the wrong magic, nor a header
    // that aliases the first checksum byte with the last key byte.
    for n in [39, 40] {
        let mut b = MAGIC.to_vec();
        b.resize(n, 5);
        if n == 40 {
            b[0] ^= 1;
        }
        b.extend(sha256(&b));
        let key = b[8..40].try_into().unwrap();
        let end = payload(&b, key).map_or(0, |s| 40 + s.len());
        println!(
            "gm_archive_payload(bytes: {}, key: {})=={end}",
            literal(&b),
            literal(&key)
        );
    }
    for (build, gpu, family, seals) in [
        ("build-0", "gpu-0", 1, vec![[1; 32]]),
        ("build-1", "gpu-0", 1, vec![[1; 32]]),
        ("build-0", "gpu-1", 1, vec![[1; 32]]),
        ("build-0", "gpu-0", 2, vec![[1; 32]]),
        ("build-0", "gpu-0", 1, vec![[2; 32]]),
        ("", "", 0, vec![]),
        ("abc", "", 0xaab1, vec![[1; 32], [255; 32]]),
    ] {
        let key = key_for(build.as_bytes(), gpu, family, seals.iter().copied());
        println!(
            "gm_test_key(build: {}, gpu: {}, families: {family}, seals: {}, expected: {})",
            literal(build.as_bytes()),
            literal(gpu.as_bytes()),
            literal(seals.as_flattened()),
            literal(&key)
        );
    }
    for data in [
        b"".as_slice(),
        b"native bytes",
        b"other archive",
        b"\x00\xff\x80",
    ] {
        let key = std::array::from_fn(|i| (i * 7 + 1) as u8);
        let record = envelope(key, data.to_vec());
        println!(
            "gm_test_seal(key: {}, data: {}, expected: {})",
            literal(&key),
            literal(data),
            literal(&record)
        );
        for case in 0..11 {
            let mut b = record.clone();
            let mut k = key;
            match case {
                0 => (),
                1 => b[0] ^= 1,
                2 => b[39] ^= 1,
                3 => k[0] ^= 1,
                4 => b.truncate(71),
                5 => b.clear(),
                6 => *b.last_mut().unwrap() ^= 1,
                7 => b[40] ^= 1,
                8 => b[8..40].fill(5),
                9 => k[31] ^= 1,
                _ => b.push(0),
            }
            let end = payload(&b, k).map_or(0, |s| 40 + s.len());
            println!(
                "gm_archive_payload(bytes: {}, key: {})=={end}",
                literal(&b),
                literal(&k)
            );
        }
    }
}
fn generate() {
    let mut seed = 0x813c321454ac803u64;
    let mut rng = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut counts = [0; 4];
    let block: Vec<_> = (0..65536).map(|i| (i * 7 + 5) as u8).collect();
    let repeats = 65536;
    let mut loans = vec![block.as_slice(); repeats];
    let tail = &block[..129];
    loans.push(tail);
    let streamed_bytes = loans.iter().map(|s| s.len() as u64).sum::<u64>();
    assert_eq!(
        streamed::stream_hash(&loans),
        repeated_hash(&block, repeats, tail)
    );
    let mut boundaries = 0;
    for n in [65535, 65536, 65537, 131071, 131072, 131073, 1048577] {
        let data: Vec<_> = (0..n).map(|i| (i * 91 + 17) as u8).collect();
        let name = "g".repeat(n);
        let seals = &data[..n / 32 * 32];
        let key = key_for(
            &data,
            &name,
            0x12ab,
            seals.chunks_exact(32).map(|s| s.try_into().unwrap()),
        );
        assert_eq!(streamed::wide_key(&data, &name, 0x12ab, seals), key);
        let record = envelope(key, data.clone());
        assert_eq!(streamed::wide_envelope(key, data), record);
        assert_eq!(streamed::wide_payload(&record, key), payload(&record, key));
        boundaries += 1;
    }
    for i in 0..1_000_000 {
        let mut bytes = [0; 264];
        for c in bytes.chunks_exact_mut(8) {
            c.copy_from_slice(&rng().to_le_bytes());
        }
        let data = &bytes[..rng() as usize % 257];
        let build = &bytes[..rng() as usize % 129];
        let gpu = ["", "Apple", "GPU\0x", "💻", "A long name with Unicode π"][i % 5];
        let f = rng() as u16;
        let seals = &bytes[..(rng() as usize % 5) * 32];
        let key = key_for(
            build,
            gpu,
            f,
            seals.chunks_exact(32).map(|c| c.try_into().unwrap()),
        );
        let mut result = [0; 32];
        let n = candidate::gm_archive_key(
            build,
            gpu.as_bytes(),
            f.into(),
            seals,
            &mut [0; 202],
            &mut result,
        )
        .unwrap();
        assert!(
            n as usize == 74 + seals.len() && result == key,
            "key {i} {build:?} {gpu:?} {f} {seals:?}"
        );
        assert_eq!(
            streamed::wide_key(build, gpu, f, seals),
            key,
            "streamed key {i}"
        );
        counts[0] += 1;
        let mut record = envelope(key, data.to_vec());
        let mut encoded = [0; 329];
        let n = candidate::gm_archive_seal(&key, data, &mut encoded).unwrap();
        assert_eq!(record, &encoded[..n as usize], "seal {i} {key:?} {data:?}");
        assert_eq!(
            streamed::wide_envelope(key, data.to_vec()),
            record,
            "streamed envelope {i}"
        );
        counts[1] += 1;
        let mut k = key;
        let j = rng() as usize;
        match i % 8 {
            0 => record.truncate(j % record.len()),
            1 => k[j % 32] ^= 1,
            2 => record[j % 8] ^= 1,
            3 => record[8 + j % 32] ^= 1,
            4 => record[40 + data.len() + j % 32] ^= 1,
            5 if !data.is_empty() => record[40 + j % data.len()] ^= 1,
            6 => record.push(j as u8),
            _ => (),
        }
        let want = payload(&record, k);
        let end = candidate::gm_archive_payload(&record, &k).unwrap() as usize;
        let got = (end != 0).then(|| &record[40..end]);
        assert_eq!(got, want, "payload {i} {k:?} {record:?}");
        assert_eq!(
            streamed::wide_payload(&record, k),
            want,
            "streamed payload {i}"
        );
        counts[2] += 1;
        counts[3] += usize::from(want.is_none());
    }
    println!(
        "{{\"keys\":{},\"envelopes\":{},\"payloads\":{},\"misses\":{},\"streamed_bytes\":{streamed_bytes},\"chunk_boundaries\":{boundaries},\"streamed\":{}}}",
        counts[0], counts[1], counts[2], counts[3], counts[2]
    );
}

use std::cell::Cell;
use std::path::{Path, PathBuf};
thread_local! {
    static SCRIPT: Cell<[u64;5]>=Cell::new([0;5]);
    static TRACE: Cell<u64>=Cell::new(0);
    static START: Cell<u64>=Cell::new(0);
}
fn event(op: u64) -> std::io::Result<()> {
    let index = (op - START.get() - 1) as usize;
    TRACE.set(TRACE.get() * 100 + op);
    match SCRIPT.get()[index] {
        0 => Ok(()),
        1 => Err(std::io::ErrorKind::NotFound.into()),
        _ => Err(std::io::ErrorKind::PermissionDenied.into()),
    }
}
struct Metadata([u64; 8]);
impl Metadata {
    fn dev(&self) -> u64 {
        self.0[0]
    }
    fn ino(&self) -> u64 {
        self.0[1]
    }
}
fn hold(_: &Path) -> std::io::Result<()> {
    event(START.get() + 1)
}
mod fs {
    use super::*;
    pub fn metadata(_: &Path) -> std::io::Result<Metadata> {
        event(if START.get() == 0 { 2 } else { 8 })?;
        Ok(Metadata(WORDS.get()))
    }
    pub fn rename(_: &Path, _: &Path) -> std::io::Result<()> {
        event(7)
    }
    pub fn remove_file(_: &Path) -> std::io::Result<()> {
        event(3)
    }
}
fn io_cases() {
    let origin = Origin {
        path: "test".into(),
        dev: 17,
        ino: 43,
    };
    for (start, d, i) in [(5, 0, 0), (0, 17, 43), (0, 17, 42), (0, 18, 43)] {
        for s in 0..27 {
            let (a, b, c) = (s % 3, s / 3 % 3, s / 9);
            START.set(start);
            TRACE.set(0);
            SCRIPT.set([a, b, c, d, i]);
            WORDS.set([d, i, 0, 0, 0, 0, 0, 0]);
            let terminal = if start == 5 {
                match publish(&origin.path, &origin.path) {
                    Ok(_) => 0,
                    Err(_) => 10 + TRACE.get() % 100,
                }
            } else {
                let checked = Cell::new(false);
                let r = origin.discard_after(|| checked.set(true));
                assert_eq!(checked.get(), TRACE.get() % 100 == 3);
                match r {
                    Ok(()) => 0,
                    Err(e) if e.starts_with("lock ") => 11,
                    Err(e) if e.starts_with("inspect ") => 12,
                    Err(e) if e.starts_with("remove ") => 13,
                    Err(e) => panic!("{e}"),
                }
            };
            println!(
                "gm_test_io(start: {start}, a: {a}, b: {b}, c: {c}, d: {d}, i: {i}, expected: {})",
                TRACE.get() * 100 + terminal
            );
        }
    }
}

thread_local! {
    static WORDS: Cell<[u64;8]>=Cell::new([0;8]);
}
impl Metadata {
    fn len(&self) -> u64 {
        self.0[2]
    }
    fn modified(&self) -> Result<std::time::SystemTime, ()> {
        use std::time::{Duration, UNIX_EPOCH};
        let d = Duration::new(self.0[4], self.0[5] as u32);
        match self.0[3] {
            1 => Ok(UNIX_EPOCH + d),
            2 => Ok(UNIX_EPOCH - d),
            _ => Err(()),
        }
    }
    fn ctime(&self) -> i64 {
        self.0[6] as i64
    }
    fn ctime_nsec(&self) -> i64 {
        self.0[7] as i64
    }
}
fn revisions() {
    let mut original = [17, 43, 2050, 1, 8, 9, 125, 23];
    for case in 0..17 {
        let mut now = original;
        let mut key = [5; 32];
        match case {
            0..=7 => now[case] += 1,
            8 => key[0] ^= 1,
            9 => key[31] ^= 1,
            13 => now[3] = 0,
            14 => {
                original[3] = 0;
                now[3] = 0;
            }
            15 => {
                original[3] = 2;
                now[3] = 2;
            }
            16 => now[3] = 1,
            _ => (),
        }
        let saved = Saved {
            path: "test".into(),
            file: Metadata(original),
            key: [5; 32],
        };
        let path = Path::new(if case == 10 { "other" } else { "test" });
        START.set(0);
        TRACE.set(0);
        WORDS.set(now);
        SCRIPT.set([0, u64::from(case == 11), 0, now[0], now[1]]);
        let hit = saved.matches(path, key);
        let field = if case < 8 { case } else { 3 };
        println!(
            "gm_test_revision(first: {}, last: {}, same: {}, missing: {}, field: {field}, prior: {}, value: {}, stat: {}, hit: {hit})",
            key[0],
            key[31],
            path == saved.path,
            case == 11,
            original[field],
            now[field],
            TRACE.get() != 0
        );
    }
}
