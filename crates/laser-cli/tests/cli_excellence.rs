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
