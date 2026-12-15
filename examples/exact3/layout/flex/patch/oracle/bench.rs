pub fn bench_patch(axis: u32) {
    use std::hint::black_box;
    let mut hash = 0u64;
    let cases = if axis == 0 {
        [0, 2, 4, 6, 10, 14, 176, 354]
    } else {
        [1, 3, 5, 177, 179, 265, 267, 355]
    };
    for case in cases {
        let n = patch_scene(black_box(case), 512);
        assert!(n != 0);
        hash = hash.wrapping_mul(37).wrapping_add(n);
    }
    black_box(hash);
    if std::env::args().nth(1).as_deref() == Some("check") {
        let mut all = 0u64;
        for case in 0..1760 {
            all = all.wrapping_mul(41).wrapping_add(patch_scene(case, 1));
        }
        println!("{hash} {all}");
    }
}
