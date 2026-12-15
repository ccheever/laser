use exact_js_api::*;
use std::hint::black_box;
mod k {
    include!(env!("K_ABI"));
}
fn main() {
    println!("global_access 50000, Rust ns, K ns");
    for i in 0..7 {
        let mut times = [0; 2];
        let mut check = [0; 2];
        for j in [i % 2, 1 - i % 2] {
            let start = std::time::Instant::now();
            for n in 0..50000 {
                let name = black_box(EXECUTION_MODE_GLOBALS[n % 35].name);
                check[j] += if j == 0 {
                    global_access(name, ExecutionMode::DrivenVerify, n % 2 == 1) as u32
                } else {
                    k::ja_global_access(name.as_bytes(), 3, n % 2 == 1).unwrap()
                };
            }
            times[j] = start.elapsed().as_nanos();
        }
        assert_eq!(check[0], check[1]);
        println!("{},{}", times[0], times[1]);
    }
}
