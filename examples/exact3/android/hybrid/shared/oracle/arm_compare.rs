mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}

fn main() {
    let (mut seed, mut missing, mut stale, mut released, mut nan) =
        (0x6a8bb729ac1d4831u64, 0, 0, 0, 0);
    let mut bank = [0; 5];
    for _ in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let present = seed % 13 != 0;
        let id = seed;
        let now = seed.rotate_left(21);
        let due = seed.rotate_left(45);
        let tolerance = seed.rotate_left(33);
        let mut dst = [0; 4];
        assert!(k::ah_alarm_stage(&mut bank, present, id, now, due, tolerance).unwrap());
        assert_eq!(k::ah_alarm_read(&bank, &mut dst).unwrap(), present);
        if !present {
            missing += 1;
            assert!(!k::ah_alarm_post(&mut bank, id, &mut dst).unwrap());
            continue;
        }
        assert_eq!(dst[0], id);
        for (want, got) in [(now, dst[1]), (due, dst[2])] {
            if f64::from_bits(want).is_nan() {
                assert!(f64::from_bits(got).is_nan());
                nan += 1;
            } else {
                assert_eq!(got, want);
            }
        }
        if seed % 3 == 0 {
            let before = bank;
            assert!(!k::ah_alarm_post(&mut bank, id ^ 1, &mut dst).unwrap());
            assert_eq!(bank, before);
            stale += 1;
        }
        let clear = seed % 7 == 2;
        assert_eq!(
            k::ah_alarm_release(&mut bank, u64::from(!clear)).unwrap(),
            clear
        );
        assert_eq!(k::ah_alarm_post(&mut bank, id, &mut dst).unwrap(), !clear);
        if clear {
            released += 1;
        } else {
            assert_eq!(dst, [id, now, due, tolerance]);
        }
        assert!(!k::ah_alarm_post(&mut bank, id, &mut dst).unwrap());
    }
    println!("1000000 {missing} {stale} {released} {nan}");
}
