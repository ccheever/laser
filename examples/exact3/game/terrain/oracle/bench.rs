mod port {
    include!("adapter/lib.rs");
}
fn main() {
    macro_rules! time {
        ($r:expr) => {{
            let r = $r;
            let start = std::time::Instant::now();
            let mut h = 0u64;
            for i in 0..100000 {
                let x = (i % 231) as f32 * 0.3 - 30.;
                let z = (i % 750) as f32 * 0.5;
                h += std::hint::black_box(&r).elevation(x, z).to_bits() as u64;
            }
            println!("{} {h}", start.elapsed().as_nanos());
        }};
    }
    if std::env::args().nth(1).unwrap() == "Rust" {
        time!(exact_game_terrain::RoadProfile::default())
    } else {
        time!(port::RoadProfile::default())
    }
}
