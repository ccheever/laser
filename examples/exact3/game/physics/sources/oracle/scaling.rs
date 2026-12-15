// Sizes and input order from the independent audit. Check every result.
// Wall clock is evidence, never a machine-dependent pass threshold.
use super::bridge;
use std::time::Instant;

pub fn scaling() {
    for n in [200usize, 1_000, 4_000, 16_000] {
        let keys: Vec<_> = (0..n as u64).rev().collect();
        let mut ids: Vec<_> = (0..n as u32).rev().collect();
        let mut pairs: Vec<_> = keys.iter().flat_map(|&i| [i, i + 1]).collect();
        let mut order = vec![0; n];
        let mut swaps = vec![0; n];
        let t = Instant::now();
        assert_eq!(bridge::ps_order(&keys, &mut order).unwrap() as usize, n);
        let sort = t.elapsed();
        assert_eq!(order, ids);
        let t = Instant::now();
        assert_eq!(
            bridge::ps_pair_swaps(&mut pairs, &mut swaps).unwrap() as usize,
            n
        );
        let pair = t.elapsed();
        assert_eq!(swaps, ids);
        assert!(pairs
            .chunks_exact(2)
            .enumerate()
            .all(|(i, r)| r == [i as u64, i as u64 + 1]));
        let t = Instant::now();
        assert_eq!(bridge::ps_unique(&mut ids).unwrap() as usize, n);
        let unique = t.elapsed();
        assert!(ids.iter().copied().eq(0..n as u32));
        let mut added = vec![0u64; 5 * n];
        let mut state = [0u64; 7];
        let mut table = vec![0u32; (2 * n + 1).next_power_of_two()];
        let t = Instant::now();
        for i in 0..n as u64 {
            assert_eq!(
                bridge::ps_intern(
                    &[],
                    &[i, 0, 0],
                    0xfffffffd,
                    &mut added,
                    &mut state,
                    &mut table
                )
                .unwrap(),
                i
            );
        }
        let intern = t.elapsed();
        let mut parts = vec![0u64; 19 * n];
        let mut tmp = vec![0u32; 2 * n];
        for (i, r) in parts.chunks_exact_mut(19).enumerate() {
            added[i * 5 + 4] = 1;
            r[1] = i as u64 + 1;
            r[2] = i as u64;
            r[4] = i as u64;
            for j in [9, 12, 15, 18] {
                r[j] = 1 << 32;
            }
        }
        let t = Instant::now();
        assert!(bridge::ps_valid(0, &added, &[], &parts, &mut tmp).unwrap());
        let valid = t.elapsed();
        parts[4] = n as u64;
        assert!(!bridge::ps_valid(0, &added, &[], &parts, &mut tmp).unwrap());
        assert_eq!(bridge::ps_first(&ids, n as u32).unwrap() as usize, n);
        assert_eq!(bridge::ps_pair_index(&pairs, 0, 2).unwrap() as usize, n);
        println!(
            "scaling_ns {n} {} {} {} {} {}",
            sort.as_nanos(),
            pair.as_nanos(),
            unique.as_nanos(),
            intern.as_nanos(),
            valid.as_nanos()
        );
    }
}
