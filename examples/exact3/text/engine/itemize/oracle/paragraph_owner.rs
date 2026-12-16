#[path = "binding.rs"]
mod binding;

fn new() -> binding::host::Session {
    let mut store = binding::host::Session::new(1).unwrap();
    store.create(0).unwrap();
    store
}

fn main() {
    let mut x = new();
    for n in [0u32, 1, 255, 256, 257, 511, 512, 513, u32::MAX] {
        assert_eq!(
            x.visits(0, n, 33).unwrap(),
            u64::from(n).div_ceil(256).max(1) * 3
        );
        assert_eq!(x.charge(0, 255, false, n).unwrap(), 255);
        let all = u64::from(n) + 1;
        assert_eq!(
            x.charge(0, 1, true, n).unwrap(),
            (all % 256) as u32 + if all >= 256 { 256 } else { 0 }
        );
        if all >= 256 {
            assert_eq!(x.charge(0, 0, true, n).unwrap(), (all % 256) as u32);
        }
    }
    let mut dst = [0; 9];
    assert!(!x.project(0, 0, 0, &mut dst).unwrap());
    assert!(x.copy_contexts(0, &mut []).unwrap());
    assert!(!x.copy_contexts(0, &mut [0]).unwrap());
    for (i, (tag, kind)) in [
        (0u32, 0),
        (1, 5),
        (2, 6),
        (3, 7),
        (4, 3),
        (5, 3),
        (6, 8),
        (7, 4),
        (8, 4),
    ]
    .into_iter()
    .enumerate()
    {
        let i = u32::try_from(i).unwrap();
        let data = [42, 7, u32::MAX, 0, 0, i, tag.saturating_sub(7)];
        let word = (tag << 24) | 65;
        assert!(x
            .cell(
                0,
                i,
                i + 1,
                word,
                20,
                10,
                101,
                0,
                1,
                126,
                if tag >= 7 { &data } else { &[] }
            )
            .unwrap());
        assert!(x.project(0, i, 1, &mut dst).unwrap());
        assert_eq!(
            dst,
            [
                i,
                word,
                126,
                101,
                65,
                i + 1,
                kind,
                u32::from(matches!(tag, 4 | 5 | 8)),
                if tag >= 7 { 42 } else { u32::MAX }
            ]
        );
    }
    assert!(!x.project(0, 0, 2, &mut dst).unwrap());
    assert!(!x.project(0, 0, 1, &mut dst[..8]).unwrap());
    assert!(!x.project(0, 9, 1, &mut dst).unwrap());
    assert!(x.marker(0, 2, 0, 0, 9).unwrap());
    assert!(!x.marker(0, 3, 0, 0, 9).unwrap());
    assert!(!x.marker(0, 1, 1, 42, 0).unwrap());
    assert!(x.marker(0, 1, 1, 42, 9).unwrap());
    assert!(x.marker(0, 1, 2, 43, 9).unwrap());
    assert!(!x.marker(0, 2, 1, 43, 9).unwrap());
    assert!(!x.marker(0, 1, 0, 43, 9).unwrap());
    assert!(x.marker(0, 2, 4, 0, 9).unwrap());
    assert!(!x.copy_contexts(0, &mut dst[..4]).unwrap());
    assert!(x.marker(0, 0, 9, 0, 9).unwrap());
    assert!(!x.copy_contexts(0, &mut dst[..8]).unwrap());
    assert!(x.copy_contexts(0, &mut dst).unwrap());
    assert_eq!(dst, [u32::MAX, 0, 1, 1, 0, 0, 0, 0, 0]);
    assert!(!x.boundaries(0, 0, &mut dst[..4]).unwrap());
    assert!(!x.boundaries(0, 2, &mut dst).unwrap());
    assert!(x.boundaries(0, 1, &mut dst[..5]).unwrap());
    assert_eq!(dst[..5], [0, 2, 4, 1, 43]);
    assert!(x.boundaries(0, 0, &mut dst).unwrap());
    assert_eq!(dst[..5], [u32::MAX, 1, 9, 0, 42]);
    assert!(!x.request(0, u32::MAX).unwrap());
    assert!(!x.receipt(0, 0, 2).unwrap());
    assert!(x.request(0, 0).unwrap());
    assert!(!x.request(0, 1).unwrap());
    assert!(!x.receipt(0, 1, 0).unwrap());
    assert!(!x.publish_runs(0, 0).unwrap());
    assert!(x.receipt(0, 0, 2).unwrap());
    assert!(!x.receipt(0, 0, 2).unwrap());
    assert!(x.request(0, 2).unwrap());
    assert!(x.abandon(0).unwrap());
    assert!(!x.abandon(0).unwrap());
    assert!(!x.receipt(0, 2, 2).unwrap());
    assert!(!x.append_run(0, 1, 1, 0, 0, 0, 0, 0).unwrap());
    assert!(!x.append_run(0, 1, 2, 127, 0, 0, 0, 0).unwrap());
    assert!(x.append_run(0, 1, 3, 126, 7, 9, 15, 2).unwrap());
    assert!(!x.append_run(0, 2, 4, 1, 7, 10, 16, 2).unwrap());
    assert!(x.append_run(0, 3, 5, 1, 7, 10, 16, 2).unwrap());
    assert!(!x.run_at(0, 1, &mut dst).unwrap());
    assert!(!x.publish_runs(0, 1).unwrap());
    assert!(x.publish_runs(0, 2).unwrap());
    assert!(!x.publish_runs(0, 2).unwrap());
    assert!(!x.append_run(0, 5, 6, 1, 7, 10, 16, 2).unwrap());
    assert!(!x.cell(0, 9, 10, 65, 0, 0, 0, 0, 0, 1, &[]).unwrap());
    assert!(!x.marker(0, 0, 9, 0, 9).unwrap());
    assert!(!x.request(0, 1).unwrap());
    assert!(!x.run_at(0, 1, &mut dst[..6]).unwrap());
    assert!(x.run_at(0, 2, &mut dst[..7]).unwrap());
    assert_eq!(dst[..7], [1, 3, 126, 7, 9, 15, 2]);
    assert!(x.run_at(0, 3, &mut dst).unwrap());
    assert_eq!(dst[..7], [3, 5, 1, 7, 10, 16, 2]);
    for i in [0, 5, u64::MAX] {
        assert!(!x.run_at(0, i, &mut dst).unwrap());
    }
    assert!(!new()
        .cell(0, 0, 1, 8 << 24, 0, 1, 0, 0, 0, 0, &[0; 7])
        .unwrap());
    assert!(!new()
        .cell(0, 0, 1, 7 << 24, 0, 1, 0, 0, 0, 0, &[0; 6])
        .unwrap());
    assert!(!new().cell(0, 0, 1, 65, 0, 1, 0, 0, 0, 127, &[]).unwrap());
    assert!(!new().cell(0, 1, 2, 65, 0, 1, 0, 0, 0, 1, &[]).unwrap());
    assert!(!new().cell(0, 0, 5, 65, 0, 1, 0, 0, 0, 1, &[]).unwrap());
    assert!(!new()
        .cell(0, 0, 1, (6 << 24) | 0xd800, 0, 1, 0, 0, 0, 1, &[])
        .unwrap());
    for word in [0xd800, 0x110000, 9 << 24, 0x200000] {
        assert!(!new().cell(0, 0, 1, word, 0, 1, 0, 0, 0, 1, &[]).unwrap());
    }
    let mut y = new();
    assert!(y.cell(0, 0, 1, 65, 0, 1, 0, 0, 0, 256, &[]).unwrap());
    assert!(y.project(0, 0, 1, &mut dst).unwrap());
    assert_eq!(dst[2], 1);
    assert!(!y.cell(0, 1, 2, 65, 0, 1, 0, 0, 0, 1, &[]).unwrap());
    println!("paragraph ok");
}
