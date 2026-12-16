//! Rust oracle for domain.py. Generated function lists exist only during testing.
#[allow(dead_code)]
mod domain;
use domain::ffi::LaserError;

type Unary = fn(u64) -> Result<u64, LaserError>;
type Select = fn(u64, u64, u64, u64) -> Result<u64, LaserError>;

fn main() {
    let mut out = 99;
    let status = unsafe { domain::ffi::laser_wrong(1, 2, 3, 4, &mut out) };
    match std::env::args().nth(1).unwrap().as_str() {
        "--check-asm" => assert_eq!((status, out), (4, 99)),
        "--asm" => assert_eq!((status, out), (0, 4)),
        _ => panic!("unexpected mode"),
    }
    let scalar: &[Unary] = &[/* SCALARS */];
    let select: &[Select] = &[/* SELECTS */];
    assert_eq!((scalar.len(), select.len()), (2272, 10));
    for x in [0, u64::MAX].into_iter().chain((0..64).map(|k| 1 << k)) {
        let mut jobs = scalar.iter();
        for i in 0..64 {
            for want in [x << i, x >> i, x.rotate_right(i)] {
                assert_eq!(jobs.next().unwrap()(x).unwrap(), want);
            }
            for width in 1..=64 - i {
                let want = (u128::from(x) >> i) % (1u128 << width);
                assert_eq!(jobs.next().unwrap()(x).unwrap(), want as u64);
            }
        }
        assert!(jobs.next().is_none());
    }
    let inputs = [0, 1, 2, 1 << 63, u64::MAX - 1, u64::MAX];
    for a in inputs {
        for b in inputs {
            let sum = u128::from(a) + u128::from(b);
            let carry = sum >> 64 != 0;
            let zero = sum as u64 == 0;
            let tests = [
                a == b,
                a != b,
                a >= b,
                a < b,
                a > b,
                a <= b,
                zero,
                !zero,
                carry,
                !carry,
            ];
            for (job, yes) in select.iter().zip(tests) {
                assert_eq!(job(a, b, 37, 91).unwrap(), if yes { 37 } else { 91 });
            }
        }
    }
    println!("2272 encodings x 66 inputs and 10 flag selections x 36 pairs passed");
}
