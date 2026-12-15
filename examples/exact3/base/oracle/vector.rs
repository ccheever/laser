fn replay<T: Copy>(src: &[T], ops: &[u64], dst: &mut [T], trace: &mut [u64]) -> i64 {
    if trace.len() < ops.len() {
        return -1;
    }
    let mut v = Vec::new();
    for (i, &op) in ops.iter().enumerate() {
        let start = op as u32 as usize;
        let n = (op >> 32) as usize;
        let mut code = 0;
        match n {
            0 => v.truncate(start),
            0xffffffff => {
                if v.pop().is_none() {
                    code = 1;
                }
            }
            _ if start + n > src.len() => code = 2,
            _ if v.len() + n > dst.len() => code = 3,
            _ => v.extend_from_slice(&src[start..start + n]),
        }
        trace[i] = (code << 32) | v.len() as u64;
    }
    dst[..v.len()].copy_from_slice(&v);
    v.len() as i64
}
fn main() {
    let mut g = Seed(0x98457537);
    let b = g.bytes(4096);
    let src: Vec<[u64; 2]> = (0..4096).map(|_| [g.next(), g.next()]).collect();
    for i in 0..500 {
        let cap = [0, 1, 5, 65, 1025, 4096][i % 6];
        let mut ops = vec![4096 << 32, 0, 65 << 32, 0xffffffff00000000];
        for _ in 0..60 {
            ops.push(match g.next() % 6 {
                0 => g.next() % 50,
                1 => 0xffffffff00000000,
                2 => u32::MAX as u64 | (5 << 32),
                _ => (g.next() % 2000) | ((1 + g.next() % 29) << 32),
            });
        }
        let mut trace = [0; 64];
        let mut expected = [0; 64];
        let mut a = vec![42; cap];
        let mut z = a.clone();
        assert_eq!(
            base_bytes(&b, &ops, &mut a, &mut trace).unwrap(),
            replay(&b, &ops, &mut z, &mut expected)
        );
        assert_eq!(trace, expected);
        assert_eq!(a, z);
        let mut a = vec![[1, 2]; cap];
        let mut z = a.clone();
        trace.fill(u64::MAX);
        assert_eq!(
            base_records(src.as_flattened(), &ops, a.as_flattened_mut(), &mut trace).unwrap(),
            replay(&src, &ops, &mut z, &mut expected)
        );
        assert_eq!(trace, expected);
        assert_eq!(a, z);
        assert_eq!(base_bytes(&b, &ops, &mut [], &mut []).unwrap(), -1);
    }
    println!("1000 batches, 64000 commands");
    let mut d = [0; 4096];
    let mut r = d;
    let mut t = [0; 1];
    let mut u = t;
    bench(
        "extend4096",
        2000,
        || {
            let n = base_bytes(bb(&b), &[4096 << 32], &mut d, &mut t).unwrap();
            bb((&d, &t));
            n
        },
        || {
            let n = replay(bb(&b), &[4096 << 32], &mut r, &mut u);
            bb((&r, &u));
            n
        },
    );
}
