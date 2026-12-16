mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}
fn main() {
    let mut seed = 0x5c31f234u32;
    let (mut hits, mut misses, mut stale, mut failures) = (0, 0, 0, 0);
    for step in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let mut key = [0; 160];
        let n = (seed >> 26) as usize;
        let size = 32 + n + 14 * ((seed >> 20) as usize % 4);
        key[24..28].copy_from_slice(&seed.to_le_bytes());
        key[28..32].copy_from_slice(&(n as u32).to_le_bytes());
        let mut state = [33; 6];
        let style = seed % 2;
        assert_eq!(
            k::ah_measure_start(&mut state, style, &key[..size]).unwrap(),
            1
        );
        assert_eq!(state, [1, style, seed, 32 + n as u32, size as u32, 0]);
        if seed % 3 == 0 {
            assert_eq!(k::ah_measure_continue(&mut state, 1, 1, 0).unwrap(), 4);
            hits += 1;
            continue;
        }
        misses += 1;
        assert_eq!(k::ah_measure_continue(&mut state, 1, 0, 0).unwrap(), 2);
        if step % 5 == 1 {
            let before = state;
            assert_eq!(k::ah_measure_continue(&mut state, 3, 1, 0).unwrap(), 0);
            assert_eq!(state, before);
            stale += 1;
        }
        let used = if seed % 11 == 1 { u32::MAX - 5 } else { seed };
        let response = k::ah_measure_continue(&mut state, 2, 1, used).unwrap();
        if let Some(capacity) = used.checked_add(size as u32) {
            assert_eq!(response, 3);
            assert_eq!(state[5], capacity);
            let accepted = seed % 7 != 4;
            assert_eq!(
                k::ah_measure_continue(&mut state, 3, accepted as i32, 0).unwrap(),
                if accepted { 4 } else { 0 }
            );
            if !accepted {
                failures += 1
            }
        } else {
            assert_eq!(response, 0);
            failures += 1;
        }
    }
    println!("1000000 {hits} {misses} {stale} {failures}");
}
