extern crate self as gd_native;
pub mod baselines {
    include!("baselines.rs");
}
include!("distances.rs");

fn main() {
    let mut maps: [Distances; 4] = Default::default();
    let mut checks = 0;
    for (i, map) in maps.iter_mut().enumerate() {
        let mut expected = std::collections::BTreeMap::<usize, i64>::new();
        for (key, value) in [
            (4095, -42),
            (0, 0),
            (0, -1),
            (7, i64::MIN),
            (4094, i64::MAX),
        ] {
            map.insert(key, value);
            let old = expected.entry(key).or_insert(value);
            *old = (*old).max(value);
            assert_eq!(map.get(&key), Some(*old), "baseline mismatch");
            checks += 1;
        }
        map.insert(33, i as i64);
        expected.insert(33, i as i64);
        let mut seed = 89 + i as u64;
        for _ in 0..2048 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let key = ((seed >> 32) as usize) & 4095;
            if key == 33 {
                continue;
            }
            let value = seed as i64;
            map.insert(key, value);
            let old = expected.entry(key).or_insert(value);
            *old = (*old).max(value);
        }
        for key in 0..4096 {
            assert_eq!(
                map.get(&key),
                expected.get(&key).copied(),
                "baseline mismatch"
            );
            checks += 1;
        }
        let mut slot = map.0.borrow_mut();
        let s = slot.as_mut().unwrap();
        let mut dst = [9];
        for key in [4096, 1_u64 << 32, u64::MAX] {
            assert!(!s.insert(0, key, 67).unwrap());
            assert_eq!(s.lookup(0, key, &mut dst).unwrap(), 0);
        }
        assert_eq!(s.lookup(0, 33, &mut []).unwrap(), 0);
        assert_eq!(dst[0], 9);
    }
    for (i, map) in maps.iter_mut().enumerate() {
        assert_eq!(map.get(&33), Some(i as i64), "baseline mismatch");
        map.clear();
        assert_eq!(map.get(&33), None, "baseline mismatch");
        map.insert(33, -91);
        assert_eq!(map.get(&33), Some(-91), "baseline mismatch");
        checks += 3;
    }
    println!("baseline replies {checks}");
}
