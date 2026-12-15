use super::{k::*, Rng};
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::time::Instant;

fn path(bytes: &[u8]) -> &Path {
    Path::new(OsStr::from_bytes(bytes))
}

pub fn compare(i: usize, rng: &mut Rng, tail: &str) {
    let mut raw = rng
        .pick(&[
            "", "/", "//", "./", "../", "/./", "/.//", "/././", "/a//b/", "/a/./b/", "a/../",
        ])
        .as_bytes()
        .to_vec();
    let split = raw.len();
    raw.extend_from_slice(tail.as_bytes());
    if i % 4 == 0 {
        raw.push((i / 4) as u8);
    }
    raw.extend_from_slice(rng.pick(&["", "", "/.", "//./", "/..", "///"]).as_bytes());
    let p = path(&raw);
    let mut offsets = [0; 3];
    let status = efs_publish_source(&raw, &mut offsets).unwrap();
    if let Some(parent) = p.parent() {
        assert_eq!(
            &raw[..offsets[0] as usize],
            parent.as_os_str().as_bytes(),
            "parent {i} {raw:?}"
        );
        if let Some(leaf) = p.file_name().and_then(OsStr::to_str) {
            assert_eq!(status, 0, "publish {i} {raw:?}");
            assert_eq!(
                &raw[offsets[1] as usize..offsets[2] as usize],
                leaf.as_bytes(),
                "leaf {i} {raw:?}"
            );
        } else {
            assert_eq!(status, 2, "invalid {i} {raw:?}");
        }
    } else {
        assert_eq!(status, 1, "root {i} {raw:?}");
    }

    let prefix = match i % 4 {
        0 => &raw[..split],
        1 => rng
            .pick(&["/a", "/a/", "a", ".", "/a//b", "/a/./b", "/", ".."])
            .as_bytes(),
        2 => &raw[..(rng.next() as usize % (raw.len() + 1))],
        _ => tail.as_bytes(),
    };
    let covered = p.starts_with(path(prefix));
    assert_eq!(
        efs_protect(0, 1, 1, &raw, b"/x", prefix, b"/z").unwrap() != 0,
        covered,
        "spelling {i} {prefix:?} {raw:?}"
    );
    assert_eq!(
        efs_protect(0, 1, 1, b"/x", &raw, b"/z", prefix).unwrap() != 0,
        covered,
        "resolved {i} {prefix:?} {raw:?}"
    );
    assert_eq!(
        efs_replaceable(&raw, prefix, false, 0, 0, 0, 0).unwrap(),
        covered,
        "link {i} {prefix:?} {raw:?}"
    );

    let mut bytes = Vec::from(&b" \t"[..]);
    for _ in 0..rng.next() % 20 {
        bytes.push(rng.next() as u8);
    }
    bytes.extend_from_slice(
        rng.pick(&["\u{2002}", "\r\n", "a", "", "\u{85}"])
            .as_bytes(),
    );
    let mut dst = vec![0xa5; 3 * bytes.len()];
    let span = efs_argument(&bytes, &mut dst).unwrap();
    assert_ne!(span, u64::MAX, "argument {i} {bytes:?}");
    assert_eq!(
        &dst[span as u32 as usize..(span >> 32) as usize],
        super::stock::argument(Some(&bytes)).as_bytes(),
        "lossy {i} {bytes:?}"
    );
    let words: Vec<_> = bytes
        .chunks_exact(2)
        .map(|p| u16::from_le_bytes([p[0], p[1]]))
        .collect();
    let size = efs_win_decode(&bytes[..words.len() * 2], &mut dst).unwrap();
    match String::from_utf16(&words) {
        Ok(s) => {
            assert_ne!(size, u32::MAX, "utf16 {i} {words:?}");
            assert_eq!(&dst[..size as usize], s.as_bytes(), "utf16 {i} {words:?}");
        }
        Err(_) => assert_eq!(size, u32::MAX, "invalid utf16 {i} {words:?}"),
    }
}

// Exercise the audit populations with each insert and take checked.
// Height and bucket distribution are deterministic. Timings are descriptive.
pub fn growth() {
    for n in [2000usize, 4000, 8000, 16000] {
        let mut slots = vec![0u64; 6 + 3 * n];
        let start = Instant::now();
        for j in 0..n {
            let at = efs_locks(&mut slots, 0, b"").unwrap() as usize;
            assert_eq!(slots[at], (j + 1) as u64);
            assert_eq!(slots[at + 1], 0);
        }
        let insert = start.elapsed().as_nanos();
        let start = Instant::now();
        for j in 0..n {
            let id = (j * 1009) % n + 1;
            let at = efs_locks(&mut slots, 1, id.to_string().as_bytes()).unwrap();
            assert_eq!(at as usize, 6 + 3 * (id - 1));
        }
        let take = start.elapsed().as_nanos();
        assert_eq!(efs_lock_count(&slots).unwrap(), 0);
        for _ in 0..n {
            assert!(efs_locks(&mut slots, 0, b"").unwrap() >= 6);
        }
        let start = Instant::now();
        for _ in 0..n {
            assert!(efs_locks(&mut slots, 2, b"").unwrap() >= 6);
        }
        let drain = start.elapsed().as_nanos();
        assert_eq!(efs_lock_count(&slots).unwrap(), 0);
        let mut rows = vec![0; 3 + 7 * n];
        let mut text = vec![0; 16 * n];
        let start = Instant::now();
        for j in 0..n {
            let key = (j as u64).to_be_bytes();
            assert_eq!(
                efs_guard_insert(&mut rows, &mut text, b"music", &key).unwrap() as usize,
                3 + 7 * j
            );
        }
        let guard = start.elapsed().as_nanos();
        let height = rows[rows[2] as usize + 6];
        assert!((n.ilog2()..=2 * n.ilog2() + 1).contains(&height));
        for j in (0..n).rev() {
            assert_eq!(
                efs_guard_insert(&mut rows, &mut text, b"music", &(j as u64).to_be_bytes()).unwrap()
                    as usize,
                3 + 7 * j
            );
        }
        assert_eq!(rows[0] as usize, n);
        println!("growth {n} {insert} {take} {drain} {guard} {height}");
    }
}
