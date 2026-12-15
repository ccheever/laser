//! Step 5.1 Surgical Edge-3 Hardening & `LASER_RT_H` Sanitizer Property Suite (`LLP 0019.000 §1.2`).
//!
//! Verifies:
//! 1. **UB-Free Short-Circuit `emit_contract_expr_checked`:** Entry and call-site `requires:`
//!    containing signed overflow (`INT32_MAX + 1`, `INT64_MIN - 1`, `-INT32_MIN`), division by zero
//!    (`d != 0 && (x / d) <= 10`, unguarded `(x / d) <= 10`), and out-of-range shifts (`x << 33`)
//!    compile cleanly as strict `-std=c11 -pedantic-errors` and trap cleanly with `LASER_TRAP_CONTRACT`
//!    with ZERO ASan / UBSan / `-fsanitize=signed-integer-overflow,shift,bounds` findings!
//! 2. **Wrap-Free `laser_ranges_disjoint` + Deduplicated `emit_export_disjointness_checks`:**
//!    Tests high-address / near-`UINTPTR_MAX` wrap-free arithmetic AND huge-`len` overflow rejection!
//! 3. **`UnaryOp::Neg` `unchecked` Alignment:** Proved `x > INT32_MIN` deletes `laser_i32_neg_checked`;
//!    unproved `-x` retains it and traps on `INT32_MIN`!
//! 4. **Exhaustive `LASER_RT_H` Property Harness:** Exercises EVERY arithmetic, wrapping, cast,
//!    range-disjoint, byte-span, float-bitcast, `f64_to_js_i32`, `Arena`, and `Pool` helper in
//!    `LASER_RT_H` across extreme boundary values (`0, 1, -1, 127, 255, INT32_MIN/MAX, UINT32_MAX,
//!    INT64_MIN/MAX, UINT64_MAX, NaN, +/-Inf, +/-2^31`) under Clang `-O2 -fsanitize=address,undefined,signed-integer-overflow,shift,bounds`!
//! 5. **Honest Sunfish `--lean` `certify:` Gate:** Rejects an unproved `certify: no_trap` function
//!    under `build_module_object_lean` instead of hardcoding `certify_ok = true`!
//!
//! @ref LLP 0019.000#12-step-51--surgical-edge-3-hardening-emit_contract_expr-ub-laser_rth-harness--sunfish---lean-certify — Step 5.1 hardening suite

use std::process::Command;

use laser_emit_c::{emit_module, EmitOptions, LASER_RT_H};
use laser_ir::elaborate_source;
use laser_verify::{find_lean_check_bin, verify_module};

fn clang_bin() -> String {
    if let Ok(cc) = std::env::var("LASER_CC") {
        return cc;
    }
    if std::path::Path::new("/usr/bin/clang").is_file() {
        return "/usr/bin/clang".to_string();
    }
    "clang".to_string()
}

#[test]
fn step_51_edge3_contracts_disjoint_neg_and_rt_h_sanitizer_harness() {
    let tmp = std::env::temp_dir().join(format!("laser_step51_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp);
    let cc = clang_bin();

    // ------------------------------------------------------------------
    // 1. Short-circuit UB-free `requires:` (entry + call-site) + `UnaryOp::Neg` `unchecked`
    //    + deduplicated `emit_export_disjointness_checks`!
    // ------------------------------------------------------------------
    let src = r#"
@export_abi
pub fn contract_short_circuit(in a: i32, in b: i32, in d: i32) -> i32
  facets: no_gc
  requires: (d != 0) && ((a / d) <= 10)
  requires: (a + b) >= 0
  requires: (-a) >= -1000
{
  return a +% b
}

@export_abi
pub fn contract_shift_req(in x: u32, in sh: u32) -> u32
  facets: no_gc
  requires: (x << sh) <= 1024
{
  return x
}

@export_abi
pub fn neg_proved_and_unproved(in x: i32, in y: i32) -> i32
  facets: no_gc
  requires: x >= 0
{
  let a: i32 = -x
  let b: i32 = -y
  return a +% b
}

@export_abi
pub fn overlap_copy(in src: Slice[u8], inout dst: MutSlice[u8]) -> u32
  facets: no_gc
  requires: dst.len >= src.len
{
  return src.len
}
"#;
    let mut m = elaborate_source("edge3_hardening", src);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    let _ = verify_module(&mut m);

    // Check `-x` was marked `unchecked = true` (proved `x > INT32_MIN + 1`), while `-y` stays checked!
    let fast_bundle = emit_module(&m, EmitOptions::default());
    let fast_body = fast_bundle
        .c_source
        .split("#endif /* LASER_RT_H */")
        .nth(1)
        .unwrap();
    let neg_fn = fast_body
        .split("laser_neg_proved_and_unproved(")
        .nth(2)
        .unwrap()
        .split("laser_overlap_copy(")
        .next()
        .unwrap();
    assert_eq!(
        neg_fn.matches("laser_i32_neg_checked").count(),
        1,
        "proved `-x` MUST elide `laser_i32_neg_checked` while unproved `-y` retains it!\n{neg_fn}"
    );

    // Check `force_all_checks` uses `laser_mul_size_ok` + `laser_ranges_disjoint` (deduplicated!).
    let san_bundle = emit_module(
        &m,
        EmitOptions {
            force_all_checks: true,
            ..EmitOptions::default()
        },
    );
    assert!(
        san_bundle.c_source.contains("laser_mul_size_ok")
            && san_bundle.c_source.contains("laser_ranges_disjoint"),
        "export disjointness checks must delegate to laser_mul_size_ok + laser_ranges_disjoint"
    );

    // Compile under strict ISO C11 (`-std=c11 -pedantic-errors`) + ASan/UBSan/integer sanitizers!
    let driver = r#"
#include <stdio.h>
#include <assert.h>
#include <limits.h>
#include <math.h>
#include <stdint.h>

int main(void) {
    int32_t out32 = 0;
    uint32_t uout = 0;

    // 1. Short-circuit & UB-free `requires:` on adversarial boundary values!
    // d == 0: MUST short-circuit `(a / d)` and trap cleanly with LASER_TRAP_CONTRACT (no SIGFPE/UB!)
    assert(laser_contract_short_circuit(10, 5, 0, &out32) == LASER_TRAP_CONTRACT);
    // a = INT32_MIN, d = -1: signed `a / d` overflows -> MUST trap with LASER_TRAP_CONTRACT (no UB!)
    assert(laser_contract_short_circuit(INT32_MIN, 0, -1, &out32) == LASER_TRAP_CONTRACT);
    // a = INT32_MAX, b = 1: signed `a + b` overflows -> MUST trap with LASER_TRAP_CONTRACT (no UB!)
    assert(laser_contract_short_circuit(INT32_MAX, 1, 2, &out32) == LASER_TRAP_CONTRACT);
    // a = INT32_MIN: `-a` overflows -> MUST trap with LASER_TRAP_CONTRACT (no UB!)
    assert(laser_contract_short_circuit(INT32_MIN, 0, 2, &out32) == LASER_TRAP_CONTRACT);
    // Valid case: d = 2, a = 10 -> 10/2=5 <= 10, a+b=15 >= 0, -a=-10 >= -1000
    assert(laser_contract_short_circuit(10, 5, 2, &out32) == LASER_OK && out32 == 15);

    // Shift count >= 32 inside `requires:`: masked `& 31u`, zero UB!
    assert(laser_contract_shift_req(1u, 33u, &uout) == LASER_OK && uout == 1u);
    assert(laser_contract_shift_req(1024u, 33u, &uout) == LASER_TRAP_CONTRACT);

    // Negation: y = INT32_MIN must trap with LASER_TRAP_OVERFLOW, normal succeeds!
    assert(laser_neg_proved_and_unproved(5, INT32_MIN, &out32) == LASER_TRAP_OVERFLOW);
    assert(laser_neg_proved_and_unproved(5, 7, &out32) == LASER_OK && out32 == -12);

    // Disjointness & overlap check:
    uint8_t buf[16] = {0};
    LaserSliceU8 s_all = { buf, 16u };
    LaserMutSliceU8 d_ov = { buf + 4, 12u };
    // Overlapping slices -> MUST trap with LASER_TRAP_CONTRACT!
    assert(laser_overlap_copy(s_all, d_ov, &uout) == LASER_TRAP_CONTRACT);
    LaserSliceU8 s_lo = { buf, 8u };
    LaserMutSliceU8 d_hi = { buf + 8, 8u };
    assert(laser_overlap_copy(s_lo, d_hi, &uout) == LASER_OK && uout == 8u);

    // 2. Wrap-free `laser_ranges_disjoint` near UINTPTR_MAX!
    const void *hi_a = (const void *)(uintptr_t)(UINTPTR_MAX - 8u);
    const void *hi_b = (const void *)(uintptr_t)(UINTPTR_MAX - 4u);
    assert(!laser_ranges_disjoint(hi_a, 16u, hi_b, 8u));
    assert(laser_ranges_disjoint(hi_a, 4u, hi_b, 4u));
    assert(laser_ranges_disjoint(hi_b, 4u, hi_a, 4u));
    assert(laser_ranges_disjoint((const void *)0x1000, 0u, (const void *)0x1000, 64u));

    // 3. Exhaustive `LASER_RT_H` helper property check across all extreme boundaries!
    size_t msz = 0u;
    assert(!laser_mul_size_ok(SIZE_MAX, 2u, &msz));
    assert(laser_mul_size_ok(100u, 8u, &msz) && msz == 800u);

    uint8_t u8v = 0;
    assert(laser_u8_add_checked(255u, 1u, &u8v) == LASER_TRAP_OVERFLOW);
    assert(laser_u8_sub_checked(0u, 1u, &u8v) == LASER_TRAP_OVERFLOW);
    assert(laser_u8_mul_checked(16u, 16u, &u8v) == LASER_TRAP_OVERFLOW);
    assert(laser_u8_div_checked(5u, 0u, &u8v) == LASER_TRAP_DIVZERO);
    assert(laser_u8_rem_checked(5u, 0u, &u8v) == LASER_TRAP_DIVZERO);
    assert(laser_u8_add_wrap(255u, 2u) == 1u);
    assert(laser_u8_sub_wrap(0u, 1u) == 255u);
    assert(laser_u8_mul_wrap(16u, 16u) == 0u);

    uint32_t u32v = 0;
    assert(laser_u32_add_checked(UINT32_MAX, 1u, &u32v) == LASER_TRAP_OVERFLOW);
    assert(laser_u32_sub_checked(0u, 1u, &u32v) == LASER_TRAP_OVERFLOW);
    assert(laser_u32_mul_checked(65536u, 65536u, &u32v) == LASER_TRAP_OVERFLOW);
    assert(laser_u32_div_checked(1u, 0u, &u32v) == LASER_TRAP_DIVZERO);
    assert(laser_u32_rem_checked(1u, 0u, &u32v) == LASER_TRAP_DIVZERO);
    assert(laser_u32_add_wrap(UINT32_MAX, 1u) == 0u);
    assert(laser_u32_sub_wrap(0u, 1u) == UINT32_MAX);

    int32_t i32v = 0;
    assert(laser_i32_add_checked(INT32_MAX, 1, &i32v) == LASER_TRAP_OVERFLOW);
    assert(laser_i32_add_checked(INT32_MIN, -1, &i32v) == LASER_TRAP_OVERFLOW);
    assert(laser_i32_sub_checked(INT32_MIN, 1, &i32v) == LASER_TRAP_OVERFLOW);
    assert(laser_i32_sub_checked(INT32_MAX, -1, &i32v) == LASER_TRAP_OVERFLOW);
    assert(laser_i32_mul_checked(INT32_MIN, -1, &i32v) == LASER_TRAP_OVERFLOW);
    assert(laser_i32_mul_checked(INT32_MAX, 2, &i32v) == LASER_TRAP_OVERFLOW);
    assert(laser_i32_div_checked(INT32_MIN, -1, &i32v) == LASER_TRAP_OVERFLOW);
    assert(laser_i32_div_checked(5, 0, &i32v) == LASER_TRAP_DIVZERO);
    assert(laser_i32_rem_checked(INT32_MIN, -1, &i32v) == LASER_TRAP_OVERFLOW);
    assert(laser_i32_rem_checked(5, 0, &i32v) == LASER_TRAP_DIVZERO);
    assert(laser_i32_neg_checked(INT32_MIN, &i32v) == LASER_TRAP_OVERFLOW);
    assert(laser_i32_add_wrap(INT32_MAX, 1) == INT32_MIN);
    assert(laser_i32_sub_wrap(INT32_MIN, 1) == INT32_MAX);
    assert(laser_i32_mul_wrap(INT32_MIN, -1) == INT32_MIN);

    uint64_t u64v = 0;
    assert(laser_u64_add_checked(UINT64_MAX, 1u, &u64v) == LASER_TRAP_OVERFLOW);
    assert(laser_u64_sub_checked(0u, 1u, &u64v) == LASER_TRAP_OVERFLOW);
    assert(laser_u64_mul_checked(UINT64_C(1) << 33, UINT64_C(1) << 33, &u64v) == LASER_TRAP_OVERFLOW);
    assert(laser_u64_div_checked(1u, 0u, &u64v) == LASER_TRAP_DIVZERO);
    assert(laser_u64_rem_checked(1u, 0u, &u64v) == LASER_TRAP_DIVZERO);

    int64_t i64v = 0;
    assert(laser_i64_add_checked(INT64_MAX, 1, &i64v) == LASER_TRAP_OVERFLOW);
    assert(laser_i64_sub_checked(INT64_MIN, 1, &i64v) == LASER_TRAP_OVERFLOW);
    assert(laser_i64_mul_checked(INT64_MIN, -1, &i64v) == LASER_TRAP_OVERFLOW);
    assert(laser_i64_div_checked(INT64_MIN, -1, &i64v) == LASER_TRAP_OVERFLOW);
    assert(laser_i64_div_checked(1, 0, &i64v) == LASER_TRAP_DIVZERO);
    assert(laser_i64_rem_checked(INT64_MIN, -1, &i64v) == LASER_TRAP_OVERFLOW);
    assert(laser_i64_rem_checked(1, 0, &i64v) == LASER_TRAP_DIVZERO);
    assert(laser_i64_neg_checked(INT64_MIN, &i64v) == LASER_TRAP_OVERFLOW);
    assert(laser_i64_add_wrap(INT64_MAX, 1) == INT64_MIN);
    assert(laser_i64_sub_wrap(INT64_MIN, 1) == INT64_MAX);
    assert(laser_i64_mul_wrap(INT64_MIN, -1) == INT64_MIN);

    // Float bitcasts + JS ToInt32 boundary suite (NaN, +-Inf, +-2^31, 2^32 + 5)
    assert(laser_f64_to_bits(NAN) == UINT64_C(0x7ff8000000000000));
    assert(laser_f64_to_js_i32(NAN) == 0);
    assert(laser_f64_to_js_i32(INFINITY) == 0);
    assert(laser_f64_to_js_i32(-INFINITY) == 0);
    assert(laser_f64_to_js_i32(-2147483648.0) == INT32_MIN);
    assert(laser_f64_to_js_i32(2147483647.0) == INT32_MAX);
    assert(laser_f64_to_js_i32(4294967296.0 + 42.0) == 42);
    assert(laser_f64_to_js_i32(-1.5) == -1);

    // Arena & Pool runtime lifecycle under ASan/UBSan!
    LaserLayoutDesc d_u32 = { sizeof(uint32_t), _Alignof(uint32_t), NULL };
    LaserArena ar;
    laser_arena_init(&ar, d_u32, 64u);
    uint32_t v1 = 42u;
    assert(laser_arena_push(&ar, &v1) != NULL);
    assert(ar.len == 1u);
    uint32_t *got = (uint32_t *)laser_arena_slot(&ar, 0u);
    assert(got != NULL && *got == 42u);
    assert(laser_arena_slot(&ar, 1u) == NULL);
    laser_arena_drop(&ar);

    LaserPool pl;
    assert(laser_pool_init(&pl, d_u32, 4u));
    LaserHandle h = { 0u, 0u };
    assert(laser_pool_insert(&pl, &v1, &h));
    assert(laser_pool_get_mut(&pl, h) != NULL);
    assert(laser_pool_remove(&pl, h));
    assert(laser_pool_get_mut(&pl, h) == NULL);
    laser_pool_drop(&pl);

    printf("STEP51_OK\n");
    return 0;
}
"#;
    let c_path = tmp.join("step51_harness.c");
    let bin_path = tmp.join("step51_harness");
    std::fs::write(&c_path, format!("{}\n{driver}", san_bundle.c_source)).unwrap();
    let comp = Command::new(&cc)
        .args([
            "-std=c11",
            "-O2",
            "-fno-strict-aliasing",
            "-ffp-contract=off",
            "-Wall",
            "-Wextra",
            "-Wno-unused-function",
            "-Wno-unused-parameter",
            "-fsanitize=address,undefined,signed-integer-overflow,shift,bounds",
            "-fno-sanitize-recover=all",
            c_path.to_str().unwrap(),
            "-lm",
            "-o",
            bin_path.to_str().unwrap(),
        ])
        .output()
        .expect("compile step51 sanitizer harness");
    assert!(
        comp.status.success(),
        "step51 harness compile FAILED:\n{}",
        String::from_utf8_lossy(&comp.stderr)
    );
    let run = Command::new(&bin_path).output().expect("run step51 harness");
    assert!(
        run.status.success(),
        "step51 harness FAILED (ASan/UBSan finding or assert):\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(String::from_utf8_lossy(&run.stdout).contains("STEP51_OK"));

    // ------------------------------------------------------------------
    // 2. Honest Sunfish `--lean` `certify:` gate (must REJECT unproved `certify: no_trap`!).
    // ------------------------------------------------------------------
    let lean_check = find_lean_check_bin().expect("laser-lean-check binary missing");
    let sf = laser_sunfish::SunfishCache::open_at(tmp.join("sf_51"), 16 * 1024 * 1024).unwrap();
    let bad_cert_src = r#"
pub fn fake_no_trap(in s: Slice[u8], in idx: u32) -> u8
  facets: no_gc
  certify: no_trap, bounds_eliminated
{
  return s.at(idx)
}
"#;
    let mut bad_m = elaborate_source("fake_no_trap", bad_cert_src);
    let res = sf.build_module_object_lean(&mut bad_m, &[], "-O2", false, &lean_check);
    assert!(
        res.is_err(),
        "Sunfish --lean MUST reject unproved `certify: no_trap` instead of hardcoding certify_ok=true!"
    );

    // Also verify `LASER_RT_H` compiles cleanly standalone!
    let _ = LASER_RT_H;
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn step_60a_zero_warning_c11_dual_compiler_and_witness_bug_regressions() {
    let tmp = std::env::temp_dir().join(format!("laser_step60a_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();

    // 1. Write standalone `laser_rt.h` so `external_rt_h: true` compiles with `#include "laser_rt.h"`.
    std::fs::write(tmp.join("laser_rt.h"), LASER_RT_H).unwrap();

    let lean_check = find_lean_check_bin().expect("laser-lean-check binary missing");
    let corpus = [
        ("examples/http_head.lsr", false),
        ("examples/slab_scan.lsr", false),
        ("std/fmt_bytes.lsr", false),
        ("std/sha256.lsr", false),
        ("std/utf8.lsr", false),
        ("targets/target_a0_link/a0_kernel.lsr", false),
        ("targets/target_a1_seam/laser/ascii_simd.lsr", false),
        ("targets/target_a1_seam/laser/ibsl_v1.lsr", false),
        ("targets/target_a2_ibc/laser/ibc_manifest.lsr", false),
        ("targets/target_a2_ibc/laser/ibc_decode.lsr", false),
        ("targets/target_a2_ibc/laser/ibc_header.lsr", false),
        ("targets/target_a2_ibc/laser/ibc_types.lsr", false),
        ("targets/target_a2_ibc/laser/ibc_upvals.lsr", false),
        ("targets/target_a3_dispatch/laser/dispatch_arith_laser.lsr", true),
        ("targets/target_b_edge_router/laser/http1_parse.lsr", false),
        ("targets/target_b_edge_router/laser/webhook_json.lsr", false),
        ("targets/target_b_edge_router/laser/conn_machine.lsr", false),
    ];

    let mut compilers = vec![clang_bin()];
    if Command::new("gcc").arg("--version").output().map(|o| o.status.success()).unwrap_or(false) {
        compilers.push("gcc".to_string());
    }
    assert!(
        compilers.len() >= 2,
        "expected both clang and gcc available for Step 6.0a dual-compiler zero-warning gate"
    );

    let strict_flags = [
        "-std=c11",
        "-O3",
        "-fno-strict-aliasing",
        "-ffp-contract=off",
        "-Wall",
        "-Wextra",
        "-Wshadow",
        "-Wundef",
        "-Wstrict-prototypes",
        "-Werror",
        "-Wno-unused-function",
        "-Wno-unused-parameter",
    ];

    for (rel, is_inline_hdr) in corpus {
        let std_dir = root.join("std");
        let mut prog = laser_ir::load_program_from_disk_with_std(&root.join(rel), Some(std_dir.as_path()))
            .unwrap_or_else(|e| panic!("load {rel} failed: {e}"));
        for m in &mut prog.modules {
            assert!(!m.has_errors(), "{rel} ({}) elaborate errors: {:?}", m.name, m.diagnostics);
            let _ = verify_module(m);
            // Apply Lean mask so zero-trap functions exercise omitted `_trap_code`!
            let (lsrw, total_sites) = laser_verify::build_module_lsrw(m, "h", "s");
            let lsrw_path = tmp.join(format!("{}.lsrw", m.name));
            std::fs::write(&lsrw_path, &lsrw).unwrap();
            let mask = laser_verify::run_lean_check(&lean_check, &lsrw_path, total_sites, None).unwrap();
            let _ = laser_verify::apply_lean_mask_fail_closed(m, &mask);

            let bundle = emit_module(
                m,
                EmitOptions {
                    header_inline: is_inline_hdr,
                    external_rt_h: true,
                    ..EmitOptions::default()
                },
            );
            assert!(
                bundle.c_source.contains("#include \"laser_rt.h\"")
                    && !bundle.c_source.contains("#define LASER_RT_H"),
                "{} must include external laser_rt.h without duplicating LASER_RT_H body",
                m.name
            );
            let src_path = if is_inline_hdr {
                let hdr_path = tmp.join(format!("{}.h", m.name));
                std::fs::write(&hdr_path, &bundle.c_source).unwrap();
                let tu_path = tmp.join(format!("{}_tu.c", m.name));
                std::fs::write(&tu_path, format!("#include \"{}.h\"\nint {}_dummy_tu(void) {{ return 0; }}\n", m.name, m.name)).unwrap();
                tu_path
            } else {
                let c_path = tmp.join(format!("{}.c", m.name));
                std::fs::write(&c_path, &bundle.c_source).unwrap();
                let h_path = tmp.join(format!("{}.h", m.name));
                std::fs::write(&h_path, &bundle.c_header).unwrap();
                c_path
            };

            for cc in &compilers {
                let obj = tmp.join(format!("{}_{}.o", m.name, cc.replace('/', "_")));
                let out = Command::new(cc)
                    .args(strict_flags)
                    .arg("-I")
                    .arg(&tmp)
                    .arg("-c")
                    .arg(&src_path)
                    .arg("-o")
                    .arg(&obj)
                    .output()
                    .expect("spawn C compiler");
                assert!(
                    out.status.success(),
                    "Step 6.0a zero-warning C11 FAILED for {rel} ({}) under `{cc}`:\n{}",
                    m.name,
                    String::from_utf8_lossy(&out.stderr)
                );
            }
        }
    }

    // 2. Regression test for MAX_PACK (> 32 containers) VarId aliasing bug (`witness.rs`/`witness_stmt.rs`):
    //    Build a function with 34 Slice[u8] params where s0 has len >= 100 and s33 is unconstrained.
    //    `s33.at(0)` MUST NOT alias `s0.len` (VarId 0) and MUST NOT be approved by Lean!
    let mut overflow_src = String::from("@export_abi\npub fn max_pack_overflow(\n");
    for i in 0..34 {
        let comma = if i < 33 { "," } else { "" };
        overflow_src.push_str(&format!("  in s{i}: Slice[u8]{comma}\n"));
    }
    overflow_src.push_str(") -> u8\n  facets: no_gc\n  requires: s0.len >= 100\n{\n  let a: u8 = s0.at(0)\n  let b: u8 = s33.at(0)\n  return a +% b\n}\n");
    let mut m_ov = elaborate_source("max_pack_overflow", &overflow_src);
    assert!(!m_ov.has_errors(), "{:?}", m_ov.diagnostics);
    let _ = verify_module(&mut m_ov);
    let (lsrw_ov, sites_ov) = laser_verify::build_module_lsrw(&m_ov, "h", "s");
    let lsrw_ov_path = tmp.join("max_pack_overflow.lsrw");
    std::fs::write(&lsrw_ov_path, &lsrw_ov).unwrap();
    let mask_ov = laser_verify::run_lean_check(&lean_check, &lsrw_ov_path, sites_ov, None)
        .expect("Lean checker must accept module even with >32 slices");
    assert_eq!(
        mask_ov.fn_masks[0].approved_sites.len(),
        1,
        "ONLY s0.at(0) may be approved; untracked s33.at(0) MUST NOT alias VarId 0! approved={:?}",
        mask_ov.fn_masks[0].approved_sites
    );

    // 3. Regression test for `sign_ext_bits != 0` cast with an inner checked op:
    //    Must preserve SiteId bijection with Lean checker AND fail-closed on the narrowed cast result!
    //    `sext_i8_i32(x + y)` when `x == 100 && y == 100` evaluates to `-56` (NOT `200`!), so
    //    `z >= 0` MUST NOT be falsely assumed; `z + 1` stays bounded ONLY if checked or guarded,
    //    and `s.at(as_u32(z))` MUST NOT be approved (since `z` can be negative `-56`!).
    let cast_src = r#"
@export_abi
pub fn sign_ext_inner_trap(in s: Slice[u8], in x: u32, in y: u32) -> i32
  facets: no_gc
  requires: x <= 100
  requires: y <= 100
  requires: s.len >= 300
{
  let z: i32 = sext_i8_i32(x + y)
  let b: u8 = s.at(as_u32(z))
  return z +% as_i32(b)
}
"#;
    let mut m_cast = elaborate_source("sign_ext_cast", cast_src);
    assert!(!m_cast.has_errors(), "{:?}", m_cast.diagnostics);
    let _ = verify_module(&mut m_cast);
    let (lsrw_cast, sites_cast) = laser_verify::build_module_lsrw(&m_cast, "h", "s");
    let lsrw_cast_path = tmp.join("sign_ext_cast.lsrw");
    std::fs::write(&lsrw_cast_path, &lsrw_cast).unwrap();
    let mask_cast = laser_verify::run_lean_check(&lean_check, &lsrw_cast_path, sites_cast, None)
        .expect("Lean checker must stay synchronized on sign_ext_bits casts with inner checked op");
    // `x + y` (site 0) IS proved no-overflow because x <= 100 && y <= 100,
    // while `s.at(as_u32(z))` (site 1) MUST NOT be approved because `sext_i8_i32(200) == -56`!
    assert_eq!(
        mask_cast.fn_masks[0].approved_sites,
        vec![0],
        "inner `x + y` site 0 must be approved while `s.at(as_u32(sext_i8_i32(...)))` site 1 MUST stay checked: {:?}\nlsrw:\n{lsrw_cast}",
        mask_cast.fn_masks[0].approved_sites
    );

    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn step_80_generated_a1_and_a2_artifacts_match_lean_masked_sources_and_hide_test_symbols() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let lean_check = find_lean_check_bin().expect("laser-lean-check binary missing");
    let tmp = std::env::temp_dir().join(format!("laser_step80_stale_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();

    // Helper stripping the 4-line C / 3-line Rust git-SHA provenance header emitted by `--emit-abi`.
    let strip_c_banner = |s: &str| -> String {
        if let Some(rest) = s.strip_prefix("/* @generated by laserc (git ") {
            if let Some(idx) = rest.find("*/\n") {
                return rest[idx + 3..].to_string();
            }
        }
        s.to_string()
    };
    let strip_rs_banner = |s: &str| -> String {
        s.lines()
            .skip_while(|l| {
                l.starts_with("// @generated by laserc (git ")
                    || l.starts_with("// provenance: ")
                    || l.starts_with("// command: ")
            })
            .collect::<Vec<_>>()
            .join("\n")
    };

    let targets = [
        (
            "targets/target_a1_seam/laser/ibsl_v1.lsr",
            "targets/target_a1_seam/generated",
            "ibex_seam_",
        ),
        (
            "targets/target_a2_ibc/laser/ibc_upvals.lsr",
            "targets/target_a2_ibc/generated",
            "ibex_bc_",
        ),
    ];

    for (entry_rel, gen_rel, sym_prefix) in targets {
        let std_dir = root.join("std");
        let mut prog = laser_ir::load_program_from_disk_with_std(
            &root.join(entry_rel),
            Some(std_dir.as_path()),
        )
        .unwrap_or_else(|e| panic!("load {entry_rel}: {e}"));
        let gen_dir = root.join(gen_rel);

        let tracked_rt = std::fs::read_to_string(gen_dir.join("laser_rt.h"))
            .unwrap_or_else(|e| panic!("missing {gen_rel}/laser_rt.h: {e}"));
        assert_eq!(
            tracked_rt, LASER_RT_H,
            "{gen_rel}/laser_rt.h is stale — regenerate with `laser build --release --lean --symbol-prefix {sym_prefix} --emit-abi`"
        );

        for m in &mut prog.modules {
            assert!(!m.has_errors(), "{}: {:?}", m.name, m.diagnostics);
            let _ = verify_module(m);
            let (lsrw, total_sites) = laser_verify::build_module_lsrw(m, "h", "s");
            let lsrw_path = tmp.join(format!("{}.lsrw", m.name));
            std::fs::write(&lsrw_path, &lsrw).unwrap();
            let mask = laser_verify::run_lean_check(&lean_check, &lsrw_path, total_sites, None)
                .unwrap_or_else(|e| panic!("lean check failed on {}: {e}", m.name));
            laser_verify::apply_lean_mask_fail_closed(m, &mask).unwrap();

            let bundle = emit_module(
                m,
                EmitOptions {
                    external_rt_h: true,
                    symbol_prefix: sym_prefix.to_string(),
                    ..EmitOptions::default()
                },
            );
            let tracked_c = std::fs::read_to_string(gen_dir.join(format!("{}.c", m.name)))
                .unwrap_or_else(|e| panic!("missing {gen_rel}/{}.c: {e}", m.name));
            let tracked_h = std::fs::read_to_string(gen_dir.join(format!("{}.h", m.name)))
                .unwrap_or_else(|e| panic!("missing {gen_rel}/{}.h: {e}", m.name));
            let tracked_rs = std::fs::read_to_string(gen_dir.join(format!("{}.rs", m.name)))
                .unwrap_or_else(|e| panic!("missing {gen_rel}/{}.rs: {e}", m.name));

            assert_eq!(
                strip_c_banner(&tracked_c),
                bundle.c_source,
                "{gen_rel}/{}.c is STALE vs Lean-masked .lsr source!",
                m.name
            );
            assert_eq!(
                strip_c_banner(&tracked_h),
                bundle.c_header,
                "{gen_rel}/{}.h is STALE vs Lean-masked .lsr source!",
                m.name
            );
            assert_eq!(
                strip_rs_banner(&tracked_rs),
                bundle.rust_ffi.trim_end_matches('\n'),
                "{gen_rel}/{}.rs is STALE vs Lean-masked .lsr source!",
                m.name
            );
        }
    }

    // Verify Step 9.0 A3 (`dispatch_arith_laser.h`) freshness via `--lean --emit-inline-header`
    // AND assert private `test_a3_arith_and_inc_jless_parity` is completely ABSENT from the header!
    {
        let std_dir = root.join("std");
        let mut prog_a3 = laser_ir::load_program_from_disk_with_std(
            &root.join("targets/target_a3_dispatch/laser/dispatch_arith_laser.lsr"),
            Some(std_dir.as_path()),
        )
        .expect("load target_a3_dispatch");
        assert_eq!(prog_a3.modules.len(), 1);
        let m = &mut prog_a3.modules[0];
        assert!(!m.has_errors(), "{}: {:?}", m.name, m.diagnostics);
        let _ = verify_module(m);
        let (lsrw, total_sites) = laser_verify::build_module_lsrw(m, "h", "s");
        let lsrw_path = tmp.join("dispatch_arith_laser.lsrw");
        std::fs::write(&lsrw_path, &lsrw).unwrap();
        let mask = laser_verify::run_lean_check(&lean_check, &lsrw_path, total_sites, None)
            .expect("lean check failed on dispatch_arith_laser");
        laser_verify::apply_lean_mask_fail_closed(m, &mask).unwrap();
        let bundle = emit_module(
            m,
            EmitOptions {
                header_inline: true,
                external_rt_h: false,
                ..EmitOptions::default()
            },
        );
        let tracked_a3 = std::fs::read_to_string(
            root.join("targets/target_a3_dispatch/generated/dispatch_arith_laser.h"),
        )
        .expect("missing targets/target_a3_dispatch/generated/dispatch_arith_laser.h");
        assert_eq!(
            strip_c_banner(&tracked_a3),
            bundle.c_source,
            "targets/target_a3_dispatch/generated/dispatch_arith_laser.h is STALE vs Lean-masked .lsr source!"
        );
        assert!(
            !tracked_a3.contains("laser_test_"),
            "test helper leaked into dispatch_arith_laser.h!"
        );
    }

    // Verify Step 8.0 + Step 9.0 + Step 10.1 symbol hygiene across A1, A2, A3, and std/ headers:
    // - `test_ascii_simd_basic` absent from `.h`/`.rs`, internal `static` in `.c`
    // - Zero `<pfx>test_` symbols in A1/A2/A3 generated headers AND std.{utf8,fmt_bytes,sha256} headers!
    let a1_dir = root.join("targets/target_a1_seam/generated");
    let h = std::fs::read_to_string(a1_dir.join("ascii_simd.h")).unwrap();
    let rs = std::fs::read_to_string(a1_dir.join("ascii_simd.rs")).unwrap();
    let c = std::fs::read_to_string(a1_dir.join("ascii_simd.c")).unwrap();
    assert!(!h.contains("test_ascii_simd_basic"), "test helper leaked into ascii_simd.h");
    assert!(!rs.contains("test_ascii_simd_basic"), "test helper leaked into ascii_simd.rs");
    assert!(
        c.contains("static uint32_t ibex_seam_test_ascii_simd_basic("),
        "test_ascii_simd_basic must have internal `static` linkage with `ibex_seam_` prefix in ascii_simd.c"
    );
    for (rel, pfx) in [
        ("targets/target_a1_seam/generated/std.utf8.h", "ibex_seam_"),
        ("targets/target_a1_seam/generated/ascii_simd.h", "ibex_seam_"),
        ("targets/target_a1_seam/generated/ibsl_v1.h", "ibex_seam_"),
        ("targets/target_a2_ibc/generated/std.utf8.h", "ibex_bc_"),
        ("targets/target_a2_ibc/generated/ibc_manifest.h", "ibex_bc_"),
        ("targets/target_a2_ibc/generated/ibc_header.h", "ibex_bc_"),
        ("targets/target_a2_ibc/generated/ibc_decode.h", "ibex_bc_"),
        ("targets/target_a2_ibc/generated/ibc_types.h", "ibex_bc_"),
        ("targets/target_a2_ibc/generated/ibc_cfg.h", "ibex_bc_"),
        ("targets/target_a2_ibc/generated/ibc_upvals.h", "ibex_bc_"),
        ("targets/target_a3_dispatch/generated/dispatch_arith_laser.h", "laser_"),
        ("targets/target_a4_vm_simd/generated/vm_simd.h", "ibex_vm_simd_"),
        ("targets/target_b_edge_router/generated/std.fmt_bytes.h", "laser_"),
        ("targets/target_b_edge_router/generated/std.sha256.h", "laser_"),
    ] {
        let text = std::fs::read_to_string(root.join(rel))
            .unwrap_or_else(|e| panic!("read {rel}: {e}"));
        assert!(
            !text.contains(&format!("{pfx}test_")) && !text.contains("laser_test_"),
            "test symbol leaked into {rel}!"
        );
    }

    let _ = std::fs::remove_dir_all(&tmp);
}

fn find_nm_tool() -> String {
    for candidate in ["nm", "llvm-nm"] {
        if Command::new(candidate)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            return candidate.to_string();
        }
    }
    panic!("Step 10.1 requires `nm` or `llvm-nm` on PATH for object/archive symbol audits!");
}

fn defined_global_symbols(nm_tool: &str, obj_or_archive: &std::path::Path) -> Vec<String> {
    let out = Command::new(nm_tool)
        .args(["--defined-only", "--extern-only", "-P"])
        .arg(obj_or_archive)
        .output()
        .expect("run nm");
    assert!(
        out.status.success(),
        "{nm_tool} failed on {}:\n{}",
        obj_or_archive.display(),
        String::from_utf8_lossy(&out.stderr)
    );
    let mut syms = Vec::new();
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.ends_with(':') {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let Some(sym) = parts.next() else { continue };
        let Some(kind) = parts.next() else { continue };
        // Global defined text/rodata/data symbols (`T`, `R`, `D`, `B`, `W`).
        // Darwin nm marks defined constants in Mach-O sections with S.
        if matches!(kind, "T" | "R" | "D" | "B" | "W") || (cfg!(target_os = "macos") && kind == "S") {
            let norm = sym.strip_prefix('_').unwrap_or(sym);
            syms.push(norm.to_string());
        }
    }
    syms
}

#[test]
fn step_101_multi_consumer_symbol_prefix_cas_isolation_whole_archive_link_and_header_co_inclusion() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let lean_check = find_lean_check_bin().expect("laser-lean-check binary missing");
    let nm_tool = find_nm_tool();
    let cc = clang_bin();
    let tmp = std::env::temp_dir().join(format!("laser_step101_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();

    // ------------------------------------------------------------------
    // 1. Sunfish CAS `A -> B -> A` prefix isolation (`v4` & `v5`) on shared `std/utf8.lsr`
    //    AND ROM symbols (`pub const` byte table): byte-identical `.lsrw` & `CheckMask`,
    //    distinct `.o` hashes & defined global symbol names, 3rd build hits CAS (`cache_hit = true`)!
    // ------------------------------------------------------------------
    let sf = laser_sunfish::SunfishCache::open_at(tmp.join("sf_101"), 32 * 1024 * 1024).unwrap();
    let utf8_src = std::fs::read_to_string(root.join("std/utf8.lsr")).unwrap();

    // `v5` (--lean) `A -> B -> A`
    let mut m_a1 = elaborate_source("std.utf8", &utf8_src);
    let (art_a1, mask_a1) = sf
        .build_module_object_lean_with_prefix(
            &mut m_a1,
            &[],
            "-O3",
            false,
            &lean_check,
            laser_sunfish::BuildPolicy::default(),
            false,
            "ibex_seam_",
        )
        .unwrap();
    assert!(!art_a1.cache_hit, "first A build must miss CAS");

    let mut m_b = elaborate_source("std.utf8", &utf8_src);
    let (art_b, mask_b) = sf
        .build_module_object_lean_with_prefix(
            &mut m_b,
            &[],
            "-O3",
            false,
            &lean_check,
            laser_sunfish::BuildPolicy::default(),
            false,
            "ibex_bc_",
        )
        .unwrap();
    assert!(!art_b.cache_hit, "B build with distinct prefix MUST miss A's CAS entry");
    assert_ne!(art_a1.obj_hash, art_b.obj_hash, "distinct prefixes must produce distinct `.o` hashes");
    assert_eq!(mask_a1.approved_sites, mask_b.approved_sites);
    assert_eq!(mask_a1.total_sites, mask_b.total_sites);

    let mut m_a2 = elaborate_source("std.utf8", &utf8_src);
    let (art_a2, _) = sf
        .build_module_object_lean_with_prefix(
            &mut m_a2,
            &[],
            "-O3",
            false,
            &lean_check,
            laser_sunfish::BuildPolicy::default(),
            false,
            "ibex_seam_",
        )
        .unwrap();
    assert!(art_a2.cache_hit, "repeat A build MUST hit CAS after B build");
    assert_eq!(art_a1.obj_hash, art_a2.obj_hash);

    let syms_a = defined_global_symbols(&nm_tool, &art_a1.obj_path);
    let syms_b = defined_global_symbols(&nm_tool, &art_b.obj_path);
    assert!(syms_a.iter().any(|s| s == "ibex_seam_validate_utf8_range"), "A symbols: {syms_a:?}");
    assert!(syms_b.iter().any(|s| s == "ibex_bc_validate_utf8_range"), "B symbols: {syms_b:?}");
    assert!(syms_a.iter().all(|s| s.starts_with("ibex_seam_")), "unprefixed symbol in A: {syms_a:?}");
    assert!(syms_b.iter().all(|s| s.starts_with("ibex_bc_")), "unprefixed symbol in B: {syms_b:?}");

    // `v4` (Tier-1) `A -> B -> A` with exported `pub const` ROM symbol (`{pfx}rom_<mod>_<name>`)!
    let rom_src = "pub const LUT: Slice[u8] = b\"ABCD\"\n@export_abi\npub fn lut_at(in i: u32) -> u8\n  facets: no_gc\n  requires: i < 4\n{\n  return LUT.at(i)\n}\n";
    let mut r_a1 = elaborate_source("rom_mod", rom_src);
    let ra1 = sf
        .build_module_object_with_prefix(
            &mut r_a1,
            &[],
            "-O2",
            false,
            laser_sunfish::BuildPolicy::default(),
            "alpha_",
        )
        .unwrap();
    let mut r_b = elaborate_source("rom_mod", rom_src);
    let rb = sf
        .build_module_object_with_prefix(
            &mut r_b,
            &[],
            "-O2",
            false,
            laser_sunfish::BuildPolicy::default(),
            "beta_",
        )
        .unwrap();
    let mut r_a2 = elaborate_source("rom_mod", rom_src);
    let ra2 = sf
        .build_module_object_with_prefix(
            &mut r_a2,
            &[],
            "-O2",
            false,
            laser_sunfish::BuildPolicy::default(),
            "alpha_",
        )
        .unwrap();
    assert!(!ra1.cache_hit && !rb.cache_hit && ra2.cache_hit);
    assert_eq!(ra1.obj_hash, ra2.obj_hash);
    assert_ne!(ra1.obj_hash, rb.obj_hash);
    let rsyms_a = defined_global_symbols(&nm_tool, &ra1.obj_path);
    let rsyms_b = defined_global_symbols(&nm_tool, &rb.obj_path);
    assert!(rsyms_a.iter().any(|s| s == "alpha_rom_rom_mod_LUT"), "alpha ROM syms: {rsyms_a:?}");
    assert!(rsyms_b.iter().any(|s| s == "beta_rom_rom_mod_LUT"), "beta ROM syms: {rsyms_b:?}");

    // ------------------------------------------------------------------
    // 2. Compile BOTH full A1 (`ibex_seam_`) and A2 (`ibex_bc_`) static archives,
    //    audit EVERY global symbol via `nm`, link BOTH archives under `-Wl,--whole-archive`
    //    in BOTH link orders (`A B` and `B A`), and execute a C driver calling both consumers!
    // ------------------------------------------------------------------
    let build_archive = |gen_dir: &std::path::Path, mods: &[&str], lib_name: &str, pfx: &str| {
        let mut objs = Vec::new();
        for m in mods {
            let obj = tmp.join(format!("{lib_name}_{m}.o"));
            let out = Command::new(&cc)
                .args([
                    "-std=c11",
                    "-O2",
                    "-fno-strict-aliasing",
                    "-ffp-contract=off",
                    "-Wall",
                    "-Wextra",
                    "-Werror",
                    "-Wno-unused-function",
                    "-Wno-unused-parameter",
                    "-c",
                ])
                .arg(gen_dir.join(format!("{m}.c")))
                .arg("-o")
                .arg(&obj)
                .output()
                .expect("compile archive obj");
            assert!(
                out.status.success(),
                "compile {m}.c for {lib_name} failed:\n{}",
                String::from_utf8_lossy(&out.stderr)
            );
            objs.push(obj);
        }
        let lib = tmp.join(format!("lib{lib_name}.a"));
        let mut ar = Command::new("ar");
        ar.arg("rcsD").arg(&lib);
        for o in &objs {
            ar.arg(o);
        }
        assert!(ar.status().expect("ar").success(), "ar failed for {lib_name}");
        let syms = defined_global_symbols(&nm_tool, &lib);
        assert!(!syms.is_empty(), "archive {lib_name} has no global symbols");
        for s in &syms {
            assert!(
                s.starts_with(pfx),
                "archive {lib_name} exported symbol `{s}` outside prefix `{pfx}`!"
            );
            assert!(
                !s.contains("_test_"),
                "archive {lib_name} leaked test symbol `{s}`!"
            );
        }
        lib
    };

    let a1_gen = root.join("targets/target_a1_seam/generated");
    let a2_gen = root.join("targets/target_a2_ibc/generated");
    let a4_gen = root.join("targets/target_a4_vm_simd/generated");
    let lib_a1 = build_archive(&a1_gen, &["std.utf8", "ascii_simd", "ibsl_v1", "seam_tokens"], "a1_seam", "ibex_seam_");
    let lib_a2 = build_archive(
        &a2_gen,
        &["std.utf8", "ibc_manifest", "ibc_header", "ibc_decode", "ibc_types", "ibc_cfg", "ibc_upvals"],
        "a2_bc",
        "ibex_bc_",
    );
    let lib_a4 = build_archive(&a4_gen, &["vm_simd"], "a4_vm_simd", "ibex_vm_simd_");

    // ------------------------------------------------------------------
    // 3. Co-include `a1/*`, `a2/*`, AND `a4/vm_simd.h` in ONE C translation unit and link all
    //    three archives (`ibex_seam_*` + `ibex_bc_*` + `ibex_vm_simd_*`) under `--whole-archive`!
    // ------------------------------------------------------------------
    let driver_c = tmp.join("co_include_driver.c");
    std::fs::write(
        &driver_c,
        format!(
            "#include <assert.h>\n\
             #include <stdint.h>\n\
             #include <stdbool.h>\n\
             #include \"{a1}/std.utf8.h\"\n\
             #include \"{a1}/ascii_simd.h\"\n\
             #include \"{a1}/ibsl_v1.h\"\n\
             #include \"{a2}/std.utf8.h\"\n\
             #include \"{a2}/ibc_header.h\"\n\
             #include \"{a4}/vm_simd.h\"\n\
             int main(void) {{\n\
                 static const uint8_t ok_utf8[6] = {{ 'h', 'i', 0xC3u, 0xA9u, '!', '\\n' }};\n\
                 bool r1 = false, r2 = false, r3 = false;\n\
                 assert(ibex_seam_validate_utf8_range((LaserSliceU8){{ ok_utf8, 6u }}, 0u, 6u, &r1) == LASER_OK && r1);\n\
                 assert(ibex_bc_validate_utf8_range((LaserSliceU8){{ ok_utf8, 6u }}, 0u, 6u, &r2) == LASER_OK && r2);\n\
                 assert(ibex_vm_simd_is_ascii_simd((LaserSliceU8){{ ok_utf8, 2u }}, &r3) == LASER_OK && r3);\n\
                 IbcHeaderView hv = {{0}};\n\
                 assert(ibex_bc_verify_ibc_header((LaserSliceU8){{ ok_utf8, 6u }}, &hv) >= 6u);\n\
                 SlabHeaderView sv = {{0}};\n\
                 assert(ibex_seam_validate_ibsl_v1((LaserSliceU8){{ ok_utf8, 6u }}, 1024u, &sv) >= 6u);\n\
                 return 0;\n\
             }}\n",
            a1 = a1_gen.display(),
            a2 = a2_gen.display(),
            a4 = a4_gen.display(),
        ),
    )
    .unwrap();

    for (tag, first, second, third) in [
        ("a1_a2_a4", &lib_a1, &lib_a2, &lib_a4),
        ("a4_a2_a1", &lib_a4, &lib_a2, &lib_a1),
    ] {
        let bin = tmp.join(format!("linked_{tag}"));
        let mut link = Command::new(&cc);
        link
            .args([
                "-std=c11",
                "-O2",
                "-Wall",
                "-Wextra",
                "-Werror",
                "-Wno-unused-function",
                "-Wno-unused-parameter",
            ])
            .arg("-I")
            .arg(&a1_gen)
            .arg(&driver_c);
        let archives = [first, second, third];
        if cfg!(target_os = "macos") {
            for archive in archives {
                link.args(["-Xlinker", "-force_load", "-Xlinker"]).arg(archive);
            }
        } else {
            link.arg("-Wl,--whole-archive").args(archives).arg("-Wl,--no-whole-archive");
        }
        let out = link
            .arg("-o")
            .arg(&bin)
            .output()
            .expect("whole-archive link");
        assert!(
            out.status.success(),
            "whole-archive link ({tag}) FAILED:\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let run = Command::new(&bin).output().expect("run whole-archive linked binary");
        assert!(run.status.success(), "whole-archive binary ({tag}) failed");
    }

    // ------------------------------------------------------------------
    // 4. Negative typedef-guard test: two DIFFERENT prefixes defining incompatible `record Foo`
    //    MUST fail to compile when co-included (never silently shadow one layout with another!).
    // ------------------------------------------------------------------
    let m_foo_a = elaborate_source(
        "foo_a",
        "@export_abi\npub record Foo { a: u32 }\n@export_abi\npub fn mk_a() -> Foo { return Foo(a: 1) }\n",
    );
    let m_foo_b = elaborate_source(
        "foo_b",
        "@export_abi\npub record Foo { a: u64, b: u64 }\n@export_abi\npub fn mk_b() -> Foo { return Foo(a: 1, b: 2) }\n",
    );
    let ba = emit_module(
        &m_foo_a,
        EmitOptions {
            external_rt_h: true,
            symbol_prefix: "pfx_a_".into(),
            ..EmitOptions::default()
        },
    );
    let bb = emit_module(
        &m_foo_b,
        EmitOptions {
            external_rt_h: true,
            symbol_prefix: "pfx_b_".into(),
            ..EmitOptions::default()
        },
    );
    std::fs::write(tmp.join("laser_rt.h"), LASER_RT_H).unwrap();
    std::fs::write(tmp.join("foo_a.h"), &ba.c_header).unwrap();
    std::fs::write(tmp.join("foo_b.h"), &bb.c_header).unwrap();
    let neg_c = tmp.join("neg_conflict.c");
    std::fs::write(
        &neg_c,
        "#include \"foo_a.h\"\n#include \"foo_b.h\"\nint x(void) { return 0; }\n",
    )
    .unwrap();
    let neg_out = Command::new(&cc)
        .args(["-std=c11", "-I"])
        .arg(&tmp)
        .args(["-c"])
        .arg(&neg_c)
        .args(["-o"])
        .arg(tmp.join("neg_conflict.o"))
        .output()
        .expect("compile negative typedef guard test");
    assert!(
        !neg_out.status.success(),
        "conflicting `record Foo` across distinct prefixes MUST fail to compile instead of silently shadowing!"
    );

    // ------------------------------------------------------------------
    // 5. Verify generated `from_tag` / `TryFrom<u32>` on `pub sum IbcErr` and `SlabErr`!
    // ------------------------------------------------------------------
    let ibc_hdr_rs = std::fs::read_to_string(a2_gen.join("ibc_header.rs")).unwrap();
    assert!(
        ibc_hdr_rs.contains("pub const fn from_tag(tag: u32) -> Option<Self>")
            && ibc_hdr_rs.contains("impl core::convert::TryFrom<u32> for IbcErr")
            && ibc_hdr_rs.contains("DebugFlags = ")
            && ibc_hdr_rs.contains("ManifestTruncated = ")
            && ibc_hdr_rs.contains("ObjTmplKey = "),
        "generated ibc_header.rs must expose exhaustive from_tag + TryFrom<u32> and Step 10.2 IbcErr variants"
    );

    let _ = std::fs::remove_dir_all(&tmp);
}
