// Reuse the timing harness exactly. Run one side per fresh process so
// the allocator high-water mark cannot carry over between sides.
mod comparison {
    include!("summary.rs");

    pub fn sample() {
        let args: Vec<_> = std::env::args().collect();
        let count: usize = args[1].parse().unwrap();
        let rows: Vec<_> = (0..count).map(|i| format!("id-{i:08}")).collect();
        let result = match args[2].as_str() {
            "rust" => rust(&rows),
            "k" => laser(&rows),
            _ => panic!("unknown implementation"),
        };
        std::fs::write(&args[3], result).unwrap();
    }
}

fn main() {
    comparison::sample()
}
