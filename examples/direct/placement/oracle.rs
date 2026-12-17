//! @ref LLP 0047.010.003#revision — standalone expected edits and status.
//! rustc --edition=2024 -O oracle.rs
fn decode(data: &mut [u64]) -> bool {
    let Some((first, rest)) = data.split_first_mut() else {
        return true;
    };
    let mut last = *first;
    for word in rest {
        if *word == 0 {
            return false;
        }
        last ^= *word;
        *word = last;
    }
    true
}

fn emit(mut input: Vec<u64>) {
    let format = |data: &[u64]| format!("{data:?}").replace(' ', "");
    let before = format(&input);
    let status = u64::from(decode(&mut input));
    println!("{before} => {status} {}", format(&input));
}

fn main() {
    for len in 0..=7 {
        for mut n in 0..3u32.pow(len) {
            emit(
                (0..len)
                    .map(|_| {
                        let v = [0, 1, u64::MAX][(n % 3) as usize];
                        n /= 3;
                        v
                    })
                    .collect(),
            );
        }
    }
    let mut long = (1..=257)
        .map(|i| 0x9e3779b97f4a7c15u64.wrapping_mul(i))
        .collect::<Vec<_>>();
    emit(long.clone());
    long[255] = 0;
    emit(long);
}
