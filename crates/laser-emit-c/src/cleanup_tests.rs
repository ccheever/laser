// @ref LLP 0027.000#summary — Step 12.0a shared failure-cleanup & spilled-move trap soundness tests.
use super::*;
use laser_pilot::{ExecOutcome, PilotState, PilotTrap, Val};
use std::collections::BTreeMap;
use std::fs;
use std::process::Command;

#[test]
fn shared_error_exits_match_pilot_and_drop_only_live_containers() {
    let mut program = laser_ir::elaborate_program(&BTreeMap::from([
        (
            "helper".into(),
            r#"
pub sum Err { Early, Local, Remote }

pub fn remote(in n: u32) -> u32
  facets: no_gc, fail[Err]
{
  if n == 4 { fail Err.Remote }
  return n
}

pub fn req_remote(in n: u32) -> u32
  facets: no_gc, fail[Err]
  requires: n < 100
{
  return n
}
"#
            .into(),
        ),
        (
            "app".into(),
            r#"
use helper.{Err, remote, req_remote}
record Entry { value: u32 }

fn local(in n: u32) -> u32
  facets: no_gc, fail[Err]
{
  if n == 3 { fail Err.Local }
  return n
}

fn req_local(in n: u32) -> u32
  facets: no_gc, fail[Err]
  requires: n < 50
{
  return n
}

pub fn run(in n: u32) -> u32
  facets: fuel, no_gc, fail[Err]
{
  if n == 0 { fail Err.Early }
  var a: Arena[u32] = arena_new(128)
  let ok = a.push(n)
  if (!ok) || (n == 1) { fail Err.Early }
  if n > 1 {
    var p: Pool[Entry] = pool_new(2)
    let h = p.insert(Entry(value: n))
    let alive = p.is_live(h)
    if (!alive) || (n == 2) { fail Err.Early }
    let item = p.get(h)
    let x = try local(item.value)
    let y = try remote(x)
    if y == 5 { fail Err.Local }
    if y == 6 { return a.get(n) }
    if y == 7 { return y }
    if y >= 60 {
      if y < 100 {
        let r1: u32 = try req_local(y)
        return r1
      }
      let r2: u32 = try req_remote(y)
      return r2
    }
  }
  return a.get(0)
}
"#
            .into(),
        ),
    ]));
    for m in &mut program.modules {
        assert!(!m.has_errors(), "{:?}", m.diagnostics);
        laser_verify::verify_module(m);
    }
    assert!(!program.has_errors(), "{:?}", program.diagnostics);
    let app = program.modules.iter().find(|m| m.name == "app").unwrap();
    let mut pilot = PilotState::new_program(app, &program.modules, 10_000);
    let mut driver = String::from(
        "#include <stdint.h>\n#include <stdio.h>\nextern uint32_t laser_run(uint32_t, uint32_t*);\nint main(void) {\n",
    );
    let cases: &[(u32, u32)] = &[
        (0, 6),   // Early before containers
        (1, 6),   // Early with arena live
        (2, 6),   // Early with pool+arena live
        (3, 7),   // Local call fail with pool+arena live
        (4, 8),   // Remote call fail with pool+arena live
        (5, 7),   // Explicit Local fail with pool+arena live
        (6, 1),   // Bounds trap with pool+arena live
        (7, 0),   // Normal early return with pool+arena live
        (8, 0),   // Normal fallthrough return
        (60, 4),  // Local call-site `requires:` contract trap (`LASER_TRAP_CONTRACT = 4`)
        (120, 4), // Imported call-site `requires:` contract trap (`LASER_TRAP_CONTRACT = 4`)
    ];
    for &(n, expected) in cases {
        let status = match pilot.eval_fn("run", &mut [Val::Int(n as i128)]) {
            ExecOutcome::Return(Val::Int(v)) if v == n as i128 => 0,
            ExecOutcome::Fail(Val::Sum(_, variant, _)) => 6 + variant,
            ExecOutcome::Trap(PilotTrap::Bounds { .. }) => 1,
            ExecOutcome::Trap(PilotTrap::ContractViolation { .. }) => 4,
            other => panic!("unexpected case {n}: {other:?}"),
        };
        assert_eq!(status, expected, "case {n}");
        driver.push_str(&format!(
            "    uint32_t out_{n} = 0;\n    uint32_t got_{n} = laser_run({n}u, &out_{n});\n    if (got_{n} != {status}u || ({status}u == 0u && out_{n} != {n}u)) {{ fprintf(stderr, \"case {n}: got=%u want=%u out=%u\\n\", got_{n}, {status}u, out_{n}); return {}; }}\n",
            n + 1
        ));
    }
    driver.push_str("    return 0;\n}\n");

    let dir = std::env::temp_dir().join(format!("laser-cleanup-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    for (opt, sanitize, audit) in [
        ("-O3", false, false),
        ("-O0", true, false),
        ("-O0", true, true),
    ] {
        let mut objects = Vec::new();
        for module in &program.modules {
            let source = emit_module(
                module,
                EmitOptions {
                    force_all_checks: sanitize && !audit,
                    audit_deleted_checks: audit,
                    ..EmitOptions::default()
                },
            )
            .c_source;
            if module.name == "app" {
                // Verify ascending numeric label order `_laser_error_0:` then `_laser_error_1:`!
                let pos0 = source.find("\n_laser_error_0:\n").expect("expected _laser_error_0");
                let pos1 = source.find("\n_laser_error_1:\n").expect("expected _laser_error_1");
                assert!(pos0 < pos1, "labels must emit in ascending numeric order");
                assert!(!source.contains("\n_laser_error_2:\n"), "expected exactly 2 shared error blocks");
                assert!(source.contains("return LASER_FAIL + 0u;"));
                let body1 = &source[pos1..];
                assert!(
                    body1.find("laser_pool_drop(").unwrap()
                        < body1.find("laser_arena_drop(").unwrap(),
                    "must preserve reverse lexical drop order (pool before arena)"
                );
            }
            let tag = format!("{opt}-{sanitize}-{audit}").replace('-', "_");
            let path = dir.join(format!("{}_{tag}.o", module.name));
            compile_c_to_object(&source, &path, opt, sanitize).unwrap();
            objects.push(path);
        }
        let tag = format!("{opt}-{sanitize}-{audit}").replace('-', "_");
        let bin = dir.join(format!("exercise_{tag}"));
        link_objects_with_c_driver(&objects, &driver, &bin, opt, sanitize).unwrap();
        let out = Command::new(&bin)
            .env("ASAN_OPTIONS", "detect_leaks=1")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{tag} failed ({}): {}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn spilled_arena_move_then_trap_does_not_double_free_and_header_inline_compiles_cleanly() {
    let src = r#"
pub sum E { Boom }

fn consume(move a: Arena[u32]) -> u32
  facets: no_gc
{
  return a.len
}

pub fn move_then_trap(in trigger_trap: u32) -> u32
  facets: fuel, no_gc, fail[E]
{
  var a: Arena[u32] = arena_new(65536)
  var i: u32 = 0
  // Push 400 u32s (1,600 bytes > 1,024-byte SBO) so `a` spills onto heap malloc!
  while i < 400 {
    let ok = a.push(i)
    if !ok { fail E.Boom }
    i = i +% 1
  }
  let n: u32 = consume(move a)
  var b: Arena[u32] = arena_new(65536)
  let ok2 = b.push(n)
  if !ok2 { fail E.Boom }
  if trigger_trap != 0 {
    // Force a bounds trap AFTER `a` was moved and freed by `consume`!
    return b.get(trigger_trap)
  }
  return b.get(0)
}
"#;
    let mut m = laser_ir::elaborate_source("move_trap", src);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    laser_verify::verify_module(&mut m);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);

    // 1. Verify Pilot parity + ASan/UBSan zero double-free / zero leak on spilled move-then-trap!
    let mut pilot = PilotState::new(&m, 100_000);
    assert_eq!(
        pilot.eval_fn("move_then_trap", &mut [Val::Int(0)]),
        ExecOutcome::Return(Val::Int(400))
    );
    assert!(matches!(
        pilot.eval_fn("move_then_trap", &mut [Val::Int(99)]),
        ExecOutcome::Trap(PilotTrap::Bounds { .. })
    ));

    let dir = std::env::temp_dir().join(format!("laser-move-trap-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    for (opt, sanitize) in [("-O3", false), ("-O0", true)] {
        let emitted = emit_module(
            &m,
            EmitOptions {
                force_all_checks: sanitize,
                ..EmitOptions::default()
            },
        );
        let driver = r#"
int main(void) {
    uint32_t out0 = 0, out1 = 0;
    if (laser_move_then_trap(0u, &out0) != LASER_OK || out0 != 400u) return 1;
    if (laser_move_then_trap(99u, &out1) != LASER_TRAP_BOUNDS) return 2;
    return 0;
}
"#;
        let bin = dir.join(format!("move_trap_{}", if sanitize { "asan" } else { "o3" }));
        compile_c_to_executable(&format!("{}{driver}", emitted.c_source), &bin, opt, sanitize)
            .expect("compile move_trap");
        let out = Command::new(&bin)
            .env("ASAN_OPTIONS", "detect_leaks=1")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "move_then_trap ({opt}, san={sanitize}) failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    // 2. Verify `header_inline` mode compiles cleanly with `-Wall -Wextra -Wshadow` when invoked twice!
    let inline_h = emit_module(
        &m,
        EmitOptions {
            header_inline: true,
            ..EmitOptions::default()
        },
    )
    .c_source;
    let inline_driver = format!(
        "{inline_h}\nint main(void) {{\n    uint32_t a = 0, b = 0;\n    if (laser_move_then_trap(0u, &a) != LASER_OK || a != 400u) return 1;\n    if (laser_move_then_trap(5u, &b) != LASER_TRAP_BOUNDS) return 2;\n    return 0;\n}}\n"
    );
    let inline_bin = dir.join("header_inline_bin");
    compile_c_to_executable(&inline_driver, &inline_bin, "-O3", false)
        .expect("compile header_inline with shared cleanup");
    let out = Command::new(&inline_bin).output().unwrap();
    assert!(out.status.success());

    let _ = fs::remove_dir_all(dir);
}

// @ref LLP 0029.000#summary — Step 14.0b `Arena::clear()` & `Arena::fill(n, val)` comprehensive
// 3-arm + 4th-arm `--eval-trace` + ASan/UBSan + sub-1 KiB budget atomicity + dirty reuse +
// negative diagnostics + negative Lean stale-len soundness tests.
#[test]
fn arena_clear_and_fill_pass_3arm_4arm_trace_asan_budget_and_negative_soundness() {
    use laser_pilot::{PilotTraceFnSpec, PilotTraceSchedule};

    // 1. Negative elaboration / Law diagnostics: read-only `in`/`let` arena, non-Copy element, LinearProtocol clear.
    let bad_src = r#"
record NonCopy { buf: Arena[u32] }
record LeaseBox { lease: HostArenaLease }

pub fn bad_in_clear(in a: Arena[u32]) -> u32
  facets: no_gc
{
  a.clear()
  return a.len
}

pub fn bad_let_fill() -> bool
  facets: no_gc
{
  let a: Arena[u32] = arena_new(64)
  return a.fill(4, 9)
}

pub fn bad_noncopy_fill(inout a: Arena[NonCopy], in x: NonCopy) -> bool
  facets: no_gc
{
  return a.fill(2, x)
}

pub fn bad_linear_clear(inout a: Arena[LeaseBox]) -> u32
  facets: no_gc
{
  a.clear()
  return a.len
}
"#;
    let bad_m = laser_ir::elaborate_source("bad_arena_ops", bad_src);
    let codes: Vec<&str> = bad_m.diagnostics.iter().map(|d| d.code).collect();
    assert!(
        codes.iter().filter(|&&c| c == "LSR1003").count() >= 2,
        "expected >= 2 LSR1003 read-only arena errors: {:?}",
        bad_m.diagnostics
    );
    assert!(
        codes.contains(&"LSR1014"),
        "expected LSR1014 non-Copy fill error: {:?}",
        bad_m.diagnostics
    );
    assert!(
        codes.contains(&"LSR1006"),
        "expected LSR1006 linear clear error: {:?}",
        bad_m.diagnostics
    );

    // Verify `certify: no_alloc` rejects `Arena::fill` on an `inout Arena` param!
    let bad_no_alloc_src = r#"
pub fn bad_no_alloc_fill(inout a: Arena[u32]) -> bool
  facets: no_gc
  certify: no_alloc
{
  return a.fill(4, 1)
}
"#;
    let mut na_m = laser_ir::elaborate_source("bad_no_alloc_fill", bad_no_alloc_src);
    assert!(!na_m.has_errors(), "{:?}", na_m.diagnostics);
    let na_rep = laser_verify::verify_module(&mut na_m);
    assert!(
        !na_rep.functions[0].certify_ok,
        "Arena::fill must fail `certify: no_alloc` (sets sum.has_alloc = true)!"
    );

    // 2. Negative Lean soundness tests:
    //    (a) `a.clear()` MUST drop stale `idx < a.len` facts (accessing `a.get(0)` after clear MUST NOT certify).
    //    (b) `a.fill(n, v)` MUST havoc `a.len` (cannot assume `a.len == n` or stale `a.len == 1` without guard).
    let neg_lean_src = r#"
pub fn stale_after_clear() -> u32
  facets: no_gc
{
  var a: Arena[u32] = arena_new(64)
  let _p: bool = a.push(7)
  if a.len > 0 {
    a.clear()
    return a.get(0)
  }
  return 0
}

pub fn stale_after_fill(in n: u32) -> u32
  facets: no_gc
{
  var a: Arena[u32] = arena_new(64)
  let _p: bool = a.push(7)
  if a.len > 0 {
    let _ok: bool = a.fill(n, 42)
    return a.get(0)
  }
  return 0
}
"#;
    let mut neg_m = laser_ir::elaborate_source("neg_arena_clear_fill", neg_lean_src);
    assert!(!neg_m.has_errors(), "{:?}", neg_m.diagnostics);
    let neg_rep = laser_verify::verify_module(&mut neg_m);
    assert!(!neg_rep.functions[0].certified_bounds_eliminated);
    assert!(!neg_rep.functions[1].certified_bounds_eliminated);
    if let Some(lean_bin) = laser_verify::find_lean_check_bin() {
        let dir = std::env::temp_dir().join(format!("laser-neg-afill-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let (lsrw, total_sites) = laser_verify::build_module_lsrw(&neg_m, "neg_af", "neg_sp");
        let lsrw_path = dir.join("neg.lsrw");
        fs::write(&lsrw_path, &lsrw).unwrap();
        let mask = laser_verify::run_lean_check(&lean_bin, &lsrw_path, total_sites, None)
            .expect("lean check neg_arena_clear_fill");
        assert_eq!(
            mask.approved_sites, 0,
            "NEITHER stale_after_clear NOR stale_after_fill may be Lean-approved: {mask:?}"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    // 3. Positive 3-arm + 4th-arm `--eval-trace` + ASan/UBSan test covering:
    //    - dirty reused storage (shrinking, unchanged length, growing)
    //    - `n == 0` no-alloc + preserves capacity
    //    - sub-1 KiB `bytes_budget` failure atomicity (C SBO vs Pilot identical!)
    //    - > 1 KiB SBO-to-heap spill + heap reuse across `clear()` and `fill()`
    //    - `n > INT32_MAX` failure atomicity
    //    - `u8`, `u32` (`0`, `0xFFFFFFFF`, arbitrary), and POD `Record` (`Slot8`, `Wide32`)
    let pos_src = r#"
record Slot8 { tag: u8, pad0: u8, pad1: u8, pad2: u8, aux: u32 }
record Wide32 { w0: u64, w1: u64, w2: u64, w3: u64 }

@export_abi
pub fn test_sub1k_budget_and_dirty_reuse(in n_fail: u32) -> u32
  facets: fuel, no_gc
{
  // Budget = 16 bytes -> max 4 u32s (strictly < 1 KiB SBO!)
  var a: Arena[u32] = arena_new(16)
  let ok1: bool = a.fill(3, 11)
  if (!ok1) || (a.len != 3) { return 101 }
  a.set(0, 77)
  a.set(1, 88)
  a.set(2, 99)

  // Budget-exceeding fill MUST return false and preserve [77, 88, 99] & len == 3!
  let ok_bad: bool = a.fill(n_fail, 55)
  if ok_bad || (a.len != 3) { return 102 }
  if (a.get(0) != 77) || (a.get(1) != 88) || (a.get(2) != 99) { return 103 }

  // Same-length fill MUST destructively overwrite dirty prefix [77, 88, 99] -> [42, 42, 42]!
  let ok2: bool = a.fill(3, 42)
  if (!ok2) || (a.len != 3) { return 104 }
  if (a.get(0) != 42) || (a.get(1) != 42) || (a.get(2) != 42) { return 105 }

  // Shrinking fill MUST overwrite [0..2) and set len == 2!
  let ok3: bool = a.fill(2, 0xFFFF_FFFF)
  if (!ok3) || (a.len != 2) { return 106 }
  if (a.get(0) != 0xFFFF_FFFF) || (a.get(1) != 0xFFFF_FFFF) { return 107 }

  // `n == 0` succeeds, sets len == 0!
  let ok0: bool = a.fill(0, 123)
  if (!ok0) || (a.len != 0) { return 108 }

  // `clear()` resets len == 0 cleanly and re-fill works up to budget = 4!
  let ok4: bool = a.fill(4, 0)
  if (!ok4) || (a.len != 4) { return 109 }
  if (a.get(0) != 0) || (a.get(3) != 0) { return 110 }
  a.clear()
  if a.len != 0 { return 111 }

  // `n > INT32_MAX` fails atomically!
  let ok_big: bool = a.fill(0x8000_0000, 1)
  if ok_big || (a.len != 0) { return 112 }
  return 0
}

@export_abi
pub fn test_spill_records_and_u8(in n_big: u32) -> u32
  facets: fuel, no_gc
{
  var b: Arena[u8] = arena_new(4096)
  let okb: bool = b.fill(1500, 7)
  if (!okb) || (b.len != 1500) { return 201 }
  if (b.get(0) != 7) || (b.get(1499) != 7) { return 202 }
  b.clear()
  if b.len != 0 { return 203 }
  let okb2: bool = b.fill(16, 0)
  if (!okb2) || (b.len != 16) { return 204 }
  if (b.get(0) != 0) || (b.get(15) != 0) { return 212 }

  var slots: Arena[Slot8] = arena_new(65536)
  let zero_s: Slot8 = Slot8(tag: 0, pad0: 0, pad1: 0, pad2: 0, aux: 0)
  let nonz_s: Slot8 = Slot8(tag: 3, pad0: 1, pad1: 2, pad2: 4, aux: 999)
  let oks1: bool = slots.fill(n_big, nonz_s)
  if (!oks1) || (slots.len != n_big) { return 205 }
  if n_big > 0 {
    let last_i: u32 = n_big - 1
    let s0: Slot8 = slots.get(0)
    let sl: Slot8 = slots.get(last_i)
    if (s0.tag != 3) || (s0.aux != 999) || (sl.tag != 3) || (sl.aux != 999) { return 206 }
  }
  // Overwrite spilled heap arena with all-zero struct (hits fast memset(0) path)!
  let oks2: bool = slots.fill(n_big, zero_s)
  if (!oks2) || (slots.len != n_big) { return 207 }
  if n_big > 0 {
    let last_i2: u32 = n_big - 1
    let s0z: Slot8 = slots.get(0)
    let slz: Slot8 = slots.get(last_i2)
    if (s0z.tag != 0) || (s0z.aux != 0) || (slz.tag != 0) || (slz.aux != 0) { return 208 }
  }
  slots.clear()
  if slots.len != 0 { return 209 }

  var wide: Arena[Wide32] = arena_new(65536)
  let okw: bool = wide.fill(64, Wide32(w0: 0, w1: 0, w2: 0, w3: 0))
  if (!okw) || (wide.len != 64) { return 210 }
  let w63: Wide32 = wide.get(63)
  if (w63.w0 | w63.w1 | w63.w2 | w63.w3) != 0 { return 211 }
  return 0
}
"#;
    let mut m = laser_ir::elaborate_source("arena_clear_fill_pos", pos_src);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    let _rep = laser_verify::verify_module(&mut m);
    let (lsrw, total_sites) = laser_verify::build_module_lsrw(&m, "af_ir", "af_sp");
    let dir = std::env::temp_dir().join(format!("laser-pos-afill-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    if let Some(lean_bin) = laser_verify::find_lean_check_bin() {
        let lsrw_path = dir.join("pos.lsrw");
        fs::write(&lsrw_path, &lsrw).unwrap();
        let mask = laser_verify::run_lean_check(&lean_bin, &lsrw_path, total_sites, None)
            .expect("lean check arena_clear_fill_pos");
        assert_eq!(
            mask.approved_sites, mask.total_sites,
            "arena_clear_fill_pos must pass 100% Lean: {mask:?}"
        );
        laser_verify::apply_lean_mask_fail_closed(&mut m, &mask).unwrap();

        // 4th-arm `--eval-trace` replay on BOTH functions!
        let scheds = laser_verify::build_module_trace_schedules(&m);
        let trace_sched: PilotTraceSchedule = scheds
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
        let mut p_trace = PilotState::new(&m, 100_000);
        for (fname, arg) in [
            ("test_sub1k_budget_and_dirty_reuse", 5i128),
            ("test_spill_records_and_u8", 300i128),
        ] {
            let fid = m.functions.iter().find(|f| f.name == fname).unwrap().id.0;
            let (out, trace_txt, _) =
                p_trace.eval_fn_with_schedule(fname, &mut [Val::Int(arg)], trace_sched.clone());
            assert_eq!(out, ExecOutcome::Return(Val::Int(0)), "Pilot traced {fname} failed");
            let trace_path = dir.join(format!("{fname}.trace"));
            fs::write(&trace_path, &trace_txt).unwrap();
            let replay = Command::new(&lean_bin)
                .args([
                    lsrw_path.to_str().unwrap(),
                    "--eval-trace",
                    trace_path.to_str().unwrap(),
                    &fid.to_string(),
                    &arg.to_string(),
                ])
                .output()
                .expect("run lean --eval-trace");
            let r_out = String::from_utf8_lossy(&replay.stdout);
            assert!(
                replay.status.success() && r_out.trim() == "OK 0",
                "4th-arm Lean --eval-trace failed for {fname}:\nstdout: {r_out}\nstderr: {}",
                String::from_utf8_lossy(&replay.stderr)
            );
        }
    }

    // Pilot direct check
    let mut pilot = PilotState::new(&m, 100_000);
    assert_eq!(
        pilot.eval_fn("test_sub1k_budget_and_dirty_reuse", &mut [Val::Int(5)]),
        ExecOutcome::Return(Val::Int(0))
    );
    assert_eq!(
        pilot.eval_fn("test_spill_records_and_u8", &mut [Val::Int(300)]),
        ExecOutcome::Return(Val::Int(0))
    );
    assert_eq!(
        pilot.eval_fn("test_spill_records_and_u8", &mut [Val::Int(0)]),
        ExecOutcome::Return(Val::Int(0))
    );

    // C11 `-O3` + ASan/UBSan (`detect_leaks=1`) check!
    let driver = r#"
int main(void) {
    uint32_t r = 99u;
    if (laser_test_sub1k_budget_and_dirty_reuse(5u, &r) != LASER_OK || r != 0u) return 1;
    if (laser_test_spill_records_and_u8(300u, &r) != LASER_OK || r != 0u) return 2;
    if (laser_test_spill_records_and_u8(0u, &r) != LASER_OK || r != 0u) return 3;
    return 0;
}
"#;
    for (tag, opt, sanitize) in [("o3", "-O3", false), ("asan", "-O0", true)] {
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
        compile_c_to_executable(&format!("{}{driver}", emitted.c_source), &bin, opt, sanitize)
            .unwrap_or_else(|e| panic!("compile {tag} failed: {e}"));
        let out = Command::new(&bin)
            .env("ASAN_OPTIONS", "detect_leaks=1")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{tag} failed ({}): {}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        );
    }

    let _ = fs::remove_dir_all(dir);
}

// @ref LLP 0031.000#summary — Step 16.2 ASan + LSan (`detect_leaks=1`) soundness oracle for
// `AffineRaii` (`Arena` & `Pool`, forced to heap-spill > 1 KiB!) nested inside `record` & `sum`:
// 1. Scope-exit recursive drop of spilled `Arena` & `Pool` inside `Record` and `Sum`;
// 2. Match-arm move-out + sibling arm drop + post-match trap (no double-free of moved sum!);
// 3. `fail` & propagating `try` call error cleanup of live aggregate (`_laser_error_N:`);
// 4. Direct `return bag.data` field extraction (whole-owner move out of single-owner record);
// 5. Call-site `requires:` trap AFTER passing `move spilled_arena` (verifies D7 fix: zero leak!);
// 6. Zero-descriptor sum invariant: trap BEFORE initializing a `Sum` whose variant 0 holds `Arena`
//    (zero-initialized `tag == 0` runs `laser_arena_drop` on all-zero descriptor safely!).
// 7. 32-bit/`wasm32`-safe layout check: emitted C MUST NOT emit hardcoded 64-bit `_Static_assert`
//    on aggregates containing `Arena`/`Pool` (`has_target_dependent_size`).
#[test]
fn step_162_affine_raii_aggregates_pass_3arm_asan_lsan_requires_trap_and_zero_sum_invariant() {
    let src = r#"
record Slot { val: u32 }
record Bag {
  data: Arena[u32]
  tag: u32
}
record PoolBag {
  pool: Pool[Slot]
  count: u32
}
sum Boxed {
  WithArena(bag: Bag),
  WithPool(pbag: PoolBag),
  Empty
}
sum Err { Boom }

fn fill_spilled_arena(in n: u32) -> Arena[u32]
  facets: fuel, no_gc
{
  var a: Arena[u32] = arena_new(65536)
  var i: u32 = 0
  while i < n {
    let _ok: bool = a.push(i)
    i = i +% 1
  }
  return a
}

fn fill_spilled_pool(in n: u32) -> Pool[Slot]
  facets: fuel, no_gc
{
  var p: Pool[Slot] = pool_new(8)
  var i: u32 = 0
  while i < n {
    let _h: Handle[Slot] = p.insert(Slot(val: i))
    i = i +% 1
  }
  return p
}

fn make_boxed(in kind: u32, in n: u32) -> Boxed
  facets: fuel, no_gc
{
  if kind == 0 {
    let a: Arena[u32] = fill_spilled_arena(n)
    return Boxed.WithArena(move Bag(move a, 10))
  }
  if kind == 1 {
    let p: Pool[Slot] = fill_spilled_pool(n)
    return Boxed.WithPool(move PoolBag(move p, 20))
  }
  return Boxed.Empty
}

fn extract_arena(move b: Bag) -> Arena[u32]
  facets: no_gc
{
  return b.data
}

fn may_fail(in boom: bool) -> u32
  facets: no_gc, fail[Err]
{
  if boom { fail Err.Boom }
  return 7
}

fn guarded_sink(move a: Arena[u32], in mode: u32) -> u32
  facets: no_gc
  requires: mode < 10
{
  return a.len +% mode
}

fn guarded_bag_sink(move b: Bag, in mode: u32) -> u32
  facets: no_gc
  requires: mode < 10
{
  return b.tag +% mode
}

/// Exercises scope-exit drop, match-arm move-out, sibling drop, direct field return,
/// fail, propagating try, bounds trap after move, requires: trap on spilled moved arg,
/// and zero-descriptor sum trap (all with forced heap spills: 400 u32s = 1600B > 1024B SBO!).
pub fn exercise(in scenario: u32, in buf: Slice[u8]) -> u32
  facets: fuel, no_gc, fail[Err]
{
  // Scenario 0: scope-exit drop of spilled Arena inside Record & Sum
  if scenario == 0 {
    let b: Boxed = make_boxed(kind: 0, n: 400)
    match b {
      Boxed.WithArena(bag) => { return bag.tag }
      Boxed.WithPool(pbag) => { return pbag.count }
      Boxed.Empty => { return 0 }
    }
  }
  // Scenario 1: scope-exit drop of spilled Pool inside Record & Sum
  if scenario == 1 {
    let b: Boxed = make_boxed(kind: 1, n: 200)
    match b {
      Boxed.WithArena(bag) => { return bag.tag }
      Boxed.WithPool(pbag) => { return pbag.count }
      Boxed.Empty => { return 0 }
    }
  }
  // Scenario 2: direct `return bag.data` extraction & use
  if scenario == 2 {
    let a0: Arena[u32] = fill_spilled_arena(400)
    let bag: Bag = Bag(move a0, 99)
    let a1: Arena[u32] = extract_arena(move bag)
    return a1.get(399)
  }
  // Scenario 3: explicit `fail` with live spilled `Boxed` sum (shared `_laser_error_N:` drop!)
  if scenario == 3 {
    let _b: Boxed = make_boxed(kind: 0, n: 400)
    fail Err.Boom
  }
  // Scenario 4: propagating `try` fail with live spilled `Boxed` (WithPool)
  if scenario == 4 {
    let _b: Boxed = make_boxed(kind: 1, n: 200)
    let x: u32 = try may_fail(true)
    return x
  }
  // Scenario 5: match moves out spilled `Boxed`, drops it, THEN bounds-traps (must NOT double-free!)
  if scenario == 5 {
    let b: Boxed = make_boxed(kind: 0, n: 400)
    var acc: u32 = 0
    match b {
      Boxed.WithArena(bag) => { acc = bag.tag }
      Boxed.WithPool(pbag) => { acc = pbag.count }
      Boxed.Empty => { acc = 0 }
    }
    let bad: u8 = buf.at(999)
    return acc +% as_u32(bad)
  }
  // Scenario 6: call-site `requires:` trap with `move spilled_arena` (D7 leak fix!)
  if scenario == 6 {
    let a: Arena[u32] = fill_spilled_arena(400)
    return guarded_sink(move a, 99)
  }
  // Scenario 7: call-site `requires:` trap with `move Bag` holding spilled Arena (D7 leak fix!)
  if scenario == 7 {
    let a: Arena[u32] = fill_spilled_arena(400)
    let b: Bag = Bag(move a, 5)
    return guarded_bag_sink(move b, 99)
  }
  // Scenario 8: zero-descriptor sum invariant — trap BEFORE `uninit_sum` is ever assigned!
  if scenario == 8 {
    if buf.len == 0 {
      let _trap: u8 = buf.at(5)
    }
    let uninit_sum: Boxed = make_boxed(kind: 0, n: 400)
    match uninit_sum {
      Boxed.WithArena(bag) => { return bag.tag }
      Boxed.WithPool(pbag) => { return pbag.count }
      Boxed.Empty => { return 0 }
    }
  }
  // Scenario 9: non-trapping requires call passing `move Bag`
  let a: Arena[u32] = fill_spilled_arena(400)
  let b: Bag = Bag(move a, 5)
  return guarded_bag_sink(move b, 3)
}
"#;

    let mut m = laser_ir::elaborate_source("agg_ownership_asan", src);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    laser_verify::verify_module(&mut m);

    // 1. Verify NO hardcoded 64-bit `_Static_assert` on target-dependent `Bag`/`PoolBag`/`Boxed`!
    let emitted_o3 = emit_module(&m, EmitOptions::default());
    assert!(
        !emitted_o3.c_source.contains("Laser layout size mismatch for Bag")
            && !emitted_o3.c_source.contains("Laser layout size mismatch for PoolBag")
            && !emitted_o3.c_source.contains("Laser layout size mismatch for Boxed"),
        "target-dependent Arena/Pool aggregates must not emit hardcoded 64-bit _Static_assert!"
    );

    // 2. Pilot oracle across ALL 10 scenarios!
    let mut pilot = PilotState::new(&m, 500_000);
    let expected: &[(u32, u32, u32)] = &[
        (0, 0, 10),   // LASER_OK, out=10
        (1, 0, 20),   // LASER_OK, out=20
        (2, 0, 399),  // LASER_OK, out=399
        (3, 6, 0),    // LASER_FAIL + 0
        (4, 6, 0),    // LASER_FAIL + 0
        (5, 1, 0),    // LASER_TRAP_BOUNDS
        (6, 4, 0),    // LASER_TRAP_CONTRACT (requires: on spilled Arena!)
        (7, 4, 0),    // LASER_TRAP_CONTRACT (requires: on spilled Bag!)
        (8, 1, 0),    // LASER_TRAP_BOUNDS before uninit Boxed (zero-descriptor sum invariant!)
        (9, 0, 8),    // LASER_OK, out=8
    ];
    let mut driver = String::from(
        "#include <stdio.h>\nint main(void) {\n    uint8_t dummy[1] = {0};\n    LaserSliceU8 empty = { dummy, 0u };\n",
    );
    for &(sc, want_st, want_out) in expected {
        let out = pilot.eval_fn(
            "exercise",
            &mut [Val::Int(sc as i128), Val::Bytes(Vec::new())],
        );
        let got_st = match &out {
            ExecOutcome::Return(Val::Int(v)) => {
                assert_eq!(*v, want_out as i128, "pilot out mismatch for scenario {sc}");
                0u32
            }
            ExecOutcome::Fail(Val::Sum(_, tag, _)) => 6 + *tag,
            ExecOutcome::Trap(PilotTrap::Bounds { .. }) => 1,
            ExecOutcome::Trap(PilotTrap::ContractViolation { .. }) => 4,
            other => panic!("unexpected pilot outcome for scenario {sc}: {other:?}"),
        };
        assert_eq!(got_st, want_st, "pilot status mismatch for scenario {sc}");
        driver.push_str(&format!(
            "    {{ uint32_t out = 0u; uint32_t st = laser_exercise({sc}u, empty, &out); if (st != {want_st}u || ({want_st}u == 0u && out != {want_out}u)) {{ fprintf(stderr, \"scenario {sc}: st=%u out=%u\\n\", st, out); return {}; }} }}\n",
            sc + 1
        ));
    }
    driver.push_str("    return 0;\n}\n");

    // 3. Compile and execute under BOTH `-O3` and `-O0 -fsanitize=address,undefined` with
    //    `ASAN_OPTIONS=detect_leaks=1` (verifying ZERO leaks and ZERO double-frees on every path!).
    let dir = std::env::temp_dir().join(format!("laser-step162-agg-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    for (tag, opt, sanitize) in [("o3", "-O3", false), ("asan_lsan", "-O0", true)] {
        let emitted = emit_module(
            &m,
            EmitOptions {
                force_all_checks: sanitize,
                ..EmitOptions::default()
            },
        );
        let bin = dir.join(tag);
        compile_c_to_executable(&format!("{}{driver}", emitted.c_source), &bin, opt, sanitize)
            .unwrap_or_else(|e| panic!("compile {tag} failed: {e}"));
        let out = Command::new(&bin)
            .env("ASAN_OPTIONS", "detect_leaks=1")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{tag} failed ({}): {}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let _ = fs::remove_dir_all(&dir);
}
