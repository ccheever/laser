//! @ref LLP 0049.004#revision — two separate prefix scans in Rust.
//! Check each result independently as a triangular sum.
fn emit(input: Vec<u64>) {
    let mut output = input.clone();
    for _ in 0..2 {
        let mut total = 0u64;
        for v in &mut output {
            total = total.wrapping_add(*v);
            *v = total;
        }
    }
    for (j, &actual) in output.iter().enumerate() {
        let expected = input[..=j].iter().enumerate().fold(0u64, |sum, (i, x)| {
            sum.wrapping_add(x.wrapping_mul((j + 1 - i) as u64))
        });
        assert_eq!(actual, expected);
    }
    let list = |v: &[u64]| format!("{v:?}").replace(' ', "");
    println!(
        "{} => {} {}",
        list(&input),
        output.last().unwrap_or(&0),
        list(&output)
    );
}

fn main() {
    for n in 0..=7 {
        for mut k in 0..3usize.pow(n) {
            emit(
                (0..n)
                    .map(|_| {
                        let v = [0, 1, u64::MAX][k % 3];
                        k /= 3;
                        v
                    })
                    .collect(),
            );
        }
    }
    for n in [9, 16, 97, 257] {
        emit((0..n).map(|i| 1u64 << (i % 64)).collect());
        emit(
            (0..n)
                .map(|i| if i % 2 == 0 { u64::MAX } else { 2 })
                .collect(),
        );
    }
}
