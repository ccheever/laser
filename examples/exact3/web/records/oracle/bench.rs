use std::{borrow::Cow, hint::black_box, path::Path, time::Instant};
include!(env!("KEY_SOURCE"));
include!(env!("BINDINGS"));

fn main() {
    let k = std::env::args().nth(1).unwrap() == "k";
    let paths = [
        "assets/one.svg",
        "app.contract",
        "views/é/cart.contract",
        r"assets\one.svg",
    ];
    for path in paths {
        let mut bytes = vec![0; path.len()];
        assert_eq!(
            ffi::web_records_key(path.as_bytes(), false, &mut bytes).unwrap(),
            bytes.len() as i64
        );
        assert_eq!(&bytes, key(Path::new(path)).as_bytes());
    }
    let start = Instant::now();
    let mut total = 0u64;
    let mut buf = [0; 128];
    for i in 0..500_000 {
        let path = black_box(paths[i % paths.len()]);
        let borrowed;
        let bytes = if k {
            let n = ffi::web_records_key(path.as_bytes(), false, &mut buf).unwrap();
            &buf[..usize::try_from(n).unwrap()]
        } else {
            borrowed = key(Path::new(path));
            borrowed.as_bytes()
        };
        total += black_box(bytes).len() as u64;
        total += u64::from(bytes[0]);
    }
    let ns = start.elapsed().as_nanos();
    let rss = std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|text| {
            text.lines()
                .find(|line| line.starts_with("VmHWM:"))?
                .split_whitespace()
                .nth(1)?
                .parse::<u64>()
                .ok()
        });
    println!("{ns} {total} {}", rss.unwrap_or(0));
}
