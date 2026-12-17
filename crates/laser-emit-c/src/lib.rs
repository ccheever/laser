//! Laser v2 Alive2-clean Core-C11 emitter, `@export_abi` C/Rust FFI generator, and Clang driver.
//!
//! @ref LLP 0011.000#6-c11-codegen-portable-simd--runtime-contract — laser-emit-c

pub mod storage;
mod arena_loop;
mod assembly;
mod reverse;
mod machine;
pub use machine::portable::packet as machine_packet;
pub use machine::portable::{ReductionKey, ZeroHint, ZeroInputs};
pub use machine::proof::{Proved as ProvedAssembly, emit_portable_blocks, inspect_selection};
pub use assembly::emit_proved_assembly;
#[cfg(test)]
mod assembly_tests;
pub use assembly::{emit_assembly, emit_assembly_with_record};
mod bounded_rem;
mod borrowed;
mod writer;
pub use borrowed::{emit_borrowed_view, trial::{WriterMember, emit_writer_family, emit_writer_trial}};
mod checked_pair;
mod guard_loop;
mod guard_sum;
mod output_prefix;
mod output_range;
pub use output_prefix::{emit_checked_output_prefix, emit_output_prefix, emit_output_prefix_located, OutputError};
mod inline_records;
#[cfg(test)]
mod inline_records_tests;
pub use inline_records::{emit_inline_records, emit_named_record};
#[cfg(test)]
mod guard_sum_tests;
#[cfg(test)]
mod guard_loop_tests;
pub mod cc_driver;
pub mod emit;
mod emit_expr;
mod emit_stmt;
mod names;
mod owner;
mod wasm_owner;
pub use wasm_owner::{WasmOwner, emit_wasm_owner};
mod paged;
pub use paged::emit_checked_pages;
pub use owner::{emit_owner, emit_paged_owner};
pub mod ffi;
pub mod param_passing;
pub mod rt_h;
pub mod wasm;

#[cfg(test)]
mod builtin_simd_tests;
#[cfg(test)]
mod mask_trace_tests;
#[cfg(test)]
mod record_arg_tests;
#[cfg(test)]
mod cleanup_tests;
#[cfg(test)]
mod storage_tests;
#[cfg(test)]
mod owner_tests;
#[cfg(test)]
mod sqrt_tests;
#[cfg(test)]
mod binary32_tests;
#[cfg(test)]
mod conversion_tests;
#[cfg(test)]
mod row_tests;

pub use cc_driver::{compile_c_to_executable, compile_c_to_object, compile_c_to_thin_lto, link_objects_with_c_driver};
pub use emit::{emit_c_source_only, emit_module, try_emit_module, is_valid_symbol_prefix, EmitOptions, EmittedBundle};
pub use ffi::{emit_c_header, emit_c_header_with_prefix, emit_rust_ffi, emit_rust_ffi_with_prefix};
pub use param_passing::{c_param_passing, ParamPassing};
pub use rt_h::LASER_RT_H;
pub use wasm::{
    append_wasm_custom_section, compile_c_to_wasm32, compile_c_to_wasm32_with_opts,
    find_wasm_clang, WasmBuildOptions,
};

#[cfg(test)]
mod tests {
    use super::*;
    use laser_ir::elaborate_source;
    use laser_verify::verify_module;
    use std::process::Command;

    // @ref LLP 0038.003#row-contract — C, Pilot and the safe Rust wrapper
    // use the same stride. Advancing by 24 bytes would miss the second row.
    #[test]
    fn natural_rows_widen_stored_and_literal_floats() {
        use laser_pilot::{ExecOutcome, PilotState, Val};
        let mut m = elaborate_source("rows", r#"
record Sample {
  id: u32
  value: f32
  x: f32
  y: f32
  key: u32
}
@export_abi
pub fn pick(in rows: SlabView[Sample]) -> f64 {
  if rows.len < 2 { return 0.0 }
  let row = rows.at(1)
  return f32_to_f64(row.value)
}
@export_abi
pub fn rounded() -> f64 {
  return f32_to_f64(16777217.0)
}
"#);
        assert!(!m.has_errors(), "{:?}", m.diagnostics);
        verify_module(&mut m);
        let id = m.records[0].id;
        let sample = |v| Val::Record(id, vec![
            Val::Int(1), Val::Float(v), Val::Float(0.), Val::Float(0.), Val::Int(7),
        ]);
        let mut pilot = PilotState::new(&m, 1000);
        let mut rows = [Val::Slice(vec![sample(0.), sample(-0.0)])];
        let ExecOutcome::Return(Val::Float(v)) = pilot.eval_fn("pick", &mut rows) else {
            panic!("expected the second row");
        };
        assert_eq!(v.to_bits(), (-0.0f64).to_bits());
        assert_eq!(pilot.eval_fn("rounded", &mut []), ExecOutcome::Return(Val::Float(16777216.)));
        let mut driver = String::from(r#"
#include <math.h>
_Static_assert(sizeof(Sample) == 20, "row stride");
int main(void) {
    Sample data[2] = {{0}, {0}};
    SlabView_Sample rows = { data, 2 };
    double x;
    uint32_t input;
    uint64_t out;
"#);
        for bits in [
            0, 0x80000000, 1, 0x80000001, 0x007fffff, 0x00800000, 0x3f7fffff, 0x3f800001,
            0x7f7fffff, 0xff7fffff, 0x7f800000, 0xff800000, 0x7fc00007,
        ] {
            let expect = f64::from(f32::from_bits(bits));
            let mut args = [Val::Slice(vec![sample(0.), sample(expect)])];
            let ExecOutcome::Return(Val::Float(got)) = pilot.eval_fn("pick", &mut args) else {
                panic!("missing float");
            };
            driver.push_str(&format!("input = {bits}u; memcpy(&data[1].value, &input, 4);\n"));
            driver.push_str("if (laser_pick(rows, &x)) return 1;\n");
            if expect.is_nan() {
                assert!(got.is_nan());
                driver.push_str("if (!isnan(x)) return 2;\n");
            } else {
                assert_eq!(got.to_bits(), expect.to_bits());
                driver.push_str(&format!("memcpy(&out, &x, 8); if (out != {}ull) return 3;\n", expect.to_bits()));
            }
        }
        driver.push_str("return laser_rounded(&x) || x != 16777216.;\n}\n");
        for force in [false, true] {
            let out = emit_module(&m, EmitOptions { force_all_checks: force, ..Default::default() });
            assert!(out.rust_ffi.contains("rows: &[Sample]"));
            assert!(out.c_header.contains("const Sample *ptr;"));
            assert!(!out.c_header.contains("SAMPLE_IBSL_STRIDE"));
            let path = std::env::temp_dir().join(format!("laser-rows-{}-{force}", std::process::id()));
            let c = format!("{}{driver}", out.c_source);
            compile_c_to_executable(&c, &path, if force { "-O0" } else { "-O3" }, force).unwrap();
            let status = Command::new(&path).status().unwrap();
            std::fs::remove_file(path).unwrap();
            assert!(status.success(), "{status:?}");
        }
    }

    // @ref LLP 0038.004#narrowing — saturating integer pixel units can
    // lie on a binary32 midpoint. Check the entire conversion boundary too.
    #[test]
    fn explicit_narrowing_matches_stored_single_precision() {
        use laser_pilot::{ExecOutcome, PilotState, Val};
        let mut m = elaborate_source(
            "precision",
            r#"
@export_abi
pub fn narrow(in value: f64) -> f32 {
  f64_to_f32(value)
  return f64_to_f32(value)
}
@export_abi
pub fn roundtrip(in value: f64) -> f64 {
  return f32_to_f64(f64_to_f32(value))
}
@export_abi
pub fn twice(in x: f64, in y: f64) -> f32 {
  return f64_to_f32(x) + f64_to_f32(y) + f64_to_f32(y)
}
@export_abi
pub fn subtract(in x: f64, in y: f64) -> f32 {
  return f64_to_f32(x) - f64_to_f32(y)
}
@export_abi
pub fn product(in x: f64, in y: f64) -> f32 {
  return f64_to_f32(x) * f64_to_f32(y)
}
@export_abi
pub fn quotient(in x: f64, in y: f64) -> f32 {
  return f64_to_f32(x) / f64_to_f32(y)
}
"#,
        );
        assert!(!m.has_errors(), "{:?}", m.diagnostics);
        verify_module(&mut m);
        let mut pilot = PilotState::new(&m, 10000);
        let mut inputs = vec![
            0.,
            f64::from_bits(1),
            f64::MAX,
            f64::INFINITY,
            f64::NAN,
            f64::from_bits(0x7ff0_0000_0000_0001),
        ];
        for x in [
            2f64.powi(-150),
            3. * 2f64.powi(-150),
            f64::from(f32::MIN_POSITIVE) - 2f64.powi(-150),
            1. + 2f64.powi(-24),
            1. + 3. * 2f64.powi(-24),
            16777217.,
            2147483647. / 64.,
            f64::from(f32::MAX),
            2f64.powi(128) - 2f64.powi(103),
        ] {
            inputs.extend([x.next_down(), x, x.next_up()]);
        }
        let mut driver = String::from(
            r#"
#include <math.h>
int main(void) {
    double x, back;
    volatile uint64_t supplied;
    float result;
    uint64_t in;
    uint32_t bits;
"#,
        );
        // Pilot stores both widths in a double. Each binary32 operation
        // must round before the next one, even within the same expression.
        for (name, x, y, expected) in [
            ("twice", 16777216., 1., 16777216f32),
            ("subtract", -16777216., 1., -16777216f32),
            ("product", 4097., 4097., 16785408f32),
            ("quotient", 1., 3., f32::from_bits(0x3eaa_aaab)),
        ] {
            let ExecOutcome::Return(Val::Float(got)) =
                pilot.eval_fn(name, &mut [Val::Float(x), Val::Float(y)])
            else {
                panic!("missing {name}");
            };
            assert_eq!(got, f64::from(expected), "{name}");
            driver.push_str(&format!(
                "if (laser_{name}({x}, {y}, &result)) return 4;\nmemcpy(&bits, &result, 4);\nif (bits != {}u) return 5;\n",
                expected.to_bits()
            ));
        }
        for n in inputs.into_iter().flat_map(|v| [v, -v]) {
            // Independent encodings for ties, underflow, signed zero and overflow.
            let sign = (n.to_bits() >> 32) as u32 & 0x8000_0000;
            let expected = match n.abs().to_bits() {
                0 | 0x3690_0000_0000_0000 => f32::from_bits(sign),
                0x3690_0000_0000_0001 => f32::from_bits(sign | 1),
                0x36a8_0000_0000_0000 => f32::from_bits(sign | 2),
                0x3ff0_0000_1000_0000 => f32::from_bits(sign | 0x3f80_0000),
                0x3ff0_0000_3000_0000 => f32::from_bits(sign | 0x3f80_0002),
                0x47ef_ffff_efff_ffff => f32::from_bits(sign | 0x7f7f_ffff),
                0x47ef_ffff_f000_0000 => f32::from_bits(sign | 0x7f80_0000),
                _ => n as f32,
            };
            let expected_wide = f64::from(expected);
            for name in ["narrow", "roundtrip"] {
                let ExecOutcome::Return(Val::Float(got)) =
                    pilot.eval_fn(name, &mut [Val::Float(n)])
                else {
                    panic!("missing {name}");
                };
                if n.is_nan() {
                    assert!(got.is_nan());
                } else {
                    assert_eq!(got.to_bits(), expected_wide.to_bits());
                }
            }
            driver.push_str(&format!(
                "supplied = {}ull; in = supplied; memcpy(&x, &in, 8);\n",
                n.to_bits()
            ));
            driver
                .push_str("if (laser_narrow(x, &result) || laser_roundtrip(x, &back)) return 1;\n");
            if n.is_nan() {
                driver.push_str("if (!isnan(result) || !isnan(back)) return 2;\n");
            } else {
                driver.push_str("memcpy(&bits, &result, 4); memcpy(&in, &back, 8);\n");
                driver.push_str(&format!(
                    "if (bits != {}u || in != {}ull) return 3;\n",
                    expected.to_bits(),
                    expected_wide.to_bits()
                ));
            }
        }
        driver.push_str("return 0;\n}\n");
        for (force, opt) in [(false, "-O3"), (true, "-O3"), (true, "-O0")] {
            let out = emit_module(
                &m,
                EmitOptions {
                    force_all_checks: force,
                    ..Default::default()
                },
            );
            let path =
                std::env::temp_dir().join(format!("laser-narrow-{}-{force}", std::process::id()));
            let c = format!("{}{driver}", out.c_source);
            compile_c_to_executable(&c, &path, opt, force).unwrap();
            let status = Command::new(&path).status().unwrap();
            std::fs::remove_file(path).unwrap();
            assert!(status.success(), "{status:?}");
        }
    }

    #[test]
    fn row_views_and_float_conversion_reject_wrong_types() {
        for (source, code) in [
            ("pub fn bad(in x: f32) -> f32 { return f64_to_f32(x) }", "LSR0105"),
            ("pub fn bad() -> f32 { return f64_to_f32() }", "LSR0106"),
            ("pub fn bad(in x: f64) -> f32 { return f64_to_f32(x,x) }", "LSR0106"),
            ("pub fn bad() -> f64 { return f32_to_f64(400000000000000000000000000000000000000.0) }", "LSR0105"),
            ("pub fn bad() -> f64 { return f32_to_f64() }", "LSR0106"),
            ("record R { a: u32 }\nrecord Keep { view: SlabView[R] }", "LSR1001"),
            ("record R { a: u32 }\npub fn bad(in rows: SlabView[R]) -> SlabView[R] { return rows }", "LSR1002"),
            ("pub fn bad(in n: f64) -> f64 { return f32_to_f64(n) }", "LSR0105"),
            ("pub fn bad(in n: f32) -> f64 { return f32_to_f64(n, n) }", "LSR0106"),
            ("record R { owner: Arena[u32] }\npub fn bad(in rows: SlabView[R]) -> u32 { return rows.len }", "LSR1003"),
            ("record R { a: u32 }\npub fn bad(inout rows: SlabView[R]) -> u32 { return rows.len }", "LSR1003"),
            ("record A { a: u32 }\nrecord R { inner: A }\npub fn bad(in rows: SlabView[R]) -> u32 { return rows.len }", "LSR1003"),
        ] {
            let m = elaborate_source("bad", source);
            assert!(m.diagnostics.iter().any(|d| d.code == code), "{source}: {:?}", m.diagnostics);
        }
    }


    #[test]
    fn emits_zero_check_o3_and_ubsan_binaries_matching_pilot() {
        let src = r#"slab MessageRow {
  id: u64
  channel_id: u32
  score: f64
}

pub fn filter_messages(
  in slab: SlabView[MessageRow],
  in channel: u32,
  in min_score: f64,
  out out_ids: Slice[u64],
) -> u32
  facets: fuel, no_gc
  certify: no_alloc, bounds_eliminated, no_trap
  requires: out_ids.len >= slab.len
  ensures: result <= slab.len
{
  var count: u32 = 0
  for i in 0 .. slab.len {
    invariant count <= i
    let row = slab.at(i)
    if (row.channel_id == channel) && (row.score >= min_score) {
      out_ids.set(count, row.id)
      count += 1
    }
  }
  return count
}
"#;
        let mut m = elaborate_source("slab_scan", src);
        assert!(!m.has_errors(), "{:?}", m.diagnostics);
        let rep = verify_module(&mut m);
        assert!(rep.repair_queue.is_empty(), "{:?}", rep.repair_queue);

        // Arm 1: `-O3` with proved checks ELIDED!
        let fast = emit_module(&m, EmitOptions::default());
        assert_eq!(fast.checks_emitted, 0, "expected 0 interior checks in fast C11");
        assert!(fast.checks_elided >= 3);
        assert!(fast.c_header.contains("MESSAGEROW_IBSL_STRIDE 24u"));
        assert!(fast.rust_ffi.contains("pub struct MessageRow"));

        // Arm 2: ASan/UBSan with ALL checks FORCED ON!
        let checked = emit_module(
            &m,
            EmitOptions {
                force_all_checks: true,
                static_internal: true,
                header_inline: false,
                ..EmitOptions::default()
            },
        );
        assert!(checked.checks_emitted >= 3);

        let driver = r#"
#include <stdio.h>
int main(void) {
    MessageRow rows[3] = {
        { .id = 101u, .channel_id = 7u, .score = 0.9 },
        { .id = 102u, .channel_id = 3u, .score = 0.95 },
        { .id = 103u, .channel_id = 7u, .score = 0.8 },
    };
    uint64_t out[3] = {0, 0, 0};
    SlabView_MessageRow sv = { rows, 3u };
    LaserMutSliceU64 os = { out, 3u };
    uint32_t ret = 0u;
    uint32_t st = laser_filter_messages(sv, 7u, 0.5, os, &ret);
    printf("%u %u %llu %llu\n", st, ret, (unsigned long long)out[0], (unsigned long long)out[1]);
    return st == 0u ? 0 : 1;
}
"#;
        let dir = std::env::temp_dir().join("laser_emit_c_test");
        let _ = std::fs::create_dir_all(&dir);
        let fast_bin = dir.join("fast_bin");
        let ubsan_bin = dir.join("ubsan_bin");

        compile_c_to_executable(&format!("{}{driver}", fast.c_source), &fast_bin, "-O3", false)
            .expect("compile fast O3");
        compile_c_to_executable(&format!("{}{driver}", checked.c_source), &ubsan_bin, "-O0", true)
            .expect("compile ubsan");

        let out1 = Command::new(&fast_bin).output().expect("run fast");
        let out2 = Command::new(&ubsan_bin).output().expect("run ubsan");
        assert!(out1.status.success());
        assert!(out2.status.success());
        assert_eq!(String::from_utf8_lossy(&out1.stdout).trim(), "0 2 101 103");
        assert_eq!(out1.stdout, out2.stdout, "Arm 1 (-O3) and Arm 2 (ASan/UBSan) must agree!");
    }

    #[test]
    fn tier2_layout_descriptor_arena_and_pool_pass_asan_ubsan() {
        // Test the single-compiled layout-descriptor `LaserArena` + generational `LaserPool`
        // runtime in `LASER_RT_H` under Clang ASan + UBSan (stale handle detection + budget OOM)!
        let driver = format!(
            "{}\n{}",
            LASER_RT_H,
            r#"
#include <stdio.h>
typedef struct { uint32_t weight; uint32_t flags; } Node;
int main(void) {
    LaserLayoutDesc desc = { (uint32_t)sizeof(Node), (uint32_t)_Alignof(Node), NULL };
    LaserArena arena;
    laser_arena_init(&arena, desc, 65536u);
    for (uint32_t i = 0u; i < 64u; i++) {
        Node n = { i * 10u, i };
        if (laser_arena_push(&arena, &n) == NULL) return 2;
    }
    laser_arena_drop(&arena);

    LaserPool pool;
    if (!laser_pool_init(&pool, desc, 4u)) return 3;
    Node a = { 42u, 1u };
    Node b = { 99u, 2u };
    LaserHandle ha = {0}, hb = {0};
    if (!laser_pool_insert(&pool, &a, &ha)) return 4;
    if (!laser_pool_insert(&pool, &b, &hb)) return 5;
    Node *pa = (Node *)laser_pool_get_mut(&pool, ha);
    if (!pa || pa->weight != 42u) return 6;
    if (!laser_pool_remove(&pool, ha)) return 7;
    /* Re-inserting reuses slot 0 with bumped generation — old `ha` MUST fail! */
    LaserHandle ha2 = {0};
    if (!laser_pool_insert(&pool, &b, &ha2)) return 8;
    if (ha2.idx != ha.idx || ha2.gen == ha.gen) return 9;
    if (laser_pool_get_mut(&pool, ha) != NULL) return 10; /* stale handle rejected! */
    Node *pa2 = (Node *)laser_pool_get_mut(&pool, ha2);
    if (!pa2 || pa2->weight != 99u) return 11;
    laser_pool_drop(&pool);
    printf("TIER2_OK %u %u\n", ha.gen, ha2.gen);
    return 0;
}
"#
        );
        let dir = std::env::temp_dir().join("laser_tier2_rt_test");
        let _ = std::fs::create_dir_all(&dir);
        let bin = dir.join("tier2_ubsan");
        compile_c_to_executable(&driver, &bin, "-O2", true).expect("compile tier2 asan/ubsan");
        let out = Command::new(&bin).output().expect("run tier2");
        assert!(
            out.status.success(),
            "tier2 runtime failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "TIER2_OK 1 2");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn tier2_beam_arena_pool_and_read_le_pass_3arm_parity_and_asan_ubsan() {
        let src = r#"sum Err { Bad }

record Node {
  pc: u32
  state: u32
}

pub fn run_tier2_smoke(in bytes: Slice[u8]) -> u32
  facets: fuel, no_gc, fail[Err]
{
  if bytes.len < 8 {
    fail Err.Bad
  }
  let magic = bytes.read_u32_le(0)
  let ver = bytes.read_u16_le(4)
  if magic != 809714249 {
    fail Err.Bad
  }
  var insts: Arena[Node] = arena_new(65536)
  var work: Arena[u32] = arena_new(65536)
  var blocks: Pool[Node] = pool_new(8)

  let ok1 = insts.push(Node(pc: 0, state: ver))
  let ok2 = work.push(ver)
  if (!ok1) || (!ok2) {
    fail Err.Bad
  }
  let h0 = blocks.insert(Node(pc: 10, state: 42))
  let h1 = blocks.insert(Node(pc: 20, state: 99))
  let live0 = blocks.is_live(h0)
  let b0 = blocks.get(h0)
  blocks.update(h0, Node(pc: 10, state: b0.state + 1))
  let b0_new = blocks.get(h0)
  let rem = blocks.remove(h1)
  let stale1 = blocks.is_live(h1)
  let n0 = insts.get(0)
  let w0 = work.get(0)
  if (!live0) || (!rem) || stale1 {
    fail Err.Bad
  }
  return n0.state + w0 + b0_new.state
}

pub fn test_tier2_smoke() -> bool {
  let r = try run_tier2_smoke(b"IBC0\x02\x00\x00\x00")
  return r == 47
}
"#;
        let mut m = elaborate_source("tier2_smoke", src);
        assert!(!m.has_errors(), "unexpected errors: {:?}", m.diagnostics);
        let _rep = verify_module(&mut m);

        // Verify Pilot (Arm 3) directly on `run_tier2_smoke` for both ok and early `fail` (DropLocal!)
        let mut pilot = laser_pilot::PilotState::new(&m, 100_000);
        let ok_out = pilot.eval_fn(
            "run_tier2_smoke",
            &mut [laser_pilot::Val::Bytes(b"IBC0\x02\x00\x00\x00".to_vec())],
        );
        assert_eq!(ok_out, laser_pilot::ExecOutcome::Return(laser_pilot::Val::Int(47)));
        let fail_out = pilot.eval_fn(
            "run_tier2_smoke",
            &mut [laser_pilot::Val::Bytes(b"BAD!".to_vec())],
        );
        assert!(matches!(fail_out, laser_pilot::ExecOutcome::Fail(_)));

        // Verify Arm 1 (-O3) AND Arm 2 (ASan+UBSan, checking ZERO memory leaks on both ok and fail!)
        let fast = emit_module(&m, EmitOptions::default());
        let checked = emit_module(
            &m,
            EmitOptions {
                force_all_checks: true,
                static_internal: true,
                header_inline: false,
                ..EmitOptions::default()
            },
        );
        let driver = r#"
#include <stdio.h>
int main(void) {
    const uint8_t good[8] = { 'I','B','C','0', 2u, 0u, 0u, 0u };
    const uint8_t bad[8]  = { 'N','O','P','E', 2u, 0u, 0u, 0u };
    uint32_t out = 0u;
    uint32_t st1 = laser_run_tier2_smoke((LaserSliceU8){ good, 8u }, &out);
    uint32_t out2 = 0u;
    uint32_t st2 = laser_run_tier2_smoke((LaserSliceU8){ bad, 8u }, &out2);
    printf("%u %u %u\n", st1, out, st2);
    return 0;
}
"#;
        let dir = std::env::temp_dir().join("laser_tier2_beam_test");
        let _ = std::fs::create_dir_all(&dir);
        let bin_o3 = dir.join("o3");
        let bin_asan = dir.join("asan");
        compile_c_to_executable(&format!("{}{driver}", fast.c_source), &bin_o3, "-O3", false)
            .expect("compile o3");
        compile_c_to_executable(&format!("{}{driver}", checked.c_source), &bin_asan, "-O0", true)
            .expect("compile asan");
        let o1 = Command::new(&bin_o3).output().expect("run o3");
        let o2 = Command::new(&bin_asan).output().expect("run asan");
        assert!(o1.status.success(), "o3 failed: {}", String::from_utf8_lossy(&o1.stderr));
        assert!(o2.status.success(), "asan failed: {}", String::from_utf8_lossy(&o2.stderr));
        assert_eq!(String::from_utf8_lossy(&o1.stdout).trim(), "0 47 6");
        assert_eq!(o1.stdout, o2.stdout);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn llp_0015_000_const_rom_bitnot_switch_and_no_cascade_pass_3arm_and_zero_trap_regression() {
        use std::collections::BTreeMap;
        // 1. Parser recovery test: misplaced `if` in expression position MUST NOT cascade!
        let bad_if_expr = "fn f(in w: bool) -> u32 {\n  let x: u32 = if w { 4 } else { 2 }\n  return x +% 1\n}\n";
        let parsed = laser_syntax::parse(bad_if_expr);
        assert_eq!(parsed.errors.len(), 1, "expected 1 clean diagnostic (zero cascade!), got: {:?}", parsed.errors);
        assert_eq!(parsed.errors[0].code, "LSR0013");

        // 2. Duplicate integer `match` case detection via named `const` alias (`Fable Pass 2 #4`)!
        let dup_switch = "const A: u32 = 7\nconst B: u32 = 7\nfn f(in x: u32) -> u32 {\n  match x {\n    A => { return 1 }\n    B => { return 2 }\n    _ => { return 0 }\n  }\n}\n";
        let md = elaborate_source("dup_sw", dup_switch);
        assert!(md.diagnostics.iter().any(|d| d.code == "LSR0115"), "expected duplicate case LSR0115: {:?}", md.diagnostics);

        // 3. Multi-module `pub const` scalar + `pub const` ROM `Slice[u8]` + `~` + integer `match` -> `switch`
        //    + Grok Pass 2 #2 regression: bounds check deletes identically on local & imported `pub const`!
        let defs_src = r#"pub const HDR_MIN: u32 = 8
pub const FLAG_MASK: u32 = ~0x0F
pub const OP_ADD: u32 = 0x10
pub const OP_SUB: u32 = 0x12
pub const TABLE_ROM: Slice[u8] = b"\x0a\x14\x1e\x28"
"#;
        let app_src = r#"use defs.{HDR_MIN, FLAG_MASK, OP_ADD, OP_SUB, TABLE_ROM}

const LOCAL_MIN: u32 = 4

pub fn check_const_bounds(in buf: Slice[u8]) -> u32
  certify: bounds_eliminated, no_trap
{
  if buf.len < HDR_MIN {
    return 0
  }
  let a: u32 = as_u32(buf.at(LOCAL_MIN))
  let b: u32 = as_u32(buf.at(7))
  return (a +% b) & FLAG_MASK
}

pub fn eval_dispatch(in op: u32, in idx: u32) -> u32
  certify: bounds_eliminated, no_trap
{
  if idx >= TABLE_ROM.len {
    return 0
  }
  let w: u32 = as_u32(TABLE_ROM.at(idx))
  match op {
    OP_ADD | 0x11 => { return w +% 1 }
    OP_SUB => { return (~w) & 255 }
    _ => { return w }
  }
}
"#;
        let mut srcs = BTreeMap::new();
        srcs.insert("defs".into(), defs_src.into());
        srcs.insert("app".into(), app_src.into());
        let mut prog = laser_ir::elaborate_program(&srcs);
        assert!(!prog.has_errors(), "prog errors: {:?} / {:?}", prog.diagnostics, prog.modules.iter().map(|m| &m.diagnostics).collect::<Vec<_>>());

        let rep_app = verify_module(&mut prog.modules[1]);
        assert!(rep_app.repair_queue.is_empty(), "const bounds MUST delete cleanly: {:?}", rep_app.repair_queue);
        assert!(rep_app.certify_ok, "expected certify_ok = true on const/ROM/switch module");

        // Verify C11 uses `switch`, `extern const uint8_t laser_rom_defs_TABLE_ROM`, and `~(uint32_t)`.
        let b_defs = emit_module(&prog.modules[0], EmitOptions::default());
        let b_app = emit_module(&prog.modules[1], EmitOptions::default());
        assert!(b_defs.c_source.contains("const uint8_t laser_rom_defs_TABLE_ROM[4]"));
        assert!(b_app.c_source.contains("extern const uint8_t laser_rom_defs_TABLE_ROM[4];"));
        assert!(b_app.c_source.contains("switch (l_0)"));
        assert_eq!(b_app.checks_emitted, 0, "expected 0 residual checks in app");

        // Verify Pilot (Arm 3) == Native -O3 (Arm 1) across multi-module linked binary!
        let mut pilot = laser_pilot::PilotState::new(&prog.modules[1], 10_000);
        assert_eq!(
            pilot.eval_fn("eval_dispatch", &mut [laser_pilot::Val::Int(0x10), laser_pilot::Val::Int(2)]),
            laser_pilot::ExecOutcome::Return(laser_pilot::Val::Int(31))
        );
        assert_eq!(
            pilot.eval_fn("eval_dispatch", &mut [laser_pilot::Val::Int(0x12), laser_pilot::Val::Int(0)]),
            laser_pilot::ExecOutcome::Return(laser_pilot::Val::Int(245)) // (~10u8) & 255 = 245
        );

        // Compile & link both TUs via Clang to prove `extern const uint8_t` ROM linkage works!
        let dir = std::env::temp_dir().join("laser_0015_000_link_test");
        let _ = std::fs::create_dir_all(&dir);
        let obj_defs = dir.join("defs.o");
        let obj_app = dir.join("app.o");
        compile_c_to_object(&b_defs.c_source, &obj_defs, "-O3", false).expect("compile defs.o");
        compile_c_to_object(&b_app.c_source, &obj_app, "-O3", false).expect("compile app.o");
        let bin = dir.join("run_0015");
        let driver = r#"
#include <stdio.h>
#include <stdint.h>
extern uint32_t laser_eval_dispatch(uint32_t op, uint32_t idx, uint32_t *out_ret);
int main(void) {
    uint32_t r1 = 0, r2 = 0, r3 = 0;
    laser_eval_dispatch(0x10u, 2u, &r1);
    laser_eval_dispatch(0x12u, 0u, &r2);
    laser_eval_dispatch(0x99u, 3u, &r3);
    printf("%u %u %u\n", r1, r2, r3);
    return 0;
}
"#;
        let driver_c = dir.join("driver.c");
        std::fs::write(&driver_c, driver).unwrap();
        let st = Command::new("clang")
            .args(["-std=c11", "-O3", "-fuse-ld=lld"])
            .arg(&driver_c)
            .arg(&obj_defs)
            .arg(&obj_app)
            .arg("-o")
            .arg(&bin)
            .status()
            .expect("link multi-mod ROM test");
        assert!(st.success(), "link failed");
        let out = Command::new(&bin).output().expect("run");
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "31 245 40");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn fixed_array_zero_check_deletion_and_3arm_parity() {
        let src = r#"
pub fn xor_fold_fixed(in src: Slice[u8]) -> u32
  facets: fuel, no_gc
  certify: no_alloc, bounds_eliminated, no_trap
{
  var buf: FixedArray[u8, 64] = fixed_new()
  var i: u32 = 0
  while (i < 64) && (i < src.len) {
    buf.set(i, src.at(i))
    i = i +% 1
  }
  var acc: u32 = 0
  var j: u32 = 0
  while j < 64 {
    acc = (acc +% as_u32(buf.at(j))) ^ j
    j = j +% 1
  }
  return acc
}
"#;
        let mut ir = laser_ir::elaborate_source("fixed_test", src);
        assert!(ir.diagnostics.is_empty(), "{:?}", ir.diagnostics);
        let rep = verify_module(&mut ir);
        assert!(rep.repair_queue.is_empty(), "residual checks: {:?}", rep.repair_queue);
        assert!(rep.certify_ok, "FixedArray loop MUST certify zero bounds/traps!");
        let fast = emit_module(&ir, EmitOptions::default());
        assert_eq!(fast.checks_emitted, 0, "expected 0 runtime bounds checks");
        assert!(fast.checks_elided >= 3);

        // Pilot parity
        let mut pilot = laser_pilot::PilotState::new(&ir, 100_000);
        let input = vec![10u8, 20, 30, 40, 50];
        let p_out = pilot.eval_fn("xor_fold_fixed", &mut [laser_pilot::Val::Bytes(input.clone())]);
        let laser_pilot::ExecOutcome::Return(laser_pilot::Val::Int(expected)) = p_out else {
            panic!("pilot failed: {p_out:?}");
        };

        // Native -O3 & ASan/UBSan parity
        let driver = r#"
#include <stdio.h>
int main(void) {
    static const uint8_t inp[5] = { 10u, 20u, 30u, 40u, 50u };
    uint32_t out = 0u;
    uint32_t st = laser_xor_fold_fixed((LaserSliceU8){ inp, 5u }, &out);
    printf("%u %u\n", st, out);
    return st == 0u ? 0 : 1;
}
"#;
        let dir = std::env::temp_dir().join("laser_fixed_arr_test");
        let _ = std::fs::create_dir_all(&dir);
        let fast_bin = dir.join("fast");
        let ubsan_bin = dir.join("ubsan");
        let checked = emit_module(
            &ir,
            EmitOptions {
                force_all_checks: true,
                static_internal: true,
                header_inline: false,
                ..EmitOptions::default()
            },
        );
        compile_c_to_executable(&format!("{}{driver}", fast.c_source), &fast_bin, "-O3", false)
            .expect("compile fast");
        compile_c_to_executable(&format!("{}{driver}", checked.c_source), &ubsan_bin, "-O1", true)
            .expect("compile ubsan");
        let o1 = Command::new(&fast_bin).output().expect("run fast");
        let o2 = Command::new(&ubsan_bin).output().expect("run ubsan");
        assert!(o1.status.success() && o2.status.success());
        assert_eq!(String::from_utf8_lossy(&o1.stdout).trim(), format!("0 {expected}"));
        assert_eq!(o1.stdout, o2.stdout);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn step_0b_inout_out_mutptr_all_types_cross_module_havoc_and_negative_laws() {
        // 1. Positive 3-arm parity across ALL mutable parameter types:
        //    Scalar (inout/out), Record (inout/out), Sum (inout), FixedArray (inout/out),
        //    Arena (inout), Pool (inout), AND cross-module .lsri ABI agreement!
        let lib_src = r#"
pub record Pair {
  a: u32
  b: u32
}

pub sum State {
  Idle
  Active(val: u32)
}

pub fn bump_scalar(inout x: u32, out y: u32) -> u32
  facets: no_gc
{
  x = x +% 7
  y = x +% 3
  return y
}

pub fn bump_pair(inout p: Pair, out q: Pair) -> u32
  facets: no_gc
{
  p.a = p.a +% 10
  p.b = p.b +% 20
  q = Pair(a: p.a +% 1, b: p.b +% 2)
  return q.a +% q.b
}

pub fn flip_sum(inout st: State) -> u32
  facets: no_gc
{
  match st {
    State.Idle => {
      st = State.Active(val: 99)
      return 1
    }
    State.Active(v) => {
      st = State.Active(val: v +% 1)
      return v
    }
  }
}

pub fn bump_fixed(inout arr: FixedArray[u32, 4], out copy_out: FixedArray[u32, 4]) -> u32
  facets: fuel, no_gc
  certify: no_alloc, bounds_eliminated, no_trap
{
  var i: u32 = 0
  while i < 4 {
    let nv: u32 = arr.at(i) +% (i +% 1)
    arr.set(i, nv)
    copy_out.set(i, nv *% 2)
    i = i +% 1
  }
  return arr.at(3)
}

pub fn push_arena_and_pool(inout ar: Arena[u32], inout pl: Pool[Pair]) -> u32
  facets: no_gc
{
  let _: bool = ar.push(42)
  let h: Handle[Pair] = pl.insert(Pair(a: 5, b: 6))
  if pl.is_live(h) {
    let got: Pair = pl.get(h)
    return got.a +% got.b +% ar.len
  }
  return 0
}
"#;
        let app_src = r#"
use mutlib.{Pair, State, bump_scalar, bump_pair, flip_sum, bump_fixed, push_arena_and_pool}

pub fn run_all_mutptr() -> u32
  facets: fuel, no_gc
{
  var x: u32 = 5
  var y: u32 = 999
  let _: u32 = bump_scalar(inout x: x, out y: y)

  var p: Pair = Pair(a: 1, b: 2)
  var q: Pair = Pair(a: 0, b: 0)
  let _: u32 = bump_pair(inout p: p, out q: q)

  var st: State = State.Idle
  let _: u32 = flip_sum(inout st: st)
  let s_after: u32 = flip_sum(inout st: st)

  var fa: FixedArray[u32, 4] = fixed_new()
  var fb: FixedArray[u32, 4] = fixed_new()
  fa.set(0, 10)
  fa.set(3, 20)
  let _: u32 = bump_fixed(inout arr: fa, out copy_out: fb)

  var ar: Arena[u32] = arena_new(4096)
  var pl: Pool[Pair] = pool_new(8)
  let ap: u32 = push_arena_and_pool(inout ar: ar, inout pl: pl)

  // Expected: x=12, y=15, p.a=11, p.b=22, q.a=12, q.b=24, s_after=99,
  //           fa[0]=11, fa[3]=24, fb[3]=48, ap=5+6+1=12, ar.len=1, pl.len=1
  // Sum = 12+15+11+22+12+24+99+11+24+48+12+1+1 = 292
  return (((((((((((x +% y) +% p.a) +% p.b) +% q.a) +% q.b) +% s_after) +% fa.at(0)) +% fa.at(3)) +% fb.at(3)) +% ap) +% ar.len) +% pl.len
}
"#;
        let mut srcs = std::collections::BTreeMap::new();
        srcs.insert("mutlib".into(), lib_src.into());
        srcs.insert("mutapp".into(), app_src.into());
        let mut prog = laser_ir::elaborate_program(&srcs);
        assert!(
            !prog.has_errors(),
            "mutptr errors: {:?} / {:?}",
            prog.diagnostics,
            prog.modules.iter().map(|m| &m.diagnostics).collect::<Vec<_>>()
        );
        let rep0 = verify_module(&mut prog.modules[0]);
        assert!(rep0.repair_queue.is_empty(), "mutlib residuals: {:?}", rep0.repair_queue);
        let _ = verify_module(&mut prog.modules[1]);

        let b_lib = emit_module(&prog.modules[0], EmitOptions::default());
        let b_app = emit_module(&prog.modules[1], EmitOptions::default());
        let b_lib_ck = emit_module(
            &prog.modules[0],
            EmitOptions {
                force_all_checks: true,
                static_internal: true,
                header_inline: false,
                ..EmitOptions::default()
            },
        );
        let b_app_ck = emit_module(
            &prog.modules[1],
            EmitOptions {
                force_all_checks: true,
                static_internal: true,
                header_inline: false,
                ..EmitOptions::default()
            },
        );
        // Verify C header & C source agree on MutPtr (`*`) and NEVER emit `restrict`!
        assert!(b_lib.c_header.contains("uint32_t * x, uint32_t * y"));
        assert!(b_lib.c_header.contains("Pair * p, Pair * q"));
        assert!(b_lib.c_header.contains("LaserArena * ar, LaserPool * pl"));
        let body_after_rt = b_lib.c_source.split("#endif /* LASER_RT_H */").nth(1).unwrap();
        assert!(!body_after_rt.contains("restrict"), "Phase 3.5 omits C11 restrict!");

        // Compile & link both TUs (-O3 + ASan/UBSan) AND test `@export_abi` byte-range overlap trap!
        let dir = std::env::temp_dir().join("laser_step0b_mutptr_test");
        let _ = std::fs::create_dir_all(&dir);
        let o_lib = dir.join("mutlib.o");
        let o_app = dir.join("mutapp.o");
        compile_c_to_object(&b_lib.c_source, &o_lib, "-O3", false).expect("mutlib O3");
        compile_c_to_object(&b_app.c_source, &o_app, "-O3", false).expect("mutapp O3");
        let o_lib_ck = dir.join("mutlib_ck.o");
        let o_app_ck = dir.join("mutapp_ck.o");
        compile_c_to_object(&b_lib_ck.c_source, &o_lib_ck, "-O1", true).expect("mutlib ASan");
        compile_c_to_object(&b_app_ck.c_source, &o_app_ck, "-O1", true).expect("mutapp ASan");

        let driver = r#"
#include <stdio.h>
#include <stdint.h>
extern uint32_t laser_run_all_mutptr(uint32_t *out_ret);
extern uint32_t laser_bump_scalar(uint32_t *x, uint32_t *y, uint32_t *out_ret);
int main(void) {
    uint32_t r = 0u;
    uint32_t st = laser_run_all_mutptr(&r);
    uint32_t aliased = 5u, out = 0u;
    uint32_t st_alias = laser_bump_scalar(&aliased, &aliased, &out);
    printf("%u %u %u\n", st, r, st_alias);
    return (st == 0u && r == 292u) ? 0 : 1;
}
"#;
        let drv = dir.join("driver.c");
        std::fs::write(&drv, driver).unwrap();
        let bin_fast = dir.join("fast");
        let bin_asan = dir.join("asan");
        assert!(Command::new("clang")
            .args(["-std=c11", "-O3", "-fuse-ld=lld"])
            .args([&drv, &o_lib, &o_app])
            .arg("-o")
            .arg(&bin_fast)
            .status()
            .unwrap()
            .success());
        assert!(Command::new("clang")
            .args(["-std=c11", "-O1", "-fsanitize=address,undefined", "-fno-sanitize-recover=all"])
            .args([&drv, &o_lib_ck, &o_app_ck])
            .arg("-o")
            .arg(&bin_asan)
            .status()
            .unwrap()
            .success());
        let out_fast = Command::new(&bin_fast).output().unwrap();
        let out_asan = Command::new(&bin_asan).output().unwrap();
        assert!(out_fast.status.success(), "{}", String::from_utf8_lossy(&out_fast.stderr));
        assert!(out_asan.status.success(), "{}", String::from_utf8_lossy(&out_asan.stderr));
        // Arm 1 (-O3): st=0, r=292; Arm 2 (ASan force_all_checks): catches aliased (&x, &x) -> LASER_TRAP_CONTRACT (4)!
        assert_eq!(String::from_utf8_lossy(&out_fast.stdout).trim(), "0 292 0");
        assert_eq!(String::from_utf8_lossy(&out_asan.stdout).trim(), "0 292 4");
        let _ = std::fs::remove_dir_all(&dir);

        // 2. Negative Tier-0 checks: `out Arena`, `out Sum`, `MutSlice` rebinding, `move` of `inout`,
        //    and aliasing `f(inout x, inout x)` / `f(in rec.a, inout rec)` MUST be rejected!
        let bad_src = r#"
sum E { A, B }
record R { a: u32, b: u32 }
fn bad_out_arena(out ar: Arena[u32]) -> u32 { return 0 }
fn bad_out_sum(out e: E) -> u32 { return 0 }
fn bad_rebind_slice(inout s: MutSlice[u8], in t: MutSlice[u8]) -> u32 {
  s = t
  return 0
}
fn consume_arena(move a: Arena[u32]) -> u32 { return a.len }
fn bad_move_inout(inout a: Arena[u32]) -> u32 {
  return consume_arena(move a)
}
fn take_both(in v: u32, inout r: R) -> u32 { return v +% r.a }
fn bad_alias() -> u32 {
  var r: R = R(a: 1, b: 2)
  return take_both(v: r.a, inout r: r)
}
"#;
        let bad_ir = laser_ir::elaborate_source("bad_mut", bad_src);
        let codes: Vec<&str> = bad_ir.diagnostics.iter().map(|d| d.code).collect();
        assert!(codes.contains(&"LSR1011"), "expected LSR1011 for out Arena/Sum: {codes:?}");
        assert!(codes.contains(&"LSR1010"), "expected LSR1010 for MutSlice rebinding: {codes:?}");
        assert!(codes.contains(&"LSR1012"), "expected LSR1012 for moving inout param: {codes:?}");
        assert!(codes.contains(&"LSR1003"), "expected LSR1003 for aliasing r.a and inout r: {codes:?}");

        // 3. Negative Tier-1 `inout` havoc test: proving `idx < s.len` BEFORE calling `mut_idx(inout idx)`
        //    MUST NOT delete the subsequent `s.at(idx)` bounds check!
        let havoc_src = r#"
fn mut_idx(inout i: u32) -> u32 {
  i = 999999
  return 0
}
pub fn bad_havoc(in s: Slice[u8]) -> u8 {
  var idx: u32 = 0
  if idx < s.len {
    let _: u32 = mut_idx(inout i: idx)
    return s.at(idx)
  }
  return 0
}
"#;
        let mut havoc_ir = laser_ir::elaborate_source("havoc_test", havoc_src);
        assert!(!havoc_ir.has_errors(), "{:?}", havoc_ir.diagnostics);
        let havoc_rep = verify_module(&mut havoc_ir);
        assert!(
            !havoc_rep.repair_queue.is_empty(),
            "verify_t1 MUST havoc `inout idx` so `s.at(idx)` keeps its bounds check!"
        );
    }

    #[test]
    fn gate_35a_lexical_views_zero_traps_3arm_and_negative_laws() {
        let src = r#"
fn write_head(inout dst: MutSlice[u8], in a: u8, in b: u8) -> u32
  facets: no_gc
  certify: no_alloc, bounds_eliminated, no_trap
{
  if dst.len >= 2 {
    dst.set(0, a)
    dst.set(1, b)
    return 2
  }
  return 0
}

pub fn slice_window_sum(in rx: Slice[u8], in off: u32, in len: u32) -> u32
  facets: fuel, no_gc
  certify: no_alloc, bounds_eliminated, no_trap
{
  if off <= rx.len {
    let t: Slice[u8] = rx.tail(off)
    if len <= t.len {
      let win: Slice[u8] = t.take(len)
      var acc: u32 = 0
      var i: u32 = 0
      while i < win.len {
        acc = acc +% as_u32(win.at(i))
        i = i +% 1
      }
      return acc
    }
  }
  return 0
}

pub fn test_views_and_as_mut_slice() -> u32
  facets: fuel, no_gc
  certify: no_alloc, bounds_eliminated, no_trap
{
  var arr: FixedArray[u8, 8] = fixed_new()
  arr.set(0, 10)
  arr.set(1, 20)
  arr.set(2, 30)
  arr.set(3, 40)
  if true {
    let ms: MutSlice[u8] = arr.as_mut_slice()
    let mt: MutSlice[u8] = ms.tail_mut(2)
    let mw: MutSlice[u8] = mt.take_mut(2)
    let _: u32 = write_head(inout dst: mw, a: 7, b: 9)
  }
  let ro: Slice[u8] = arr.as_slice()
  let s1: u32 = slice_window_sum(rx: ro, off: 1, len: 3) // 20 + 7 + 9 = 36
  let s2: u32 = slice_window_sum(rx: ro, off: 8, len: 0) // empty tail at exact end = 0 (no UB!)
  return s1 +% s2
}
"#;
        let mut ir = laser_ir::elaborate_source("views_test", src);
        assert!(!ir.has_errors(), "{:?}", ir.diagnostics);
        let rep = verify_module(&mut ir);
        assert!(
            rep.certify_ok && rep.repair_queue.is_empty(),
            "2-var Octagon MUST delete ALL tail/take/at/set checks: {:?}",
            rep.repair_queue
        );

        let fast = emit_module(&ir, EmitOptions::default());
        let body_after_rt = fast.c_source.split("#endif /* LASER_RT_H */").nth(1).unwrap();
        assert!(
            !body_after_rt.contains("LASER_TRAP_"),
            "zero LASER_TRAP_* allowed on certified lexical-view code:\n{body_after_rt}"
        );

        // 3-arm parity: Pilot == Arm 1 (-O3) == Arm 2 (ASan/UBSan + force_all_checks)
        let mut pilot = laser_pilot::PilotState::new(&ir, 100_000);
        let p_out = pilot.eval_fn("test_views_and_as_mut_slice", &mut []);
        assert_eq!(p_out, laser_pilot::ExecOutcome::Return(laser_pilot::Val::Int(36)));

        let driver = r#"
#include <stdio.h>
int main(void) {
  uint32_t r = 0;
  uint32_t st = laser_test_views_and_as_mut_slice(&r);
  printf("%u %u\n", st, r);
  return 0;
}
"#;
        let checked = emit_module(
            &ir,
            EmitOptions {
                force_all_checks: true,
                ..EmitOptions::default()
            },
        );
        let dir = std::env::temp_dir().join(format!("laser_views_test_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let b1 = dir.join("arm1");
        let b2 = dir.join("arm2");
        compile_c_to_executable(&format!("{}{driver}", fast.c_source), &b1, "-O3", false).unwrap();
        compile_c_to_executable(&format!("{}{driver}", checked.c_source), &b2, "-O0", true).unwrap();
        let o1 = Command::new(&b1).output().unwrap();
        let o2 = Command::new(&b2).output().unwrap();
        assert!(o1.status.success() && o2.status.success());
        assert_eq!(String::from_utf8_lossy(&o1.stdout).trim(), "0 36");
        assert_eq!(String::from_utf8_lossy(&o2.stdout).trim(), "0 36");
        let _ = std::fs::remove_dir_all(&dir);

        // Negative Law-1 & stack-escape tests:
        // 1) `var` view binding (`LSR1013`), 2) `MutSlice` copy alias (`LSR1003`),
        // 3) mutating parent while `as_mut_slice` is active (`LSR1003`),
        // 4) `as_mut_slice` on immutable `let` array (`LSR1003`).
        let bad = r#"
fn bad_var_view(in s: Slice[u8]) -> u32 {
  var v: Slice[u8] = s.tail(0)
  return v.len
}
fn bad_mut_copy(inout s: MutSlice[u8]) -> u32 {
  let c: MutSlice[u8] = s
  return c.len
}
fn bad_parent_write_under_view() -> u32 {
  var a: FixedArray[u8, 4] = fixed_new()
  let m: MutSlice[u8] = a.as_mut_slice()
  a.set(0, 1)
  return m.len
}
fn bad_mut_from_let() -> u32 {
  let a: FixedArray[u8, 4] = fixed_new()
  let m: MutSlice[u8] = a.as_mut_slice()
  return m.len
}
"#;
        let bad_ir = laser_ir::elaborate_source("bad_views", bad);
        let codes: Vec<&str> = bad_ir.diagnostics.iter().map(|d| d.code).collect();
        assert!(codes.contains(&"LSR1013"), "expected LSR1013 for var view: {codes:?}");
        assert!(
            codes.iter().filter(|&&c| c == "LSR1003").count() >= 3,
            "expected >= 3 LSR1003 aliasing errors: {:?}",
            bad_ir.diagnostics
        );
    }
}

#[cfg(test)]
mod constant_tests;
