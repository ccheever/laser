include!(concat!(env!("K_ABI"), "/studio.rs"));
fn rust() -> Vec<u8> {
    serde_json::to_vec(&exact_studio_api::Refused::new(
        exact_studio_api::Code::NoHost,
        std::hint::black_box("no host"),
        "add host",
    ))
    .unwrap()
}
fn k() -> Vec<u8> {
    let mut dst = vec![0; 128];
    let n = ffi::st_new(2, std::hint::black_box(b"no host"), b"add host", &mut dst).unwrap();
    dst.truncate(n.try_into().unwrap());
    dst
}
fn main() {
    measure("refused", 50000, rust, k)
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
