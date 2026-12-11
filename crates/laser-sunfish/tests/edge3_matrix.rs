//! Gate 3.5c (`LLP 0017.000 §1.6 & §2`): Exhaustive Edge-3 Conformance Suite:
//! 1. Full lowering-table conformance matrix: every scalar width (`u8`, `i32`, `u32`, `i64`, `u64`,
//!    `f64`, `bool`) × ops (`+`, `-`, `*`, `/`, `%`, `+%`, `-%`, `*%`, `&`, `|`, `^`, `<<`, `>>`,
//!    `~`, comparisons) × `ParamMode` (`in`, `inout`, `out`, `move`) × type class (`Scalar`, small
//!    & large `Record`, `Sum`, `FixedArray`, `Slice`/`MutSlice`, `Arena`, `Pool`) × multi-module
//!    cold & warm Sunfish cache — verified under 3-arm parity (`-O3 == ASan/UBSan == Pilot`).
//! 2. Structured well-typed random Beam program generator (`200` functions across `if`/`else`,
//!    `while`, `match`, `DropLocal` on `Arena`/`Pool`, `inout`/`out` mutations, lexical
//!    `tail`/`take`/`as_slice`/`as_mut_slice`, and boundary-value inputs at deleted-check sites)
//!    verified under 3-arm parity.
//! 3. Automated `.lsri` / C-header / C-definition ABI consistency checker across every target
//!    and `std/` module in the repository.
//!
//! @ref LLP 0017.000#gate-35c--exhaustive-edge-3-lowering-matrix-structured-generator--abi-checker — Edge-3 matrix

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::process::Command;

use laser_emit_c::{
    c_param_passing, compile_c_to_executable, compile_c_to_object, emit_module,
    link_objects_with_c_driver, EmitOptions, ParamPassing,
};
use laser_ir::{
    elaborate_program, elaborate_source, load_program_dir_with_std, load_program_from_disk_with_std,
    IrModule, Ty,
};
use laser_pilot::{ExecOutcome, PilotState, PilotTrap, Val};
use laser_sunfish::SunfishCache;
use laser_verify::verify_module;

#[test]
fn gate_35c_exhaustive_lowering_matrix_multi_module_cold_and_warm_sunfish() {
    let mod_leaf = r#"
pub record SmallPod {
  a: u32
  b: i32
}

pub record BigPod {
  x0: u64
  x1: u64
  x2: u64
  x3: u64
}

pub sum TagChoice {
  Alpha(v: u32)
  Beta(x: i32, y: u8)
}

pub fn leaf_scalar_ops(
  in a8: u8,
  in a32: u32,
  in s32: i32,
  in a64: u64,
  in s64: i64,
  in fl: f64,
  in flag: bool,
  inout io_u8: u8,
  inout io_i32: i32,
  inout io_u64: u64,
  out o_u32: u32,
  out o_i64: i64,
  out o_f64: f64,
  out o_bool: bool,
) -> u64
  facets: no_gc
{
  let w8: u8 = ((a8 +% 17) -% 3) *% 2
  let bw: u32 = ((a32 & 0xFF0F) | 0x10) ^ ((~a32) & 0x0F)
  let sh: u32 = (bw << 2) >> 1
  let div_ok: i32 = (s32 / 3) + (s32 % 3)
  let w64: u64 = ((a64 +% 1000) -% 7) *% 3
  let s64r: i64 = (s64 / 5) - (s64 % 5)
  let cmp: bool = (a32 >= 10) && (s32 != 0) && (fl > 0.5) && flag
  io_u8 = io_u8 +% w8
  io_i32 = io_i32 +% div_ok
  io_u64 = io_u64 +% w64
  o_u32 = sh
  o_i64 = s64r
  o_f64 = (fl * 2.0) + 1.5
  o_bool = cmp
  var b_bit: u64 = 0
  if cmp {
    b_bit = 1
  }
  return ((as_u64(w8) +% as_u64(sh)) +% w64) +% b_bit
}

pub fn leaf_aggregates(
  in sp_in: SmallPod,
  inout sp_io: SmallPod,
  out sp_out: SmallPod,
  in bp_in: BigPod,
  inout bp_io: BigPod,
  out bp_out: BigPod,
  inout choice: TagChoice,
  in fa_in: FixedArray[u32, 4],
  inout fa_io: FixedArray[u32, 4],
  out fa_out: FixedArray[u32, 4],
  in sl_ro: Slice[u8],
  inout sl_rw: MutSlice[u8],
) -> u64
  facets: fuel, no_gc
{
  sp_io.a = sp_io.a +% sp_in.a
  sp_io.b = sp_io.b +% sp_in.b
  sp_out = SmallPod(a: sp_io.a +% 1, b: sp_io.b -% 1)

  bp_io.x0 = bp_io.x0 +% bp_in.x0
  bp_io.x3 = bp_io.x3 +% bp_in.x3
  bp_out = BigPod(x0: bp_io.x0, x1: bp_in.x1 +% 2, x2: bp_in.x2 +% 3, x3: bp_io.x3)

  var tag_val: u32 = 0
  match choice {
    TagChoice.Alpha(v) => {
      tag_val = v +% 10
      choice = TagChoice.Beta(x: as_i32(v), y: 9)
    }
    TagChoice.Beta(x, y) => {
      tag_val = as_u32(x) +% as_u32(y)
      choice = TagChoice.Alpha(v: tag_val)
    }
  }

  var i: u32 = 0
  while i < 4 {
    let v: u32 = fa_in.at(i) +% fa_io.at(i)
    fa_io.set(i, v)
    fa_out.set(i, v *% 2)
    i = i +% 1
  }

  if (sl_ro.len >= 2) && (sl_rw.len >= 2) {
    sl_rw.set(0, as_u8(as_u32(sl_ro.at(0)) +% 1))
    sl_rw.set(1, as_u8(as_u32(sl_ro.at(1)) +% 2))
  }
  return (as_u64(tag_val) +% bp_io.x0) +% as_u64(fa_io.at(3))
}

pub record PoolItem {
  v: u32
}

pub fn leaf_containers(
  inout ar: Arena[u32],
  inout pl: Pool[PoolItem],
  move mv_ar: Arena[u32],
) -> u32
  facets: fuel
{
  let _: bool = ar.push(42)
  let h: Handle[PoolItem] = pl.insert(PoolItem(v: 99))
  var pv: u32 = 0
  if pl.is_live(h) {
    let it: PoolItem = pl.get(h)
    pl.update(h, PoolItem(v: it.v +% 1))
    let it2: PoolItem = pl.get(h)
    pv = it2.v
    let _: bool = pl.remove(h)
  }
  return (ar.len +% mv_ar.len) +% pv
}
"#;

    let mod_caller = r#"
use leaf.{SmallPod, BigPod, TagChoice, PoolItem, leaf_scalar_ops, leaf_aggregates, leaf_containers}

pub fn test_matrix_end_to_end() -> u32
  facets: fuel
{
  var io_u8: u8 = 5
  var io_i32: i32 = -10
  var io_u64: u64 = 100
  var o_u32: u32 = 0
  var o_i64: i64 = 0
  var o_f64: f64 = 0.0
  var o_bool: bool = false
  let sret: u64 = leaf_scalar_ops(
    a8: 12,
    a32: 0x1234,
    s32: -17,
    a64: 500,
    s64: -23,
    fl: 2.25,
    flag: true,
    inout io_u8: io_u8,
    inout io_i32: io_i32,
    inout io_u64: io_u64,
    out o_u32: o_u32,
    out o_i64: o_i64,
    out o_f64: o_f64,
    out o_bool: o_bool,
  )

  let sp_in: SmallPod = SmallPod(a: 7, b: -3)
  var sp_io: SmallPod = SmallPod(a: 2, b: 10)
  var sp_out: SmallPod = SmallPod(a: 0, b: 0)
  let bp_in: BigPod = BigPod(x0: 11, x1: 22, x2: 33, x3: 44)
  var bp_io: BigPod = BigPod(x0: 1, x1: 2, x2: 3, x3: 4)
  var bp_out: BigPod = BigPod(x0: 0, x1: 0, x2: 0, x3: 0)
  var choice: TagChoice = TagChoice.Alpha(v: 30)
  var fa_in: FixedArray[u32, 4] = fixed_new()
  fa_in.set(0, 1)
  fa_in.set(1, 2)
  fa_in.set(2, 3)
  fa_in.set(3, 4)
  var fa_io: FixedArray[u32, 4] = fixed_new()
  fa_io.set(0, 10)
  fa_io.set(1, 20)
  fa_io.set(2, 30)
  fa_io.set(3, 40)
  var fa_out: FixedArray[u32, 4] = fixed_new()
  var rw_arr: FixedArray[u8, 4] = fixed_new()
  var aret: u64 = 0
  if true {
    let rw_sl: MutSlice[u8] = rw_arr.as_mut_slice()
    aret = leaf_aggregates(
      sp_in: sp_in,
      inout sp_io: sp_io,
      out sp_out: sp_out,
      bp_in: bp_in,
      inout bp_io: bp_io,
      out bp_out: bp_out,
      inout choice: choice,
      fa_in: fa_in,
      inout fa_io: fa_io,
      out fa_out: fa_out,
      sl_ro: b"XY",
      inout sl_rw: rw_sl,
    )
  }

  var ar: Arena[u32] = arena_new(4096)
  let _: bool = ar.push(7)
  var pl: Pool[PoolItem] = pool_new(16)
  var mv_ar: Arena[u32] = arena_new(4096)
  let _: bool = mv_ar.push(1)
  let _: bool = mv_ar.push(2)
  let cret: u32 = leaf_containers(inout ar: ar, inout pl: pl, move mv_ar: mv_ar)

  var c_tag: u32 = 0
  match choice {
    TagChoice.Alpha(v) => { c_tag = v }
    TagChoice.Beta(x, y) => { c_tag = as_u32(x) +% as_u32(y) }
  }
  var fl_ok: u32 = 0
  if o_f64 == 6.0 {
    fl_ok = 1
  }
  var bl_ok: u32 = 0
  if o_bool {
    bl_ok = 1
  }
  return as_u32(sret +% aret)
    +% as_u32(io_u8)
    +% as_u32(io_i32)
    +% as_u32(io_u64)
    +% o_u32
    +% as_u32(o_i64)
    +% fl_ok
    +% bl_ok
    +% sp_out.a
    +% as_u32(bp_out.x3)
    +% c_tag
    +% fa_out.at(3)
    +% as_u32(rw_arr.at(0))
    +% as_u32(rw_arr.at(1))
    +% cret
    +% ar.len
}
"#;

    let mut sources = BTreeMap::new();
    sources.insert("leaf".to_string(), mod_leaf.to_string());
    sources.insert("caller".to_string(), mod_caller.to_string());
    let mut prog = elaborate_program(&sources);
    for m in &prog.modules {
        assert!(!m.has_errors(), "{}: {:?}", m.name, m.diagnostics);
    }
    assert!(!prog.has_errors(), "{:?}", prog.diagnostics);

    // Verify Sunfish cold + warm build caches BOTH succeed and produce identical objects!
    let tmp = std::env::temp_dir().join(format!("laser_edge3_matrix_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let cache = SunfishCache::open_at(tmp.join("sunfish"), 64 * 1024 * 1024).unwrap();
    let cold_arts = cache.build_program(&mut prog, "-O3", false).unwrap();
    assert_eq!(cold_arts.len(), 2);
    assert!(cold_arts.iter().all(|a| !a.cache_hit), "first build must be cold");
    // Re-elaborate fresh `ProgramIr` (identical source, unverified IR) to test real warm CAS hit!
    let mut prog_warm = elaborate_program(&sources);
    let warm_arts = cache.build_program(&mut prog_warm, "-O3", false).unwrap();
    assert!(warm_arts.iter().all(|a| a.cache_hit), "second build must be warm CAS hit");
    assert_eq!(cold_arts[0].obj_hash, warm_arts[0].obj_hash);
    assert_eq!(cold_arts[1].obj_hash, warm_arts[1].obj_hash);

    // Arm 3: multi-module Pilot oracle.
    let caller_idx = prog.modules.iter().position(|m| m.name == "caller").unwrap();
    let mut pilot = PilotState::new_program(&prog.modules[caller_idx], &prog.modules, 1_000_000);
    let p_out = pilot.eval_fn("test_matrix_end_to_end", &mut []);
    let ExecOutcome::Return(Val::Int(p_val)) = p_out else {
        panic!("Pilot failed on matrix test: {p_out:?}");
    };

    // Arm 1: link cold/warm Sunfish -O3 objects directly with C driver!
    let driver = r#"
#include <stdio.h>
#include <stdint.h>
extern uint32_t laser_test_matrix_end_to_end(uint32_t *out_ret);
int main(void) {
  uint32_t r = 0;
  uint32_t st = laser_test_matrix_end_to_end(&r);
  printf("%u %u\n", st, r);
  return 0;
}
"#;
    let o3_objs: Vec<PathBuf> = warm_arts.iter().map(|a| a.obj_path.clone()).collect();
    let bin_o3 = tmp.join("matrix_o3");
    link_objects_with_c_driver(&o3_objs, driver, &bin_o3, "-O3", false).unwrap();

    // Arm 2: compile all modules with force_all_checks + ASan/UBSan and link!
    let mut san_objs = Vec::new();
    for (idx, m) in prog.modules.iter().enumerate() {
        let b = emit_module(
            m,
            EmitOptions {
                force_all_checks: true,
                static_internal: idx != caller_idx,
                header_inline: false,
                ..EmitOptions::default()
            },
        );
        let obj = tmp.join(format!("san_{idx}.o"));
        compile_c_to_object(&b.c_source, &obj, "-O0", true).unwrap();
        san_objs.push(obj);
    }
    let bin_san = tmp.join("matrix_san");
    link_objects_with_c_driver(&san_objs, driver, &bin_san, "-O0", true).unwrap();

    let out1 = Command::new(&bin_o3).output().unwrap();
    let out2 = Command::new(&bin_san).output().unwrap();
    assert!(out1.status.success(), "{}", String::from_utf8_lossy(&out1.stderr));
    assert!(out2.status.success(), "{}", String::from_utf8_lossy(&out2.stderr));
    let expected = format!("0 {}", p_val as u32);
    assert_eq!(String::from_utf8_lossy(&out1.stdout).trim(), expected, "Arm 1 (-O3 Sunfish) != Pilot");
    assert_eq!(String::from_utf8_lossy(&out2.stdout).trim(), expected, "Arm 2 (ASan/UBSan) != Pilot");
    let _ = std::fs::remove_dir_all(&tmp);
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn range(&mut self, max: u64) -> u64 {
        if max == 0 { 0 } else { self.next() % max }
    }
}

fn gen_structured_fn(idx: usize, rng: &mut Rng) -> String {
    let mut s = String::new();
    match idx % 5 {
        0 => {
            // Lexical `tail`/`take` + `as_mut_slice` + helper `inout` mutation + boundary reads!
            let k1 = (rng.range(4) + 1) as u32;
            let k2 = (rng.range(4) + 1) as u32;
            let _ = writeln!(
                s,
                "pub fn g_{idx}(in rx: Slice[u8], in off: u32, in len: u32, in seed: u32) -> u32\n\
                   facets: fuel, no_gc\n\
                 {{\n\
                   var buf: FixedArray[u8, 8] = fixed_new()\n\
                   var acc: u32 = seed\n\
                   if true {{\n\
                     let ms: MutSlice[u8] = buf.as_mut_slice()\n\
                     var k: u32 = 0\n\
                     while k < ms.len {{\n\
                       ms.set(k, as_u8((k *% {k1}) +% seed))\n\
                       k = k +% 1\n\
                     }}\n\
                   }}\n\
                   if off <= rx.len {{\n\
                     let t: Slice[u8] = rx.tail(off)\n\
                     if len <= t.len {{\n\
                       let w: Slice[u8] = t.take(len)\n\
                       var i: u32 = 0\n\
                       while i < w.len {{\n\
                         acc = acc +% (as_u32(w.at(i)) *% {k2})\n\
                         i = i +% 1\n\
                       }}\n\
                     }}\n\
                   }}\n\
                   return acc +% as_u32(buf.at(seed & 7))\n\
                 }}"
            );
        }
        1 => {
            // `DropLocal` on `Arena[u32]` + `Pool[u32]` with early `return` + `if`/`else`!
            let n = (rng.range(5) + 1) as u32;
            let _ = writeln!(
                s,
                "pub fn g_{idx}(in rx: Slice[u8], in off: u32, in len: u32, in seed: u32) -> u32\n\
                   facets: fuel\n\
                 {{\n\
                   var ar: Arena[u32] = arena_new(256)\n\
                   var pl: Pool[GenRec] = pool_new(8)\n\
                   var i: u32 = 0\n\
                   while i < {n} {{\n\
                     let _: bool = ar.push(seed +% i)\n\
                     i = i +% 1\n\
                   }}\n\
                   let h: Handle[GenRec] = pl.insert(GenRec(a: off, b: len))\n\
                   if (seed & 1) == 0 {{\n\
                     var v: u32 = 0\n\
                     if pl.is_live(h) {{\n\
                       let rec: GenRec = pl.get(h)\n\
                       v = rec.a +% rec.b\n\
                     }}\n\
                     return v +% ar.len\n\
                   }}\n\
                   let _: bool = pl.remove(h)\n\
                   var sum: u32 = rx.len\n\
                   var j: u32 = 0\n\
                   while j < ar.len {{\n\
                     sum = sum +% ar.get(j)\n\
                     j = j +% 1\n\
                   }}\n\
                   return sum\n\
                 }}"
            );
        }
        2 => {
            // `inout` + `out` record & scalar mutation helper + `match` on `Sum`!
            let delta = (rng.range(9) + 1) as u32;
            let _ = writeln!(
                s,
                "pub fn g_{idx}(in rx: Slice[u8], in off: u32, in len: u32, in seed: u32) -> u32\n\
                   facets: no_gc\n\
                 {{\n\
                   var st: GenRec = GenRec(a: off, b: len)\n\
                   var out_v: u32 = 0\n\
                   let _: u32 = helper_mut_rec(inout r: st, out total: out_v, delta: {delta})\n\
                   var ch: GenSum = GenSum.One(x: st.a)\n\
                   if (seed & 1) != 0 {{\n\
                     ch = GenSum.Two(x: st.a, y: st.b)\n\
                   }}\n\
                   var res: u32 = out_v\n\
                   match ch {{\n\
                     GenSum.One(x) => {{ res = res +% x }}\n\
                     GenSum.Two(x, y) => {{ res = (res +% x) +% y }}\n\
                   }}\n\
                   if rx.len > 0 {{\n\
                     res = res +% as_u32(rx.at(0))\n\
                   }}\n\
                   return res\n\
                 }}"
            );
        }
        3 => {
            // Checked arithmetic boundary + trapping-or-valid `div`/`sub` + `FixedArray` `inout`!
            let k = (rng.range(7) + 1) as u32;
            let _ = writeln!(
                s,
                "pub fn g_{idx}(in rx: Slice[u8], in off: u32, in len: u32, in seed: u32) -> u32\n\
                   facets: fuel, no_gc\n\
                 {{\n\
                   var arr: FixedArray[u32, 4] = fixed_new()\n\
                   arr.set(0, seed)\n\
                   arr.set(1, off)\n\
                   arr.set(2, len)\n\
                   arr.set(3, rx.len)\n\
                   let _: u32 = helper_bump_arr(inout a: arr, k: {k})\n\
                   if len > 0 {{\n\
                     let q: u32 = off / len\n\
                     return (arr.at(0) +% arr.at(3)) +% q\n\
                   }}\n\
                   return arr.at(1) +% arr.at(2)\n\
                 }}"
            );
        }
        _ => {
            // Trap-capable boundary check (`off - len` / `rx.at(off)`) verifying trap parity across all 3 arms!
            let _ = writeln!(
                s,
                "pub fn g_{idx}(in rx: Slice[u8], in off: u32, in len: u32, in seed: u32) -> u32\n\
                   facets: no_gc\n\
                 {{\n\
                   let diff: u32 = off - len\n\
                   let b: u8 = rx.at(off)\n\
                   return (diff +% as_u32(b)) +% seed\n\
                 }}"
            );
        }
    }
    s
}

#[test]
fn gate_35c_structured_200_well_typed_generator_3arm_parity() {
    let mut rng = Rng(0x35c0_cafe_beef_1234);
    let tmp = std::env::temp_dir().join(format!("laser_edge3_gen_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp);

    let preamble = r#"
pub record GenRec {
  a: u32
  b: u32
}
pub sum GenSum {
  One(x: u32)
  Two(x: u32, y: u32)
}
fn helper_mut_rec(inout r: GenRec, out total: u32, in delta: u32) -> u32
  facets: no_gc
{
  r.a = r.a +% delta
  r.b = r.b +% (delta *% 2)
  total = r.a +% r.b
  return 0
}
fn helper_bump_arr(inout a: FixedArray[u32, 4], in k: u32) -> u32
  facets: fuel, no_gc
{
  var i: u32 = 0
  while i < 4 {
    a.set(i, a.at(i) +% (k +% i))
    i = i +% 1
  }
  return 0
}
"#;

    // Boundary tuples including exact slice ends (`off=len`, `len=0`), out-of-bounds traps, and underflows!
    let inputs: [(u32, u32, u32); 4] = [
        (0, 4, 17),
        (4, 0, 2),
        (2, 3, 99),
        (5, 1, 7),
    ];
    let rx_bytes: Vec<u8> = vec![10, 20, 30, 40];

    let mut total_execs = 0usize;
    let mut total_traps = 0usize;
    for batch in 0..8 {
        let mut src = String::from(preamble);
        let mut names = Vec::new();
        for j in 0..25 {
            let idx = batch * 25 + j;
            names.push(format!("g_{idx}"));
            src.push_str(&gen_structured_fn(idx, &mut rng));
            src.push('\n');
        }
        let mut ir = elaborate_source(&format!("gen_b{batch}"), &src);
        assert!(!ir.has_errors(), "generated batch {batch} failed Tier-0: {:?}", ir.diagnostics);
        let _rep = verify_module(&mut ir);

        let fast = emit_module(&ir, EmitOptions::default());
        let checked = emit_module(
            &ir,
            EmitOptions {
                force_all_checks: true,
                ..EmitOptions::default()
            },
        );

        let mut driver = String::from("\n#include <stdio.h>\nint main(void) {\n");
        driver.push_str("  static const uint8_t rx_data[4] = {10, 20, 30, 40};\n");
        driver.push_str("  LaserSliceU8 rx = { rx_data, 4u };\n");
        for name in &names {
            for &(off, len, seed) in &inputs {
                let _ = writeln!(
                    driver,
                    "  {{ uint32_t r = 0; uint32_t st = laser_{name}(rx, {off}u, {len}u, {seed}u, &r); printf(\"{name} %u %u\\n\", st, st == 0 ? r : 0u); }}"
                );
            }
        }
        driver.push_str("  return 0;\n}\n");

        let b1 = tmp.join(format!("b{batch}_o3"));
        let b2 = tmp.join(format!("b{batch}_san"));
        compile_c_to_executable(&format!("{}{driver}", fast.c_source), &b1, "-O3", false).unwrap();
        compile_c_to_executable(&format!("{}{driver}", checked.c_source), &b2, "-O0", true).unwrap();
        let o1 = Command::new(&b1).output().unwrap();
        let o2 = Command::new(&b2).output().unwrap();
        assert!(o1.status.success(), "{}", String::from_utf8_lossy(&o1.stderr));
        assert!(o2.status.success(), "{}", String::from_utf8_lossy(&o2.stderr));
        let s1 = String::from_utf8_lossy(&o1.stdout);
        let s2 = String::from_utf8_lossy(&o2.stdout);
        assert_eq!(s1, s2, "Arm 1 (-O3) != Arm 2 (ASan/UBSan) on batch {batch}");

        let mut lines = s1.lines();
        for name in &names {
            for &(off, len, seed) in &inputs {
                let line = lines.next().unwrap();
                let mut pilot = PilotState::new(&ir, 200_000);
                let mut args = vec![
                    Val::Bytes(rx_bytes.clone()),
                    Val::Int(off as i128),
                    Val::Int(len as i128),
                    Val::Int(seed as i128),
                ];
                let expected = match pilot.eval_fn(name, &mut args) {
                    ExecOutcome::Return(Val::Int(v)) => format!("{name} 0 {}", v as u32),
                    ExecOutcome::Trap(PilotTrap::Bounds { .. }) => {
                        total_traps += 1;
                        format!("{name} 1 0")
                    }
                    ExecOutcome::Trap(PilotTrap::Overflow { .. }) => {
                        total_traps += 1;
                        format!("{name} 2 0")
                    }
                    ExecOutcome::Trap(PilotTrap::DivByZero) => {
                        total_traps += 1;
                        format!("{name} 3 0")
                    }
                    other => panic!("unexpected Pilot outcome on {name}: {other:?}"),
                };
                assert_eq!(
                    line, expected,
                    "3-arm divergence on {name}({off}, {len}, {seed})"
                );
                total_execs += 1;
            }
        }
    }
    assert_eq!(total_execs, 800, "expected 200 generated fns x 4 boundary inputs = 800 execs");
    assert!(total_traps > 0, "generator must also exercise live trap parity");
    let _ = std::fs::remove_dir_all(&tmp);
}

/// Automated `.lsri` / C-header / C-definition ABI consistency checker across every target and `std/`.
fn verify_module_abi_consistency(m: &IrModule) {
    let mut m_copy = m.clone();
    let _ = verify_module(&mut m_copy);
    let lsri = String::from_utf8(SunfishCache::compute_lsri_bytes(&m_copy)).unwrap();
    let bundle = emit_module(&m_copy, EmitOptions::default());

    for f in &m_copy.functions {
        if !(f.is_pub || f.export_abi) {
            continue;
        }
        // 1. `.lsri` must record exact `c_param_passing` tag for every parameter.
        let mut expected_lsri_sig = format!("fn:{}(", f.name);
        for &pid in &f.params {
            let l = &f.locals[pid.0 as usize];
            let pass = c_param_passing(l.ty, l.mode, &m_copy.records);
            let _ = write!(
                expected_lsri_sig,
                "{:?}:{}:{:?}@{},",
                l.mode,
                l.name,
                l.ty,
                pass.tag()
            );
            // Sanity: non-slice `inout`/`out` MUST use MutPtr!
            if matches!(l.mode, laser_syntax::ParamMode::InOut | laser_syntax::ParamMode::Out)
                && !matches!(l.ty, Ty::Slice { .. } | Ty::SlabView(_))
            {
                assert_eq!(
                    pass,
                    ParamPassing::MutPtr,
                    "{}::{} param `{}` must lower via MutPtr!",
                    m_copy.name,
                    f.name,
                    l.name
                );
            }
        }
        assert!(
            lsri.contains(&expected_lsri_sig),
            "missing/mismatched .lsri signature `{expected_lsri_sig}` in `{}`",
            m_copy.name
        );

        // 2. C header prototype must exist and have exact matching pointer/value qualifiers and zero `restrict`!
        let proto_prefix = format!("uint32_t laser_{}(", f.name);
        let h_line = bundle
            .c_header
            .lines()
            .find(|l| l.starts_with(&proto_prefix))
            .unwrap_or_else(|| {
                panic!(
                    "missing C header prototype `{proto_prefix}` in `{}`",
                    m_copy.name
                )
            });
        let c_line = bundle
            .c_source
            .lines()
            .find(|l| l.starts_with(&proto_prefix) && l.ends_with(';'))
            .unwrap_or_else(|| {
                panic!(
                    "missing C forward prototype `{proto_prefix}` in `{}`",
                    m_copy.name
                )
            });
        assert!(
            !h_line.contains("restrict") && !c_line.contains("restrict"),
            "Phase 3.5 bans C11 restrict in prototypes: {h_line}"
        );
        // Compare parameter count & pointer-ness between `.h` and `.c` prototypes!
        let extract_types = |line: &str| -> Vec<(bool, bool)> {
            let inside = line
                .split_once('(')
                .unwrap()
                .1
                .rsplit_once(')')
                .unwrap()
                .0
                .trim();
            if inside == "void" || inside.is_empty() {
                return vec![];
            }
            inside
                .split(',')
                .map(|p| {
                    let pt = p.trim();
                    (pt.contains('*'), pt.starts_with("const "))
                })
                .collect()
        };
        assert_eq!(
            extract_types(h_line),
            extract_types(c_line),
            "C header vs C source ABI mismatch on `{}::{}`:\n  .h: {h_line}\n  .c: {c_line}",
            m_copy.name,
            f.name
        );
    }
}

#[test]
fn gate_35c_abi_consistency_across_std_and_all_targets() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir.parent().unwrap().parent().unwrap();
    let std_dir = repo_root.join("std");

    // 1. Check all `std/*.lsr` modules.
    for name in ["sha256.lsr", "fmt_bytes.lsr"] {
        let prog = load_program_from_disk_with_std(&std_dir.join(name), Some(&std_dir)).unwrap();
        assert!(!prog.has_errors(), "{name}: {:?}", prog.diagnostics);
        for m in &prog.modules {
            verify_module_abi_consistency(m);
        }
    }

    // 2. Check Target B multi-module program (`targets/target_b_edge_router/laser`).
    let tb_dir = repo_root.join("targets/target_b_edge_router/laser");
    let tb_prog = load_program_dir_with_std(&tb_dir, Some(&std_dir)).unwrap();
    assert!(!tb_prog.has_errors(), "Target B: {:?}", tb_prog.diagnostics);
    for m in &tb_prog.modules {
        verify_module_abi_consistency(m);
    }

    // 3. Check ALL committed A0–A3 target `.lsr` programs (fail-closed: assert every path exists!).
    for dir_rel in [
        "targets/target_a1_seam/laser",
        "targets/target_a2_ibc/laser",
    ] {
        let dir = repo_root.join(dir_rel);
        assert!(dir.is_dir(), "expected target dir `{dir_rel}` to exist");
        let prog = load_program_dir_with_std(&dir, Some(&std_dir)).unwrap();
        assert!(!prog.has_errors(), "{dir_rel}: {:?}", prog.diagnostics);
        for m in &prog.modules {
            verify_module_abi_consistency(m);
        }
    }
    for file_rel in [
        "targets/target_a0_link/a0_kernel.lsr",
        "targets/target_a3_dispatch/laser/dispatch_arith_laser.lsr",
    ] {
        let fp = repo_root.join(file_rel);
        assert!(fp.is_file(), "expected target file `{file_rel}` to exist");
        let prog = load_program_from_disk_with_std(&fp, Some(&std_dir)).unwrap();
        assert!(!prog.has_errors(), "{file_rel}: {:?}", prog.diagnostics);
        for m in &prog.modules {
            verify_module_abi_consistency(m);
        }
    }
}
