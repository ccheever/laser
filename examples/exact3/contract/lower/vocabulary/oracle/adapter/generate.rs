// Cargo owns the paths and output stream. Only write a successful K result.
use std::io::Write;
mod k {
    include!(env!("VOCAB_ABI"));
}
fn main() {
    let input = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let mut scan = vec![0; input.len().max(32768)];
    let mut dst = vec![0; 65536 + 4 * input.len()];
    let result = k::cl_render_vocabulary(&input, &mut scan, &mut dst).unwrap();
    assert_eq!(
        result >> 32, 0,
        "contract/lower/src/tags.rs:{}: scanner refusal {}",
        result >> 32,
        result as u32
    );
    assert!(result < u32::MAX as u64 && result <= dst.len() as u64);
    std::io::stdout().write_all(&dst[..result as usize]).unwrap();
}
