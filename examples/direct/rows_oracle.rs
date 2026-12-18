//! @ref LLP 0049.018.001#revision — compare a valid register permutation
//! with its portable specification on inputs that distinguish the pairings.
mod rows;
use rows::{LaserError, products, shape};

fn check([a, b, c, d]: [&[u32]; 4]) {
    let actual = products(a, b, c, d);
    if [a, b, c, d].iter().any(|view| view.len() < 4) {
        assert_eq!(actual, Err(LaserError::BoundsTrap));
        return;
    }
    let mut sum = 0u64;
    for (left, right) in [(a, b), (c, d)] {
        for i in 0..4 {
            sum = sum.wrapping_add(u64::from(left[i]) * u64::from(right[i]));
        }
    }
    assert_eq!(actual, Ok(sum));
}

fn main() {
    let [a, b, c, d] = [1, 2, 3, 4].map(|v| [v, 0, 0, 0]);
    let probe = products(&a, &b, &c, &d);
    if std::env::args().nth(1).as_deref() == Some("--swapped") {
        assert_eq!(probe, Err(LaserError::ContractViolation));
        return;
    }
    assert_eq!(probe, Ok(14));
    for slot in 0..4 {
        for n in 0..4 {
            let mut short: [&[u32]; 4] = [&a, &b, &c, &d];
            short[slot] = &short[slot][..n];
            check(short);
        }
    }
    check([&[u32::MAX; 4]; 4]);
    let mut seed = 37u64;
    for _ in 0..4096 {
        let data: [u32; 16] = std::array::from_fn(|_| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            (seed >> 32) as u32
        });
        assert_eq!(shape(seed), Ok((seed >> 4) & 15));
        check([&data[..4], &data[4..8], &data[8..12], &data[12..]]);
        check([&data, &data[1..], &data[2..], &data[3..]]);
    }
}
