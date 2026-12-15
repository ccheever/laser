include!(concat!(env!("K_ABI"), "/gpu.rs"));
fn rust() -> Vec<u8> {
    exact_gpu_device::encode(&exact_gpu_web_fixture::scene(std::hint::black_box(1)))
}
fn k() -> Vec<u8> {
    let mut dst = vec![0; 4672];
    let n = ffi::wf_scene(std::hint::black_box(1), &mut dst).unwrap();
    assert_eq!(n, dst.len() as u64);
    dst
}
fn main() {
    measure("scene-encode", 2500, rust, k);
}
fn measure(name: &str, loops: usize, rust: fn() -> Vec<u8>, k: fn() -> Vec<u8>) {
    let expected = rust();
    assert_eq!(expected, k());
    for round in 0..8 {
        let mut pair = [0; 2];
        for j in 0..2 {
            let index = (round + j) % 2;
            let f = [rust, k][index];
            let start = std::time::Instant::now();
            for _ in 0..loops {
                assert_eq!(std::hint::black_box(f()), expected);
            }
            pair[index] = start.elapsed().as_nanos();
        }
        println!("{name},{loops},{round},{},{}", pair[0], pair[1]);
    }
}
