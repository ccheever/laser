mod selection {
    use std::hint::black_box;
    mod gm_keys { include!(concat!(env!("GM_WORK"), "/abi/gm_keys.rs")); }
    mod gm_visitors { include!(concat!(env!("GM_WORK"), "/abi/gm_visitors.rs")); }
    // REFERENCE
    // ADAPTER

    pub fn run() {
        let shaders: BTreeMap<_, _> = (0..129u8).rev()
            .map(|i| ((ShaderKey([i / 67; 32]), [i; 32]), u64::from(i) + 1))
            .collect();
        let queries = [
            (ShaderKey([0; 32]), None),
            (ShaderKey([1; 32]), None),
            (ShaderKey([0; 32]), Some([0; 32])),
            (ShaderKey([1; 32]), Some([128; 32])),
            (ShaderKey([0; 32]), Some([128; 32])),
            (ShaderKey([2; 32]), None),
        ];
        for (key, layout) in &queries {
            assert_eq!(selected_variant(&shaders, *key, layout.as_ref()),
                       stock_variant(&shaders, *key, layout.as_ref()));
        }
        let k = std::env::args().nth(1).unwrap() == "K";
        let mut checksum = 0u64;
        let rounds = 4_000;
        let start = std::time::Instant::now();
        for _ in 0..rounds {
            for &(key, layout) in black_box(&queries) {
                let value = if k {
                    selected_variant(black_box(&shaders), key, layout.as_ref())
                } else {
                    stock_variant(black_box(&shaders), key, layout.as_ref())
                };
                checksum = checksum.wrapping_mul(31).wrapping_add(black_box(value).copied().unwrap_or(0));
            }
        }
        let elapsed = start.elapsed().as_nanos();
        println!("{} {} {checksum} {elapsed}", rounds * queries.len(), shaders.len());
    }
}
fn main() { selection::run(); }
