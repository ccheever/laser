use std::{hint::black_box, time::Instant};
include!("scheme_body.rs");
include!("abi/publication.rs");
fn k(s: &str) -> String {
    let mut buf = vec![0; s.len() + 10];
    let n = ffi::at_publication_scheme(s.as_bytes(), &mut buf).unwrap();
    assert!(n > 0);
    buf.truncate(n as usize);
    String::from_utf8(buf).unwrap()
}
fn main() {
    let args = [
        "",
        "org.exact.hello",
        "org.exact.skeleton.tier2-text-tier2.release",
        "org.exact3.a_B",
        "9☀π...@a",
    ];
    for s in args {
        assert_eq!(app_url_scheme(s), k(s));
    }
    let entries: [fn(&str) -> String; 3] = [app_url_scheme, k, app_url_scheme];
    let id = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let f = black_box(entries[id]);
    let start = Instant::now();
    for _ in 0..50000 {
        for s in args {
            black_box(f(black_box(s)));
        }
    }
    println!("{}", start.elapsed().as_nanos() as f64 / 250000.);
}
