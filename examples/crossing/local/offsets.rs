//! @ref LLP 0049.005#revision — mixed modes, all relative lengths.
//! Recompute each output independently and compare a safe zipped loop.
fn layout(first: &[u64], starts: &mut [u64], second: &[u64], mut base: u64) -> u64 {
    for (slot, (a, b)) in starts.iter_mut().zip(first.iter().zip(second)) {
        *slot = base;
        base = base.wrapping_add(*a).wrapping_add(*b);
    }
    base
}

fn show(data: &[u64]) -> String {
    format!("{data:?}").replace(' ', "")
}

fn main() {
    for n in 0..=9 {
        for m in 0..=9 {
            for r in 0..=9 {
                for base in [0, u64::MAX] {
                    let first = (0..n).map(|i| 3 * i + 1).collect::<Vec<u64>>();
                    let second = (0..r).map(|i| u64::MAX - 7 * i).collect::<Vec<u64>>();
                    let mut starts = vec![1234567; m];
                    let before = show(&starts);
                    let total = |k: usize| {
                        first[..k]
                            .iter()
                            .chain(&second[..k])
                            .fold(base, |x, &y| x.wrapping_add(y))
                    };
                    let count = first.len().min(m).min(second.len());
                    let out = layout(&first, &mut starts, &second, base);
                    assert_eq!(out, total(count));
                    for (i, &x) in starts.iter().enumerate() {
                        assert_eq!(x, if i < count { total(i) } else { 1234567 });
                    }
                    println!(
                        "{} {before} {} {base} => {out} {}",
                        show(&first),
                        show(&second),
                        show(&starts)
                    );
                }
            }
        }
    }
}
