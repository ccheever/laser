use exact_core_cost::{delta, drive, judge::*};

fn overflow<T: std::fmt::Debug + PartialEq>(
    name: &str,
    f: impl FnOnce() -> T + std::panic::UnwindSafe,
    value: T,
) {
    let v = std::panic::catch_unwind(f);
    if cfg!(debug_assertions) {
        assert!(v.is_err(), "{name} must panic in debug");
        println!("{name} debug overflow");
    } else {
        assert_eq!(v.unwrap(), value);
        println!("{name} release wrap");
    }
}
fn main() {
    let mut reads = vec![Reading::default(); 4];
    for (i, r) in reads.iter_mut().enumerate() {
        r.input = f64::NAN;
        r.attempts.push(Attempt {
            instructions: (1000 << i) as f64,
            changed: 1 << i,
            blocked: false,
        });
    }
    for law in [Law::Flat, Law::Residual] {
        assert!(brackets("x", law, DECODE, &reads, true).is_empty());
    }
    let mut extra = reads.clone();
    extra.push(Reading {
        input: f64::INFINITY,
        revisions: 20,
        ..Default::default()
    });
    assert_eq!(
        brackets("x", Law::Flat, DECODE, &extra, true),
        brackets("x", Law::Flat, DECODE, &reads, true)
    );
    println!("ignored fifth reading");
    std::panic::set_hook(Box::new(|_| {}));
    assert!(
        std::panic::catch_unwind(|| brackets("x", Law::Flat, DECODE, &reads[..3], true)).is_err()
    );
    println!("refused three readings");
    for (a, b) in [(u64::MAX, i64::MAX as u64), (i64::MIN as u64, 0)] {
        overflow(
            "delta",
            || delta(&[("a".into(), a)], &[("a".into(), b)]),
            vec![("a".into(), i64::MIN)],
        );
    }
    let same = vec![("open".into(), u64::MAX), ("open".into(), 1)];
    overflow(
        "kind",
        || drive::by_kind(&same)["input"].as_u64().unwrap(),
        0,
    );
    let cross = vec![("open".into(), u64::MAX), ("layout".into(), 1)];
    overflow("total", || drive::total(&cross), 0);
    assert_eq!(drive::by_kind(&cross)["input"].as_u64(), Some(u64::MAX));
    let unbilled = vec![("apply".into(), u64::MAX), ("apply".into(), 1)];
    assert_eq!(drive::total(&unbilled), 0);
    println!("independent total and kind");
}
