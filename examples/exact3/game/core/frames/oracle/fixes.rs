fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for full in [false, true] {
        for seed in [false, true] {
            if full && seed { continue }
            for remove in [false, true] {
                println!("false {full} {seed} {remove} {}", duplicate::<false>(full, seed, remove));
                println!("true {full} {seed} {remove} {}", duplicate::<true>(full, seed, remove));
            }
        }
    }
}
