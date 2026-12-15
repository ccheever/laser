//! Same stock and K boundary, against the recorded spellings.
#[allow(dead_code)]
mod k {
    include!("bindings/forma.rs");
}

fn main() {
    let rows = include_str!("name.txt")
        .lines()
        .map(|s| {
            let text = (2..s.len())
                .step_by(2)
                .map(|p| u8::from_str_radix(&s[p..p + 2], 16).unwrap())
                .collect::<Vec<_>>();
            String::from_utf8(text).unwrap()
        })
        .collect::<Vec<_>>();
    let use_k = std::env::args().nth(1).unwrap() == "k";
    for name in &rows {
        assert_eq!(exact_forma::is_name(name), k::forma_is_name(name.as_bytes()).unwrap());
    }
    let start = std::time::Instant::now();
    let mut hash = 0u64;
    for _ in 0..2048 {
        for name in &rows {
            let text = std::hint::black_box(name.as_str());
            let answer = if use_k {
                k::forma_is_name(text.as_bytes()).unwrap()
            } else {
                exact_forma::is_name(text)
            };
            hash = hash.wrapping_mul(16777619) ^ u64::from(answer);
        }
    }
    println!("{} {} {}", start.elapsed().as_nanos(), rows.len() * 2048, hash);
}
