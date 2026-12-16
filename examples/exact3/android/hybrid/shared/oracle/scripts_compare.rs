mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}
fn main() {
    let (mut seed, mut retained, mut rejected, mut empty) = (0x18202dbe22be1150u64, 0, 0, 0);
    for _ in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let size = seed as usize % 17;
        let ids = std::array::from_fn::<_, 16, _>(|i| seed.rotate_left(i as u32));
        let admitted = std::array::from_fn::<_, 16, _>(|i| ((seed >> i) & 1) as u8);
        let mut dst = [0; 16];
        let n = k::ah_script_prune(&ids, &admitted[..size], &mut dst).unwrap() as usize;
        assert!(ids
            .iter()
            .zip(&admitted[..size])
            .filter_map(|(id, &live)| (live == 0).then_some(id))
            .eq(dst[..n].iter()));
        retained += size - n;
        rejected += n;
        if size == 0 {
            empty += 1
        }
    }
    println!("1000000 {retained} {rejected} {empty}");
}
