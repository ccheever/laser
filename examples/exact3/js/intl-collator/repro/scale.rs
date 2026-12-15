use exact_js_intl_collator::*;
mod port {
    mod k {
        include!(env!("K_ABI"));
    }
    include!("collator.inc");
}

fn main() {
    let blob = std::fs::read("all.blob").unwrap();
    let mut reference = CollatorCatalogue::from_postcard(&blob).unwrap();
    let mut port = port::CollatorCatalogue::from_postcard(&blob).unwrap();
    let opts = CollatorOptions::default();
    let other = port::CollatorOptions::default();
    println!("locale,workload,count,Rust ns,K ns");
    for tag in ["zh", "en"] {
        let mut pair = |kind: &str, n: usize, a: &str, b: &str| {
            let start = std::time::Instant::now();
            let x = reference.compare(tag, &opts, a, b);
            let rust = start.elapsed().as_nanos();
            let start = std::time::Instant::now();
            let y = port.compare(tag, &other, a, b);
            let k = start.elapsed().as_nanos();
            assert!(x.is_ok());
            assert_eq!(x, y);
            assert_eq!(reference.cache_len(), port.cache_len());
            assert_eq!(reference.formatter_builds(), port.formatter_builds());
            if n > 0 {
                println!("{tag},{kind},{n},{rust},{k}");
            }
        };
        pair("warm", 0, "a", "b");
        for n in [1000, 2000, 4000, 8000, 16000, 32000] {
            let marks: String = ['\u{301}', '\u{31c}', '\u{323}', '\u{302}']
                .into_iter()
                .cycle()
                .take(n)
                .collect();
            pair("marks", n, &format!("E{marks}"), &format!("Ê{marks}"));
        }
        let text = "中".repeat(1 << 22);
        pair("prefix", 1 << 22, &text, &format!("x{text}"));
    }
}
