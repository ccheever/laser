// Compare the decision at the start of compare() for arbitrary ID bytes.
// Empty is the accepted sentinel. No UTF-8 decoding belongs to this operation.
include!("abi/component.rs");

fn main() {
    let mut seed = 1191u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as u32
    };
    let mut counts = [0usize; 5];
    for i in 0..1_000_000 {
        let mut a = [0u8; 256];
        let n = match i % 11 {
            0 => 0,
            1 => 256,
            _ => usize::try_from(next() % 256).unwrap(),
        };
        for v in &mut a[..n] {
            *v = next().to_le_bytes()[0];
        }
        let mut b = a;
        let m = match i % 5 {
            0 if n > 0 => {
                b[n - 1] ^= 1;
                n
            }
            1 => (n + 1) % 257,
            2 if n > 0 => {
                b[usize::try_from(next()).unwrap() % n] ^= 128;
                n
            }
            _ => n,
        };
        let (a, b) = (&a[..n], &b[..m]);
        let d = [0, 1, u32::MAX][i % 3];
        let t = [0, 1, u32::MAX][i % 7 % 3];
        let expected = match (a.is_empty(), b.is_empty()) {
            (true, true) if d == 0 => 2,
            (true, true) if t == 0 => 3,
            (true, true) => 4,
            (false, false) if a == b => 0,
            _ => 1,
        };
        let got = cli_component_pair(a, b, d, t);
        assert_eq!(
            got,
            Ok(expected),
            "input {i} {a:?} {b:?} definitions={d} tests={t}"
        );
        counts[usize::try_from(expected).unwrap()] += 1;
    }
    assert!(counts.iter().all(|&n| n > 0));
    println!("{counts:?}");
}
