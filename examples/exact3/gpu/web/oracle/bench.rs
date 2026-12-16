use exact_gpu_device::*;
include!(concat!(env!("K_ABI"), "/port.rs"));
fn rust(b: &[u8]) -> Vec<u8> {
    encode_replies(&decode_replies(b).unwrap())
}
fn k(b: &[u8]) -> Vec<u8> {
    let mut w = vec![0; 128 + 3 * b.len()];
    let mut dst = vec![0; b.len()];
    assert_eq!(ffi::wb_replies(&mut w, b).unwrap(), 0);
    assert_eq!(ffi::wb_poll(&mut w, &mut dst).unwrap(), 0);
    assert_eq!(w[2] as usize, b.len());
    dst
}
fn main() {
    let b = encode_replies(&reply_examples());
    assert_eq!(rust(&b), k(&b));
    let loops = 500;
    for round in 0..8 {
        let mut pair = [0; 2];
        for j in 0..2 {
            let index = (round + j) % 2;
            let f = [rust, k][index];
            let start = std::time::Instant::now();
            for _ in 0..loops {
                assert_eq!(f(std::hint::black_box(&b)), b);
            }
            pair[index] = start.elapsed().as_nanos();
        }
        println!("reply-roundtrip,{loops},{round},{},{}", pair[0], pair[1]);
    }
}
