use exact_js_intl_collator::*;
mod port {
    mod k {
        include!(env!("K_ABI"));
    }
    include!("collator.inc");
}
fn main() {
    let blob = exact_js_intl_pack::pack_collator(Some(&["en-US"])).unwrap();
    let mut rust = CollatorCatalogue::from_postcard(&blob).unwrap();
    let mut k = port::CollatorCatalogue::from_postcard(&blob).unwrap();
    let opts = CollatorOptions {
        numeric: true,
        ..Default::default()
    };
    let p = port::CollatorOptions {
        numeric: true,
        ..Default::default()
    };
    println!("5000 cached numeric pairs, Rust ns, K ns");
    for i in 0..7 {
        let mut times = [0; 2];
        let mut checks = [0; 2];
        for j in [i % 2, 1 - i % 2] {
            let start = std::time::Instant::now();
            for _ in 0..5000 {
                let x = std::hint::black_box("item2");
                let r = if j == 0 {
                    rust.compare("en-US", &opts, x, "item10")
                } else {
                    k.compare("en-US", &p, x, "item10")
                }
                .unwrap();
                checks[j] += r as i32;
            }
            times[j] = start.elapsed().as_nanos();
        }
        assert_eq!(checks[0], checks[1]);
        println!("{},{}", times[0], times[1]);
    }
}
