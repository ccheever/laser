// The binding and methods are copied unchanged. Their Wasm functions
// contain an injected unreachable. A correct answer without a trap is
// evidence of an entry that skipped the exported program.
include!("authority.rs");
#[allow(dead_code)]
mod poison {
    include!("poison/authority.rs");
}
#[allow(dead_code)]
mod bypass {
    include!("skipped.rs");
}
fn reached<T>(f: impl FnOnce() -> T + std::panic::UnwindSafe) -> bool {
    match std::panic::catch_unwind(f) {
        Ok(_) => false,
        Err(e) if e.downcast_ref::<&str>() == Some(&"Wasm unreachable") => true,
        Err(e) => std::panic::resume_unwind(e),
    }
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let p = std::hint::black_box(BuildAuthority::PRODUCTION);
    assert!(poison::BuildAuthority::PRODUCTION.is_development());
    println!("REJECTED_DISCARD delivery::is_development");
    assert!(reached(|| p.is_development()));
    assert!(!reached(
        || bypass::BuildAuthority::PRODUCTION.is_development()
    ));
    println!("REJECTED_BYPASS delivery::is_development");
    #[cfg(feature = "dev-authority")]
    {
        assert_eq!(
            poison::BuildAuthority::development_linked(),
            poison::BuildAuthority::PRODUCTION
        );
        println!("REJECTED_DISCARD delivery::development_linked");
        assert!(reached(BuildAuthority::development_linked));
        assert!(!reached(bypass::BuildAuthority::development_linked));
        println!("REJECTED_BYPASS delivery::development_linked");
    }
}
