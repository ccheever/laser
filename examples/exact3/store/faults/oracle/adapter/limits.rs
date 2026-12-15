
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
