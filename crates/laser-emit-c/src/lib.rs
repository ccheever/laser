//! Laser v2 Alive2-clean Core-C11 emitter, `@export_abi` C/Rust FFI generator, and Clang driver.
//!
//! @ref LLP 0011.000#6-c11-codegen-portable-simd--runtime-contract — laser-emit-c

pub mod emit;
mod emit_expr;
pub mod ffi;
pub mod rt_h;

pub use emit::{
    compile_c_to_executable, compile_c_to_object, emit_module, EmitOptions, EmittedBundle,
};
pub use ffi::{emit_c_header, emit_rust_ffi};
pub use rt_h::LASER_RT_H;

#[cfg(test)]
mod tests {
    use super::*;
    use laser_ir::elaborate_source;
    use laser_verify::verify_module;
    use std::process::Command;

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
}
