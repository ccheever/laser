//! Step 6.0b Rust-side `--lean` repair packet test suite (`LLP 0020.000 §1.2`).
//!
//! Verifies that `build_module_lsrw_with_diags` + `reconcile_lean_residuals` + `laser verify --lean [--json]`
//! emit accurate `(fn, line:col, reason_code, hint)` repair packets across all 4 required failure modes
//! while keeping `Checker.lean` and the 6-file Lean soundness proof 100% frozen:
//! 1. `examples/http_head.lsr` (real corpus file with unproved `pos >= 1` site + dropped invariant);
//! 2. Wrapping-sub guard (`len -% i < 2` -> `LEAN_NONLINEAR_OR_WRAP` with linear-guard hint);
//! 3. Broken loop invariant (`LEAN_CUTPOINT_FAIL` + `LEAN_CERT_MISSING`);
//! 4. Recursive SCC (`LEAN_RECURSIVE_OR_FORWARD_CALL`);
//! 5. Synthetic `LEAN_CHECKER_MISMATCH` detection when a producer-emitted cert is not approved.
//!
//! @ref LLP 0020.000#12-step-60b--strictly-rust-side---lean-repair-packets-zero-churn-to-bigstepsoundnesslean — Step 6.0b tests

use std::path::PathBuf;
use std::process::Command;

use laser_ir::elaborate_source;
use laser_verify::{
    build_module_lsrw_with_diags, find_lean_check_bin, reconcile_lean_residuals, run_lean_check,
    verify_module, LeanCheckMask, LeanFnMask, LeanRejectReason,
};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

#[test]
fn step_60b_rust_side_lean_repair_packets_all_4_failure_modes_and_cli_json() {
    let lean_bin = find_lean_check_bin().expect("laser-lean-check missing");
    let tmp = std::env::temp_dir().join(format!("laser_step60b_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    let root = repo_root();

    // ------------------------------------------------------------------
    // Mode 1: Unproved `pos >= 1` missing guard (`LEAN_CERT_MISSING` with concrete hint!)
    // (Note: `examples/http_head.lsr` is now 10/10 Lean-certified as of Step 17.1, so we exercise
    //  a dedicated unguarded `pos - 1` fixture for `LEAN_CERT_MISSING` AND verify `http_head.lsr`
    //  reports 0 residuals / 10/10 Lean!)
    // ------------------------------------------------------------------
    let http_src = std::fs::read_to_string(root.join("examples/http_head.lsr")).unwrap();
    let mut http_m = elaborate_source("http_head", &http_src);
    assert!(!http_m.has_errors(), "{:?}", http_m.diagnostics);
    let _ = verify_module(&mut http_m);
    let (lsrw, total_sites, diag_table) =
        build_module_lsrw_with_diags(&http_m, "h_http", "s_http");
    let lsrw_path = tmp.join("http_head.lsrw");
    std::fs::write(&lsrw_path, &lsrw).unwrap();
    let mask = run_lean_check(&lean_bin, &lsrw_path, total_sites, None).unwrap();
    assert_eq!(mask.approved_sites, mask.total_sites, "http_head is 100% Lean after Step 17.1");
    let http_res = reconcile_lean_residuals(&http_m, &diag_table, &mask);
    assert!(http_res.is_empty(), "http_head should have 0 Lean residuals: {http_res:?}");

    let missing_guard_src = r#"
pub fn unguarded_prev(in rx_buf: Slice[u8], in pos: u32) -> u8
  facets: no_gc
  requires: pos < rx_buf.len
{
  return rx_buf.at(pos - 1)
}
"#;
    let mut mg_m = elaborate_source("missing_guard", missing_guard_src);
    assert!(!mg_m.has_errors(), "{:?}", mg_m.diagnostics);
    let _ = verify_module(&mut mg_m);
    let (lsrw_mg, sites_mg, table_mg) =
        build_module_lsrw_with_diags(&mg_m, "h_mg", "s_mg");
    let mg_path = tmp.join("missing_guard.lsrw");
    std::fs::write(&mg_path, &lsrw_mg).unwrap();
    let mask_mg = run_lean_check(&lean_bin, &mg_path, sites_mg, None).unwrap();
    let res = reconcile_lean_residuals(&mg_m, &table_mg, &mask_mg);
    assert!(
        !res.is_empty(),
        "unguarded_prev must report Lean residuals for its uncertified `pos - 1` sites"
    );
    assert!(
        res.iter().any(|r| r.fn_name == "unguarded_prev"
            && r.reason == LeanRejectReason::CertMissing
            && r.detail.contains("pos >= 1")
            && !r.hint.is_empty()),
        "unguarded_prev must explain missing `pos >= 1` goal cleanly: {res:?}"
    );
    assert!(
        res.iter()
            .all(|r| r.reason != LeanRejectReason::CheckerMismatch),
        "unguarded_prev should have 0 LEAN_CHECKER_MISMATCH: {res:?}"
    );

    // ------------------------------------------------------------------
    // Mode 2: Wrapping-sub guard (`s.len -% i < 2`) -> LEAN_NONLINEAR_OR_WRAP
    // ------------------------------------------------------------------
    let wrap_src = r#"
@export_abi
pub fn wrap_sub_guard(in s: Slice[u8], in i: u32) -> u8
  facets: no_gc
  requires: i <= s.len
{
  if (s.len -% i) < 2 {
    return 0
  }
  return s.at(i +% 1)
}
"#;
    let mut wrap_m = elaborate_source("wrap_sub_guard", wrap_src);
    assert!(!wrap_m.has_errors(), "{:?}", wrap_m.diagnostics);
    let _ = verify_module(&mut wrap_m);
    let (lsrw_w, sites_w, table_w) = build_module_lsrw_with_diags(&wrap_m, "hw", "sw");
    let p_w = tmp.join("wrap_sub.lsrw");
    std::fs::write(&p_w, &lsrw_w).unwrap();
    let mask_w = run_lean_check(&lean_bin, &p_w, sites_w, None).unwrap();
    let res_w = reconcile_lean_residuals(&wrap_m, &table_w, &mask_w);
    assert!(
        res_w.iter().any(|r| r.fn_name == "wrap_sub_guard"
            && r.reason == LeanRejectReason::NonlinearOrWrap
            && r.hint.contains("-%")),
        "wrapping-sub guard must surface LEAN_NONLINEAR_OR_WRAP with linear-guard hint: {res_w:?}"
    );

    // ------------------------------------------------------------------
    // Mode 3: Broken loop invariant -> LEAN_CUTPOINT_FAIL
    // ------------------------------------------------------------------
    let broken_inv_src = r#"
@export_abi
pub fn broken_loop_inv(in s: Slice[u8]) -> u8
  facets: no_gc
  requires: s.len >= 4
{
  var acc: u32 = 0
  var idx: u32 = 0
  while idx < s.len {
    invariant acc <= 10
    acc = acc +% 3
    let b: u8 = s.at(acc)
    idx = idx +% 1
    if b == 99 {
      break
    }
  }
  return 0
}
"#;
    let mut inv_m = elaborate_source("broken_inv", broken_inv_src);
    assert!(!inv_m.has_errors(), "{:?}", inv_m.diagnostics);
    let _ = verify_module(&mut inv_m);
    let (lsrw_i, sites_i, table_i) = build_module_lsrw_with_diags(&inv_m, "hi", "si");
    let p_i = tmp.join("broken_inv.lsrw");
    std::fs::write(&p_i, &lsrw_i).unwrap();
    let mask_i = run_lean_check(&lean_bin, &p_i, sites_i, None).unwrap();
    let res_i = reconcile_lean_residuals(&inv_m, &table_i, &mask_i);
    assert!(
        res_i.iter().any(|r| r.fn_name == "broken_loop_inv"
            && r.reason == LeanRejectReason::CutpointFail),
        "broken loop invariant must emit LEAN_CUTPOINT_FAIL: {res_i:?}"
    );

    // ------------------------------------------------------------------
    // Mode 4: Recursive SCC -> LEAN_RECURSIVE_OR_FORWARD_CALL
    // ------------------------------------------------------------------
    let rec_src = r#"
@export_abi
pub fn rec_scan(in s: Slice[u8], in i: u32) -> u8
  facets: no_gc
  requires: i < s.len
{
  let b: u8 = s.at(i)
  if (i +% 1) < s.len {
    return rec_scan(s: s, i: i +% 1)
  }
  return b
}
"#;
    let mut rec_m = elaborate_source("rec_scc", rec_src);
    assert!(!rec_m.has_errors(), "{:?}", rec_m.diagnostics);
    let _ = verify_module(&mut rec_m);
    let (lsrw_r, sites_r, table_r) = build_module_lsrw_with_diags(&rec_m, "hr", "sr");
    let p_r = tmp.join("rec_scc.lsrw");
    std::fs::write(&p_r, &lsrw_r).unwrap();
    let mask_r = run_lean_check(&lean_bin, &p_r, sites_r, None).unwrap();
    assert!(
        !mask_r.fn_masks[0].cutpoints_ok,
        "recursive SCC must fail cutpoints_ok fail-closed"
    );
    let res_r = reconcile_lean_residuals(&rec_m, &table_r, &mask_r);
    assert!(
        res_r.iter().any(|r| r.fn_name == "rec_scan"
            && r.reason == LeanRejectReason::RecursiveOrForwardCall),
        "recursive SCC must emit LEAN_RECURSIVE_OR_FORWARD_CALL: {res_r:?}"
    );

    // ------------------------------------------------------------------
    // Mode 5: Synthetic LEAN_CHECKER_MISMATCH (producer emitted cert, checker rejected site)
    // ------------------------------------------------------------------
    let ok_src = r#"
@export_abi
pub fn ok_at(in s: Slice[u8]) -> u8
  facets: no_gc
  requires: s.len >= 1
{
  return s.at(0)
}
"#;
    let mut ok_m = elaborate_source("ok_at", ok_src);
    assert!(!ok_m.has_errors(), "{:?}", ok_m.diagnostics);
    let _ = verify_module(&mut ok_m);
    let (_, _, table_ok) = build_module_lsrw_with_diags(&ok_m, "ho", "so");
    let fake_reject_mask = LeanCheckMask {
        fn_masks: vec![LeanFnMask {
            fn_id: 0,
            cutpoints_ok: true,
            approved_sites: vec![], // producer certified site 0, but checker did not approve it!
            certified_ens: vec![],
        }],
        total_sites: 1,
        approved_sites: 0,
    };
    let res_mismatch = reconcile_lean_residuals(&ok_m, &table_ok, &fake_reject_mask);
    assert!(
        res_mismatch.iter().any(|r| r.reason == LeanRejectReason::CheckerMismatch),
        "producer-certified site rejected by checker MUST flag LEAN_CHECKER_MISMATCH: {res_mismatch:?}"
    );

    // ------------------------------------------------------------------
    // CLI integration check: `laser verify --lean --json` on unguarded fixture AND `http_head.lsr`
    // ------------------------------------------------------------------
    let cli_bin = root.join("target/debug/laser");
    if cli_bin.is_file() {
        let mg_lsr = tmp.join("missing_guard.lsr");
        std::fs::write(&mg_lsr, missing_guard_src).unwrap();
        let out_mg = Command::new(&cli_bin)
            .args(["verify", mg_lsr.to_str().unwrap(), "--lean", "--json"])
            .output()
            .expect("run laser verify missing_guard --lean --json");
        let stdout_mg = String::from_utf8_lossy(&out_mg.stdout);
        assert!(
            stdout_mg.contains("\"lean_residuals\":[")
                && stdout_mg.contains("\"reason_code\":\"LEAN_CERT_MISSING\"")
                && stdout_mg.contains("\"fn\":\"unguarded_prev\""),
            "JSON output missing structured lean_residuals: {stdout_mg}"
        );

        let out = Command::new(&cli_bin)
            .args([
                "verify",
                root.join("examples/http_head.lsr").to_str().unwrap(),
                "--lean",
                "--json",
            ])
            .output()
            .expect("run laser verify --lean --json");
        assert!(
            out.status.success(),
            "laser verify --lean --json failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(
            stdout.contains("\"lean_residuals\":[]")
                && stdout.contains("\"lean_approved_sites\":10,\"lean_total_sites\":10"),
            "examples/http_head.lsr should report 10/10 Lean with empty residuals: {stdout}"
        );
    }

    let _ = std::fs::remove_dir_all(&tmp);
}
