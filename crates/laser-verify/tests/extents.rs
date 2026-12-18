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
