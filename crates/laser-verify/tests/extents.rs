//! @ref LLP 0049.015.001#revision — require both the witness and Lean
//! to agree on each call site. The solver cannot approve its own proposal.
use laser_verify::{build_module_lsrw_with_diags, find_lean_check_bin, run_lean_check};
use std::fs;

const RECORDS: &str = include_str!("../../../examples/crossing/pyramid/extents/records.lsrk");
const PYRAMID: &str = include_str!("../../../examples/crossing/pyramid/fern/pyramid.lsrk");

fn check(name: &str, source: &str) -> Vec<(String, String, bool)> {
    let (beam, _, _) = laser_syntax::compact::lower_selection_mapped(source).unwrap();
    let mut ir = laser_ir::elaborate_k(name, &beam, &[], None).0;
    assert!(!ir.has_errors(), "{:?}", ir.diagnostics);
    laser_verify::verify_module(&mut ir);
    let (witness, total, table) = build_module_lsrw_with_diags(&ir, "extent", "spec");
    let mask = find_lean_check_bin().map(|bin| {
        let file = std::env::temp_dir().join(format!("laser-{name}-{}.lsrw", std::process::id()));
        fs::write(&file, witness).unwrap();
        let checked = run_lean_check(&bin, &file, total, None).unwrap();
        fs::remove_file(file).unwrap();
        assert!(
            checked.fn_masks.iter().all(|f| f.cutpoints_ok),
            "{checked:?}"
        );
        checked
    });
    table
        .sites
        .into_values()
        .map(|s| {
            if let Some(m) = &mask {
                let f = m.fn_masks.iter().find(|f| f.fn_id == s.fn_id).unwrap();
                assert_eq!(
                    f.approved_sites.contains(&s.site_id),
                    s.cert_emitted,
                    "{s:?}"
                );
            }
            (s.fn_name, s.site_kind.to_owned(), s.cert_emitted)
        })
        .collect()
}

#[test]
fn reuse_through_nested_calls_without_assuming_entry_success() {
    let sites = check("records", RECORDS);
    assert!(
        sites
            .iter()
            .any(|(n, k, ok)| n == "probe" && k == "arith_overflow" && !ok)
    );
    let calls: Vec<_> = sites
        .iter()
        .filter(|(_, k, _)| k == "call_requires")
        .map(|(name, _, ok)| (name.as_str(), *ok))
        .collect();
    assert_eq!(
        calls,
        [
            ("stage", true),
            ("decode", true),
            ("direct", false),
            ("unrestricted", false),
            ("bounded", true),
            ("stale", false),
            ("wrapped", false),
            ("wrap_entry", false),
            ("joined", false),
        ]
    );
    assert!(
        sites
            .iter()
            .any(|(n, k, ok)| n == "decode" && k == "arith_overflow" && !ok)
    );
    assert!(
        sites
            .iter()
            .any(|(n, k, ok)| n == "decode" && k == "slice_take" && !ok)
    );
}

#[test]
fn paired_slices_need_the_right_stride_on_every_iteration() {
    let shrink = |src: &str| {
        check("pyramid", src)
            .into_iter()
            .filter(|(n, _, _)| n == "shrink")
            .collect::<Vec<_>>()
    };
    let sites = shrink(PYRAMID);
    assert_eq!(sites.len(), 13);
    assert!(sites.iter().all(|(_, _, ok)| *ok));
    for source in [
        PYRAMID.replace("stride=width*4", "stride=width*3"),
        PYRAMID.replace("stride=width*4", "stride=width*%4"),
        PYRAMID
            .replace("let stride=width*4", "var stride=width*4")
            .replace("pos=pos+width", "pos=pos+width\n    stride=width"),
    ] {
        let sites = shrink(&source);
        assert!(
            sites.iter().any(|(_, k, ok)| k == "call_requires" && !ok),
            "{sites:?}"
        );
    }
}

#[test]
fn counted_row_needs_no_handwritten_loop_invariant() {
    let source = include_str!("../../../examples/crossing/pyramid/extents/counted.lsrk");
    let sites = check("counted", source);
    for (name, expected) in [("row", 8), ("shrink", 13)] {
        let group: Vec<_> = sites.iter().filter(|(n, _, _)| n == name).collect();
        assert_eq!(group.len(), expected);
        assert!(group.iter().all(|(_, _, ok)| *ok));
    }
}

#[test]
fn unsupported_or_partial_clauses_keep_the_guard() {
    for req in ["n*%3==3*n", "n*3==3*n and n*n==0", "n*3==3*n and n==0"] {
        let src = RECORDS.replace("n*3==3*n", req);
        let sites = check("negative", &src);
        assert!(
            sites
                .iter()
                .any(|(n, k, ok)| n == "bounded" && k == "call_requires" && !ok),
            "{req}: {sites:?}"
        );
    }
}

// @ref LLP 0049.019.000#revision — the result must carry the caller's
// bound on its own, even when both operands came from the same variable.
const NARROW: &str = include_str!("../../../examples/crossing/line/probes/narrow.lsrk");

#[test]
fn preserve_the_callers_limit_across_a_smaller_result() {
    for (name, source) in [
        ("narrow", NARROW),
        (
            "reverse",
            include_str!("../../../examples/crossing/line/probes/reverse.lsrk"),
        ),
        (
            "search",
            include_str!("../../../examples/crossing/line/probes/p3.lsrk"),
        ),
        (
            "echoed",
            include_str!("../../../examples/crossing/line/probes/echoed.lsrk"),
        ),
        (
            "explicit",
            include_str!("../../../examples/crossing/line/probes/p4.lsrk"),
        ),
    ] {
        let sites = check(name, source);
        assert_eq!(sites.len(), 4);
        assert!(sites.iter().all(|(_, _, ok)| *ok), "{name}: {sites:?}");
    }
    let call = "n=step(current:n,offer:)";
    for source in [
        NARROW.replace("ensures result<current\n\t", ""),
        NARROW.replace("return current-1", "return current+%1"),
        NARROW.replace("requires current>0", "requires current>1"),
        NARROW.replace("if used>data.len", "if used>data.len+%1"),
        NARROW.replace(call, &format!("{call}\n\t\tn=offer")),
        NARROW.replace(call, &format!("{call}\n\t\tif offer>0: n=offer")),
        NARROW.replace(call, &format!("n=offer\n\t\t{call}")),
        NARROW.replace(call, &format!("{call}\n\t\tn=n+%2")),
    ] {
        let sites = check("miss", &source);
        assert!(
            sites
                .iter()
                .any(|(n, k, ok)| n == "drain" && k == "bounds_check" && !ok),
            "{source}\n{sites:?}"
        );
    }
}

#[test]
fn a_result_cannot_cite_its_own_projected_bound() {
    let (beam, _, _) = laser_syntax::compact::lower_selection_mapped(NARROW).unwrap();
    let mut ir = laser_ir::elaborate_k("tamper", &beam, &[], None).0;
    laser_verify::verify_module(&mut ir);
    let (witness, total, _) = build_module_lsrw_with_diags(&ir, "extent", "spec");
    // Freeze the post-call premise order on this probe. Index 8 is the
    // invariant, 18 the callee result. Index 19 is the new conclusion.
    let cert = "(fcg ((8 1) (18 1)) 1)";
    assert_eq!(witness.matches(cert).count(), 1);
    assert!(
        witness.contains("(call 3 0 ((var 2 u32) (var 3 u32)) 5 () 3) (assign 2 u32 (var 5 u32))")
    );
    let Some(bin) = find_lean_check_bin() else {
        assert!(
            std::env::var_os("LASER_LEAN_CHECK").is_none(),
            "configured Lean checker missing"
        );
        eprintln!("No Lean binary. Checked witness shape only.");
        return;
    };
    let file = std::env::temp_dir().join(format!("laser-corrupt-{}.lsrw", std::process::id()));
    // Even a second, identical conclusion must be proved from the original
    // context. A preceding sibling is not an additional premise.
    let bound = "(le ((1 -1) (5 1)) -1)";
    // Include cancelling occurrences of n so dropVar removes the duplicate
    // before the assignment shifts indices in the back-edge certificate.
    let sibling = "(le ((1 -1) (5 1) (2 1) (2 -1)) -1)";
    let twice = witness.replacen(bound, &format!("{bound} {sibling}"), 1);
    for (candidate, valid) in [
        (witness.clone(), true),
        (witness.replace(cert, "(fcg ((19 1)) 1)"), false),
        (witness.replace(cert, "(fcg ((8 1) (17 1)) 1)"), false),
        (twice.replace(cert, &format!("{cert} {cert}")), true),
        (
            twice.replace(cert, &format!("{cert} (fcg ((19 1)) 1)")),
            false,
        ),
        // Appending *all* preceding goals would put the first projection
        // at index 19 + 19, which is equally invalid.
        (
            twice.replace(cert, &format!("{cert} (fcg ((38 1)) 1)")),
            false,
        ),
    ] {
        fs::write(&file, candidate).unwrap();
        let checked = run_lean_check(&bin, &file, total, None).unwrap();
        let caller = checked.fn_masks.iter().find(|m| m.fn_id == 1).unwrap();
        assert_eq!(caller.cutpoints_ok, valid);
        assert_eq!(caller.approved_sites.len(), if valid { 3 } else { 0 });
    }
    fs::remove_file(file).unwrap();
}
