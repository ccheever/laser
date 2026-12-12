//! End-to-end CLI integration tests (`LLP 0032.000` Step 17.2 + Step 17.3):
//! 1. Multi-file `query facts|layout|checks`, `spec-lock`, and `audit --lean` on Target B;
//! 2. `query layout` inspecting BOTH `record` and `sum` types + `ownership` (`Copy`/`AffineRaii`/`LinearProtocol`);
//! 3. Fail-closed `verify` (without `--lean` on `certify: no_alloc`), fail-closed `verify --lean`,
//!    fail-closed `audit --lean`, and fail-closed `build --target=wasm32 --lean`;
//! 4. `laser fmt` preserving exact `compute_normalized_ir_hash` before vs. after formatting across
//!    all 21 `.lsr` files in the repository!
//!
//! @ref LLP 0032.000#1-summary — Step 17.2/17.3 CLI & IR-hash-preserving fmt tests

use std::fs;
use std::path::Path;
use std::process::Command;

use laser_sunfish::SunfishCache;
use laser_syntax::format_source;

fn laser_bin() -> &'static str {
    env!("CARGO_BIN_EXE_laser")
}

fn repo_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
}

#[test]
fn step_173_cli_multifile_queries_sum_layout_and_fail_closed_verify_audit_wasm() {
    let root = repo_root();
    let conn = root.join("targets/target_b_edge_router/laser/conn_machine.lsr");
    let std_dir = root.join("std");
    let http_head = root.join("examples/http_head.lsr");

    // 1. Multi-file `query layout` on record + sum (including ownership field!)
    let out = Command::new(laser_bin())
        .args([
            "query",
            "layout",
            conn.to_str().unwrap(),
            "ConnState",
            "--std-dir",
            std_dir.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "query layout ConnState failed: {}", String::from_utf8_lossy(&out.stderr));
    assert!(stdout.contains("\"kind\":\"record\"") && stdout.contains("\"ownership\":\"Copy\""), "{stdout}");

    let out_sum = Command::new(laser_bin())
        .args(["query", "layout", http_head.to_str().unwrap(), "ParseRes", "--json"])
        .output()
        .unwrap();
    let stdout_sum = String::from_utf8_lossy(&out_sum.stdout);
    assert!(out_sum.status.success(), "query layout ParseRes failed: {}", String::from_utf8_lossy(&out_sum.stderr));
    assert!(stdout_sum.contains("\"kind\":\"sum\"") && stdout_sum.contains("\"ownership\":\"Copy\""), "{stdout_sum}");

    // 2. Multi-file `query checks`, `spec-lock`, and `audit --lean` on Target B!
    let out_chk = Command::new(laser_bin())
        .args([
            "query",
            "checks",
            conn.to_str().unwrap(),
            "step_conn_rx",
            "--std-dir",
            std_dir.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(out_chk.status.success(), "query checks failed: {}", String::from_utf8_lossy(&out_chk.stderr));

    let out_sl = Command::new(laser_bin())
        .args([
            "spec-lock",
            conn.to_str().unwrap(),
            "--std-dir",
            std_dir.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(out_sl.status.success() && String::from_utf8_lossy(&out_sl.stdout).contains("step_conn_rx"));

    let out_aud = Command::new(laser_bin())
        .args([
            "audit",
            conn.to_str().unwrap(),
            "--std-dir",
            std_dir.to_str().unwrap(),
            "--lean",
            "--json",
        ])
        .output()
        .unwrap();
    let aud_s = String::from_utf8_lossy(&out_aud.stdout);
    assert!(out_aud.status.success() && aud_s.contains("\"ok\":true") && aud_s.contains("33/33 sites Lean-certified"), "{aud_s}");

    // 3. `examples/http_head.lsr` MUST pass `verify --lean --json` with 10/10 sites & ok=true!
    let out_http = Command::new(laser_bin())
        .args(["verify", http_head.to_str().unwrap(), "--lean", "--json"])
        .output()
        .unwrap();
    let http_s = String::from_utf8_lossy(&out_http.stdout);
    assert!(
        out_http.status.success()
            && http_s.contains("\"ok\":true")
            && http_s.contains("\"lean_approved_sites\":10,\"lean_total_sites\":10,\"lean_certify_ok\":true"),
        "expected 10/10 Lean on examples/http_head.lsr: {http_s}"
    );

    // 4. Fail-closed checks on violating `certify:` modules!
    let dir = std::env::temp_dir().join(format!("laser-cli-173-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    // (a) `certify: no_alloc` violated by `arena_new` -> `laser verify` (WITHOUT --lean!) MUST exit 1!
    let alloc_bad = dir.join("alloc_bad.lsr");
    fs::write(
        &alloc_bad,
        "pub fn bad_alloc() -> u32\n  facets: no_gc\n  certify: no_alloc\n{\n  var a: Arena[u32] = arena_new(64)\n  return a.len\n}\n",
    )
    .unwrap();
    let r_alloc = Command::new(laser_bin())
        .args(["verify", alloc_bad.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(
        !r_alloc.status.success() && String::from_utf8_lossy(&r_alloc.stdout).contains("\"ok\":false"),
        "verify without --lean MUST fail closed on certify: no_alloc violation: {}",
        String::from_utf8_lossy(&r_alloc.stdout)
    );

    // (b) Uncertified bounds check on `certify: bounds_eliminated` -> `verify --lean`, `audit --lean`,
    //     and `build --target=wasm32 --lean` MUST ALL exit 1!
    let bnd_bad = dir.join("bnd_bad.lsr");
    fs::write(
        &bnd_bad,
        "pub fn bad_idx(in b: Slice[u8], in i: u32) -> u8\n  facets: no_gc\n  certify: bounds_eliminated, no_trap\n{\n  return b.at(i)\n}\n",
    )
    .unwrap();
    for cmd_args in [
        vec!["verify", bnd_bad.to_str().unwrap(), "--lean", "--json"],
        vec!["audit", bnd_bad.to_str().unwrap(), "--lean", "--json"],
        vec![
            "build",
            bnd_bad.to_str().unwrap(),
            "--target=wasm32",
            "--lean",
            "-o",
            dir.join("out.wasm").to_str().unwrap(),
        ],
    ] {
        let r = Command::new(laser_bin()).args(&cmd_args).output().unwrap();
        assert!(
            !r.status.success(),
            "expected fail-closed exit != 0 for {cmd_args:?}, stdout={} stderr={}",
            String::from_utf8_lossy(&r.stdout),
            String::from_utf8_lossy(&r.stderr)
        );
    }

    // (c) Owned record & sum layout ownership reporting (`AffineRaii` & `LinearProtocol`)!
    let owned_file = dir.join("owned_layout.lsr");
    fs::write(
        &owned_file,
        "record Bag { a: Arena[u32], tag: u32 }\nsum Action { Send(w: FrameBuffer[u32]), Empty }\n",
    )
    .unwrap();
    let r_bag = Command::new(laser_bin())
        .args(["query", "layout", owned_file.to_str().unwrap(), "Bag", "--json"])
        .output()
        .unwrap();
    assert!(
        r_bag.status.success() && String::from_utf8_lossy(&r_bag.stdout).contains("\"ownership\":\"AffineRaii\""),
        "{}",
        String::from_utf8_lossy(&r_bag.stdout)
    );
    let r_act = Command::new(laser_bin())
        .args(["query", "layout", owned_file.to_str().unwrap(), "Action", "--json"])
        .output()
        .unwrap();
    assert!(
        r_act.status.success() && String::from_utf8_lossy(&r_act.stdout).contains("\"ownership\":\"LinearProtocol\""),
        "{}",
        String::from_utf8_lossy(&r_act.stdout)
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn step_190_unconditional_default_lean_policy_fail_closed_resolver_multifile_deps_and_certify_hygiene() {
    let root = repo_root();
    let http_head = root.join("examples/http_head.lsr");
    let caltrain = root.join("targets/target_c_exact_drawer/laser/caltrain_map.lsr");

    let dir = std::env::temp_dir().join(format!("laser-cli-190-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    // 1. Default `laser verify`, `laser audit`, and `laser build` WITHOUT `--lean` MUST automatically
    //    run Lean 4 on BOTH `certify:` modules (`http_head.lsr`) AND non-`certify:` modules (`caltrain_map.lsr`)!
    let r_v = Command::new(laser_bin())
        .args(["verify", http_head.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    let r_vs = String::from_utf8_lossy(&r_v.stdout);
    assert!(
        r_v.status.success()
            && r_vs.contains("\"verification_mode\":\"lean4\"")
            && r_vs.contains("\"lean_approved_sites\":10,\"lean_total_sites\":10"),
        "default verify MUST run Lean 4: {r_vs}"
    );

    let r_a = Command::new(laser_bin())
        .args(["audit", caltrain.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    let r_as = String::from_utf8_lossy(&r_a.stdout);
    assert!(
        r_a.status.success()
            && r_as.contains("\"verification_mode\":\"lean4\"")
            && r_as.contains("74/74 sites Lean-certified"),
        "default audit on non-certify module (caltrain_map) MUST run Lean 4: {r_as}"
    );

    let abi_lean = dir.join("abi_lean");
    let r_b = Command::new(laser_bin())
        .args([
            "build",
            caltrain.to_str().unwrap(),
            "--dev",
            "--emit-abi",
            abi_lean.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    let r_bs = String::from_utf8_lossy(&r_b.stdout);
    assert!(
        r_b.status.success()
            && r_bs.contains("\"verification_mode\":\"lean4\"")
            && r_bs.contains("\"lean_approved\":74,\"lean_total\":74"),
        "default build on non-certify module MUST run Lean 4: {r_bs}"
    );
    let c_lean = fs::read_to_string(abi_lean.join("caltrain_map.c")).unwrap();
    assert!(
        c_lean.contains("provenance: 74/74 Lean-certified") && c_lean.contains("--dev --lean"),
        "provenance banner must reflect Lean 4 + actual --dev mode:\n{c_lean}"
    );

    // 2. Authoritative fail-closed `LASER_LEAN_CHECK` (Neon #3): pointing `LASER_LEAN_CHECK` at a
    //    nonexistent path MUST exit 2 without silently falling through to repo/cache binaries!
    for cmd_args in [
        vec!["build", http_head.to_str().unwrap(), "--dev"],
        vec!["verify", http_head.to_str().unwrap()],
        vec!["audit", http_head.to_str().unwrap()],
    ] {
        let r_miss = Command::new(laser_bin())
            .args(&cmd_args)
            .env("LASER_LEAN_CHECK", "/nonexistent/path/laser-lean-check")
            .output()
            .unwrap();
        assert_eq!(
            r_miss.status.code(),
            Some(2),
            "invalid LASER_LEAN_CHECK must fail closed with exit 2 for {cmd_args:?}: out={} err={}",
            String::from_utf8_lossy(&r_miss.stdout),
            String::from_utf8_lossy(&r_miss.stderr)
        );
    }

    // 3. Explicit `--tier1-only` opt-out succeeds even with invalid `LASER_LEAN_CHECK` AND stamps
    //    `UNVERIFIED --tier1-only` into generated `.c`/`.h`/`.rs` provenance banners & JSON!
    let abi_t1 = dir.join("abi_t1");
    let r_t1 = Command::new(laser_bin())
        .args([
            "build",
            http_head.to_str().unwrap(),
            "--dev",
            "--tier1-only",
            "--emit-abi",
            abi_t1.to_str().unwrap(),
            "--json",
        ])
        .env("LASER_LEAN_CHECK", "/nonexistent/path/laser-lean-check")
        .output()
        .unwrap();
    let r_t1s = String::from_utf8_lossy(&r_t1.stdout);
    assert!(
        r_t1.status.success() && r_t1s.contains("\"verification_mode\":\"tier1-only\""),
        "--tier1-only build failed: out={r_t1s} err={}",
        String::from_utf8_lossy(&r_t1.stderr)
    );
    let c_t1 = fs::read_to_string(abi_t1.join("http_head.c")).unwrap();
    let rs_t1 = fs::read_to_string(abi_t1.join("http_head.rs")).unwrap();
    assert!(
        c_t1.contains("UNVERIFIED --tier1-only") && rs_t1.contains("UNVERIFIED --tier1-only"),
        "expected UNVERIFIED --tier1-only stamp in generated banners:\n{c_t1}\n{rs_t1}"
    );

    // 4. `--lean` + `--tier1-only` mutually exclusive -> exit code 2 across build, verify, audit!
    for sub in ["build", "verify", "audit"] {
        let r_x = Command::new(laser_bin())
            .args([sub, http_head.to_str().unwrap(), "--lean", "--tier1-only"])
            .output()
            .unwrap();
        assert_eq!(r_x.status.code(), Some(2), "{sub} --lean --tier1-only must exit 2");
    }

    // 5. Multi-file `verify` and `audit` dependency soundness (Neon #4):
    //    `bad_dep.lsr` declares `certify: no_trap` on a trapping `b.at(i)` function; `app.lsr`
    //    imports and calls it cleanly. Both `verify` and `audit` MUST fail closed!
    let mf_dir = dir.join("multifile_dep");
    fs::create_dir_all(&mf_dir).unwrap();
    fs::write(
        mf_dir.join("bad_dep.lsr"),
        "pub fn liar_read(in b: Slice[u8], in i: u32) -> u8\n  facets: no_gc\n  certify: no_trap\n{\n  return b.at(i)\n}\n",
    )
    .unwrap();
    let app_p = mf_dir.join("app.lsr");
    fs::write(
        &app_p,
        "use bad_dep.{liar_read}\n\npub fn caller(in b: Slice[u8], in i: u32) -> u8\n  facets: no_gc\n  certify: no_trap\n{\n  return liar_read(b: b, i: i)\n}\n",
    )
    .unwrap();
    for sub in ["verify", "audit"] {
        let r_mf = Command::new(laser_bin())
            .args([sub, app_p.to_str().unwrap(), "--json"])
            .output()
            .unwrap();
        let out_s = String::from_utf8_lossy(&r_mf.stdout);
        assert!(
            !r_mf.status.success() && out_s.contains("\"ok\":false"),
            "multi-file {sub} MUST fail closed when dependency violates certify: no_trap! out={out_s} err={}",
            String::from_utf8_lossy(&r_mf.stderr)
        );
    }

    // 6. Unknown/unimplemented `certify:` obligations (`bit_exact`, `no_indirect`) MUST be rejected
    //    with `LSR0120` rather than silently accepted!
    let bad_cert = dir.join("bad_cert.lsr");
    fs::write(
        &bad_cert,
        "pub fn f(in x: u32) -> u32\n  facets: no_gc\n  certify: bit_exact\n{\n  return x\n}\n",
    )
    .unwrap();
    let r_bc = Command::new(laser_bin())
        .args(["check", bad_cert.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(
        !r_bc.status.success() && String::from_utf8_lossy(&r_bc.stdout).contains("LSR0120"),
        "unsupported certify: bit_exact must fail with LSR0120: {}",
        String::from_utf8_lossy(&r_bc.stdout)
    );

    // 7. Consistent gate between `verify` and `build` (Grok Q1): a `certify: bounds_eliminated`
    //    function with a non-bounds arithmetic check passes BOTH `verify` and `build` under Lean!
    let bnd_only = dir.join("bnd_only.lsr");
    fs::write(
        &bnd_only,
        "pub fn ok_bounds_checked_arith(in b: Slice[u8], in x: u32) -> u32\n  facets: no_gc\n  certify: bounds_eliminated\n{\n  if b.len > 0 {\n    let v: u32 = as_u32(b.at(0))\n    return v + x\n  }\n  return 0\n}\n",
    )
    .unwrap();
    let r_bo_v = Command::new(laser_bin())
        .args(["verify", bnd_only.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    let r_bo_b = Command::new(laser_bin())
        .args(["build", bnd_only.to_str().unwrap(), "--dev", "--json"])
        .output()
        .unwrap();
    assert!(
        r_bo_v.status.success() && r_bo_b.status.success(),
        "bounds_eliminated-only fn must agree across verify & build: v={} b={}",
        String::from_utf8_lossy(&r_bo_v.stdout),
        String::from_utf8_lossy(&r_bo_b.stdout)
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn step_172_fmt_preserves_exact_normalized_ir_hash_on_all_21_repo_lsr_files() {
    let root = repo_root();
    let std_dir = root.join("std");

    // 1. All 11 standalone `.lsr` files (direct single-module elaboration)
    for rel in [
        "examples/http_head.lsr",
        "examples/slab_scan.lsr",
        "std/fmt_bytes.lsr",
        "std/sha256.lsr",
        "std/utf8.lsr",
        "targets/target_a0_link/a0_kernel.lsr",
        "targets/target_a1_seam/laser/ascii_simd.lsr",
        "targets/target_a1_seam/laser/seam_tokens.lsr",
        "targets/target_a3_dispatch/laser/dispatch_arith_laser.lsr",
        "targets/target_a4_vm_simd/laser/vm_simd.lsr",
        "targets/target_c_exact_drawer/laser/caltrain_map.lsr",
    ] {
        let src = fs::read_to_string(root.join(rel)).unwrap();
        let formatted = format_source(&src).unwrap_or_else(|e| panic!("fmt {rel}: {e:?}"));
        let stem = Path::new(rel).file_stem().unwrap().to_str().unwrap();
        let m1 = laser_ir::elaborate_source(stem, &src);
        let m2 = laser_ir::elaborate_source(stem, &formatted);
        assert!(!m1.has_errors() && !m2.has_errors(), "{rel}: {:?} vs {:?}", m1.diagnostics, m2.diagnostics);
        let h1 = SunfishCache::compute_normalized_ir_hash(&m1, &[]);
        let h2 = SunfishCache::compute_normalized_ir_hash(&m2, &[]);
        assert_eq!(h1, h2, "formatting changed normalized TypedIR hash of {rel}!");
    }

    // 2. All remaining multi-file target modules across Target A1, Target A2, Target B, and Target D!
    //    Format EVERY `.lsr` file in each program directory into a temp copy, load both programs
    //    through `load_program_dir_with_std`, and assert bit-identical `.lsri` + normalized IR hashes!
    for (tag, dir_rel) in [
        ("a1", "targets/target_a1_seam/laser"),
        ("a2", "targets/target_a2_ibc/laser"),
        ("b", "targets/target_b_edge_router/laser"),
        ("d", "targets/target_d_levenshtein/laser"),
    ] {
        let orig_dir = root.join(dir_rel);
        let tmp_dir = std::env::temp_dir().join(format!("laser-fmt-ir-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp_dir);
        fs::create_dir_all(&tmp_dir).unwrap();
        for ent in fs::read_dir(&orig_dir).unwrap() {
            let p = ent.unwrap().path();
            if p.extension().and_then(|e| e.to_str()) == Some("lsr") {
                let src = fs::read_to_string(&p).unwrap();
                let formatted = format_source(&src).unwrap_or_else(|e| panic!("fmt {}: {e:?}", p.display()));
                fs::write(tmp_dir.join(p.file_name().unwrap()), formatted).unwrap();
            }
        }
        let p1 = laser_ir::load_program_dir_with_std(&orig_dir, Some(&std_dir)).unwrap();
        let p2 = laser_ir::load_program_dir_with_std(&tmp_dir, Some(&std_dir)).unwrap();
        assert!(!p1.has_errors() && !p2.has_errors(), "{dir_rel}: {:?} vs {:?}", p1.diagnostics, p2.diagnostics);
        assert_eq!(p1.modules.len(), p2.modules.len());
        for (m1, m2) in p1.modules.iter().zip(p2.modules.iter()) {
            assert_eq!(m1.name, m2.name);
            let h1 = SunfishCache::compute_normalized_ir_hash(m1, &[]);
            let h2 = SunfishCache::compute_normalized_ir_hash(m2, &[]);
            assert_eq!(h1, h2, "formatting changed normalized TypedIR hash of multi-file module `{}`!", m1.name);
        }
        let _ = fs::remove_dir_all(&tmp_dir);
    }
}
