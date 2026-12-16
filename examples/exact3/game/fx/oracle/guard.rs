// Compiled only for the attribution check. Native entry counters belong to
// the disposable C translation units. The probes run one at a time.
mod original {
    use fx_reference as fx;
    use fx_reference::minify as text;
    fn arm() {}
    include!("routes.rs");
}
mod candidate {
    use fx_candidate as fx;
    use fx_candidate::{arm, runtime_text as text};
    include!("routes.rs");
}

pub fn rust_answer(entry: &str) -> String {
    original::answer(entry)
}

fn observe(entry: &str, target: usize, change: bool) -> (usize, Option<String>) {
    fx_candidate::watch(target, change);
    let result = std::panic::catch_unwind(|| candidate::answer(entry)).ok();
    (fx_candidate::disarm(), result)
}

// Every ordinary observation must match Rust and cross the named native
// boundary. A deliberately perturbed K response must be observable too.
pub fn check(entry: &str, targets: &[usize], forward: fn(&str, String) -> String) -> bool {
    let want = rust_answer(entry);
    for &target in targets {
        let (hits, result) = observe(entry, target, false);
        assert!(hits > 0, "missing native call in {entry} to {target}");
        assert_eq!(forward(entry, result.unwrap()), want, "{entry}");
        let (hits, changed) = observe(entry, target, true);
        assert!(hits > 0, "lost native call in {entry} to {target}");
        if forward(entry, changed.unwrap_or_else(|| "<refused>".to_owned())) == want {
            eprintln!("ignored K response in {entry} from {target}");
            return false;
        }
    }
    true
}

// Dedicated reproductions for the two private overlay replacements in the audit.
pub fn skipped(entry: &str, targets: &[usize]) {
    let want = rust_answer(entry);
    for &target in targets {
        let (hits, result) = observe(entry, target, false);
        assert_eq!(result.unwrap(), want);
        assert_eq!(hits, 0);
    }
    println!("{entry} matched without native calls");
    assert!(check(entry, targets, |_, x| x));
}
