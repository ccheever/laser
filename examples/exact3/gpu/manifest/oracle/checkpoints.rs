// Split the long, block-aligned FIPS call at compression boundaries for
// the CLI. The harness still compares the one-shot result separately.
include!(concat!(env!("S"), "/compress.rs"));
fn main() {
    let mut state = [
        0x6a09e667u32,
        0xbb67ae85,
        0x3c6ef372,
        0xa54ff53a,
        0x510e527f,
        0x9b05688c,
        0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut trace = Vec::new();
    let data = vec![b'a'; 1_000_000];
    for group in data.chunks(8192) {
        for x in state {
            trace.extend(x.to_le_bytes());
        }
        for block in group.chunks_exact(64) {
            compress(&mut state, block);
        }
    }
    trace.extend(exact_gpu_manifest::sha256(&data));
    std::fs::write(concat!(env!("S"), "/checkpoints"), trace).unwrap();
}
