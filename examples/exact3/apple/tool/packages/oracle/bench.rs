include!("abi/packages.rs");
fn measure(arm: u8) -> (u128, usize, usize) {
    let start = Instant::now();
    let mut total = 0;
    let mut peak = 0;
    for i in 0..20000 {
        let flags = black_box((i & 7) as u8);
        let mut s = if arm == 2 { String::new() } else { String::with_capacity(2048) };
        if arm == 0 {
            let mut bytes = s.into_bytes();
            bytes.resize(2048, 0);
            let n = ffi::at_packages_pump(flags, &mut bytes).unwrap();
            assert!(n >= 0);
            bytes.truncate(n as usize);
            s = String::from_utf8(bytes).unwrap();
        } else {
            calls::pump(flags & 1 != 0, flags & 2 != 0, flags & 4 != 0, &mut s);
        }
        peak = peak.max(s.capacity());
        total += black_box(s).len();
    }
    (start.elapsed().as_nanos(), total, peak)
}
fn main() {
    for f in 0..8 {
        let mut bytes = [0;2048];
        let n = ffi::at_packages_pump(f, &mut bytes).unwrap();
        assert_eq!(&bytes[..n as usize], pump(f).as_bytes());
    }
    for round in 0..18 {
        let mut row = [(0,0,0);4];
        for j in 0..4 {
            let i = (j + round) % 4;
            row[i] = measure(i as u8);
        }
        assert!(row.iter().all(|x| x.1 == row[0].1));
        if round > 0 { println!("{row:?}"); }
    }
}
