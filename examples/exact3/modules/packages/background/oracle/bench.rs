use exact_pkg_background::*;
use std::{hint::black_box, time::Instant};

fn rust(reg: &SyncRegistration) -> String {
    match validate_sync_registration(reg) {
        Ok(()) => String::new(),
        Err(BackgroundError::InvalidConstraint(msg)) => msg,
        other => panic!("{other:?}"),
    }
}
fn k(reg: &SyncRegistration) -> String {
    let mut buf = [0; 96];
    let n = bg::bg_validate(reg.task_id.as_bytes(), reg.min_interval_ms, &mut buf).unwrap();
    String::from_utf8(buf[..usize::try_from(n).unwrap()].to_vec()).unwrap()
}
fn main() {
    let inputs = [
        ("notes-sync", 30000),
        ("🌕", 15000),
        ("  ", 0),
        ("overflow", 1 << 63),
        ("x", 14999),
    ]
    .map(|(id, ms)| SyncRegistration {
        task_id: id.into(),
        min_interval_ms: ms,
        constraints: TaskConstraints {
            unmetered: false,
            charging: false,
            discretionary: false,
        },
    });
    for reg in &inputs {
        assert_eq!(rust(reg), k(reg))
    }
    let f = if std::env::args().nth(1).unwrap() == "k" {
        k
    } else {
        rust
    };
    let start = Instant::now();
    let mut bytes = 0;
    for _ in 0..100_000 {
        for reg in &inputs {
            bytes += black_box(f(black_box(reg))).len()
        }
    }
    println!("{} {}", start.elapsed().as_nanos(), bytes);
}
