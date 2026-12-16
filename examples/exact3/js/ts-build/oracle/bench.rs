use exact_js_ts_build::{BuildError, BuildMode};
use std::{hint::black_box, time::Instant};
mod original;
include!("abi/define.rs");

fn rust(key: &str, value: &str) -> usize {
    let mut env = original::PublicEnv::new();
    env.insert(key, value).unwrap();
    let n = env.keys().next().unwrap().len();
    black_box(&env);
    n
}
fn kernel(key: &str, value: &str) -> usize {
    let mut data = vec![0; 3 + 128 + 2 + 6 * value.len()];
    let n = ffi::ts_insert(&[], key.as_bytes(), value.as_bytes(), &mut data).unwrap();
    data.truncate(n.try_into().unwrap());
    let len = ffi::ts_key(&data, 0).unwrap() as u32;
    black_box(&data);
    len as usize
}
fn main() {
    let mode = std::env::args().nth(1).unwrap();
    let op = if mode == "k" { kernel } else { rust };
    let start = Instant::now();
    let mut count = 0;
    for _ in 0..100000 {
        count += op(
            black_box("PUBLIC_API_URL"),
            black_box("https://api.example"),
        );
    }
    assert_eq!(count, 1400000);
    println!("{}", start.elapsed().as_nanos());
}
