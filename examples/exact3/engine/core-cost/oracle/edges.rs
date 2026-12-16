use exact_core_cost::{delta, drive, judge::*};

fn overflow<T: std::fmt::Debug + PartialEq>(
    name: &str,
    f: impl FnOnce() -> T + std::panic::UnwindSafe,
    value: T,
) {
    let v = std::panic::catch_unwind(f);
    if cfg!(any(cc_checked, all(debug_assertions, not(cc_wrapping)))) {
        assert!(v.is_err(), "{name} must panic in debug");
        println!("{name} debug overflow");
    } else {
        assert_eq!(v.unwrap(), value);
        println!("{name} release wrap");
    }
}
fn audit_phases() -> Vec<(String, u64)> {
    [
        ("layout", 0),
        ("take ", 697401),
        ("take", 0),
        ("blocked-publication", u64::MAX - 1),
        ("acknowledge", u64::MAX),
        ("take", 866481),
    ]
    .map(|(s, n)| (s.into(), n))
    .to_vec()
}
fn main() {
    #[cfg(any(cc_checked, all(debug_assertions, not(cc_wrapping))))]
    {
        let panic =
            std::panic::catch_unwind(|| Reading::of(&audit_phases(), &[1, 2, 1], 0)).unwrap_err();
        assert_eq!(
            panic.downcast_ref::<&str>(),
            Some(&"no subject has a layout entry")
        );
        println!("layout assertion precedes total overflow");
    }
    for n in [1, 2, 3, (1usize << 32) + 7, usize::MAX] {
        let row = rows_laws(n);
        println!("row targets {n} {row:?}");
        for (subject, op, _) in row {
            if n == usize::MAX && matches!(op, drive::Op::Insert(usize::MAX)) {
                continue;
            }
            println!("row name {}", rows_name(subject, op, n));
        }
    }
    overflow("matrix zero", || drive::Op::matrix(0).len(), 16);
    overflow(
        "position max",
        || drive::Op::Press(usize::MAX).name(10),
        "press-middle".to_owned(),
    );
    for changed in [false, true] {
        let b = exact_core_cost::notes::list(32769, changed);
        println!(
            "notes bytes {} hash {}",
            b.len(),
            b.iter()
                .fold(0u64, |acc, &c| acc.wrapping_mul(31).wrapping_add(c as u64))
        );
    }
    let anchor = "      for item in list key=item.id:\n        Counter(item=item)\n";
    for size in [0, (1 << 20) - 13] {
        let input = format!("{}{anchor}猫", ".".repeat(size));
        let changed = exact_core_cost::scroll_source(&input);
        assert!(changed.ends_with("Counter(item=item)\n猫"));
        println!("edited bytes {}", changed.len());
    }
    let long = "猫".repeat(360000);
    let diagnostics = judge(&long, Law::Flat, &[1., 1., 1., 10000.]);
    assert!(!diagnostics.is_empty());
    assert!(diagnostics.iter().all(|line| line.starts_with(&long)));
    assert!(judge(&long, Law::Flat, &[1.; 4]).is_empty());
    println!("long verdicts {}", diagnostics.len());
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
    // The pinned release profile aborts on panic. Isolate that refusal
    // and require Rust panic output, so a signal alone cannot pass.
    if std::env::args().nth(1).as_deref() == Some("--short") {
        let _ = brackets("x", Law::Flat, DECODE, &reads[..3], true);
        return;
    }
    let short = std::process::Command::new(std::env::current_exe().unwrap())
        .arg("--short")
        .output()
        .unwrap();
    assert!(!short.status.success());
    assert!(String::from_utf8_lossy(&short.stderr).contains("panicked at"));
    std::panic::set_hook(Box::new(|_| {}));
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
    publication();
}

// A caller can pass a nonempty sample to present. Debug overflow must
// preserve the writes before the failing field, including publications.
fn publication() {
    use exact_core_cost::{decode, product};
    use exact_engine_api::Engine;
    use exact_engine_cost::Sample;
    use exact_scene::Snapshot;
    for field in 0..3 {
        let plan = decode(product::rows::BYTES);
        let mut engine = product::rows::core(&plan);
        engine.open("/").unwrap();
        let mut s = Sample::default();
        match field {
            0 => s.bytes = usize::MAX,
            1 => s.changed = usize::MAX,
            _ => s.revisions = usize::MAX,
        }
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            drive::present(
                &mut engine,
                &mut Snapshot::default(),
                &mut s,
                &drive::Options::default(),
            );
        }));
        assert_eq!(
            result.is_err(),
            cfg!(any(cc_checked, all(debug_assertions, not(cc_wrapping))))
        );
        println!(
            "publication {field} {} {} {} {:?}",
            s.bytes, s.changed, s.revisions, s.publications
        );
    }
}
