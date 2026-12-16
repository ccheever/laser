// @ref LLP 0041.004#falsification — run both widths in one process,
// regardless of the pointer width of the machine running cargo test.
use laser_ir::{
    elaborate_for_width, IrModule,
    PointerWidth::{self, W32, W64},
};
use laser_pilot::{
    ExecOutcome::{Return, Trap},
    PilotState, PilotTrap, Val,
};
use laser_sunfish::{blake3_hex, SunfishCache};
use laser_verify::{apply_lean_mask_fail_closed, build_module_lsrw, lean_mask::replay_sized};
use std::{fs, process::Command};

fn module(source: &str, width: PointerWidth) -> IrModule {
    let m = elaborate_for_width("trial", source, Some(width));
    assert!(!m.has_errors(), "{source}: {:?}", m.diagnostics);
    m
}

fn hashes(m: &IrModule) -> (String, String) {
    (
        SunfishCache::compute_normalized_ir_hash(m, &[]),
        blake3_hex(&SunfishCache::compute_lsri_bytes(m)),
    )
}

#[test]
fn sizes_are_nominal_and_require_a_target() {
    for w in [W32, W64] {
        for body in [
            "fn bad(in x: u64) -> usize { return x }",
            "fn bad(in n: u64) -> usize { return unknown(n) }",
            "fn bad(in x: usize) -> u32 { return x }",
            "fn bad(in x: usize, in n: u64) -> usize { return x + n }",
            "fn bad(in x: usize) -> u32 { return as_u32(x) }",
            "fn bad(in data: Slice[u8], in i: usize) -> u8 { return data.at(i) }",
            "fn bad(in x: i64) -> usize { return usize_from_u64(x) }",
            "fn bad(in x: usize) -> usize { return -x }",
            "const Y: u64 = 1\nconst X: usize = Y",
            "record R { sizes: Slice[usize] }",
        ] {
            let m = elaborate_for_width("bad", body, Some(w));
            assert!(m.has_errors(), "{body} {w:?}");
        }
    }
    for body in ["const X: usize = 4294967296", "const X: usize = 1 << 32"] {
        assert!(elaborate_for_width("bad", body, None).has_errors());
        assert!(elaborate_for_width("bad", body, Some(W32)).has_errors());
        module(body, W64);
    }
}

#[test]
fn independent_layout_and_cache_identity() {
    let src =
        "record Extent { tag: u32, size: usize }\npub fn next(in x: usize) -> usize { return x+1 }";
    let private = "const HIDDEN: usize = 1\npub fn id(in x: u64) -> u64 { return x }";
    let fixed = private.replace("usize", "u64");
    let portable = laser_ir::elaborate_source("trial", &fixed);
    for w in [W32, W64, W64, W32] {
        let m = module(src, w);
        let r = &m.records[0];
        let bytes = w.bits() / 8;
        assert_eq!(
            (r.size, r.align, r.fields[1].offset),
            (2 * bytes, bytes, bytes)
        );
        let p = module(private, w);
        assert_eq!(hashes(&p).1, hashes(&portable).1);
        assert_ne!(hashes(&p).0, hashes(&portable).0);
        assert_eq!(hashes(&module(&fixed, w)), hashes(&portable));
        let f = module(&src.replace("usize", &format!("u{}", w.bits())), w);
        assert_ne!(hashes(&m).1, hashes(&f).1);
    }
    assert_ne!(
        hashes(&module(private, W32)).0,
        hashes(&module(private, W64)).0
    );
    assert_ne!(hashes(&module(src, W32)).1, hashes(&module(src, W64)).1);
}

#[test]
fn native_tag_and_checked_sizes_in_pilot() {
    let k = include_str!("../../../../examples/counts/native_size.lsrk");
    let (mut src, _) = laser_syntax::compact::lower_with_asm(k).unwrap();
    src.push_str("\nfn shift(in n: usize, in k: u32) -> usize { return n << k }\nfn wrap(in n: usize) -> usize { return n +% 1 }\n");
    for w in [W32, W64] {
        let m = module(&src, w);
        let mut pilot = PilotState::new(&m, 50000);
        let mut run = |name: &str, values: &[i128]| {
            pilot.eval_fn(
                name,
                &mut values.iter().copied().map(Val::Int).collect::<Vec<_>>(),
            )
        };
        let max = (1i128 << w.bits()) - 1;
        let over = 1i128 << 32;
        assert_eq!(
            run("position", &[0x80000005]),
            Return(Val::Int(if w == W32 { 5 } else { 0x80000005 }))
        );
        assert_eq!(
            run("shift", &[1, 32]),
            Return(Val::Int(if w == W32 { 1 } else { over }))
        );
        assert_eq!(run("wrap", &[max]), Return(Val::Int(0)));
        assert_eq!(run("expand", &[over - 1]), Return(Val::Int(over - 1)));
        assert_eq!(run("fits", &[over]), Return(Val::Bool(w == W64)));
        assert_eq!(run("section_end", &[1, max - 1, 1]), Return(Val::Int(max)));
        for v in [[max, 1, 1], [0, max, 2], [0, max, max]] {
            assert!(matches!(
                run("section_end", &v),
                Trap(PilotTrap::Overflow { .. })
            ));
        }
        let narrow = if w == W32 { "native_length" } else { "index32" };
        assert!(matches!(
            run(narrow, &[over]),
            Trap(PilotTrap::ContractViolation { .. })
        ));
        assert_eq!(run(narrow, &[over - 1]), Return(Val::Int(over - 1)));
    }
}

#[test]
fn stale_proofs_do_not_authorize_size_arithmetic() {
    let bin = laser_verify::find_lean_check_bin().expect("build laser-lean-check");
    let src="pub fn step(in x: usize) -> usize\n requires: x <= 4294967295\n certify: no_trap\n{ return x+1 }";
    let mut good = module(src, W64);
    let file = std::env::temp_dir().join(format!("laser-size-{}.lsrw", std::process::id()));
    let (ir, api) = hashes(&good);
    let (witness, _) = build_module_lsrw(&good, &ir, &api);
    fs::write(&file, &witness).unwrap();
    let mask = replay_sized(&mut good, &bin, &file, &ir, &api).unwrap();
    assert_eq!((mask.total_sites, mask.approved_sites), (1, 1));
    for mut other in [module(src, W32), module(&src.replace("x+1", "x+2"), W64)] {
        let (h, s) = hashes(&other);
        assert!(apply_lean_mask_fail_closed(&mut other, &mask).is_err());
        assert!(replay_sized(&mut other, &bin, &file, &h, &s)
            .unwrap_err()
            .contains("mismatched"));
        assert_eq!((h, s), hashes(&other));
    }
    let mut small = module(src, W32);
    let (h, s) = hashes(&small);
    fs::write(&file, build_module_lsrw(&small, &h, &s).0).unwrap();
    let mask = replay_sized(&mut small, &bin, &file, &h, &s).unwrap();
    assert_eq!((mask.total_sites, mask.approved_sites), (1, 0));
    fs::remove_file(file).unwrap();
}

#[test]
fn explicit_cli_target_is_checked_before_building() {
    let src = super::repo_root().join("examples/counts/native_size.lsrk");
    let native = format!("--target=native{}", usize::BITS);
    let wrong = format!("--target=native{}", 96 - usize::BITS);
    for (args, expected) in [
        (vec![], false),
        (vec![native.as_str()], true),
        (vec!["--target", "wasm32"], true),
        (vec![wrong.as_str()], false),
        (vec![native.as_str(), "--target=wasm32"], false),
        (vec!["--target=wasm64"], false),
    ] {
        let out = Command::new(super::laser_bin())
            .arg("check")
            .arg(&src)
            .args(&args)
            .arg("--json")
            .output()
            .unwrap();
        assert_eq!(out.status.success(), expected, "{args:?} {out:?}");
        if expected {
            assert!(String::from_utf8_lossy(&out.stdout).contains("pointer_width"));
        }
    }
}

#[test]
fn lean_checks_size_conversions_at_the_call_site() {
    let dir = std::env::temp_dir().join(format!("laser-size-guards-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("guards.lsrk");
    let source = "@export_abi\nfn to_size(n: u64) -> usize:\n\tcertify no_trap\n\trequires n<=4294967295\n\treturn usize_from_u64(n)\n\
                  @export_abi\nfn to_index(n: usize) -> u32:\n\tcertify no_trap\n\trequires n<=4294967295\n\treturn u32_from_usize(n)\n";
    for guarded in [true, false] {
        fs::write(
            &path,
            if guarded {
                source.to_owned()
            } else {
                source.replace("\trequires n<=4294967295\n", "")
            },
        )
        .unwrap();
        for target in [
            format!("--target=native{}", usize::BITS),
            "--target=wasm32".to_owned(),
        ] {
            let out = Command::new(super::laser_bin())
                .env("LASER_CACHE_DIR", dir.join("cache"))
                .arg("verify")
                .arg(&path)
                .args([&target, "--lean", "--json"])
                .output()
                .unwrap();
            assert_eq!(out.status.success(), guarded, "{out:?}");
            let report = String::from_utf8(out.stdout).unwrap();
            let expected = if guarded {
                r#""lean_approved_sites":1,"#
            } else {
                "no_trap"
            };
            assert!(report.contains(expected), "{report}");
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn wasm_size_conversions_preserve_output_on_failure() {
    if !["wasm-ld", "node"].iter().all(|tool| {
        Command::new(tool)
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success())
    }) {
        return;
    }
    let dir = std::env::temp_dir().join(format!("laser-size-wasm-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let src = super::repo_root().join("examples/counts/native_size.lsrk");
    for force in [false, true] {
        let mut cmd = Command::new(super::laser_bin());
        cmd.current_dir(&dir)
            .env("LASER_CACHE_DIR", dir.join("cache"))
            .arg("build")
            .arg(&src)
            .args(["--release", "--lean", "--target=wasm32", "-o", "size.wasm"]);
        if force {
            cmd.arg("--force-all-checks");
        }
        let output = cmd.output().unwrap();
        assert!(output.status.success(), "{output:?}");
        let result=Command::new("node").current_dir(&dir).args(["-e",r#"
const assert = require('node:assert/strict');
const k = new WebAssembly.Instance(new WebAssembly.Module(require('fs').readFileSync('size.wasm'))).exports;
assert(!Object.keys(k).some(name => name.includes('usize_from_u64')));
const v = new DataView(k.memory.buffer);
assert.equal(k.laser_position(0x80000005, 64), 0);
assert.equal(v.getUint32(64, true), 5);
assert.notEqual(k.laser_native_length(4294967296n, 64), 0);
assert.equal(v.getUint32(64, true), 5);
assert.equal(k.laser_native_length(4294967295n, 64), 0);
assert.equal(v.getUint32(64, true), 4294967295);
assert.equal(k.laser_test_roundtrip(64), 0);
assert.equal(v.getUint8(64), 1);
"#]).output().unwrap();
        assert!(result.status.success(), "{result:?}");
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn switch_patterns_cannot_alias_zero_on_a_narrower_target() {
    let src = "fn classify(in x: usize) -> u32 { match x { 4294967296 => { return 1 } _ => { return 2 } } }";
    let m = module(src, W64);
    let mut pilot = PilotState::new(&m, 500);
    for (x, want) in [(0, 2), (1i128 << 32, 1)] {
        assert_eq!(
            pilot.eval_fn("classify", &mut [Val::Int(x)]),
            Return(Val::Int(want))
        );
    }
    for bad in [src.to_owned(), src.replace("usize", "u32")] {
        let m = elaborate_for_width("bad", &bad, Some(W32));
        assert!(
            m.diagnostics
                .iter()
                .any(|d| d.code == "LSR0105" && d.message.contains("case 4294967296")),
            "{:?}",
            m.diagnostics
        );
    }
    for w in [W32, W64] {
        let typed = format!(
            "const CASE: usize = 2\n{}",
            src.replace("4294967296", "0 | CASE")
        );
        module(&typed, w);
        for bad in [
            typed.replace("CASE: usize", "CASE: u32"),
            typed.replace("x: usize", "x: u64"),
        ] {
            assert!(elaborate_for_width("bad", &bad, Some(w)).has_errors());
        }
    }
}
