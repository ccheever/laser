//! Paired test inputs and unoptimized semantics for the two-state loop.
fn emit(mut xs: Vec<u64>) {
    let before = format!("{xs:?}");
    let mut ok = 1;
    if let [a, b, rest @ ..] = &mut xs[..] {
        let (mut left, mut right) = (*a, *b);
        for x in rest {
            if *x == 0 {
                ok = 0;
                break;
            }
            left ^= *x;
            right = right.wrapping_add(left);
            *x = right;
        }
    }
    println!(
        "{} => {ok} {}",
        before.replace(' ', ""),
        format!("{xs:?}").replace(' ', "")
    );
}

fn main() {
    for n in 0..=7 {
        for mut k in 0..3usize.pow(n) {
            emit(
                (0..n)
                    .map(|_| {
                        let x = [0, 1, u64::MAX][k % 3];
                        k /= 3;
                        x
                    })
                    .collect(),
            );
        }
    }
    for n in [3, 13, 71, 257] {
        let mut v: Vec<u64> = (1..=n)
            .map(|i| 0x9e3779b97f4a7c15u64.wrapping_mul(i))
            .collect();
        emit(v.clone());
        v[n as usize - 1] = 0;
        emit(v);
    }
}
