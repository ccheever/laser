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

    // 3. Positive 100%-Lean module exercising ALL 12 new builtins (`ctz32`, `ctz64`, 10 `v128_*`),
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
            "#define LASER_FORCE_SCALAR_CTZ 1\n#define LASER_FORCE_SCALAR_V128 1\n",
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
