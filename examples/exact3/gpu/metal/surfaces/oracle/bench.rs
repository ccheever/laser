#[allow(dead_code)]
mod k {
    include!("abi/gm_surfaces.rs");
}
struct Surface {
    max_dimension: u32,
}
include!("extent.rs");
fn main() {
    let s = Surface {
        max_dimension: 4096,
    };
    let arm = std::env::args().nth(1).unwrap();
    let mut count = 0u64;
    let start = std::time::Instant::now();
    for i in 0..1_000_000u32 {
        let (w, h, hosted) = std::hint::black_box((i % 4111, i % 4153, i & 1 != 0));
        let ok = if arm == "k" {
            k::gm_surfaces_extent(w, h, s.max_dimension, hosted).unwrap()
        } else {
            s.check_extent(w, h, hosted).is_ok()
        };
        count += ok as u64;
    }
    println!("{},{count}", start.elapsed().as_nanos());
}
