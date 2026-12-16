// Same public driver for the unmodified Cargo library and the staged SDK.
use contract::{CompileSession, Stop};
use std::fs;
use std::hint::black_box;
use std::path::Path;
use std::time::Instant;
include!(concat!(env!("TMPDIR"), "/fixtures.rs"));

fn trace(entry: &Path) {
    let mut s = CompileSession::new();
    assert!(s.retained().is_none());
    fs::write(entry, OVERLAY_A).unwrap();
    *s.retained_mut() = s.retention_build(entry, None).kept;
    let original = s.retained().unwrap().clone();
    for (i, src) in [
        Some(OVERLAY_A),
        Some(OVERLAY_B),
        Some(BROKEN),
        None,
        Some(OVERLAY_A),
        Some(OVERLAY_B),
        Some(OVERLAY_B),
        Some(OVERLAY_A),
    ]
    .into_iter()
    .enumerate()
    {
        match src {
            None => fs::remove_file(entry).unwrap(),
            Some(src) => fs::write(entry, src).unwrap(),
        }
        for stop in [Stop::View, Stop::Refusal] {
            let mut loan = s.retained_mut().take();
            assert!(s.retained().is_none());
            let check = s.check_path_reusing(entry, &mut loan, stop);
            *s.retained_mut() = loan;
            println!(
                "{i} {stop:?} {} {} {:?}",
                check.reused,
                s.retained().is_some(),
                check.first
            );
        }
        let offered = s.retained_mut().take();
        let built = s.retention_build(entry, offered);
        println!(
            "{i} build {} {} {} {} {:?} {} {:?}",
            built.kept.is_some(),
            built.reused,
            built.stale,
            built.retention.is_some(),
            built.candidates,
            built.rows.len(),
            built.paths
        );
        *s.retained_mut() = built.kept;
    }
    // A cloned loan can outlive both its original slot and its session.
    drop(s);
    let mut other = CompileSession::new();
    *other.retained_mut() = Some(original);
    let mut loan = other.retained_mut().take();
    let check = other.check_path_reusing(entry, &mut loan, Stop::View);
    assert!(check.reused && loan.is_some());
    println!("transfer {} {:?}", check.reused, check.first);

    let design = entry.with_extension("forma");
    let moved = PIN.replace("reading.pin = reading.pin.base", "reading.pin = ink2");
    let mut prior = None;
    for (i, text) in [PIN, moved.as_str(), "forma t\n\ntheme\n  ink = ", PIN, PIN]
        .into_iter()
        .enumerate()
    {
        fs::write(&design, text).unwrap();
        let result = other.retention_build(entry, prior);
        if i == 1 || i == 4 {
            assert!(result.reused && result.retention.is_some() && !result.stale);
        }
        prior = result.kept;
        let check = other.check_path_reusing(entry, &mut prior, Stop::Refusal);
        println!(
            "design {i} {} {} {} {} {} {:?}",
            result.reused,
            result.stale,
            result.retention.is_some(),
            prior.is_some(),
            check.reused,
            check.first
        );
    }
    fs::remove_file(design).unwrap();
}

fn main() {
    let entry = std::env::current_dir().unwrap().join("app.contract");
    if std::env::args().len() == 1 {
        trace(&entry);
        return;
    }
    let mut s = CompileSession::new();
    fs::write(&entry, OVERLAY_A).unwrap();
    *s.retained_mut() = s.retention_build(&entry, None).kept;
    for n in [10, 200] {
        let start = Instant::now();
        for _ in 0..n {
            let mut loan = s.retained_mut().take();
            let result = s.check_path_reusing(&entry, &mut loan, Stop::View);
            assert!(result.reused && result.first.is_none());
            *s.retained_mut() = loan;
            black_box(s.retained().unwrap());
        }
        if n == 200 {
            println!("{}", start.elapsed().as_nanos());
        }
    }
}
