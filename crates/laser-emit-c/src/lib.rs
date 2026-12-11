//! Laser v2 Alive2-clean Core-C11 emitter, `@export_abi` C/Rust FFI generator, and Clang driver.
//!
//! @ref LLP 0011.000#6-c11-codegen-portable-simd--runtime-contract — laser-emit-c

pub mod emit;
pub mod rt_h;

pub use emit::{
    compile_c_to_executable, compile_c_to_object, emit_c_header, emit_module, emit_rust_ffi,
    EmitOptions, EmittedBundle,
};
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
}
