extern crate alloc;
#[allow(unused_imports)]
mod native {
    include!(concat!(env!("OUT_DIR"), "/idx.rs"));
}
fn main() {
    let mut checked = 0;
    for a in [0.0f64, -0.0] {
        for b in [0.0f64, -0.0] {
            let x = std::hint::black_box(a);
            let y = std::hint::black_box(b);
            for (high, rust) in [(false, x.min(y)), (true, x.max(y))] {
                let k = native::ffi::cp_index_select(x, y, high, cfg!(target_arch = "aarch64"))
                    .unwrap();
                assert_eq!(rust.to_bits(), k.to_bits(), "{x:?} {y:?} high={high}");
                checked += 1;
            }
        }
    }
    println!("{checked} signed zero ties");
}
