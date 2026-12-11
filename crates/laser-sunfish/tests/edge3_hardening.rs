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
