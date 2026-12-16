mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}
fn main() {
    let (mut seed, mut accepted, mut seeded, mut named) = (0xede86510dc567cafu64, 0, 0, 0);
    for _ in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let height = seed & 1 != 0;
        let valid = seed & 2 != 0;
        let registered = seed & 4 != 0;
        let id = if seed & 8 != 0 {
            (seed >> 32) as u32
        } else {
            0
        };
        let mut st = [9; 4];
        let mut op = k::ah_registration_start(&mut st, height).unwrap();
        if height {
            assert_eq!(op, 1);
            op = k::ah_registration_reply(&mut st, valid as u32).unwrap();
            if !valid {
                assert_eq!(op, 0);
                continue;
            }
        }
        for i in 0..4 {
            assert_eq!(op, 2);
            assert_eq!(st[1], i);
            let present = seed & (16 << i) != 0;
            op = k::ah_registration_reply(&mut st, present as u32).unwrap();
            if !present {
                assert_eq!(op, 3);
                assert_eq!(k::ah_registration_value(i).unwrap(), i % 2);
                seeded += 1;
                op = k::ah_registration_reply(&mut st, 0).unwrap();
            }
        }
        assert_eq!(op, 4);
        op = k::ah_registration_reply(&mut st, 0).unwrap();
        assert_eq!(op, if height { 5 } else { 6 });
        op = k::ah_registration_reply(&mut st, registered as u32).unwrap();
        if registered {
            assert_eq!(op, 7);
            op = k::ah_registration_reply(&mut st, id).unwrap();
            if id != 0 && height {
                assert_eq!(op, 8);
                op = k::ah_registration_reply(&mut st, 0).unwrap();
                named += 1;
            }
        }
        if registered && id != 0 {
            accepted += 1;
            assert_eq!(op, 9);
            assert_eq!(st[3], id);
        } else {
            assert_eq!(op, 0)
        }
    }
    println!("1000000 {accepted} {seeded} {named}");
}
