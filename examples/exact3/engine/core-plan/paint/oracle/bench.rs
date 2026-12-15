mod pinned {
    include!("main.rs");
    pub fn field_code(word: &str) -> u32 {
        field(word).map_or(u32::MAX, encode)
    }
}
mod k {
    include!(concat!(env!("PAINT_ABI"), "/paint.rs"));
}
fn main() {
    let names: Vec<_> = include_str!("vectors.tsv")
        .lines()
        .filter_map(|line| line.strip_prefix("field\t")?.split('\t').next())
        .collect();
    let use_k = std::env::args().nth(1).unwrap() == "k";
    let mut hash = 0_u64;
    let start = std::time::Instant::now();
    for _ in 0..5000 {
        for name in &names {
            let input = std::hint::black_box(*name);
            let code = if use_k {
                k::cp_field(input.as_bytes()).unwrap()
            } else {
                pinned::field_code(input)
            };
            hash = hash.wrapping_mul(31).wrapping_add(u64::from(code));
        }
    }
    println!("{} {}", start.elapsed().as_nanos(), hash);
}
