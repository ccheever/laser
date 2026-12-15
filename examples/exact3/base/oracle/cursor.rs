fn main() {
    let mut g = Seed(11);
    for i in 0..4096 {
        let mut dst = g.bytes(i % 33);
        let mut want = dst.clone();
        let mut state = [(i % 4) as u32, 0];
        let mut expected = state;
        for _ in 0..12 {
            let x = g.next();
            let n = (g.next() % 11) as usize;
            let op = g.next() % 4;
            let start = expected[0] as usize;
            if expected[1] == 0 {
                if op < 2 && !(1..=8).contains(&n) {
                    expected[1] = 2;
                } else if want.get(start..start + n).is_none() {
                    expected[1] = 1;
                } else {
                    expected[0] += n as u32;
                }
            }
            let ok = expected[1] == 0;
            match op {
                0 => {
                    let mut bytes = [0; 8];
                    if ok {
                        bytes[..n].copy_from_slice(&want[start..start + n]);
                    }
                    assert_eq!(
                        base_read_le(&dst, &mut state, n as u32).unwrap(),
                        u64::from_le_bytes(bytes)
                    );
                }
                1 => {
                    if ok {
                        want[start..start + n].copy_from_slice(&x.to_le_bytes()[..n]);
                    }
                    assert_eq!(
                        base_write_le(&mut dst, &mut state, x, n as u32).unwrap(),
                        ok
                    );
                }
                2 => {
                    let bytes = g.bytes(n);
                    if ok {
                        want[start..start + n].copy_from_slice(&bytes);
                    }
                    assert_eq!(base_append(&bytes, &mut dst, &mut state).unwrap(), ok);
                }
                _ => assert_eq!(
                    base_reserve(&mut state, dst.len() as u32, n as u32).unwrap(),
                    if ok { start as i64 } else { -1 }
                ),
            }
            assert_eq!(state, expected);
            assert_eq!(dst, want);
        }
    }
    assert_eq!(base_reserve(&mut [1], 1, 0).unwrap(), -1);
    println!("4096 sticky traces, 49152 byte operations");
}
