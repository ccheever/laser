use exact_js_intl_pack::*;
mod port {
    mod k {
        include!(env!("K_ABI"));
    }
    include!("pack.inc");
}
fn main() {
    let f = PackFilter {
        locales: Some(&["en-US"]),
        calendars: Some(&["gregory"]),
    };
    let g = port::PackFilter {
        locales: f.locales,
        calendars: f.calendars,
    };
    println!("pack base en-US Gregorian, Rust ns, K ns");
    for i in 0..7 {
        let mut times = [0; 2];
        let mut bytes = [vec![], vec![]];
        for j in [i % 2, 1 - i % 2] {
            let start = std::time::Instant::now();
            bytes[j] = if j == 0 {
                pack_base(&f)
            } else {
                port::pack_base(&g)
            }
            .unwrap();
            times[j] = start.elapsed().as_nanos();
        }
        assert!(bytes[0] == bytes[1]);
        println!("{},{}", times[0], times[1]);
    }
}
