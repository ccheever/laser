#[allow(dead_code)]
mod k { include!(env!("K_BINDINGS")); }
fn main() {
    // The source helper is private. Exercise its exclusive scan law
    // independently before comparing the public batches.
    let mut seed = 1u64;
    for _ in 0..1000 {
        let mut counts = [0u64; 64];
        for n in &mut counts {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            *n = seed >> 32;
        }
        let mut offsets = counts;
        assert!(k::game_space_starts(&mut offsets, false).unwrap());
        for (i,n) in offsets.iter().enumerate() {
            assert_eq!(*n, counts[..i].iter().sum::<u64>());
        }
    }
    println!("1000 exclusive scans matched");
}
