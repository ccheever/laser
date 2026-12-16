
#[test]
fn k_display_uses_current_field() {
    let mut f = Finding { line: String::new(), rule: Rule::Fence, report: Report::default() };
    assert_eq!(f.to_string(), "");
    f.line = "é\0β".into();
    assert_eq!(format!("{f}"), "é\0β");
}

#[test]
fn k_masks_wide_counts() {
    let m32 = masks(32);
    assert_eq!(m32.len(), 62);
    assert_eq!(m32[0], 1);
    assert_eq!(*m32.last().unwrap(), 0x8000_0000);
    assert_eq!(masks(33).len(), 61);
    // Shifts wrap: 2^32+1 sectors try all 32 shifts, as 33 do (kmutate, masks.lsrk).
    assert_eq!(masks((1usize << 32) + 1), masks(33));
    for n in [34usize, 35, 40, 63, 64, 255, 256] {
        let m = masks(n);
        assert!(!m.is_empty() && m.len() <= 104);
        assert!(m.windows(2).all(|w| w[0] < w[1]));
    }
}

// Expected values are what the original Rust crate returns for the same calls
// (rustc 1.100.1, release), printed by a probe linked to exact-store-faults.
fn k_paths(states: &crate::States) -> Vec<(Vec<(u32, Vec<u8>)>, String)> {
    states.images.iter().map(|(k, v)| (k.iter().map(|(&n, b)| (n, b.to_vec())).collect(), v.clone())).collect()
}

#[test]
fn k_large_bound_matches_rust() {
    for bound in [u32::MAX as usize, u32::MAX as usize + 1, usize::MAX] {
        for samples in [0usize, 1, 3] {
            let empty = Files::default().crash().states(0, bound, samples);
            assert!(empty.exhaustive);
            assert_eq!(empty.images.len(), 1);
            let mut files = Files::default();
            files.create(1).unwrap();
            exact_store_files::FileLayer::write(&mut files, 1, 0, b"a").unwrap();
            let one = files.crash().states(0, bound, samples);
            assert!(one.exhaustive);
            assert_eq!(k_paths(&one), vec![
                (vec![], "0:1,1:".to_string()),
                (vec![(1, vec![])], "-".to_string()),
                (vec![(1, vec![0])], "0:2".to_string()),
                (vec![(1, vec![97])], "0:1".to_string()),
            ]);
        }
    }
}

#[test]
fn k_resolve_trailing_comma_and_anchor_order() {
    let mut files = Files::default();
    files.create(1).unwrap();
    exact_store_files::FileLayer::flush(&mut files, 1).unwrap();
    exact_store_files::FileLayer::write(&mut files, 1, 0, b"A").unwrap();
    let crash = files.crash();
    assert!(crash.resolve("0:1,").is_none());
    assert!(crash.resolve("0:1").is_some());
    let big = crash.states(0, u32::MAX as usize + 1, 0);
    assert!(big.exhaustive);
    assert_eq!(k_paths(&big), vec![
        (vec![(1, vec![])], "-".to_string()),
        (vec![(1, vec![0])], "0:2".to_string()),
        (vec![(1, vec![65])], "0:1".to_string()),
    ]);

    let flushed = Files::default();
    flushed.create(1).unwrap();
    let mut flushed = flushed;
    exact_store_files::FileLayer::flush(&mut flushed, 1).unwrap();
    flushed.remove(1).unwrap();
    let st = flushed.crash().states(17, 0, 1);
    assert!(!st.exhaustive);
    assert_eq!(k_paths(&st), vec![(vec![], "0:".to_string()), (vec![(1, vec![])], "-".to_string())]);

    let unflushed = Files::default();
    unflushed.create(1).unwrap();
    unflushed.remove(1).unwrap();
    let st = unflushed.crash().states(17, 0, 1);
    assert!(!st.exhaustive);
    assert_eq!(k_paths(&st), vec![(vec![], "1:".to_string())]);
}

// MAX_FILE (16 MiB): the last byte can be written and a file truncated to it;
// one byte more is NoSpace (kmutate, disk.lsrk SF_FULL; oracle/limits.lsrk).
#[test]
fn k_file_limit_matches_rust() {
    use exact_store_files::{FileLayer, Refusal};
    let full = 16 * 1024 * 1024u64;
    let mut files = Files::default();
    files.create(1).unwrap();
    assert_eq!(FileLayer::write(&mut files, 1, full - 1, b"a"), Ok(()));
    assert_eq!(FileLayer::write(&mut files, 1, full - 1, b"ab"), Err(Refusal::NoSpace));
    assert_eq!(FileLayer::write(&mut files, 1, full, b"a"), Err(Refusal::NoSpace));
    assert_eq!(FileLayer::len(&mut files, 1), Ok(full));
    assert_eq!(FileLayer::truncate(&mut files, 1, full + 1), Err(Refusal::NoSpace));
    assert_eq!(FileLayer::truncate(&mut files, 1, 3), Ok(()));
    assert_eq!(FileLayer::truncate(&mut files, 1, full), Ok(()));
    assert_eq!(FileLayer::len(&mut files, 1), Ok(full));
}

// Malformed paths, empty writes, reads past 16 MiB, a NoSpace fault inside one
// sector and a flush of one of two files (driver_tests.lsrk holds the same).
#[test]
fn k_paths_and_disk_edges_match_rust() {
    use exact_store_files::{FileLayer, Refusal};
    let mut files = Files::default();
    files.create(1).unwrap();
    FileLayer::write(&mut files, 1, 0, b"a").unwrap();
    let crash = files.crash();
    for bad in ["", "5", ":1", "0:1\0", "0:1\u{0}0:1", "0", "-0:1", "0:"] {
        assert!(crash.resolve(bad).is_none(), "{bad:?}");
    }
    assert!(crash.resolve("+0:1").is_some());
    assert_eq!(FileLayer::write(&mut files, 1, 1 << 40, b""), Ok(()));
    assert_eq!(FileLayer::write(&mut files, 9, 1 << 40, b""), Err(Refusal::NotFound));
    let mut one = [0u8; 1];
    assert_eq!(FileLayer::read(&mut files, 1, (1 << 24) + 1, &mut one), Err(Refusal::ShortRead));
    let mut cut = Files::default();
    cut.create(1).unwrap();
    cut.fail_at(1, Refusal::NoSpace);
    assert_eq!(FileLayer::write(&mut cut, 1, 10, b"abc"), Err(Refusal::NoSpace));
    assert_eq!(FileLayer::len(&mut cut, 1), Ok(0));
    let mut two = Files::default();
    two.create(1).unwrap();
    two.create(2).unwrap();
    FileLayer::write(&mut two, 1, 0, b"a").unwrap();
    FileLayer::write(&mut two, 2, 0, b"b").unwrap();
    FileLayer::flush(&mut two, 1).unwrap();
    let st = two.crash().states(0, usize::MAX, 0);
    assert!(st.exhaustive);
    assert_eq!(k_paths(&st), vec![
        (vec![(1, vec![97])], "0:1,1:".to_string()),
        (vec![(1, vec![97]), (2, vec![])], "-".to_string()),
        (vec![(1, vec![97]), (2, vec![0])], "0:2".to_string()),
        (vec![(1, vec![97]), (2, vec![98])], "0:1".to_string()),
    ]);
}

// Crash::flipped keeps the ops and flips one bit of the base; a missing file,
// an offset past the end and bit 8 give none (driver_tests.lsrk test_sf_flipped).
#[test]
fn k_flipped_matches_rust() {
    use exact_store_files::FileLayer;
    let mut files = Files::default();
    files.create(1).unwrap();
    FileLayer::write(&mut files, 1, 0, b"A").unwrap();
    FileLayer::flush(&mut files, 1).unwrap();
    FileLayer::write(&mut files, 1, 0, b"B").unwrap();
    let crash = files.crash();
    let flipped = crash.flipped(1, 0, 1).unwrap();
    let base = flipped.resolve("-").unwrap();
    assert_eq!(base.iter().map(|(&n, b)| (n, b.to_vec())).collect::<Vec<_>>(), vec![(1, vec![67])]);
    assert_eq!(flipped.resolve("0:1").unwrap()[&1].as_slice(), b"B");
    for (file, at, bit) in [(2, 0, 1), (1, 1, 1), (1, u64::MAX, 0), (1, 0, 8)] {
        assert!(crash.flipped(file, at, bit).is_none(), "{file} {at} {bit}");
    }
}
