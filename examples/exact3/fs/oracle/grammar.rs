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

    let mut parts = [0; 3];
    let kind = efs_host_parts(&raw, &mut parts).unwrap();
    let expected = match (p.parent(), p.file_name()) {
        (None, _) => 0,
        (_, None) => 1,
        (_, Some(name)) if name.to_str().is_none() => 2,
        _ => 3,
    };
    assert_eq!(kind, expected, "parts {i} {raw:?}");
    if let Some(leaf) = p.file_name() {
        assert_eq!(
            &raw[parts[1] as usize..parts[2] as usize],
            leaf.as_bytes(),
            "parts leaf {i} {raw:?}"
        );
    }
    let mut actual = vec![0; raw.len() + 10];
    let n = efs_realized(b"/base", &raw, &mut actual).unwrap();
    let mut wanted = Path::new("/base").to_path_buf();
    for part in p.components() {
        use std::path::Component::*;
        if let Normal(_) | ParentDir = part {
            wanted.push(part)
        }
    }
    assert_eq!(
        &actual[..n as usize],
        wanted.as_os_str().as_bytes(),
        "realized {i} {raw:?}"
    );
    let root = ["", "app:", "win:C", "doc:"][i % 4];
    let text = format!("{root}{tail}");
    let ends = [root.len() as u32, text.len() as u32];
    let n = efs_grant_spelling(text.as_bytes(), &ends, &mut actual).unwrap();
    let head = if root == "win:C" { "C:" } else { root };
    assert_eq!(
        &actual[..n as usize],
        format!("{head}/{tail}").as_bytes(),
        "grant {i} {text:?}"
    );
    assert_eq!(
        efs_sqlite_app(text.as_bytes()).unwrap(),
        text.starts_with("app:"),
        "sqlite {i} {text:?}"
    );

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
    for trim in [false, true] {
        let mut state = [0; 2];
        let mut pending = &bytes[..];
        let mut decoded = Vec::new();
        while !pending.is_empty() {
            let at = pending.len().min(i % 7 + 1);
            let part = &pending[..pending.len().min(at + 3)];
            let window = efs_decode_part(part, at as u32, trim, &mut state, &mut dst).unwrap();
            assert!(
                window != u64::MAX && window >> 32 != 0,
                "window {i} {bytes:?}"
            );
            decoded.extend_from_slice(&dst[..window as u32 as usize]);
            pending = &pending[(window >> 32) as usize..];
        }
        decoded.truncate(state[1] as usize);
        let reference = String::from_utf8_lossy(&bytes);
        let expected = if trim {
            reference.trim()
        } else {
            reference.as_ref()
        };
        assert_eq!(&decoded, expected.as_bytes(), "window {i} {bytes:?} {trim}");
    }
    let mut compact = [0; 21];
    let mut state = [0; 2];
    let mut pending = &bytes[..];
    let mut ok = true;
    while !pending.is_empty() {
        let at = pending.len().min(i % 7 + 1);
        let part = &pending[..pending.len().min(at + 3)];
        let len = efs_decimal_part(part, at as u32, &mut state, &mut compact).unwrap();
        if len == u32::MAX {
            ok = false;
            break;
        }
        assert!(len > 0, "decimal {i} {bytes:?}");
        pending = &pending[len as usize..];
    }
    let digits = if ok {
        &compact[..state[0] as usize]
    } else {
        &[]
    };
    let argument = super::stock::argument(Some(&bytes));
    assert_eq!(
        efs_timeout(digits).unwrap(),
        argument.parse::<u64>().unwrap_or(0).min(600000),
        "decimal {i} {bytes:?}"
    );
    assert_eq!(
        efs_access_mode(digits).unwrap(),
        argument
            .parse::<i32>()
            .map(|n| n as u32 as u64)
            .unwrap_or(u64::MAX),
        "decimal {i} {bytes:?}"
    );
    let mut upper = bytes.clone();
    assert_eq!(efs_digest_part(&mut upper).unwrap() as usize, bytes.len());
    assert_eq!(
        upper,
        bytes.to_ascii_uppercase(),
        "digest part {i} {bytes:?}"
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
        // Recreate the tree in descending order. Reinserting an existing
        // key only exercises lookup and cannot trigger a rotation.
        rows.fill(0);
        text.fill(0);
        for j in (0..n).rev() {
            let key = (j as u64).to_be_bytes();
            assert_eq!(
                efs_guard_insert(&mut rows, &mut text, b"music", &key).unwrap() as usize,
                3 + 7 * (n - 1 - j)
            );
        }
        let descending = rows[rows[2] as usize + 6];
        assert_eq!(descending, height);
        for at in (3..rows.len()).step_by(7) {
            let child_height = |slot: u32| {
                if slot == 0 {
                    0
                } else {
                    rows[slot as usize + 6]
                }
            };
            let left = child_height(rows[at + 4]);
            let right = child_height(rows[at + 5]);
            assert!(left.abs_diff(right) <= 1, "unbalanced row {at} at size {n}");
            assert_eq!(rows[at + 6], 1 + left.max(right));
        }
        println!("descending {n} {descending}");
    }
}
