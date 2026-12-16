mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}

fn main() {
    let (mut seed, mut short, mut clears, mut rejected) = (0x45736b7369a17u64, 0, 0, 0);
    let mut bank = Vec::new();
    let mut st = [0];
    for _ in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let n = (seed % 19) as usize;
        let keys: Vec<_> = (0..n).map(|i| seed.rotate_left((i % 5) as u32)).collect();
        if n == 0 {
            clears += 1;
        }
        if n > bank.len() {
            let before = (st, bank.clone());
            assert_eq!(
                k::ah_popped_publish(&mut st, &mut bank, &keys).unwrap(),
                n as u64
            );
            assert_eq!((st, &bank), (before.0, &before.1));
            bank.resize(n, 0);
            short += 1;
        }
        assert_eq!(k::ah_popped_publish(&mut st, &mut bank, &keys).unwrap(), 0);
        assert_eq!(st[0], n as u32);
        assert_eq!(&bank[..n], keys.as_slice());
        let start = (seed >> 32) as u32 % 21;
        let left = k::ah_popped_view(st[0], bank.len() as u32, start).unwrap();
        if start > st[0] {
            rejected += 1;
            assert_eq!(left, u64::MAX);
        } else {
            assert_eq!(left, n as u64 - start as u64);
        }
    }
    println!("1000000 {short} {clears} {rejected}");
}
