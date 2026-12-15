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

// @ref LLP 0038.000#object-identity — the same program with two emission
// policies must work in both cache orders, with and without imported code.
#[test]
fn forced_checks_reach_objects_headers_and_dependencies() {
    let dir = std::env::temp_dir().join(format!("laser-check-modes-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("probe.lsrk"), "@export_abi\nfn read(src: Slice[u8]) -> u32:\n  facets no_gc\n  if src.len==0: return 0\n  return as_u32(src[0])\n").unwrap();
    fs::write(dir.join("dep.lsr"), "pub fn at(in xs: Slice[u8]) -> u32\n  facets: no_gc\n{\n  if xs.len == 0 { return 0 }\n  return as_u32(xs.at(0))\n}\n").unwrap();
    fs::write(dir.join("root.lsr"), "use dep.{at}\npub fn fetch(in xs: Slice[u8]) -> u32\n  facets: no_gc\n{\n  return at(in xs)\n}\n").unwrap();

    for (input, module) in [("probe.lsrk", "probe"), ("root.lsr", "dep")] {
        let single = module == "probe";
        for (mode, forced_first) in [
            ("--lean", true), ("--lean", false),
            ("--tier1-only", true), ("--tier1-only", false),
        ] {
            let cache = dir.join(format!("cache-{module}-{mode}-{forced_first}"));
            let mut cold = Vec::new();
            for i in 0..4 {
                let force = (i % 2 == 0) == forced_first;
                let mut cmd = Command::new(laser_bin());
                cmd.current_dir(&dir).env("LASER_CACHE_DIR", &cache).args([
                    "build", input, mode, "--emit-abi", "api", "--static-lib", "out.a", "--json",
                ]);
                if single {
                    cmd.args(["--emit-inline-header", "impl.h"]);
                }
                if force {
                    cmd.arg("--force-all-checks");
                }
                let result = cmd.output().unwrap();
                assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
                let report = String::from_utf8(result.stdout).unwrap();
                let hit = if single {
                    format!("\"cache_hit\":{}", i >= 2)
                } else {
                    assert!(report.contains("\"modules\":2,"), "{report}");
                    format!("\"cache_hits\":{},", if i >= 2 { 2 } else { 0 })
                };
                assert!(report.contains(&hit), "{report}");
                assert!(report.contains(&format!("\"checks_elided\":{},", u8::from(!force))), "{report}");
                assert!(report.contains(&format!("\"checks_emitted\":{},", u8::from(force))), "{report}");
                let c = fs::read_to_string(dir.join(format!("api/{module}.c"))).unwrap();
                assert_eq!(c.contains("return LASER_TRAP_BOUNDS;"), force);
                assert_eq!(c.contains("--force-all-checks"), force);
                if single {
                    let header = fs::read_to_string(dir.join("impl.h")).unwrap();
                    assert_eq!(header.contains("return LASER_TRAP_BOUNDS;"), force);
                }
                let archive = fs::read(dir.join("out.a")).unwrap();
                if i < 2 {
                    cold.push(archive);
                } else {
                    assert_eq!(archive, cold[i - 2]);
                }
            }
            assert!(cold[0] != cold[1], "same debug archive for both check modes");
        }
    }
    // Exercise the optional WebAssembly toolchain when installed.
    if Command::new("wasm-ld").arg("--version").output().is_ok_and(|p| p.status.success()) {
        for force in [false, true] {
            let mut cmd = Command::new(laser_bin());
            cmd.current_dir(&dir).env("LASER_CACHE_DIR", dir.join("wasm")).args([
                "build", "probe.lsrk", "--target=wasm32", "--wasm-export", "laser_read",
                "--lean", "--out", "probe.wasm", "--json",
            ]);
            if force {
                cmd.arg("--force-all-checks");
            }
            let output = cmd.output().unwrap();
            assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
            let report = String::from_utf8(output.stdout).unwrap();
            assert!(report.contains("\"lean_approved\":1,"), "{report}");
            assert!(report.contains(&format!("\"checks_emitted\":{},", u8::from(force))), "{report}");
        }
    }
    fs::create_dir(dir.join("only_k")).unwrap();
    fs::copy(dir.join("probe.lsrk"), dir.join("only_k/input.lsrk")).unwrap();
    fs::write(dir.join("invalid.lsr"), "pub fn bad(in xs: Slice[u8], in i: u32) -> u8\n  facets: no_gc\n  certify: no_trap\n{\n  return xs.at(i)\n}\n").unwrap();
    for (input, arg, why) in [
        ("only_k", "--force-all-checks", "pass a .lsrk entry file"),
        ("probe.lsrk", "--force-all-checks=no", "takes no value"),
        ("invalid.lsr", "--force-all-checks", "certif"),
    ] {
        for mode in ["--lean", "--tier1-only"] {
            for _ in 0..2 {
                let out = Command::new(laser_bin())
                    .current_dir(&dir)
                    .env("LASER_CACHE_DIR", dir.join("reject-cache"))
                    .args(["build", input, mode, arg, "--static-lib", "rejected.a"])
                    .output()
                    .unwrap();
                let msg = String::from_utf8_lossy(&out.stderr);
                assert!(!out.status.success() && msg.contains(why), "{input} {msg}");
                assert!(!dir.join("rejected.a").exists());
            }
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn batch_lean_is_a_native_program_option_and_replays_warm_hits() {
    let dir = std::env::temp_dir().join(format!("laser_batch_cli_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let src = dir.join("modules");
    fs::create_dir_all(&src).unwrap();
    let helper = src.join("helper.lsr");
    fs::write(&helper, "pub fn id(in x: u32) -> u32 { return x }\n").unwrap();
    let app = src.join("app.lsr");
    fs::write(
        &app,
        "use helper.{id}\npub fn f(in x: u32) -> u32 { return id(x) }\n",
    )
    .unwrap();
    let abi = dir.join("abi");
    let checker = laser_verify::find_lean_check_bin().unwrap();
    let build = |path: &Path, flags: &[&str], bin: &Path| {
        Command::new(laser_bin())
            .env("LASER_CACHE_DIR", dir.join("cache"))
            .env("LASER_LEAN_CHECK", bin)
            .arg("build")
            .arg(path)
            .args(flags)
            .arg("--emit-abi")
            .arg(&abi)
            .arg("--json")
            .output()
            .unwrap()
    };
    for (path, flags) in [
        (&src, &["--batch-lean", "--tier1-only"][..]),
        (&src, &["--batch-lean=false"]),
        (&src, &["--batch-lean="]),
        (&src, &["--batch-lean=0"]),
        (&src, &["--batch-lean=25"]),
        (&src, &["--batch-lean=-2"]),
        (&src, &["--batch-lean=2", "--tier1-only"]),
        (&src, &["--batch-lean=24", "--batch-lean"]),
        (&src, &["--batch-lean=3", "--batch-lean=3"]),
        (&src, &["--batch-lean", "--asm"]),
        (&src, &["--batch-lean", "--target=wasm32"]),
        (&helper, &["--batch-lean"]),
    ] {
        assert_eq!(build(path, flags, &checker).status.code(), Some(2));
        assert!(!abi.exists());
    }
    for (entry, hits) in [(&src, 0), (&app, 2)] {
        let out = build(entry, &["--batch-lean", "--force-all-checks"], &checker);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let result = String::from_utf8(out.stdout).unwrap();
        assert!(
            result.contains(&format!("\"cache_hits\":{hits}")),
            "{result}"
        );
        assert!(result.contains("\"verification_mode\":\"lean4\""));
        let banner = fs::read_to_string(abi.join("app.c")).unwrap();
        assert!(banner.contains("--lean --force-all-checks --batch-lean"));
        fs::remove_dir_all(&abi).unwrap();
    }
    for flag in ["--batch-lean=1", "--batch-lean=24"] {
        let out = build(&app, &[flag, "--force-all-checks"], &checker);
        assert!(out.status.success());
        assert!(String::from_utf8(out.stdout).unwrap().contains(r#""cache_hits":2"#));
        assert!(fs::read_to_string(abi.join("app.c")).unwrap().contains(flag));
        fs::remove_dir_all(&abi).unwrap();
    }
    // A real executable that cannot complete the batch protocol, even on warm hits.
    let bad = build(
        &src,
        &["--batch-lean", "--force-all-checks"],
        Path::new(laser_bin()),
    );
    assert!(!bad.status.success());
    assert!(!abi.exists());
    fs::remove_dir_all(dir).unwrap();
}
// @ref LLP 0034.004#native-k-modules — no script tools, no implicit
// mutation and no cached success for a changed private claim.
struct KProject(std::path::PathBuf);

impl KProject {
    fn new(name: &str) -> Self {
        let p = std::env::temp_dir().join(format!("laser-k-{name}-{}", std::process::id()));
        fs::create_dir(&p).unwrap();
        Self(p)
    }

    fn put(&self, file: &str, src: &str) {
        fs::write(self.0.join(file), src).unwrap();
    }

    fn invoke(&self, args: &[&str], ok: bool) -> String {
        let out = Command::new(laser_bin())
            .current_dir(&self.0)
            .env("LASER_CACHE_DIR", self.0.join("cache"))
            .env(
                "LASER_LEAN_CHECK",
                laser_verify::find_lean_check_bin().unwrap(),
            )
            .env("LASER_IBEX_SDK", self.0.join("absent"))
            .env("TSC", self.0.join("absent"))
            .args(args)
            .output()
            .unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(out.status.success(), ok, "{args:?} -> {text}");
        assert!(
            out.status.code().is_some() && !text.contains("panicked"),
            "{text}"
        );
        text
    }
}

impl Drop for KProject {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn k_project_reuses_only_unchanged_objects_and_runs_the_selected_diamond() {
    let p = KProject::new("diamond");
    let leaf = "fn offset(x: u32) -> u32:\n\treturn x^1\npub fn adjust(x: u32) -> u32:\n\treturn offset(x)\n";
    p.put("base.lsrk", leaf);
    p.put(
        "base.lsr",
        "pub fn adjust(in x: u32) -> u32 { return 42 }\n",
    );
    for name in ["left", "right"] {
        p.put(&format!("{name}.lsrk"), &format!(
            "from \"base.lsrk\" import adjust\npub fn {name}(x: u32) -> u32:\n\treturn adjust(x)\n"
        ));
    }
    p.put("app.lsrk", "// diamond\nfrom \"left.lsrk\" import left\nfrom \"right.lsrk\" import right\npub fn main(x: u32) -> u32:\n\treturn left(x)+right(x)\n");
    p.put("app.lsr", "pub fn main(in x: u32) -> u32 { return 77 }\n");
    p.put("unused.lsrk", "broken source");
    assert!(
        p.invoke(&["check", "app.lsrk", "--json"], true)
            .contains("\"modules\":4")
    );
    assert!(
        p.invoke(&["check", ".", "--json"], true)
            .contains("\"language\":\"beam\"")
    );
    assert!(
        p.invoke(&["check", ".", "--k-modules"], false)
            .contains("unused.lsrk")
    );
    fs::remove_file(p.0.join("unused.lsrk")).unwrap();
    let all = p.invoke(&["check", ".", "--k-modules", "--json"], true);
    assert!(
        all.contains("\"omitted\":[\"app.lsr\",\"base.lsr\"]"),
        "{all}"
    );
    p.invoke(&["check", "app.lsrk", "--k-modules"], false);
    p.invoke(&["check", "app.lsrk", "--entry", "adjust"], false);
    p.invoke(&["check", "app.lsrk", "--entry", "main", "--json"], true);
    p.invoke(&["verify", "app.lsrk", "--lean"], true);
    p.invoke(&["query", "checks", "app.lsrk", "main", "--json"], true);
    p.invoke(&["query", "effects", "app.lsrk", "main", "--json"], true);
    p.invoke(&["fmt", "app.lsrk", "--check"], true);
    let build = [
        "build",
        "app.lsrk",
        "--lean",
        "--static-lib",
        "app.a",
        "--json",
    ];
    assert!(p.invoke(&build, true).contains("\"cache_hits\":0"));
    let cold = fs::read(p.0.join("app.a")).unwrap();
    let warm = p.invoke(
        &[
            "build",
            ".",
            "--k-modules",
            "--batch-lean",
            "--static-lib",
            "all.a",
            "--json",
        ],
        true,
    );
    assert!(warm.contains("\"cache_hits\":4"), "{warm}");
    assert_eq!(cold, fs::read(p.0.join("all.a")).unwrap());
    assert_eq!(p.invoke(&["run", "app.lsrk", "--", "4"], true).trim(), "10");
    p.put("base.lsrk", &leaf.replace("^1", "^2"));
    let edited = p.invoke(&build, true);
    assert!(edited.contains("\"cache_hits\":3"), "{edited}");
    assert_ne!(cold, fs::read(p.0.join("app.a")).unwrap());
    assert_eq!(p.invoke(&["run", "app.lsrk", "--", "4"], true).trim(), "12");
    let exe = p.invoke(
        &["build", "app.lsrk", "--release", "--exe", "app", "--json"],
        true,
    );
    assert!(exe.contains("\"ibex\":false"), "{exe}");
    let out = Command::new(p.0.join("app")).arg("3").output().unwrap();
    assert!(out.status.success());
    assert_eq!(out.stdout, b"2\n");
    p.invoke(&["build", "app.lsrk", "--exe", "app"], false);
    p.put("right.lsrk", "pub fn adjust(x: u32) -> u32:\n\treturn x\npub fn right(x: u32) -> u32:\n\treturn adjust(x)\n");
    let dup = p.invoke(&["build", "app.lsrk", "--exe", "collision"], false);
    assert!(dup.contains("duplicate native export"), "{dup}");
    assert!(!p.0.join("collision").exists());
}

#[test]
fn k_project_checks_provider_modes_and_rejects_ambiguous_imports() {
    let p = KProject::new("imports");
    let provider = "pub fn set(edit dst: Slice[u32]) -> u32:\n\tfacets no_gc\n\tcertify no_alloc\n\tdst[0]=11\n\treturn dst[0]\n";
    let src = "// header\nfrom \"helper.lsrk\" import set\npub fn go(edit dst: Slice[u32]) -> u32:\n\tfacets no_gc\n\tcertify no_alloc\n\treturn set(edit dst:)\n";
    p.put("helper.lsrk", provider);
    p.put("app.lsrk", src);
    let build = ["build", "app.lsrk", "--json"];
    assert!(p.invoke(&build, true).contains("\"checks_elided\":1"));
    let forced = p.invoke(&["build", "app.lsrk", "--force-all-checks", "--json"], true);
    assert!(
        forced.contains("\"cache_hits\":0") && forced.contains("\"checks_elided\":0"),
        "{forced}"
    );
    assert!(p.invoke(&build, true).contains("\"cache_hits\":2"));
    for bad in ["dst", "dst:", "edit other: dst", "inout dst"] {
        p.put(
            "app.lsrk",
            &src.replace("set(edit dst:)", &format!("set({bad})")),
        );
        let err = p.invoke(&["check", "app.lsrk", "--json"], false);
        assert!(
            err.contains("\"file\":\"app.lsrk\"") && err.contains("\"line\":6"),
            "{err}"
        );
        p.invoke(&build, false);
    }
    p.put("app.lsrk", src);
    p.put(
        "helper.lsrk",
        "pub fn set(dst: Slice[u32]) -> u32:\n\treturn dst.len\n",
    );
    assert!(p.invoke(&build, false).contains("LSR0107"));
    p.put(
        "helper.lsrk",
        &provider.replace("pub fn", "@export_abi\nfn"),
    );
    assert!(p.invoke(&build, false).contains("LSR0203"));
    p.put(
        "helper.lsrk",
        &format!("from \"app.lsrk\" import go\n{provider}"),
    );
    assert!(p.invoke(&build, false).contains("LSR0201"));
    p.put("helper.lsrk", provider);
    for bad in [
        "../helper.lsrk",
        "helper.lsr",
        "absent.lsrk",
        "laser_rt.lsrk",
    ] {
        p.put("app.lsrk", &src.replace("helper.lsrk", bad));
        p.invoke(&build, false);
    }
    p.put("app.lsrk", &src.replace("import set", "import set, set"));
    p.invoke(&build, false);
    // @ref LLP 0034.002#mixed-imports-in-k-callers — formatting a
    // mixed header needs no script tools. The native library path still
    // refuses callbacks, and duplicate imported names remain invalid.
    let mixed = format!("from \"app.ts\" import call\n{src}");
    p.put("app.lsrk", &mixed);
    let fmt = ["fmt", "app.lsrk", "--stdout"];
    assert_eq!(p.invoke(&fmt, true), mixed);
    p.invoke(&build, false);
    p.put("app.lsrk", &mixed.replace("import call", "import set"));
    assert!(p.invoke(&fmt, false).contains("duplicate imported name"));
    p.put("app.lsrk", &format!("from \"other.ts\" import score\n{mixed}"));
    assert!(p.invoke(&fmt, false).contains("expected one TypeScript import"));
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("helper.lsrk", p.0.join("alias.lsrk")).unwrap();
        p.put("app.lsrk", &src.replace("helper.lsrk", "alias.lsrk"));
        p.invoke(&build, false);
    }
}

#[test]
fn k_project_replays_private_transitive_promises_before_publication() {
    let p = KProject::new("claims");
    let base = "pub fn apply(x: u32) -> u32:\n\tfacets no_gc\n\tcertify no_alloc\n\treturn x\n";
    let valid = "fn hidden(x: u32) -> u32:\n\tensures result==x\n\treturn x\n";
    let invalid = "fn hidden(src: Slice[u8]) -> u32:\n\tfacets no_gc\n\tcertify no_trap\n\treturn as_u32(src[0])\n";
    p.put(
        "mid.lsrk",
        "from \"base.lsrk\" import apply\npub fn work(x: u32) -> u32:\n\treturn apply(x)\n",
    );
    p.put(
        "app.lsrk",
        "from \"mid.lsrk\" import work\npub fn main(x: u32) -> u32:\n\treturn work(x)\n",
    );
    for bad in [invalid, &valid.replace("return x", "return x^1"), invalid] {
        p.put("base.lsrk", &format!("{base}{bad}"));
        for cmd in [
            &["build", "app.lsrk", "--exe", "bad"][..],
            &["build", "app.lsrk", "--batch-lean=24", "--exe", "bad"],
            &["run", "app.lsrk", "--batch-lean", "--", "11"],
            &["check", "app.lsrk", "--entry", "main"],
            &["run", "app.lsrk", "--", "11"],
            &["verify", "app.lsrk", "--lean"],
            &["build", "app.lsrk", "--batch-lean", "--static-lib", "bad.a"],
            &["build", "app.lsrk", "--tier1-only", "--static-lib", "bad.a"],
        ] {
            let err = p.invoke(cmd, false);
            assert!(
                err.contains("hidden") || err.contains("certify") || err.contains("ensures"),
                "{err}"
            );
        }
        assert!(!p.0.join("bad").exists() && !p.0.join("bad.a").exists());
        p.put("base.lsrk", &format!("{base}{valid}"));
        let verified = p.invoke(&["check", "app.lsrk", "--entry", "main", "--json"], true);
        assert!(
            verified.contains("native_certification") && verified.contains("base.lsrk"),
            "{verified}"
        );
        assert_eq!(
            p.invoke(&["run", "app.lsrk", "--", "11"], true).trim(),
            "11"
        );
        p.invoke(&["build", "app.lsrk", "--batch-lean"], true);
    }
}

#[test]
fn k_project_handles_native_bytes_and_preserves_entry_guards() {
    use std::io::Write;
    use std::process::Stdio;
    let p = KProject::new("bytes");
    for name in ["app.lsrk", "lines.lsrk"] {
        fs::copy(repo_root().join("examples/native_lines").join(name), p.0.join(name)).unwrap();
        p.invoke(&["fmt", name, "--check"], true);
    }
    let report = p.invoke(&["build", "app.lsrk", "--exe", "lines", "--json"], true);
    assert!(report.contains("\"ibex\":false") && report.contains("no_alloc"), "{report}");
    let batched = p.invoke(
        &["build", "app.lsrk", "--batch-lean=24", "--exe", "parallel", "--json"],
        true,
    );
    assert_eq!(report, batched.replace(r#""exe":"parallel""#, r#""exe":"lines""#));
    for args in [
        &["run", "app.lsrk", "--batch-lean=0"][..],
        &["build", "app.lsrk", "--batch-lean=25", "--exe", "bad"],
        &["run", "app.lsrk", "--batch-lean", "--batch-lean=4"],
        &["run", "lines.lsrk", "--entry", "breaks", "--batch-lean=1"],
    ] {
        assert!(p.invoke(args, false).contains("--batch-lean"));
    }
    assert!(!p.0.join("bad").exists());
    for (data, answer) in [
        (&b""[..], "0\n"),
        (b"\n", "1\n"),
        (b"one\n\n", "2\n"),
        (b"\0\xff\nsecond", "2\n"),
    ] {
        let mut run = Command::new(p.0.join("lines"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        run.stdin.take().unwrap().write_all(data).unwrap();
        let out = run.wait_with_output().unwrap();
        assert!(out.status.success());
        assert_eq!(out.stdout, answer.as_bytes());
    }
    p.put("value.lsrk", "pub fn get(x: u32) -> u32:\n\trequires x<10\n\treturn x\n");
    p.put("guard.lsrk", "from \"value.lsrk\" import get\npub fn main(x: u32) -> u32:\n\trequires x<10\n\treturn get(x)\npub fn test_get() -> bool:\n\treturn get(5)==5\n");
    p.invoke(&["test", "guard.lsrk"], true);
    assert_eq!(p.invoke(&["run", "guard.lsrk", "--", "9"], true).trim(), "9");
    assert!(p.invoke(&["run", "guard.lsrk", "--", "10"], false).contains("Native("));
    assert!(p.invoke(&["run", "guard.lsrk", "--batch-lean=24", "--", "10"], false)
        .contains("Native("));
    assert_eq!(p.invoke(&["run", "guard.lsrk", "--batch-lean", "--", "8"], true).trim(), "8");
    p.put("value.lsrk", "pub fn get(x: u32) -> u32:\n\trequires x<10\n\trequires x>=10\n\treturn x\n");
    for cmd in ["verify", "build"] {
        assert!(p.invoke(&[cmd, "guard.lsrk"], false).contains("LSR4002"));
    }
}

#[cfg(unix)]
#[test]
fn k_project_joins_private_launcher_and_prioritizes_failed_proofs() {
    use std::os::unix::fs::PermissionsExt;
    let p = KProject::new("launcher");
    p.put("app.lsrk", "from \"base.lsrk\" import read\npub fn main(x: u32) -> u32:\n\treturn read(x)\n");
    // Reject only the launcher. Drain stdin so even a large generated
    // header reports the intended Clang error instead of a broken pipe.
    p.put("clang", r#"#!/bin/sh
case "$*" in
  *"/launcher.o")
    cat >/dev/null
    echo done > launcher-finished
    echo "test launcher failure" >&2
    exit 2
    ;;
esac
PATH=${PATH#*:}
exec clang "$@"
"#);
    fs::set_permissions(p.0.join("clang"), fs::Permissions::from_mode(0o700)).unwrap();
    let path = std::env::var_os("PATH").unwrap();
    let search = std::env::join_paths(std::iter::once(p.0.clone()).chain(std::env::split_paths(&path))).unwrap();
    for (value, expected) in [("x^1", "ensures"), ("x", "test launcher failure")] {
        p.put("base.lsrk", &format!(
            "pub fn read(x: u32) -> u32:\n\tensures result==x\n\treturn {value}\n"
        ));
        let output = Command::new(laser_bin())
            .env("PATH", &search)
            .env("LASER_LEAN_CHECK", laser_verify::find_lean_check_bin().unwrap())
            .env("LASER_CACHE_DIR", p.0.join("cache"))
            .current_dir(&p.0)
            .args(["build", "app.lsrk", "--exe", "out", "--batch-lean=2"])
            .output().unwrap();
        let error = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{error}");
        assert!(error.contains(expected), "{error}");
        assert!(!p.0.join("out").exists());
        assert!(!fs::read_dir(&p.0).unwrap().any(|e| e.unwrap().file_name().to_string_lossy().starts_with(".laser-")));
        fs::remove_file(p.0.join("launcher-finished")).unwrap();
    }
}

// @ref LLP 0034.002#native-dependencies-of-script-kernels — two script
// roots use the same public spelling and share one verified implementation.
#[test]
#[ignore = "requires a matching Ibex3 SDK, tsc and Lean checker"]
fn script_roots_share_providers_without_sharing_dispatch_slots() {
    let p = KProject::new("script-roots");
    let leaf = "pub fn seed(x: u32) -> u32:\n\tfacets no_gc\n\tcertify no_alloc\n\treturn x+1\n";
    let root = "from \"shared.lsrk\" import seed\npub fn score(x: u32) -> u32:\n\tfacets no_gc\n\tcertify no_alloc\n\treturn seed(x:)\n";
    let script = "import { score as first } from './a';\nimport { score as second } from './b';\nexport function measure(x: number): number {\n  return first(x) * 10 + second(x);\n}\n";
    p.put("a.lsrk", root);
    p.put("b.lsrk", &root.replace("return seed(x:)", "return seed(x:)+2"));
    p.put("shared.lsrk", leaf);
    p.put("unreachable.lsrk", "bad syntax");
    p.put("main.ts", script);
    p.put(
        "app.lsrk",
        "from \"main.ts\" import measure\npub fn main(x: u32) -> u32:\n\treturn measure(x:)+1\n",
    );
    let invoke = |args: &[&str], ok: bool| {
        let out = Command::new(laser_bin()).current_dir(&p.0)
            .env("LASER_CACHE_DIR", p.0.join("cache")).args(args).output().unwrap();
        let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        assert_eq!(out.status.success(), ok, "{args:?}: {text}");
        assert!(!text.contains("panicked"));
        text
    };
    let report = invoke(&["check", "main.ts", "--entry", "measure", "--json"], true);
    assert!(!report.contains("seed") && !report.contains("shared.lsrk"), "{report}");
    assert_eq!(report.matches("\"symbol\":\"score\"").count(), 4);
    let run = || invoke(&["run", "main.ts", "--entry", "measure", "--", "3"], true);
    assert_eq!(run().trim(), "46");
    assert_eq!(invoke(&["run", "app.lsrk", "--release", "--", "3"], true).trim(), "47");

    p.put("shared.lsrk", &leaf.replace("x+1", "x+2"));
    assert_eq!(run().trim(), "57");
    p.put("main.ts", &format!("import {{ seed }} from './shared';\n{}", script.replace("second(x);", "second(x) + seed(x);")));
    assert_eq!(run().trim(), "62");

    p.put("shared.lsrk", &leaf.replace("return x+1", "var a: Arena[u32]=arena_new(x)\n\treturn x+1"));
    for source in ["main.ts", "app.lsrk"] {
        let entry = if source == "main.ts" { "measure" } else { "main" };
        let message = invoke(&["build", source, "--entry", entry, "--exe", "bad"], false);
        assert!(message.contains("no_alloc"), "{message}");
        assert!(!p.0.join("bad").exists());
    }
}

// @ref LLP 0034.002#mixed-imports-in-k-callers — a direct native read
// after a callback must still see the entry's original bytes.
#[test]
#[ignore = "requires a matching Ibex3 SDK, tsc and Lean checker"]
fn mixed_script_entry_keeps_direct_reads_and_loan_lifetimes_separate() {
    use std::{io::Write, process::Stdio};
    let p = KProject::new("mixed-entry");
    p.put(
        "app.lsrk",
        concat!(
            "from \"policy.ts\" import keep\nfrom \"native.lsrk\" import first\n",
            "pub fn main(data: Slice[u8]) -> u32:\n",
            "\tlet old=keep(data:)\n\treturn old*1000+first(data:)\n",
        ),
    );
    let native = concat!(
        "pub fn first(data: Slice[u8]) -> u32:\n\tfacets no_gc\n",
        "\tif data.len==0: return 0\n\treturn as_u32(data[0])\n",
    );
    p.put("native.lsrk", native);
    p.put(
        "policy.ts",
        r#"let kept: Uint8Array | undefined;
export function keep(data: Uint8Array): number {
  const n = kept ? kept.length : 0;
  kept = data.subarray(0).subarray(0);
  if (n > 0 && data.length > 0) data[0] = 125;
  return n;
}
"#,
    );
    for (mode, expected) in [("snapshot", "97\n3100\n"), ("loan", "97\n100\n")] {
        let mut child = Command::new(laser_bin())
            .current_dir(&p.0)
            .env("LASER_CACHE_DIR", p.0.join("cache"))
            .args([
                "run",
                "app.lsrk",
                &format!("--buffers={mode}"),
                "--",
                "--lines",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(b"abc\nde\n").unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(String::from_utf8(out.stdout).unwrap(), expected);
    }
    let changed = format!(
        "{native}\nfn hidden(n: u32) -> u32:\n\tfacets no_gc\n\tensures result==n\n\treturn 0\n"
    );
    p.put("native.lsrk", &changed);
    let out = Command::new(laser_bin())
        .current_dir(&p.0)
        .env("LASER_CACHE_DIR", p.0.join("cache"))
        .args(["build", "app.lsrk", "--exe", "bad"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("ensures"));
    assert!(!p.0.join("bad").exists());
}

// @ref LLP 0034.002#mixed-executable-object-reuse — both entry directions
// check the current implementation, even when its native object is warm.
#[test]
#[ignore = "requires Ibex3, tsc, Lean and a cacheable Clang toolchain"]
fn mixed_object_reuse_follows_generated_code_and_never_replaces_checks() {
    let p = KProject::new("object-reuse");
    let leaf = "pub fn seed(x: u32) -> u32:\n\tfacets no_gc\n\tcertify no_alloc\n\treturn x+1\n";
    let script = "import { score } from './root.lsrk';\nexport function main(x: number): number { return score(x)+1; }\n";
    p.put("leaf.lsrk", leaf);
    p.put("root.lsrk", "from \"leaf.lsrk\" import seed\npub fn score(x: u32) -> u32:\n\tfacets no_gc\n\tcertify no_alloc\n\treturn seed(x:)\n");
    p.put("script.ts", script);
    p.put(
        "app.lsrk",
        "from \"script.ts\" import main\npub fn run(x: u32) -> u32:\n\treturn main(x:)+1\n",
    );
    let build = |entry: &str, name: &str, hits: Option<usize>, expected: Option<u32>| {
        let k = entry == "app.lsrk";
        let mut cmd = Command::new(laser_bin());
        cmd.current_dir(&p.0)
            .env("LASER_CACHE_DIR", p.0.join("cache"))
            .args([
                "build",
                entry,
                "--exe",
                name,
                "--entry",
                if k { "run" } else { "main" },
                "--json",
            ]);
        if hits.is_some() {
            cmd.arg("--cache-mixed");
        }
        let out = cmd.output().unwrap();
        let text = String::from_utf8(out.stdout).unwrap();
        assert_eq!(
            out.status.success(),
            expected.is_some(),
            "{text} {:?}",
            out.stderr
        );
        let dest = p.0.join(name);
        let Some(value) = expected else {
            assert!(text.contains("no_alloc") && !dest.exists(), "{text}");
            return String::new();
        };
        if let Some(n) = hits {
            let total = if k { 3 } else { 2 };
            assert!(
                text.contains(&format!(
                    r#""native_objects":{{"total":{total},"reused":{n}}}"#
                )),
                "{text}"
            );
        } else {
            assert!(!text.contains("native_objects"));
        }
        let run = Command::new(dest).arg("3").output().unwrap();
        assert!(run.status.success());
        assert_eq!(
            String::from_utf8(run.stdout).unwrap().trim(),
            value.to_string()
        );
        text.split_once("\"bundle\":\"")
            .unwrap()
            .1
            .split('"')
            .next()
            .unwrap()
            .to_owned()
    };
    let cold = build("app.lsrk", "cold", Some(0), Some(6));
    assert_eq!(cold, build("app.lsrk", "warm", Some(3), Some(6)));
    assert_eq!(cold, build("app.lsrk", "fresh", None, Some(6)));
    p.put("script.ts", &script.replace("+1;", "+2;"));
    assert_ne!(cold, build("app.lsrk", "script", Some(3), Some(7)));
    p.put("leaf.lsrk", &leaf.replace("x+1", "x+2"));
    build("app.lsrk", "edit", Some(2), Some(8));
    build("script.ts", "direct", Some(2), Some(7));
    p.put(
        "leaf.lsrk",
        &leaf.replace("return x+1", "var a: Arena[u32]=arena_new(x)\n\treturn x+2"),
    );
    for entry in ["app.lsrk", "script.ts"] {
        build(entry, "bad", Some(0), None);
    }
}

// @ref LLP 0034.002#several-byte-views-in-a-native-call — the second
// argument can overlap or outlive a first call. Only snapshots survive a turn.
#[test]
#[ignore = "requires the audited Ibex3 SDK, tsc and Lean checker"]
fn script_kernels_check_every_view_before_using_any() {
    use std::{io::Write, process::Stdio};
    let p = KProject::new("kernel-views");
    p.put(
        "views.lsrk",
        concat!(
            "record Pick:\n\ti: u32\n",
            "pub fn pair(a: Slice[u8], pick: Pick, b: Slice[u8]) -> Pick:\n",
            "\tfacets no_gc\n\tcertify no_alloc\n",
            "\tif a.len<=pick.i or b.len==0: return Pick(i: 0)\n",
            "\treturn Pick(i: as_u32(a[pick.i])*%1000+%as_u32(b[0]))\n",
        ),
    );
    p.put("app.lsrk", "from \"policy.ts\" import read\npub fn main(data: Slice[u8], mode: u32) -> u32:\n\treturn read(data:, mode:)\n");
    p.put(
        "policy.ts",
        r#"import { pair } from "./views.lsrk";
let prior: Uint8Array | undefined;
export function read(data: Uint8Array, mode: number): number {
  let b = data.subarray(1).subarray(1);
  if (mode === 1) b = data;
  if (mode === 2) b = data.subarray(data.length);
  if (mode === 3) b = new Uint8Array([42]);
  if (mode === 4) b = new Uint8ClampedArray(2) as unknown as Uint8Array;
  if (mode === 5 && prior) b = prior;
  prior = data.subarray(0);
  try { return pair(data, {i: 1}, b).i; }
  catch { return 99; }
}
"#,
    );
    for (input, entry, buffers) in [
        ("policy.ts", "read", "snapshot"),
        ("app.lsrk", "main", "loan"),
    ] {
        let exe = p.0.join(buffers);
        let build = Command::new(laser_bin())
            .current_dir(&p.0)
            .env("LASER_CACHE_DIR", p.0.join("cache"))
            .args(["build", input, "--entry", entry, &format!("--buffers={buffers}"), "--exe", buffers])
            .output().unwrap();
        assert!(build.status.success(), "{build:?}");
        let check = |mode: u32, expected: &str, fault: Option<&str>| {
            let mut child = Command::new(&exe)
                .args(["--lines", &mode.to_string()])
                .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
                .spawn().unwrap();
            child.stdin.take().unwrap().write_all(b"abc\ndef\n").unwrap();
            let result = child.wait_with_output().unwrap();
            assert_eq!(result.stdout, expected.as_bytes(), "{buffers} {mode}: {result:?}");
            assert_eq!(result.status.success(), fault.is_none(), "{result:?}");
            if let Some(msg) = fault {
                assert!(String::from_utf8_lossy(&result.stderr).contains(msg), "{result:?}");
            }
        };
        check(0, "98099\n101102\n", None);
        check(1, "98097\n101100\n", None);
        check(2, "0\n0\n", None);
        check(3, "98042\n101042\n", None);
        check(4, "", Some("Type"));
        if buffers == "snapshot" {
            check(5, "98099\n101097\n", None);
        } else {
            check(5, "98099\n", Some("Loan"));
        }
    }
}

#[path = "width/target.rs"]
mod target_sizes;
