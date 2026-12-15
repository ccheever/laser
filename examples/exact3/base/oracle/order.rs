macro_rules! check {
    ($keys:expr,$sort:expr,$lower:expr,$key:expr) => {{
        let keys = $keys;
        let n = keys.len();
        let mut p = vec![u32::MAX; n + 1];
        if n > 0 {
            assert!(!($sort)(&keys, &mut p[..n - 1]).unwrap());
            assert!(p.iter().all(|&x| x == u32::MAX));
        }
        let mut expected: Vec<_> = (0..n as u32).collect();
        expected.sort_by_key(|&j| keys[j as usize]);
        assert!(($sort)(&keys, &mut p).unwrap());
        assert_eq!(&p[..n], expected);
        assert_eq!(p[n], u32::MAX);
        for key in [$key, 0, keys.first().copied().unwrap_or_default()] {
            assert_eq!(
                ($lower)(&keys, &p, key).unwrap(),
                expected.partition_point(|&j| keys[j as usize] < key) as i64
            );
        }
    }};
}
fn main() {
    let mut g = Seed(0x439ee4);
    for i in 0..1000 {
        let mut v: Vec<_> = (0..i % 301)
            .map(|_| if i % 2 == 0 { g.next() % 11 } else { g.next() })
            .collect();
        if v.len() > 3 {
            v[..3].copy_from_slice(&[u64::MAX, 1 << 63, 0]);
        }
        check!(
            v.iter().map(|&x| x as u32).collect::<Vec<_>>(),
            base_sort32,
            base_lower32,
            g.next() as u32
        );
        let signed: Vec<_> = v.iter().map(|&x| x as i64).collect();
        check!(
            signed,
            |_: &[i64], p| base_sort_signed(&v, p),
            |_: &[i64], p, x| base_lower_signed(&v, p, x),
            g.next() as i64
        );
        check!(&v, base_sort64, base_lower64, g.next());
    }
    println!("3000 permutations, 9000 searches");
    let keys: Vec<_> = (0..256).map(|_| g.next() % 31).collect();
    let mut p = [0; 256];
    let mut r = [0; 256];
    bench(
        "perm256",
        1000,
        || {
            assert!(base_sort64(bb(&keys), &mut p).unwrap());
            bb(&p);
            p[42]
        },
        || {
            let a = bb(&keys);
            for (i, v) in r.iter_mut().enumerate() {
                *v = i as u32;
            }
            r.sort_by_key(|&j| a[j as usize]);
            bb(&r);
            r[42]
        },
    );
}
