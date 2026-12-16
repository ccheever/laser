mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}
fn main() {
    let (mut seed, mut posted, mut drains, mut removed) = (0x90d0b8d2a55ce120u64, 0, 0, 0);
    let mut st = vec![0; 2];
    let mut want = Vec::new();
    for _ in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let node = seed % 16;
        let mut dst = vec![0; want.len()];
        if seed % 13 == 0 {
            let n = k::ah_cue_take(&mut st, &mut dst).unwrap();
            assert_eq!(n as usize, want.len());
            assert!(want.iter().map(|&(_, v)| v).eq(dst.into_iter()));
            want.clear();
            drains += 1;
        } else if seed % 5 == 1 {
            assert_eq!(
                k::ah_gestures_record(&mut st, 2, node, 0, &mut dst).unwrap(),
                0
            );
            let before = want.len();
            want.retain(|&(n, _)| n != node);
            removed += before - want.len();
        } else {
            let kind = (seed >> 32) as u32 % 4;
            let size = k::ah_event_space(st[0]).unwrap();
            assert_eq!(size, 5 + 3 * want.len() as u64);
            st.resize(size as usize, 0);
            assert!(k::ah_cue_post(&mut st, node, kind).unwrap());
            want.push((node, u64::from(kind)));
            posted += 1;
        }
        assert_eq!(st[0] as usize, want.len());
    }
    println!("1000000 {posted} {drains} {removed}");
}
