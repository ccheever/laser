use exact_js_admit::*;

#[test]
fn beyond_old_limit() {
    let src = " ".repeat(238_609_293);
    let r = admit_source(&src, ModuleOrigin::AppAuthored, Default::default());
    let (text, rewritten) =
        admit_and_rewrite_traps(&src, ModuleOrigin::NodeModules, Default::default()).unwrap();
    assert_eq!(text, src);
    assert_eq!(rewritten, r);
    assert!(r.passed() && r.bridged_e14.is_empty() && r.guarded_probes.is_empty());
}

#[test]
fn grow_both_loans() {
    let src = "!".repeat(20_000) + "function f(){window}";
    let (text, r) =
        admit_and_rewrite_traps(&src, ModuleOrigin::NodeModules, Default::default()).unwrap();
    assert!(r.passed_after_trap_rewrite() && !r.passed());
    assert_eq!(r.admitted_traps.len(), 1);
    assert!(text.starts_with(&src[..20_000]));
    assert!(text.contains("ExactForbiddenGlobalError"));
}
