#[allow(dead_code)]
mod generate {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/generate.rs"));
    pub fn picks(seed: u64) {
        let mut g = Generator { state: seed, keys: vec![] };
        for width in [256, 255, 277, 21, 8, 4, 3, 32, 1, 5, 6, 10, 2] {
            let state = g.state; println!("pick {state} {width} {}", g.pick(width));
        }
    }
}

fn main() {
    exact_store_conformance::drive(&exact_store_memory::Directories::default(), std::path::Path::new("reference"), 1, 400).unwrap();
    for seed in [0, 1, 2, 3, 199, u64::MAX] {
        generate::picks(seed);
    }
}
