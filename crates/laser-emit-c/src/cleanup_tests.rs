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
