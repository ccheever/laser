use std::{hint::black_box, time::Instant};

pub fn bench() {
    // Both sides start from a prepared input and return the same rejection.
    let implementation = std::env::args().nth(1).unwrap();
    let s = super::feeds().remove(3);
    let f = contract_syntax::parse(&s).unwrap();
    let ck = contract_types::check(&f, |_| false).unwrap();
    let doc = super::Doc::checked(&ck);
    let n = doc.data.len();
    let iterations = 5000;
    let start = Instant::now();
    if implementation == "Rust" {
        for _ in 0..iterations {
            let errors = contract_analyze::check_all(black_box(&ck)).unwrap_err();
            assert_eq!(errors.len(), 1);
            black_box(errors);
        }
    } else {
        for _ in 0..iterations {
            let mut w = vec![0; n * 2];
            let mut d = vec![0; n.max(512)];
            let count = ca_ffi::ffi::ca_run(7, black_box(&doc.data), &mut w, &mut d).unwrap();
            assert!(count > 0 && count < 512);
            black_box((&d[..count as usize], w));
        }
    }
    println!(
        "{implementation} {iterations} {n} {}",
        start.elapsed().as_nanos()
    );
}
