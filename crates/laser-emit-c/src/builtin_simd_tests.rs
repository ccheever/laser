// @ref LLP 0027.000#summary — Step 12.0c + 12.1 typed pure builtins (`ctz32`, `ctz64`, `v128_*`)
// 3-arm + 4th-arm `--eval-trace` + forced-scalar C parity + negative certification tests.
use super::*;
use laser_pilot::{ExecOutcome, PilotState, PilotTraceFnSpec, PilotTraceSchedule, Val};
use std::fs;
use std::process::Command;

#[test]
fn typed_builtins_ctz_and_v128_pass_3arm_4arm_trace_forced_scalar_and_negative_cert() {
    // 1. Negative elaboration tests: wrong arity and wrong arg type MUST emit diagnostics (zero silent Ty::Hole)!
    let bad_src = r#"
pub fn bad_arity(in x: u32) -> u32 {
  return ctz32(x, x)
}
pub fn bad_type(in x: u32) -> v128 {
  return v128_splat_u8(x)
}
"#;
    let bad_m = laser_ir::elaborate_source("bad_builtins", bad_src);
    let codes: Vec<&str> = bad_m.diagnostics.iter().map(|d| d.code).collect();
    assert!(codes.contains(&"LSR0106"), "expected arity error LSR0106: {codes:?}");
    assert!(codes.contains(&"LSR0105"), "expected type error LSR0105: {codes:?}");

    // 2. Negative certification test (Astra #2): unguarded `ctz64(m)` MUST NOT prove `bytes.at(idx)`
    //    because `ctz64` returns `[0, 64]` (even inside `if m != 0`!) and `bytes.len` may be `< 65`.
    let neg_cert_src = r#"
pub fn unguarded_ctz(in bytes: Slice[u8], in m: u64) -> u8
  facets: no_gc
  requires: bytes.len >= 64
{
  if m != 0 {
    let idx: u32 = ctz64(m)
    return bytes.at(idx)
  }
  return 0
}
"#;
    let mut neg_m = laser_ir::elaborate_source("neg_cert_ctz", neg_cert_src);
    assert!(!neg_m.has_errors(), "{:?}", neg_m.diagnostics);
    let neg_rep = laser_verify::verify_module(&mut neg_m);
    assert!(
        !neg_rep.functions[0].certified_bounds_eliminated,
        "ctz64(m) in [0, 64] must NOT prove idx < 64 without explicit guard!"
    );
    if let Some(lean_bin) = laser_verify::find_lean_check_bin() {
        let dir_n = std::env::temp_dir().join(format!("laser-neg-ctz-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir_n);
        fs::create_dir_all(&dir_n).unwrap();
        let (lsrw, total) = laser_verify::build_module_lsrw(&neg_m, "neg_ir", "neg_spec");
        let lsrw_path = dir_n.join("neg.lsrw");
        fs::write(&lsrw_path, &lsrw).unwrap();
        let mask =
            laser_verify::run_lean_check(&lean_bin, &lsrw_path, total, None).expect("lean check neg_cert");
        assert!(
            mask.approved_sites < mask.total_sites,
            "Lean must reject unguarded ctz64 index into 64B slice: {mask:?}"
        );
        let _ = fs::remove_dir_all(&dir_n);
    }

    // 3. Positive 100%-Lean module exercising the four scalar scans and the 10 vector builtins,
    //    verified with Pilot == -O3 C == -O0 ASan/UBSan == Forced-Scalar C == Lean 4th-arm `--eval-trace`!
    let pos_src = r#"
pub fn test_ctz32(in x: u32) -> u32
  facets: no_gc
  certify: no_alloc, bounds_eliminated, no_trap
{
  return ctz32(x)
}

pub fn test_ctz64(in x: u64) -> u32
  facets: no_gc
  certify: no_alloc, bounds_eliminated, no_trap
{
  return ctz64(x)
}

pub fn test_ctz_bounded_index(in buf: Slice[u8], in m: u64) -> u8
  facets: no_gc
  certify: no_alloc, bounds_eliminated, no_trap
  requires: buf.len >= 65
{
  let idx: u32 = ctz64(m)
  return buf.at(idx)
}

pub fn test_clz32(in x: u32) -> u32
  facets: no_gc
  certify: no_alloc, bounds_eliminated, no_trap
{
  return clz32(x)
}

pub fn test_clz64(in x: u64) -> u32
  facets: no_gc
  certify: no_alloc, bounds_eliminated, no_trap
{
  return clz64(x)
}

pub fn test_clz_bounded_index(in buf: Slice[u8], in m: u64) -> u8
  facets: no_gc
  certify: no_alloc, bounds_eliminated, no_trap
  requires: buf.len >= 65
{
  let idx: u32 = clz64(m)
  return buf.at(idx)
}

pub fn test_v128_find_json(in buf: Slice[u8]) -> u32
  facets: no_gc
  certify: no_alloc, bounds_eliminated, no_trap
  requires: buf.len >= 16
{
  let v: v128 = v128_load_u(buf, 0)
  let c1f: v128 = v128_splat_u8(0x1F)
  let cq: v128 = v128_splat_u8(0x22)
  let cb: v128 = v128_splat_u8(0x5C)
  let m: v128 = v128_or(v128_le_u8(v, c1f), v128_or(v128_cmpeq_u8(v, cq), v128_cmpeq_u8(v, cb)))
  if !v128_all_ascii(m) {
    return v128_first_msb_u8(m)
  }
  return 16
}

pub fn test_v128_find_u16(in buf: Slice[u8], in needle: u32) -> u32
  facets: no_gc
  certify: no_alloc, bounds_eliminated, no_trap
  requires: buf.len >= 16
{
  let v: v128 = v128_load_u(buf, 0)
  let vn: v128 = v128_splat_u16_le(needle)
  let m: v128 = v128_cmpeq_u16_le(v, vn)
  if !v128_all_ascii(m) {
    return v128_first_msb_u8(m) >> 1
  }
  return 8
}

pub fn test_v128_eq_u8_u16(in one: Slice[u8], in two: Slice[u8]) -> bool
  facets: no_gc
  certify: no_alloc, bounds_eliminated, no_trap
  requires: (one.len >= 16) && (two.len >= 32)
{
  let b: v128 = v128_load_u(one, 0)
  let lo: v128 = v128_zext_lo_u8_u16(b)
  let hi: v128 = v128_zext_hi_u8_u16(b)
  let u_lo: v128 = v128_load_u(two, 0)
  let u_hi: v128 = v128_load_u(two, 16)
  let eq: v128 = v128_and(v128_cmpeq_u16_le(lo, u_lo), v128_cmpeq_u16_le(hi, u_hi))
  return v128_all_highbit(eq)
}

pub fn test_v128_first_msb_arbitrary(in buf: Slice[u8]) -> u32
  facets: no_gc
  certify: no_alloc, bounds_eliminated, no_trap
  requires: buf.len >= 16
{
  let v: v128 = v128_load_u(buf, 0)
  return v128_first_msb_u8(v)
}
"#;
    let mut m = laser_ir::elaborate_source("builtin_simd_parity", pos_src);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    let rep = laser_verify::verify_module(&mut m);
    assert!(rep.repair_queue.is_empty(), "{:?}", rep.repair_queue);
    if let Some(lean_bin) = laser_verify::find_lean_check_bin() {
        let dir_t = std::env::temp_dir().join(format!("laser-builtin-trace-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir_t);
        fs::create_dir_all(&dir_t).unwrap();
        let (lsrw, total) = laser_verify::build_module_lsrw(&m, "pos_ir", "pos_spec");
        let lsrw_path = dir_t.join("mod.lsrw");
        fs::write(&lsrw_path, &lsrw).unwrap();
        let mask =
            laser_verify::run_lean_check(&lean_bin, &lsrw_path, total, None).expect("lean check pos");
        assert_eq!(mask.approved_sites, mask.total_sites, "expected 100% Lean: {mask:?}");
        laser_verify::apply_lean_mask_fail_closed(&mut m, &mask).unwrap();

        // 4th-arm `--eval-trace` replay on `test_ctz_bounded_index` AND `test_v128_find_json`!
        let sched_map: PilotTraceSchedule = laser_verify::build_module_trace_schedules(&m)
            .into_iter()
            .map(|(fid, s)| {
                (
                    fid,
                    PilotTraceFnSpec {
                        tracked_locals: s.tracked_locals,
                        tracked_lens: s.tracked_lens,
                    },
                )
            })
            .collect();
        let mut pilot = PilotState::new(&m, 10_000);

        let fn_ctz_id = m.functions.iter().find(|f| f.name == "test_ctz_bounded_index").unwrap().id.0;
        let buf65: Vec<u8> = (0u8..65u8).collect();
        let m_val = 1u64 << 42;
        let (out1, tr1, _) = pilot.eval_fn_with_schedule(
            "test_ctz_bounded_index",
            &mut [Val::Bytes(buf65), Val::Int(m_val as i128)],
            sched_map.clone(),
        );
        assert_eq!(out1, ExecOutcome::Return(Val::Int(42)));
        let tr1_path = dir_t.join("tr1.txt");
        fs::write(&tr1_path, &tr1).unwrap();
        let r1 = Command::new(&lean_bin)
            .args([
                lsrw_path.to_str().unwrap(),
                "--eval-trace",
                tr1_path.to_str().unwrap(),
                &fn_ctz_id.to_string(),
                "65",
                &m_val.to_string(),
            ])
            .output()
            .unwrap();
        let r1_out = String::from_utf8_lossy(&r1.stdout);
        assert!(
            r1.status.success() && r1_out.trim() == "OK 42",
            "4th-arm trace replay failed on test_ctz_bounded_index: out={r1_out} err={}",
            String::from_utf8_lossy(&r1.stderr)
        );

        let fn_json_id = m.functions.iter().find(|f| f.name == "test_v128_find_json").unwrap().id.0;
        let mut jbuf = vec![b'a'; 16];
        jbuf[11] = b'"';
        let (out2, tr2, _) = pilot.eval_fn_with_schedule(
            "test_v128_find_json",
            &mut [Val::Bytes(jbuf)],
            sched_map,
        );
        assert_eq!(out2, ExecOutcome::Return(Val::Int(11)));
        let tr2_path = dir_t.join("tr2.txt");
        fs::write(&tr2_path, &tr2).unwrap();
        let r2 = Command::new(&lean_bin)
            .args([
                lsrw_path.to_str().unwrap(),
                "--eval-trace",
                tr2_path.to_str().unwrap(),
                &fn_json_id.to_string(),
                "16",
            ])
            .output()
            .unwrap();
        let r2_out = String::from_utf8_lossy(&r2.stdout);
        assert!(
            r2.status.success() && r2_out.trim() == "OK 11",
            "4th-arm trace replay failed on test_v128_find_json: out={r2_out} err={}",
            String::from_utf8_lossy(&r2.stderr)
        );
        let _ = fs::remove_dir_all(&dir_t);
    }

    // 4. Exhaustive 3-arm + Forced-Scalar C parity across ctz edge cases, all 256 bytes, and all 16 lanes!
    let mut pilot = PilotState::new(&m, 100_000);
    let mut driver = String::from("#include <stdio.h>\nint main(void) {\n");

    let ctz32_cases: &[u32] = &[0, 1, 2, 3, 4, 0x80, 0x100, 0x8000, 0x1_0000, 0x8000_0000, u32::MAX];
    for (i, &x) in ctz32_cases.iter().enumerate() {
        let want = x.trailing_zeros();
        assert_eq!(
            pilot.eval_fn("test_ctz32", &mut [Val::Int(x as i128)]),
            ExecOutcome::Return(Val::Int(want as i128))
        );
        driver.push_str(&format!(
            "    {{ uint32_t r = 0; if (laser_test_ctz32({x}u, &r) != 0u || r != {want}u) return {}; }}\n",
            10 + i
        ));
    }

    let ctz64_cases: &[u64] = &[
        0,
        1,
        2,
        1 << 7,
        1 << 15,
        1 << 31,
        1 << 32,
        1 << 47,
        1 << 63,
        u64::MAX,
    ];
    for (i, &x) in ctz64_cases.iter().enumerate() {
        let want = x.trailing_zeros();
        assert_eq!(
            pilot.eval_fn("test_ctz64", &mut [Val::Int(x as i128)]),
            ExecOutcome::Return(Val::Int(want as i128))
        );
        driver.push_str(&format!(
            "    {{ uint32_t r = 0; if (laser_test_ctz64(UINT64_C({x}), &r) != 0u || r != {want}u) return {}; }}\n",
            30 + i
        ));
    }

    for x in [0u64, u64::MAX].into_iter().chain((0..64).map(|n| 1u64 << n)) {
        for (width, value, want) in [
            (32, u64::from(x as u32), (x as u32).leading_zeros()),
            (64, x, x.leading_zeros()),
        ] {
            let name = format!("test_clz{width}");
            assert_eq!(pilot.eval_fn(&name, &mut [Val::Int(value.into())]), ExecOutcome::Return(Val::Int(want.into())));
            driver.push_str(&format!(
                "    {{ uint32_t r = 0; if (laser_{name}(UINT{width}_C({value}), &r) != 0u || r != {want}u) return 93; }}\n"
            ));
        }
    }

    // All 256 byte values tested in `test_v128_find_json` across lanes, plus arbitrary MSB (0x80..0xFF vs 0x01..0x7F)!
    driver.push_str(
        r#"    for (uint32_t b = 0u; b < 256u; b++) {
        uint8_t buf[16];
        for (uint32_t k = 0u; k < 16u; k++) buf[k] = 'x';
        uint32_t lane = b & 15u;
        buf[lane] = (uint8_t)b;
        uint32_t want = (b < 0x20u || b == 0x22u || b == 0x5Cu) ? lane : 16u;
        uint32_t got = 0u;
        if (laser_test_v128_find_json((LaserSliceU8){ buf, 16u }, &got) != 0u || got != want) return 60;
        uint32_t want_msb = (b >= 0x80u) ? lane : 16u;
        if (laser_test_v128_first_msb_arbitrary((LaserSliceU8){ buf, 16u }, &got) != 0u || got != want_msb) return 61;
    }
    for (uint32_t u = 0u; u < 8u; u++) {
        uint8_t buf[16];
        for (uint32_t k = 0u; k < 8u; k++) { buf[k*2u] = 0x41u; buf[k*2u+1u] = 0x00u; }
        buf[u*2u] = 0x28u; buf[u*2u+1u] = 0x20u;
        uint32_t got = 0u;
        if (laser_test_v128_find_u16((LaserSliceU8){ buf, 16u }, 0x2028u, &got) != 0u || got != u) return 62;
    }
    {
        uint8_t one[16], two[32];
        for (uint32_t k = 0u; k < 16u; k++) {
            one[k] = (uint8_t)(k * 17u + 3u);
            two[k*2u] = one[k];
            two[k*2u+1u] = 0u;
        }
        bool eq = false;
        if (laser_test_v128_eq_u8_u16((LaserSliceU8){ one, 16u }, (LaserSliceU8){ two, 32u }, &eq) != 0u || !eq) return 63;
        two[29] = 1u; // non-zero high byte at lane 14!
        if (laser_test_v128_eq_u8_u16((LaserSliceU8){ one, 16u }, (LaserSliceU8){ two, 32u }, &eq) != 0u || eq) return 64;
    }
    return 0;
}
"#,
    );

    // Spot-check Pilot on representative v128 cases too
    for b in [0x00u8, 0x1F, 0x20, 0x22, 0x5C, 0x7F, 0x80, 0xFF] {
        let mut buf = vec![b'x'; 16];
        let lane = (b as usize) & 15;
        buf[lane] = b;
        let want = if b < 0x20 || b == b'"' || b == b'\\' { lane } else { 16 };
        assert_eq!(
            pilot.eval_fn("test_v128_find_json", &mut [Val::Bytes(buf.clone())]),
            ExecOutcome::Return(Val::Int(want as i128))
        );
        let want_msb = if b >= 0x80 { lane } else { 16 };
        assert_eq!(
            pilot.eval_fn("test_v128_first_msb_arbitrary", &mut [Val::Bytes(buf)]),
            ExecOutcome::Return(Val::Int(want_msb as i128))
        );
    }

    let dir = std::env::temp_dir().join(format!("laser-builtin-simd-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    for (tag, opt, sanitize, extra_defines) in [
        ("o3_simd", "-O3", false, ""),
        ("asan_simd", "-O0", true, ""),
        (
            "o3_scalar",
            "-O3",
            false,
            "#define LASER_FORCE_SCALAR_CLZ 1\n#define LASER_FORCE_SCALAR_CTZ 1\n#define LASER_FORCE_SCALAR_V128 1\n",
        ),
    ] {
        let emitted = emit_module(
            &m,
            EmitOptions {
                force_all_checks: sanitize,
                ..EmitOptions::default()
            },
        );
        if !sanitize {
            assert_eq!(emitted.checks_emitted, 0, "{tag} expected 0 checks emitted");
        }
        let bin = dir.join(tag);
        compile_c_to_executable(
            &format!("{extra_defines}{}{driver}", emitted.c_source),
            &bin,
            opt,
            sanitize,
        )
        .unwrap_or_else(|e| panic!("compile {tag} failed: {e}"));
        let out = Command::new(&bin).output().unwrap();
        assert!(
            out.status.success(),
            "{tag} failed ({}): {}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let _ = fs::remove_dir_all(dir);
}

// @ref LLP 0030.000#summary — Step 15.1 portable `v256` SIMD:
// 1. Negative elaboration: forbid `v128`/`v256` in records, `FixedArray`, and `@export_abi` signatures.
// 2. Negative Lean certification: 31B slice for `v256_load_u`, and unguarded `v256_first_msb_u8` on len 32.
// 3. Positive 3-arm + 4th-arm `--eval-trace` + ASan/UBSan + forced-scalar + baseline SSE2 (0 %ymm/VEX!)
//    + `-mavx2` (real %ymm + vzeroupper!) on BOTH Clang and GCC + freestanding wasm32 compilation!
#[test]
fn portable_v256_builtins_pass_negative_certs_4arm_trace_dual_cc_avx2_and_freestanding() {
    // 1. Negative elaboration diagnostics
    let bad_src = r#"
record BadRec { v: v256 }
record BadRec128 { v: v128 }
pub fn bad_fixed() -> u32 {
  var a: FixedArray[v256, 2] = fixed_new()
  return a.len
}
@export_abi
pub fn bad_export_param(in x: v256) -> u32 {
  return 0
}
@export_abi
pub fn bad_export_ret(in b: Slice[u8]) -> v256
  requires: b.len >= 32
{
  return v256_load_u(b, 0)
}
"#;
    let bad_m = laser_ir::elaborate_source("bad_v256_types", bad_src);
    let codes: Vec<&str> = bad_m.diagnostics.iter().map(|d| d.code).collect();
    assert!(
        codes.iter().filter(|&&c| c == "LSR0102").count() >= 3,
        "expected >= 3 LSR0102 errors for v128/v256 in records/FixedArray: {:?}",
        bad_m.diagnostics
    );
    assert!(
        codes.iter().filter(|&&c| c == "LSR0105").count() >= 2,
        "expected >= 2 LSR0105 errors for v256 in @export_abi param/ret: {:?}",
        bad_m.diagnostics
    );

    // 2. Negative Lean certification tests:
    //    (a) 32-byte `v256_load_u` with only 31 bytes remaining MUST NOT certify!
    //    (b) unguarded `bytes.at(v256_first_msb_u8(m))` with `bytes.len >= 32` MUST NOT certify (result can be 32)!
    let neg_src = r#"
pub fn load_31_bytes(in bytes: Slice[u8]) -> u32
  facets: no_gc
  requires: bytes.len >= 31
{
  let v: v256 = v256_load_u(bytes, 0)
  return v256_first_msb_u8(v)
}

pub fn unguarded_first_msb_32(in bytes: Slice[u8]) -> u8
  facets: no_gc
  requires: bytes.len >= 32
{
  let v: v256 = v256_load_u(bytes, 0)
  let idx: u32 = v256_first_msb_u8(v)
  return bytes.at(idx)
}
"#;
    let mut neg_m = laser_ir::elaborate_source("neg_v256_cert", neg_src);
    assert!(!neg_m.has_errors(), "{:?}", neg_m.diagnostics);
    let neg_rep = laser_verify::verify_module(&mut neg_m);
    assert!(
        !neg_rep.functions[0].certified_bounds_eliminated,
        "32-byte load on 31-byte slice MUST NOT certify!"
    );
    assert!(
        !neg_rep.functions[1].certified_bounds_eliminated,
        "unguarded v256_first_msb_u8 in [0, 32] on 32-byte slice MUST NOT certify!"
    );
    if let Some(lean_bin) = laser_verify::find_lean_check_bin() {
        let dir_n = std::env::temp_dir().join(format!("laser-v256-neg-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir_n);
        fs::create_dir_all(&dir_n).unwrap();
        let (lsrw, total_sites) = laser_verify::build_module_lsrw(&neg_m, "nv256", "sp");
        let p = dir_n.join("neg.lsrw");
        fs::write(&p, &lsrw).unwrap();
        let mask = laser_verify::run_lean_check(&lean_bin, &p, total_sites, None)
            .expect("lean check neg_v256_cert");
        // fn 0 has 1 site (rejected), fn 1 has 2 sites (v256_load_u approved, bytes.at(idx) rejected -> total 1/3)
        assert_eq!(
            mask.approved_sites, 1,
            "only valid v256_load_u(32) in fn 1 may be approved; 31B load and unguarded idx=32 MUST be rejected: {mask:?}"
        );
        let _ = fs::remove_dir_all(&dir_n);
    }

    // 3. Positive 100%-Lean v256 kernel exercising ALL 9 pure builtins + v256_load_u + bounded [0,32] indexing!
    let pos_src = r#"
@export_abi
pub fn test_v256_find_json(in bytes: Slice[u8]) -> u32
  facets: fuel, no_gc
  certify: no_alloc, bounds_eliminated, no_trap
{
  if bytes.len >= 32 {
    let v1f: v256 = v256_splat_u8(0x1F)
    let vq: v256 = v256_splat_u8(0x22)
    let vb: v256 = v256_splat_u8(0x5C)
    let x: v256 = v256_load_u(bytes, 0)
    let m: v256 = v256_or(v256_le_u8(x, v1f), v256_or(v256_cmpeq_u8(x, vq), v256_cmpeq_u8(x, vb)))
    if !v256_all_ascii(m) {
      return v256_first_msb_u8(m)
    }
    return 32
  }
  return 99
}

@export_abi
pub fn test_v256_u16_and_bounded_index(in bytes: Slice[u8], in needle: u32) -> u32
  facets: fuel, no_gc
  certify: no_alloc, bounds_eliminated, no_trap
  requires: bytes.len >= 33
{
  let vn: v256 = v256_splat_u16_le(needle)
  let x: v256 = v256_load_u(bytes, 0)
  let m: v256 = v256_and(v256_cmpeq_u16_le(x, vn), v256_splat_u8(0xFF))
  let idx: u32 = v256_first_msb_u8(m)
  let _b: u8 = bytes.at(idx)
  return idx
}

@export_abi
pub fn test_v256_eq_u8_u16(in one: Slice[u8], in two: Slice[u8]) -> bool
  facets: fuel, no_gc
  certify: no_alloc, bounds_eliminated, no_trap
  requires: (one.len >= 16) && (two.len >= 32)
{
  let b: v128 = v128_load_u(one, 0)
  let w: v256 = v256_zext_u8_u16(b)
  let u: v256 = v256_load_u(two, 0)
  return v256_all_highbit(v256_cmpeq_u16_le(w, u))
}

@export_abi
pub fn test_v256_all_highbit_raw(in bytes: Slice[u8]) -> bool
  facets: fuel, no_gc
  certify: no_alloc, bounds_eliminated, no_trap
  requires: bytes.len >= 32
{
  return v256_all_highbit(v256_load_u(bytes, 0))
}

@export_abi
pub fn test_v128_movemask_raw(in bytes: Slice[u8]) -> u32
  facets: fuel, no_gc
  certify: no_alloc, bounds_eliminated, no_trap
  requires: bytes.len >= 16
{
  return v128_movemask_msb(v128_load_u(bytes, 0))
}

@export_abi
pub fn test_v256_movemask_raw(in bytes: Slice[u8]) -> u32
  facets: fuel, no_gc
  certify: no_alloc, bounds_eliminated, no_trap
  requires: bytes.len >= 32
{
  return v256_movemask_msb(v256_load_u(bytes, 0))
}
"#;
    let mut m = laser_ir::elaborate_source("v256_pos_test", pos_src);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    let rep = laser_verify::verify_module(&mut m);
    assert!(rep.functions.iter().all(|f| f.certify_ok), "v256_pos_test must certify: {rep:?}");
    let (lsrw, total_sites) = laser_verify::build_module_lsrw(&m, "v256_ir", "v256_sp");
    let dir = std::env::temp_dir().join(format!("laser-v256-pos-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    if let Some(lean_bin) = laser_verify::find_lean_check_bin() {
        let lsrw_path = dir.join("pos.lsrw");
        fs::write(&lsrw_path, &lsrw).unwrap();
        let mask = laser_verify::run_lean_check(&lean_bin, &lsrw_path, total_sites, None)
            .expect("lean check v256_pos_test");
        assert_eq!(
            mask.approved_sites, mask.total_sites,
            "v256_pos_test must pass 100% Lean: {mask:?}"
        );
        laser_verify::apply_lean_mask_fail_closed(&mut m, &mask).unwrap();

        // 4th-arm `--eval-trace` replay on BOTH functions!
        let scheds = laser_verify::build_module_trace_schedules(&m);
        let sched_map: PilotTraceSchedule = scheds
            .into_iter()
            .map(|(fid, s)| {
                (
                    fid,
                    PilotTraceFnSpec {
                        tracked_locals: s.tracked_locals,
                        tracked_lens: s.tracked_lens,
                    },
                )
            })
            .collect();
        let mut pilot = PilotState::new(&m, 10_000);
        let mut buf33 = vec![b'x'; 33];
        buf33[29] = b'"';
        let fid0 = m.functions[0].id.0;
        let (o0, tr0, _) = pilot.eval_fn_with_schedule(
            "test_v256_find_json",
            &mut [Val::Bytes(buf33.clone())],
            sched_map.clone(),
        );
        assert_eq!(o0, ExecOutcome::Return(Val::Int(29)));
        let tr0_path = dir.join("tr0.txt");
        fs::write(&tr0_path, &tr0).unwrap();
        let r0 = Command::new(&lean_bin)
            .args([lsrw_path.to_str().unwrap(), "--eval-trace", tr0_path.to_str().unwrap(), &fid0.to_string(), "33"])
            .output()
            .unwrap();
        assert!(
            r0.status.success() && String::from_utf8_lossy(&r0.stdout).trim() == "OK 29",
            "4th-arm trace replay failed on test_v256_find_json: out={} err={}",
            String::from_utf8_lossy(&r0.stdout),
            String::from_utf8_lossy(&r0.stderr)
        );

        let mut u16buf = vec![0x41u8; 33];
        u16buf[26] = 0x28;
        u16buf[27] = 0x20; // 0x2028 at byte offset 26
        let fid1 = m.functions[1].id.0;
        let (o1, tr1, _) = pilot.eval_fn_with_schedule(
            "test_v256_u16_and_bounded_index",
            &mut [Val::Bytes(u16buf), Val::Int(0x2028)],
            sched_map.clone(),
        );
        assert_eq!(o1, ExecOutcome::Return(Val::Int(26)));
        let tr1_path = dir.join("tr1.txt");
        fs::write(&tr1_path, &tr1).unwrap();
        let r1 = Command::new(&lean_bin)
            .args([lsrw_path.to_str().unwrap(), "--eval-trace", tr1_path.to_str().unwrap(), &fid1.to_string(), "33", "8232"])
            .output()
            .unwrap();
        assert!(
            r1.status.success() && String::from_utf8_lossy(&r1.stdout).trim() == "OK 26",
            "4th-arm trace replay failed on test_v256_u16_and_bounded_index: out={} err={}",
            String::from_utf8_lossy(&r1.stdout),
            String::from_utf8_lossy(&r1.stderr)
        );

        // Pilot parity + 4th-arm trace on `v256_zext_u8_u16` & `v256_all_highbit` (incl. 0x80/0x7f & nonzero hi-byte)!
        let one16: Vec<u8> = (0u8..16u8).map(|k| k.wrapping_mul(17).wrapping_add(3)).collect();
        let mut two32 = vec![0u8; 32];
        for k in 0..16 {
            two32[k * 2] = one16[k];
        }
        let fid2 = m.functions[2].id.0;
        let (o2, tr2, _) = pilot.eval_fn_with_schedule(
            "test_v256_eq_u8_u16",
            &mut [Val::Bytes(one16.clone()), Val::Bytes(two32.clone())],
            sched_map.clone(),
        );
        assert_eq!(o2, ExecOutcome::Return(Val::Bool(true)));
        let tr2_path = dir.join("tr2.txt");
        fs::write(&tr2_path, &tr2).unwrap();
        let r2 = Command::new(&lean_bin)
            .args([lsrw_path.to_str().unwrap(), "--eval-trace", tr2_path.to_str().unwrap(), &fid2.to_string(), "16", "32"])
            .output()
            .unwrap();
        assert!(
            r2.status.success() && String::from_utf8_lossy(&r2.stdout).trim() == "OK 1",
            "4th-arm trace replay failed on test_v256_eq_u8_u16: out={} err={}",
            String::from_utf8_lossy(&r2.stdout),
            String::from_utf8_lossy(&r2.stderr)
        );
        two32[29] = 1; // nonzero UTF-16 high byte at lane 14 -> must be false!
        assert_eq!(
            pilot.eval_fn("test_v256_eq_u8_u16", &mut [Val::Bytes(one16), Val::Bytes(two32)]),
            ExecOutcome::Return(Val::Bool(false))
        );
        let all80 = vec![0x80u8; 32];
        assert_eq!(
            pilot.eval_fn("test_v256_all_highbit_raw", &mut [Val::Bytes(all80)]),
            ExecOutcome::Return(Val::Bool(true))
        );
        let mut drop7f = vec![0x80u8; 32];
        drop7f[31] = 0x7f;
        assert_eq!(
            pilot.eval_fn("test_v256_all_highbit_raw", &mut [Val::Bytes(drop7f)]),
            ExecOutcome::Return(Val::Bool(false))
        );
        // Pilot + 4th-arm trace parity on `v128_movemask_msb` & `v256_movemask_msb`!
        let mut pat16 = vec![0x00u8; 16];
        let mut pat32 = vec![0x00u8; 32];
        let mut want16 = 0u32;
        let mut want32 = 0u32;
        for i in 0..16 {
            if (i % 3 == 0) || i == 15 {
                pat16[i] = 0x80 | (i as u8);
                want16 |= 1u32 << i;
            } else {
                pat16[i] = 0x7F;
            }
        }
        for i in 0..32 {
            if (i % 5 == 0) || i == 16 || i == 31 {
                pat32[i] = 0x80 | (i as u8);
                want32 |= 1u32 << i;
            } else {
                pat32[i] = 0x7F;
            }
        }
        assert_eq!(
            pilot.eval_fn("test_v128_movemask_raw", &mut [Val::Bytes(pat16)]),
            ExecOutcome::Return(Val::Int(want16 as i128))
        );
        let fid5 = m.functions[5].id.0;
        let (o5, tr5, _) = pilot.eval_fn_with_schedule(
            "test_v256_movemask_raw",
            &mut [Val::Bytes(pat32)],
            sched_map.clone(),
        );
        assert_eq!(o5, ExecOutcome::Return(Val::Int(want32 as i128)));
        let tr5_path = dir.join("tr5.txt");
        fs::write(&tr5_path, &tr5).unwrap();
        let r5 = Command::new(&lean_bin)
            .args([lsrw_path.to_str().unwrap(), "--eval-trace", tr5_path.to_str().unwrap(), &fid5.to_string(), "32"])
            .output()
            .unwrap();
        assert!(
            r5.status.success() && String::from_utf8_lossy(&r5.stdout).trim() == format!("OK {want32}"),
            "4th-arm trace replay failed on test_v256_movemask_raw: out={} err={}",
            String::from_utf8_lossy(&r5.stdout),
            String::from_utf8_lossy(&r5.stderr)
        );
    }

    // 4. Exhaustive C11 execution across baseline SSE2, -mavx2, ASan/UBSan, forced-scalar!
    let emitted = emit_module(&m, EmitOptions::default());
    assert_eq!(emitted.checks_emitted, 0, "v256_pos_test must emit 0 checks");
    let driver = r#"
int main(void) {
    uint8_t buf[33];
    for (uint32_t lane = 0u; lane < 32u; lane++) {
        for (uint32_t b = 0u; b < 256u; b++) {
            memset(buf, 'a', sizeof(buf));
            buf[lane] = (uint8_t)b;
            uint32_t res = 999u;
            if (laser_test_v256_find_json((LaserSliceU8){ buf, 32u }, &res) != LASER_OK) return 1;
            uint32_t want = (b < 0x20u || b == '"' || b == '\\') ? lane : 32u;
            if (res != want) return 2;
        }
    }
    for (uint32_t u = 0u; u < 16u; u++) {
        memset(buf, 0x30, sizeof(buf));
        buf[u * 2u] = 0x28u;
        buf[u * 2u + 1u] = 0x20u;
        uint32_t res = 999u;
        if (laser_test_v256_u16_and_bounded_index((LaserSliceU8){ buf, 33u }, 0x2028u, &res) != LASER_OK) return 3;
        if (res != u * 2u) return 4;
    }
    /* No-match -> returns 32 and reads buf[32] safely! */
    memset(buf, 0x30, sizeof(buf));
    uint32_t miss = 0u;
    if (laser_test_v256_u16_and_bounded_index((LaserSliceU8){ buf, 33u }, 0x2028u, &miss) != LASER_OK || miss != 32u) return 5;
    /* v256_zext_u8_u16 + v256_all_highbit: lane ordering, every byte/hi-byte flip, 0x80 vs 0x7f! */
    {
        uint8_t one[16], two[32];
        for (uint32_t k = 0u; k < 16u; k++) {
            one[k] = (uint8_t)(k * 17u + 3u);
            two[k * 2u] = one[k];
            two[k * 2u + 1u] = 0u;
        }
        bool eq = false;
        if (laser_test_v256_eq_u8_u16((LaserSliceU8){ one, 16u }, (LaserSliceU8){ two, 32u }, &eq) != LASER_OK || !eq) return 6;
        for (uint32_t b = 0u; b < 32u; b++) {
            two[b] ^= 1u;
            if (laser_test_v256_eq_u8_u16((LaserSliceU8){ one, 16u }, (LaserSliceU8){ two, 32u }, &eq) != LASER_OK || eq) return 7;
            two[b] ^= 1u;
        }
        uint8_t hb[32];
        memset(hb, 0x80, sizeof(hb));
        if (laser_test_v256_all_highbit_raw((LaserSliceU8){ hb, 32u }, &eq) != LASER_OK || !eq) return 8;
        for (uint32_t b = 0u; b < 32u; b++) {
            hb[b] = 0x7Fu;
            if (laser_test_v256_all_highbit_raw((LaserSliceU8){ hb, 32u }, &eq) != LASER_OK || eq) return 9;
            hb[b] = 0x80u;
        }
        /* Exhaustive per-lane bit check for v128_movemask_msb and v256_movemask_msb! */
        uint8_t m16[16], m32[32];
        memset(m16, 0x7F, sizeof(m16));
        uint32_t mm = 0u;
        if (laser_test_v128_movemask_raw((LaserSliceU8){ m16, 16u }, &mm) != LASER_OK || mm != 0u) return 10;
        for (uint32_t i = 0u; i < 16u; i++) {
            m16[i] = 0x80u;
            if (laser_test_v128_movemask_raw((LaserSliceU8){ m16, 16u }, &mm) != LASER_OK || mm != (1u << i)) return 11;
            m16[i] = 0x7Fu;
        }
        memset(m16, 0xFF, sizeof(m16));
        if (laser_test_v128_movemask_raw((LaserSliceU8){ m16, 16u }, &mm) != LASER_OK || mm != 0xFFFFu) return 12;

        memset(m32, 0x7F, sizeof(m32));
        if (laser_test_v256_movemask_raw((LaserSliceU8){ m32, 32u }, &mm) != LASER_OK || mm != 0u) return 13;
        for (uint32_t i = 0u; i < 32u; i++) {
            m32[i] = 0x80u;
            if (laser_test_v256_movemask_raw((LaserSliceU8){ m32, 32u }, &mm) != LASER_OK || mm != (1u << i)) return 14;
            m32[i] = 0x7Fu;
        }
        memset(m32, 0xFF, sizeof(m32));
        if (laser_test_v256_movemask_raw((LaserSliceU8){ m32, 32u }, &mm) != LASER_OK || mm != 0xFFFFFFFFu) return 15;
    }
    return 0;
}
"#;
    let c_path = dir.join("v256_mod.c");
    fs::write(&c_path, &emitted.c_source).unwrap();

    // Whole-object disassembly gate on BOTH Clang and GCC:
    // - Baseline `.o` MUST contain 0 `%ymm` and 0 `vzeroupper` / VEX `vp*` instructions!
    // - `-mavx2` `.o` MUST contain real `%ymm` + `vzeroupper` instructions!
    #[cfg(target_arch = "x86_64")]
    for cc in ["clang", "gcc"] {
        let base_o = dir.join(format!("base_{cc}.o"));
        let st_b = Command::new(cc)
            .args(["-std=c11", "-O3", "-Wall", "-Wextra", "-Wshadow", "-Wundef", "-Wno-unused-function", "-c"])
            .arg(&c_path)
            .arg("-o")
            .arg(&base_o)
            .status()
            .unwrap();
        assert!(st_b.success(), "{cc} baseline compile failed");
        let dis_b = String::from_utf8_lossy(
            &Command::new("objdump").args(["-d"]).arg(&base_o).output().unwrap().stdout,
        )
        .to_string();
        assert!(
            !dis_b.contains("%ymm") && !dis_b.contains("vzeroupper") && !dis_b.contains("vpcmpeq"),
            "baseline {cc} object MUST NOT contain AVX/AVX2 instructions!\n{dis_b}"
        );

        let avx_o = dir.join(format!("avx2_{cc}.o"));
        let st_a = Command::new(cc)
            .args(["-std=c11", "-O3", "-mavx2", "-Wall", "-Wextra", "-Wshadow", "-Wundef", "-Wno-unused-function", "-c"])
            .arg(&c_path)
            .arg("-o")
            .arg(&avx_o)
            .status()
            .unwrap();
        assert!(st_a.success(), "{cc} -mavx2 compile failed");
        let dis_a = String::from_utf8_lossy(
            &Command::new("objdump").args(["-d"]).arg(&avx_o).output().unwrap().stdout,
        )
        .to_string();
        assert!(
            dis_a.contains("%ymm") && dis_a.contains("vzeroupper") && dis_a.contains("vpmovzxbw"),
            "-mavx2 {cc} object MUST emit true 256-bit %ymm + vzeroupper + vpmovzxbw!\n{dis_a}"
        );
    }

    // Run baseline, -mavx2 (if host supports AVX2), ASan/UBSan, forced-scalar-both, AND
    // forced-scalar-v256-alone (with native LaserV128, verifying memcpy extraction in rt_h.rs!).
    let full_src = format!("{}{driver}", emitted.c_source);
    for (tag, extra_flags, defines) in [
        ("o3_base", vec!["-O3"], ""),
        ("o3_scalar_both", vec!["-O3"], "#define LASER_FORCE_SCALAR_V128 1\n#define LASER_FORCE_SCALAR_V256 1\n"),
        ("o3_scalar_v256_only", vec!["-O3"], "#define LASER_FORCE_SCALAR_V256 1\n"),
        ("asan_base", vec!["-O0", "-fsanitize=address,undefined", "-fno-sanitize-recover=all"], ""),
        #[cfg(target_arch = "x86_64")]
        ("o3_avx2", vec!["-O3", "-mavx2"], ""),
    ] {
        #[cfg(target_arch = "x86_64")]
        if tag == "o3_avx2" && !std::arch::is_x86_feature_detected!("avx2") {
            continue;
        }
        let src_f = dir.join(format!("{tag}.c"));
        let bin_f = dir.join(tag);
        fs::write(&src_f, format!("{defines}{full_src}")).unwrap();
        let st = Command::new("clang")
            .arg("-std=c11")
            .args(&extra_flags)
            .arg(&src_f)
            .arg("-o")
            .arg(&bin_f)
            .status()
            .unwrap();
        assert!(st.success(), "compile {tag} failed");
        let out = Command::new(&bin_f).output().unwrap();
        assert!(
            out.status.success(),
            "run {tag} failed ({}): {}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        );
    }

    // 5. Freestanding `-DLASER_FREESTANDING` compilation check (simulates wasm32/bare-metal header hygiene!)
    let fs_o = dir.join("freestanding.o");
    let st_fs = Command::new("clang")
        .args(["-std=c11", "-O2", "-DLASER_FREESTANDING", "-DLASER_FORCE_SCALAR_V128", "-DLASER_FORCE_SCALAR_V256", "-Wall", "-Wextra", "-Wno-unused-function", "-Werror", "-c"])
        .arg(&c_path)
        .arg("-o")
        .arg(&fs_o)
        .status()
        .unwrap();
    assert!(st_fs.success(), "freestanding v256 compile failed");

    let _ = fs::remove_dir_all(&dir);
}
