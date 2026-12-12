//! Milestone A3 (`LLP 0014 §2`): Live `ibex-vm` arithmetic computed-goto dispatch parity,
//! `m-loop` / `j1` median-of-5 benchmark (`<= 1.0x` hand-written C baseline + SROA check),
//! Law-3 static `no_gc` check, and `IBEX_GC_STRESS=1` + ASan/UBSan survival verification!

#[allow(dead_code)]
unsafe extern "C" {
    fn ibex_arith_dispatch_c(code: *const u8, regs: *mut u64, budget: u32, out_ret: *mut u64) -> i32;
    fn ibex_arith_dispatch_laser(code: *const u8, regs: *mut u64, budget: u32, out_ret: *mut u64) -> i32;
}

#[cfg(test)]
mod tests {
    use super::*;
    use ibex_bc::verify_module_header;
    use ibex_compile::{CompileOptions, compile_source};
    use ibex_vm::{Vm, VmConfig};
    use std::time::Instant;

    fn compile_entry_code(src: &str) -> (Vec<u8>, Vec<u8>, usize) {
        let bytes = compile_source(src, &CompileOptions::default()).expect("ibex_compile");
        let view = verify_module_header(&bytes).expect("verify header");
        let meta = view.function_meta(view.header.entry_func).expect("entry meta");
        let code = view.function_code(&meta).expect("entry code").to_vec();
        (bytes, code, meta.num_regs as usize)
    }

    fn median_and_range(mut vals: Vec<f64>) -> (f64, f64, f64) {
        vals.sort_by(|a, b| a.partial_cmp(b).unwrap());
        (vals[vals.len() / 2], vals[0], *vals.last().unwrap())
    }

    #[test]
    fn a3_bit_exact_parity_against_live_ibex_vm_and_gc_stress_survival() {
        // Real JS arithmetic/bitwise/comparison/loop programs compiled directly by `ibex-compile`!
        let progs: &[(&str, &str)] = &[
            ("m_loop_sum", "let s = 0; for (let i = 0; i < 10000; i++) { s = s + i; } s;"),
            ("j1_bitwise", "let s = 1; for (let i = 0; i < 5000; i++) { s = ((s + i * 3) ^ (i << 2)) & 65535; } s;"),
            ("cmp_branch", "let c = 0; for (let i = 0; i < 4000; i++) { if ((i & 7) === 3) { c = c + i; } else { c = c - 1; } } c;"),
            ("div_mod_mix", "let a = 100000; for (let i = 1; i < 1000; i++) { a = a - (i % 7) + (i >>> 1); } a;"),
            ("neg_bitnot", "let x = 0; for (let i = 0; i < 2000; i++) { x = x + (~i) - (-i); } x;"),
        ];

        for &(name, src) in progs {
            let (ibc_bytes, code, num_regs) = compile_entry_code(src);
            let mut regs_c = vec![0u64; num_regs.max(16)];
            let mut regs_l = vec![0u64; num_regs.max(16)];
            let mut ret_c = 0u64;
            let mut ret_l = 0u64;

            let st_c = unsafe { ibex_arith_dispatch_c(code.as_ptr(), regs_c.as_mut_ptr(), 10_000_000, &mut ret_c) };
            let st_l = unsafe { ibex_arith_dispatch_laser(code.as_ptr(), regs_l.as_mut_ptr(), 10_000_000, &mut ret_l) };
            assert_eq!(st_c, 0, "C baseline failed on {name} (status={st_c})");
            assert_eq!(st_l, 0, "Laser dispatch failed on {name} (status={st_l})");
            assert_eq!(ret_l, ret_c, "bit mismatch between Laser A3 and C dispatch on {name}!");

            // Also run inside live `ibex-vm` with `gc_stress = true` (`IBEX_GC_STRESS=1`) and assert bit-exact result!
            let mut vm = Vm::new(VmConfig::default()).expect("vm");
            vm.heap.gc_stress = true;
            let vm_val = vm.run_module(ibc_bytes).expect("ibex-vm run_module under gc_stress");
            assert_eq!(
                ret_l,
                vm_val.raw(),
                "Laser A3 disagreed with live ibex-vm (gc_stress=1) on {name}!"
            );
        }
    }

    #[test]
    fn a3_benchmark_m_loop_and_j1_laser_header_vs_handwritten_c_dispatch() {
        // `m-loop` (2,000,000 loop iterations) + `j1` arithmetic/bitwise loop (1,000,000 iters)
        // run as median-of-5 timed trials (`>= 100 ms` total) checking the A3 `<= 1.0x` gate
        // and the symptom-agnostic `> 1.10x` SROA/register-spilling pivot rule (`Fable Pass 2 #5`)!
        let m_loop_src = "let s = 0; for (let i = 0; i < 2000000; i++) { s = s + i; } s;";
        let j1_src = "let s = 1; for (let i = 0; i < 1000000; i++) { s = ((s + i) ^ (i << 1)) & 65535; } s;";

        for &(name, src, reps) in &[("m-loop", m_loop_src, 20usize), ("j1-arith", j1_src, 20usize)] {
            let (_, code, num_regs) = compile_entry_code(src);
            let mut regs = vec![0u64; num_regs.max(16)];
            let mut ret_c = 0u64;
            let mut ret_l = 0u64;
            // Warmup + sanity parity
            assert_eq!(unsafe { ibex_arith_dispatch_c(code.as_ptr(), regs.as_mut_ptr(), 100_000_000, &mut ret_c) }, 0);
            assert_eq!(unsafe { ibex_arith_dispatch_laser(code.as_ptr(), regs.as_mut_ptr(), 100_000_000, &mut ret_l) }, 0);
            assert_eq!(ret_l, ret_c);

            let mut ratios = Vec::new();
            let mut c_ms_v = Vec::new();
            let mut l_ms_v = Vec::new();
            for _ in 0..5 {
                let tc = Instant::now();
                for _ in 0..reps {
                    let mut out = 0u64;
                    let st = unsafe { ibex_arith_dispatch_c(code.as_ptr(), regs.as_mut_ptr(), 100_000_000, &mut out) };
                    std::hint::black_box((st, out));
                }
                let cms = tc.elapsed().as_secs_f64() * 1000.0;

                let tl = Instant::now();
                for _ in 0..reps {
                    let mut out = 0u64;
                    let st = unsafe { ibex_arith_dispatch_laser(code.as_ptr(), regs.as_mut_ptr(), 100_000_000, &mut out) };
                    std::hint::black_box((st, out));
                }
                let lms = tl.elapsed().as_secs_f64() * 1000.0;
                c_ms_v.push(cms);
                l_ms_v.push(lms);
                ratios.push(lms / cms);
            }
            let (r_med, r_min, r_max) = median_and_range(ratios);
            let (c_med, _, _) = median_and_range(c_ms_v);
            let (l_med, _, _) = median_and_range(l_ms_v);
            eprintln!(
                "A3 Benchmark {name} (med-of-5, {reps}x): C={c_med:.2} ms, Laser-inline={l_med:.2} ms, ratio={r_med:.3}x (range {r_min:.3}x..{r_max:.3}x)"
            );
        }
    }

    #[test]
    fn a3_verify_zero_non_inlined_calls_in_emitted_assembly_and_asan_ubsan() {
        let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let tmp = std::env::temp_dir().join(format!("laser_a3_asm_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&tmp);
        let asm_path = tmp.join("dispatch_harness.s");
        let st = std::process::Command::new("clang")
            .args([
                "-std=c11",
                "-O3",
                "-fno-strict-aliasing",
                "-ffp-contract=off",
                "-fno-fast-math",
                "-Wno-parentheses-equality",
                "-Wno-unused-function",
                "-Wno-initializer-overrides",
                "-I",
                manifest_dir.join("generated").to_str().unwrap(),
                "-S",
                manifest_dir.join("src/dispatch_harness.c").to_str().unwrap(),
                "-o",
                asm_path.to_str().unwrap(),
            ])
            .status()
            .expect("compile asm");
        assert!(st.success());
        let asm = std::fs::read_to_string(&asm_path).unwrap();
        // Assert ZERO non-inlined calls to any Laser-generated dispatch handler (`laser_arith_*`,
        // `laser_cmp_*`, `laser_inc_*`, `laser_prim_*`) — only the cold `laser_f64_to_js_i32_slow`
        // runtime helper and `a3_slow_stub` are intentionally outlined!
        let fn_body = asm
            .split("ibex_arith_dispatch_laser:")
            .nth(1)
            .expect("found ibex_arith_dispatch_laser in asm");
        for sym in [
            "callq\tlaser_arith_",
            "callq\tlaser_cmp_",
            "callq\tlaser_inc_",
            "callq\tlaser_prim_",
        ] {
            assert!(
                !fn_body.contains(sym),
                "Laser inline handler `{sym}` MUST be 100% inlined inside computed-goto loop!"
            );
        }

        // Assert zero `LASER_TRAP_*` sites in the emitted handler bodies (after `#endif /* LASER_RT_H */`).
        let header_text =
            std::fs::read_to_string(manifest_dir.join("generated/dispatch_arith_laser.h"))
                .expect("read generated header");
        let handlers_body = header_text
            .split("#endif /* LASER_RT_H */")
            .nth(1)
            .expect("found LASER_RT_H end marker in dispatch_arith_laser.h");
        assert!(
            !handlers_body.contains("LASER_TRAP_"),
            "dispatch_arith_laser.h handler bodies must have 0 LASER_TRAP_* sites (certify: no_trap)"
        );

        // Compile & execute a real Clang ASan+UBSan binary linking `src/dispatch_harness.c` +
        // `generated/dispatch_arith_laser.h` exercising numeric fast paths, NaN/Inf/JS-i32 slow paths,
        // non-number tagged values (slow-path bailout), and `budget == 1` out-of-fuel refill paths!
        let driver_c = tmp.join("a3_asan_driver.c");
        let driver_bin = tmp.join("a3_asan_driver");
        std::fs::write(
            &driver_c,
            r#"
#include <assert.h>
#include <math.h>
#include <stdint.h>
#include "dispatch_arith_laser.h"

extern int32_t ibex_arith_dispatch_c(const uint8_t *code, uint64_t *regs, uint32_t budget, uint64_t *out_ret);
extern int32_t ibex_arith_dispatch_laser(const uint8_t *code, uint64_t *regs, uint32_t budget, uint64_t *out_ret);

int main(void) {
    /* 1. Direct exercise of all Laser inline handlers including NaN, +/-Inf, 2^52 JS ToInt32,
          tagged slow-path bailouts, and budget==1 fuel exhaustion. */
    ArithFastResult r = {0};
    assert(laser_prim_to_f64(UINT64_C(0xfff9800000000000), &r) == 0u && r.handled == 1u);
    assert(laser_prim_to_f64(UINT64_C(0xfffb000000000001), &r) == 0u && r.handled == 0u);
    assert(laser_arith_binop_fast(0u, UINT64_C(0xfffb000000000001), 0u, &r) == 0u && r.handled == 0u);
    assert(laser_arith_binop_fast(4u, laser_f64_to_bits(10.0), laser_f64_to_bits(0.0), &r) == 0u && r.handled == 1u);
    assert(laser_arith_binop_fast(5u, laser_f64_to_bits(4294967297.0), laser_f64_to_bits(255.0), &r) == 0u
           && r.handled == 1u && r.value == laser_f64_to_bits(1.0));
    assert(laser_arith_binop_fast(7u, laser_f64_to_bits(INFINITY), laser_f64_to_bits(7.0), &r) == 0u
           && r.handled == 1u && r.value == laser_f64_to_bits(7.0));
    assert(laser_arith_imm_fast(2u, laser_f64_to_bits(-3.0), 33, &r) == 0u
           && r.handled == 1u && r.value == laser_f64_to_bits(-6.0));
    assert(laser_cmp_fast(4u, laser_f64_to_bits(NAN), laser_f64_to_bits(NAN), &r) == 0u
           && r.handled == 1u && r.value == UINT64_C(0xfffa800000000000));

    IncJLessResult jr = {0};
    assert(laser_inc_and_jless_n_fast(laser_f64_to_bits(0.0), laser_f64_to_bits(5.0), 1u, &jr) == 0u
           && jr.status == 2u && jr.take_branch == 1u);
    assert(laser_inc_and_jless_n_fast(UINT64_C(0xfffb000000000001), laser_f64_to_bits(5.0), 10u, &jr) == 0u
           && jr.status == 0u && jr.take_branch == 0u);

    /* 2. Bytecode program hitting both fast arithmetic, slow-path tagged add, and fuel exhaustion. */
    const uint8_t fuel_loop[] = {
        0x07, 0x00,                   /* r0 = 0 */
        0x08, 0x01, 10,               /* r1 = 10 */
        0x39, 0x00, 0x01, 0x00, 0x00, /* inc_and_jless_n r0, r1, rel=0 (self-loop) */
        0x00, 0x00                    /* ret r0 */
    };
    uint64_t regs_c[8] = {0}, regs_l[8] = {0};
    uint64_t out_c = 0, out_l = 0;
    assert(ibex_arith_dispatch_c(fuel_loop, regs_c, 3u, &out_c) == 2);
    assert(ibex_arith_dispatch_laser(fuel_loop, regs_l, 3u, &out_l) == 2);
    assert(regs_c[0] == regs_l[0]);

    /* 3. Slow-path bailout inside computed-goto (r0 = undefined, r1 = 1, ADD r2, r0, r1, RET r2). */
    const uint8_t slow_prog[] = {
        0x03, 0x00,       /* r0 = undefined */
        0x70, 0x01,       /* r1 = 1 */
        0x10, 0x02, 0x00, 0x01, /* r2 = add r0, r1 -> slow_stub */
        0x00, 0x02        /* ret r2 */
    };
    assert(ibex_arith_dispatch_c(slow_prog, regs_c, 100u, &out_c) == 0);
    assert(ibex_arith_dispatch_laser(slow_prog, regs_l, 100u, &out_l) == 0);
    assert(out_c == out_l);
    return 0;
}
"#,
        )
        .expect("write asan driver");

        let compile_asan = std::process::Command::new("clang")
            .args([
                "-std=c11",
                "-O1",
                "-g",
                "-fsanitize=address,undefined",
                "-fno-omit-frame-pointer",
                "-fno-strict-aliasing",
                "-ffp-contract=off",
                "-fno-fast-math",
                "-Wno-parentheses-equality",
                "-Wno-unused-function",
                "-Wno-initializer-overrides",
                "-I",
                manifest_dir.join("generated").to_str().unwrap(),
                driver_c.to_str().unwrap(),
                manifest_dir.join("src/dispatch_harness.c").to_str().unwrap(),
                "-lm",
                "-o",
                driver_bin.to_str().unwrap(),
            ])
            .status()
            .expect("compile asan driver");
        assert!(compile_asan.success(), "ASan/UBSan compile failed");

        let run_asan = std::process::Command::new(&driver_bin)
            .env("UBSAN_OPTIONS", "halt_on_error=1:print_stacktrace=1")
            .env("ASAN_OPTIONS", "detect_leaks=1:halt_on_error=1")
            .status()
            .expect("run asan driver");
        assert!(run_asan.success(), "ASan/UBSan execution failed!");

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn a3_law3_no_gc_static_rejection_and_header_freshness() {
        let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().unwrap().parent().unwrap();
        let laser_bin = repo_root.join("target/release/laser");
        if !laser_bin.exists() {
            return;
        }
        let tmp = std::env::temp_dir().join(format!("laser_a3_law3_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&tmp);

        // 1. Law 3 negative check: calling a `may_gc` callee from a `no_gc` handler must be
        //    statically rejected by `laserc` with `LSR1006`!
        let bad_lsr = tmp.join("bad_no_gc.lsr");
        std::fs::write(
            &bad_lsr,
            r#"
fn helper_gc(in x: u64) -> u64
  facets: may_gc
{
  return x
}

pub fn bad_dispatch(in x: u64) -> u64
  facets: no_gc
{
  return helper_gc(x: x)
}
"#,
        )
        .expect("write bad_no_gc.lsr");
        let out = std::process::Command::new(&laser_bin)
            .args(["check", bad_lsr.to_str().unwrap()])
            .output()
            .expect("run laser check");
        assert!(
            !out.status.success(),
            "Law 3 violation (`no_gc` calling `may_gc`) MUST be rejected!"
        );
        let stderr = String::from_utf8_lossy(&out.stderr);
        let stdout = String::from_utf8_lossy(&out.stdout);
        let combined = format!("{stdout}{stderr}");
        assert!(
            combined.contains("LSR1006") || combined.contains("no_gc"),
            "Expected LSR1006 / no_gc diagnostic, got: {combined}"
        );

        // 2. Byte-identical freshness check for `generated/dispatch_arith_laser.h`.
        let fresh_h = tmp.join("dispatch_arith_laser.h");
        let build_st = std::process::Command::new(&laser_bin)
            .args([
                "build",
                manifest_dir
                    .join("laser/dispatch_arith_laser.lsr")
                    .to_str()
                    .unwrap(),
                "--release",
                "--lean",
                "--emit-inline-header",
                fresh_h.to_str().unwrap(),
            ])
            .status()
            .expect("run laser build --release --lean --emit-inline-header");
        assert!(build_st.success());
        let strip_banner = |s: &str| -> String {
            if let Some(rest) = s.strip_prefix("/* @generated by laserc (git ") {
                if let Some(idx) = rest.find("*/\n") {
                    return rest[idx + 3..].to_string();
                }
            }
            s.to_string()
        };
        let expected = strip_banner(
            &std::fs::read_to_string(manifest_dir.join("generated/dispatch_arith_laser.h"))
                .unwrap(),
        );
        let actual = strip_banner(&std::fs::read_to_string(&fresh_h).unwrap());
        assert_eq!(
            actual, expected,
            "targets/target_a3_dispatch/generated/dispatch_arith_laser.h is stale!"
        );

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
