//! @ref LLP 0046.047.003#revision — independent validity and result.
//! Use the generated public methods, with no host access to K internals.
#[cfg(composition)]
mod composition;
mod k {
    include!(env!("POSITIONS_ABI"));
}

mod rust {
    struct Word(u32);
    struct Row(usize);
    impl Word {
        fn checked(self, count: usize) -> Option<Row> {
            let n = self.0 as usize;
            (n % 4 == 0 && n < count).then_some(Row(n / 4))
        }
    }
    pub fn two_pass(g: &[u32], values: &[u64]) -> Option<u64> {
        let (rows, tail) = g.as_chunks::<4>();
        if !tail.is_empty() || values.len() != rows.len() {
            return None;
        }
        for &[a, b, _, _] in rows {
            for target in [a, b] {
                if target != u32::MAX {
                    Word(target).checked(g.len())?;
                }
            }
        }
        let mut result = 0;
        for &[a, b, _, _] in rows.iter().rev() {
            for target in [a, b] {
                if target != u32::MAX {
                    result ^= values[target as usize / 4];
                }
            }
        }
        Some(result)
    }

    pub fn digest(g: &[u32], values: &[u64]) -> Option<u64> {
        let (rows, tail) = g.as_chunks::<4>();
        if !tail.is_empty() || values.len() != rows.len() {
            return None;
        }
        let mut answer = 0;
        for &[a, b, _, _] in rows.iter().rev() {
            for target in [a, b] {
                if target != u32::MAX {
                    let Row(i) = Word(target).checked(g.len())?;
                    answer ^= values[i];
                }
            }
        }
        Some(answer)
    }
}

fn check(g: &[u32], values: &[u64]) {
    let want = rust::digest(g, values);
    #[cfg(composition)]
    composition::check(g, values, want);
    assert_eq!(rust::two_pass(g, values), want);
    assert_eq!(k::accepts(g, values).unwrap(), want.is_some());
    for f in [k::typed_digest, k::raw_digest, k::gathered] {
        assert_eq!(f(g, values).unwrap(), want.unwrap_or(u64::MAX));
    }
}

fn graph_column(line: &str) -> Option<Vec<u32>> {
    let (col, rest) = line.trim_start().strip_prefix('[')?.split_once(']')?;
    if !rest.is_empty() && !rest.starts_with(char::is_whitespace) {
        return None;
    }
    if col.trim().is_empty() {
        return Some(vec![]);
    }
    col.split(',').map(|v| v.trim().parse().ok()).collect()
}

// Compare identical sentinel-returning operations after checking the
// separate acceptance channel. Include the language call boundaries.
type Gather = fn(&[u32], &[u64]) -> u64;
type Input = (Vec<u32>, Vec<u64>);
fn measure(inputs: &[Input]) {
    use std::hint::black_box;
    use std::time::Instant;
    #[cfg(composition)]
    let variants = composition::variants();
    #[cfg(not(composition))]
    let variants: [Gather; 6] = [
        |g, v| k::raw_digest(g, v).unwrap(),
        |g, v| k::typed_digest(g, v).unwrap(),
        |g, v| rust::two_pass(g, v).unwrap_or(u64::MAX),
        |g, v| rust::digest(g, v).unwrap_or(u64::MAX),
        |g, v| k::gathered(g, v).unwrap(),
        |g, v| k::raw_digest(g, v).unwrap(),
    ];
    assert!(!inputs.is_empty());
    // Rotate every implementation through every slot. Warm up one cycle.
    for trial in 0..18 {
        let mut times = [0; 6];
        for slot in 0..6 {
            let index = (trial + slot) % 6;
            let f = black_box(variants[index]);
            let start = Instant::now();
            for (g, v) in inputs {
                black_box(f(g, v));
            }
            times[index] = start.elapsed().as_nanos();
        }
        if trial >= 6 {
            let [a, b, c, d, e, f] = times;
            println!("{},{a},{b},{c},{d},{e},{f}", trial - 6);
        }
    }
}

fn main() {
    assert_eq!(graph_column(" [0, 1] []"), Some(vec![0, 1]));
    for bad in ["[1,,2]", "[1,]", "[,1]", "[1]2", "[1"] {
        assert!(graph_column(bad).is_none());
    }
    let none = u32::MAX;
    for g in [
        &[0, none, 0, 0][..],
        &[1, none, 0, 0],
        &[4, none, 0, 0],
        &[none; 3],
        &[none; 4],
        &[],
    ] {
        check(g, &[u64::MAX]);
        check(g, &[]);
    }
    assert_eq!(rust::digest(&[0, none, 0, 0], &[u64::MAX]), Some(u64::MAX));
    check(&[4, none, 0, 0, none, none, 0, 0], &[1, 2]);

    for g in [
        &[none, 0, 0, 0][..],
        &[0, 0, 0, 0],
        &[none, 1, 0, 0],
        &[none, 4, 0, 0],
    ] {
        check(g, &[7]);
    }
    for pair in [[0, 4], [4, 0], [4, 4], [0, 0]] {
        check(&[pair[0], pair[1], 0, 0, none, none, 0, 0], &[7, 29]);
    }

    // All other graph lanes are opaque payloads. Reuse the first
    // column of any solver transcript and give each row its own bit mix.
    let mut cases = 0;
    let mut accepted = 0;
    let mut files = std::env::args().skip(1).peekable();
    let pairs = files.next_if(|s| s == "--pairs").is_some();
    let mut inputs = vec![];
    for file in files {
        for line in std::fs::read_to_string(file).unwrap().lines() {
            if line.trim().is_empty() || line.trim_start().starts_with('#') {
                continue;
            }
            let words = graph_column(line).expect("malformed input graph");
            let values: Vec<_> = (0..words.len() / 4)
                .map(|i| (i as u64 + 1).wrapping_mul(0x9e3779b97f4a7c15))
                .collect();
            check(&words, &values);
            cases += 1;
            accepted += usize::from(rust::digest(&words, &values).is_some());
            if pairs {
                inputs.push((words, values));
            }
        }
    }
    if pairs {
        measure(&inputs);
    }
    eprintln!(
        "Fixed cases passed. {cases} transcript graphs, {accepted} accepted by this projection"
    );
}
