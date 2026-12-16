// Exercise the three byte boundaries independently of parser completions.
include!(concat!(env!("TMPDIR"), "/abi/session.rs"));
use sha2::{Digest, Sha256};
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
fn main() {
    join_capacity();
    let mut state = 173_u32;
    let mut stats = [0u64; 7];
    let mut table = vec![0u64; 9 + 12 * 1024];
    let mut input = [0; 129];
    let mut path_table = [0u64; 21];
    let mut pool = [0u8; 130];
    let mut state_map = ffi::CliStore::default();
    let mut rows = [ffi::CliRange::default(); 32];
    let mut text = [0u8; 4096];
    let mut reference = std::collections::BTreeMap::<std::path::PathBuf, Vec<u8>>::new();
    let mut pairs = [0u64; 5];
    let mut entries = [0u64; 3];
    let mut good = 0;
    let mut bad = 0;
    for i in 0..1_000_000 {
        let len = if i < 256 { 1 } else { i % 130 };
        for b in &mut input[..len] {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            *b = (state >> 24) as u8;
            if i % 2 == 0 {
                *b &= 127
            }
        }
        if i < 256 {
            input[0] = i as u8;
        }
        if i % 13 == 1 && len >= 6 {
            input[..6].copy_from_slice("é🦀".as_bytes());
        }
        let src = &input[..len];
        let mut path = input;
        for b in &mut path[..len] {
            *b = match *b % 9 {
                0 | 1 | 2 => b'/',
                3 | 4 | 5 => b'.',
                6 => b'a',
                _ => *b,
            };
        }
        let (a, b) = path[..len].split_at((state as usize) % (len + 1));
        let expected = Path::new(OsStr::from_bytes(a)).cmp(Path::new(OsStr::from_bytes(b)));
        assert_eq!(
            ffi::cli_session_path_order(a, b).unwrap(),
            expected as i32,
            "{i} {a:?} {b:?}"
        );
        pairs[0] += 1;
        // One existing file key, then an arbitrary second lookup. Two
        // generation IDs can be equal only when Unix Path agrees.
        let mut ends = [0u32; 4];
        path_table[0] = 0;
        assert_eq!(
            ffi::cli_cache_path(&path_table, 1, true, a, &mut pool, &mut ends).unwrap(),
            0
        );
        path_table[0] = 1;
        assert_eq!(
            ffi::cli_cache_path(&path_table, 1, true, b, &mut pool, &mut ends).unwrap(),
            u32::from(!expected.is_eq())
        );
        pairs[1] += 1;
        let valid = std::str::from_utf8(src).is_ok();
        if i % 8 == 0 {
            reference.clear();
            assert!(ffi::cli_overlay_clear(&mut state_map).unwrap());
        }
        let before = state_map;
        let r = ffi::cli_overlay_put(&mut state_map, &mut rows, &mut text, a, b, src).unwrap();
        let pa = Path::new(OsStr::from_bytes(a));
        let pb = Path::new(OsStr::from_bytes(b));
        // Drive canonicalization and symlink_metadata failures without
        // making a million host calls. Rust computes the parent and leaf.
        let mut out = [0u8; 260];
        let mode = (i % 3) as u32;
        let phase = if mode == 2 { 1 } else { 2 };
        let request = ffi::cli_cx_key_step(mode, phase, 1, a, &[], &mut out).unwrap();
        if let Some(name) = pa.file_name() {
            let parent = pa.parent().unwrap();
            let parent = if mode != 2 && parent.as_os_str().is_empty() {
                Path::new(".")
            } else {
                parent
            };
            assert_eq!((request.status, request.value), (4, 3));
            assert_eq!(
                &out[..request.progress as usize],
                parent.as_os_str().as_bytes(),
                "parent {i} {a:?}"
            );
            let step = ffi::cli_cx_key_step(mode, if mode == 2 { 3 } else { 4 }, 0, a, b, &mut out)
                .unwrap();
            assert_eq!(step.status, 0);
            assert_eq!(
                &out[..step.progress as usize],
                pb.join(name).as_os_str().as_bytes(),
                "join {i}"
            );
        } else {
            assert_eq!(request.status, u32::from(mode == 1));
            if mode != 1 {
                assert_eq!(&out[..request.progress as usize], a);
            }
        }
        pairs[3] += 1;
        if valid {
            assert_eq!(r.status, 0, "overlay {i}");
            if pa != pb {
                reference.insert(pa.into(), src.into());
            }
            reference.insert(pb.into(), src.into());
        } else {
            assert_eq!(r.status, 3);
            assert_eq!(before, state_map);
        }
        assert_eq!(state_map.rows as usize, 2 * reference.len());
        for (pair, (name, data)) in rows.chunks_exact(2).zip(&reference) {
            assert_eq!(
                &text[pair[0].start as usize..pair[0].end as usize],
                name.as_os_str().as_bytes(),
                "key {i}"
            );
            assert_eq!(
                &text[pair[1].start as usize..pair[1].end as usize],
                data,
                "payload {i}"
            );
        }
        let hit = ffi::cli_overlay_get(&state_map, &rows, &text, a, b).unwrap();
        assert_eq!(
            (hit.start != u32::MAX).then(|| &text[hit.start as usize..hit.end as usize]),
            reference
                .get(pb)
                .or_else(|| reference.get(pa))
                .map(Vec::as_slice),
            "lookup {i}"
        );
        pairs[2] += 1;
        let mut frame_state = ffi::CliStore::default();
        let frame = ffi::cli_watch_begin(&mut frame_state).unwrap();
        let mut ids = [0; 2];
        let mut offsets = [0; 3];
        for p in [a, b] {
            assert_eq!(
                ffi::cli_watch_append(&mut frame_state, &mut ids, &mut offsets, &mut pool, p)
                    .unwrap()
                    .progress,
                1
            );
        }
        let n = ffi::cli_watch_end(&mut frame_state, frame, &mut ids, &offsets, &pool).unwrap();
        assert_eq!(n, if pa == pb { 1 } else { 2 });
        assert_eq!(ids[0], u32::from(pa > pb));
        pairs[4] += 1;
        if valid {
            good += 1
        } else {
            bad += 1
        }
        let digest = Sha256::digest(src);
        for kind in 0..3 {
            assert!(ffi::cli_session_cache_clear(&mut table).unwrap());
            let action = match kind {
                0 => ffi::cli_parse_unit(&mut stats, &mut table, 7, src),
                1 => ffi::cli_session_cache_parse_design(&mut stats, &mut table, src),
                _ => ffi::cli_intern_data_bytes(&mut stats, &mut table, 7, src),
            }
            .unwrap();
            assert_eq!(
                action,
                if valid { u32::MAX } else { u32::MAX - 1 },
                "{kind} {i} {src:?}"
            );
            assert_eq!(table[4], if kind == 1 { 0 } else { 7 });
            for (j, word) in digest.chunks_exact(8).enumerate() {
                assert_eq!(
                    table[j + 5],
                    u64::from_be_bytes(word.try_into().unwrap()),
                    "{kind} {i} {src:?}"
                );
            }
            if valid {
                assert_eq!(
                    ffi::cli_session_cache_complete(&mut stats, &mut table, true).unwrap(),
                    0
                );
            }
            assert_eq!(table[0], u64::from(valid));
            assert_eq!(table[3], 0);
            entries[kind] += 1;
        }
    }
    for i in 0..3 {
        assert_eq!(stats[i * 2 + 1], good + bad);
    }
    assert_eq!(stats[6], 3 * good);
    println!(
        "{{\"pairs\":{pairs:?},\"entries\":{entries:?},\"accepted\":{good},\"refused\":{bad}}}"
    );
}
// Native-only boundary. The system allocator supplies demand-zero pages.
// The join must return before copying any payload. Only the last byte of
// each prefix is read, so the virtual extent costs a single data page.
fn join_capacity() {
    let limit = u32::MAX as usize;
    let parent = vec![0u8; limit - 1];
    for (len, status, need) in [
        (limit - 3, 2, u32::MAX - 1),
        (limit - 2, 2, u32::MAX),
        (limit - 1, 7, 0),
    ] {
        let result = ffi::cli_cx_key_step(2, 3, 0, b"x", &parent[..len], &mut []).unwrap();
        assert_eq!((result.status, result.remaining), (status, need));
    }
}
