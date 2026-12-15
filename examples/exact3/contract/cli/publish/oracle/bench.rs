#[path = "abi/publisher.rs"]
mod lib;
use std::{hint::black_box, path::Path, time::Instant};

fn rust(path: &[u8], sec: u64, ns: u32, best: &[u8], prior: u64, sub: u32) -> bool {
    use std::os::unix::ffi::OsStrExt;
    let path = Path::new(std::ffi::OsStr::from_bytes(path));
    let b = Path::new(std::ffi::OsStr::from_bytes(best));
    (path.extension().is_some_and(|e| e == "rs") || path.ends_with("Cargo.toml"))
        && ((sec, ns) > (prior, sub) || ((sec, ns) == (prior, sub) && path < b))
}
fn main() {
    let paths = [
        "logic/z.rs",
        "logic/x.txt",
        "logic/sub/a.rs",
        "logic/a.rs",
        "logic/Cargo.toml",
        "logic/.rs",
    ];
    let evaluate = |k: bool| {
        let start = Instant::now();
        let mut sum = 0u64;
        for i in 0..1000000u64 {
            let p = black_box(paths[i as usize % paths.len()].as_bytes());
            let b = black_box(b"logic/b.rs");
            let sec = black_box(i % 3);
            let ns = black_box((i % 7) as u32);
            let pick = if k {
                lib::cli_surface_newer_rust_than(p, sec, ns, b, 1, 3).unwrap()
            } else {
                rust(p, sec, ns, b, 1, 3)
            };
            sum += pick as u64;
        }
        (start.elapsed().as_nanos(), sum)
    };
    for i in 0..10 {
        let (r, k) = if i % 2 == 0 {
            (evaluate(false), evaluate(true))
        } else {
            let k = evaluate(true);
            (evaluate(false), k)
        };
        assert_eq!(r.1, k.1);
        if i != 0 {
            println!("{} {} {}", r.0, k.0, r.1);
        }
    }
}
