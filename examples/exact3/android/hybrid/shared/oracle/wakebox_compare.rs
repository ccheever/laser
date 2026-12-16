mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}
fn main() {
    let (mut seed, mut created, mut cleared, mut methods) = (0x943411fabe1bcdeeu64, 0, 0, 0);
    for _ in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let mut op = k::ah_waker_begin(seed % 29 != 0).unwrap();
        if seed % 29 == 0 {
            assert_eq!(op, 0);
            continue;
        }
        assert_eq!(op, 1);
        op = k::ah_waker_next(op, seed % 13 != 0).unwrap();
        if seed % 13 == 0 {
            assert_eq!(op, 0);
            continue;
        }
        for stage in 1..=3 {
            let at = stage << 8;
            let bits = seed >> (stage * 4);
            let good = bits & 1 != 0;
            let exception = bits & 2 != 0;
            let second = bits & 4 != 0;
            if stage == 2 {
                methods += 1;
                assert_eq!(op, 519);
                op = k::ah_waker_next(op, true).unwrap();
            }
            assert_eq!(op, at + [0, 2, 8, 9][stage as usize]);
            op = k::ah_waker_next(op, good).unwrap();
            if good {
                assert_eq!(op, at + 3);
                op = k::ah_waker_next(op, exception).unwrap()
            }
            if !good || exception {
                assert_eq!(op, at + 4);
                op = k::ah_waker_next(op, second).unwrap();
                if second {
                    cleared += 1;
                    assert_eq!(op, at + 5);
                    op = k::ah_waker_next(op, true).unwrap();
                }
                if stage == 1 {
                    assert_eq!(op, 262);
                    op = k::ah_waker_next(op, true).unwrap()
                }
                assert_eq!(op, 0);
                break;
            }
        }
        if op != 0 {
            assert_eq!(op, 778);
            created += 1
        }
    }
    println!("1000000 {created} {cleared} {methods}");
}
