use exact_game_os_text::fallback;
use std::hint::black_box;
mod k {
    include!(env!("PORT_ABI"));
}
fn main() {
    let laser = std::env::args().nth(1).unwrap() == "K";
    let start = std::time::Instant::now();
    let mut sum = 0u64;
    for i in 0..20000 {
        let gid = black_box(if i % 2 == 0 {
            65 + i % 26
        } else {
            57344 + (i / 2) % 4
        });
        let size = 20f32.to_bits();
        let pixels = if laser {
            let mut p = vec![0; 1024];
            let n = k::got_raster(0, gid, size, &mut [0; 5], &mut p).unwrap();
            p.truncate(n as usize);
            p
        } else {
            fallback::rasterize(0, gid as u16, size).unwrap().pixels
        };
        sum += pixels.iter().map(|&x| x as u64).sum::<u64>();
    }
    println!("{} {sum}", start.elapsed().as_nanos());
}
