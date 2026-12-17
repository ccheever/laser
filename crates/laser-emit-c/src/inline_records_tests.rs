//! @ref LLP 0036.002#limits-fixed-before-the-compiler-comparison — keep
//! the experiment opt-in and pin its behavior on an unrelated kernel.
use crate::{EmitOptions, compile_c_to_executable, emit_inline_records, emit_module};
use laser_ir::{IrModule, elaborate_source};

const SOURCE: &str = "record Pair:
  first: u32
  next: u32

fn read(src: Slice[u32], i: u32) -> Pair:
  facets no_gc
  let value=src[i]
  return Pair(first: value, next: value+1)

pub fn write(src: Slice[u32], edit dst: Slice[u32]) -> u32:
  facets no_gc, fuel
  for i in 0..<dst.len:
    let p=read(src:, i:)
    dst[i]=p.next
  return dst.len
";

fn module(source: &str) -> IrModule {
    let m = elaborate_source("probe", &laser_syntax::compact::lower(source).unwrap());
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    m
}

#[test]
fn only_internal_signatures_change() {
    let m = module(SOURCE);
    for force_all_checks in [false, true] {
        let opts = EmitOptions {
            force_all_checks,
            symbol_prefix: "widget_".into(),
            ..Default::default()
        };
        let plain = emit_module(&m, opts.clone());
        let (trial, names) = emit_inline_records(&m, opts);
        assert_eq!(names, ["read"]);
        assert_eq!(plain.c_header, trial.c_header);
        assert_eq!(plain.rust_ffi, trial.rust_ffi);
        assert_eq!(plain.checks_emitted, trial.checks_emitted);
        assert_eq!(plain.checks_elided, trial.checks_elided);
        let ordinary = "static uint32_t widget_read(";
        let hinted = "static LASER_ALWAYS_INLINE uint32_t widget_read(";
        assert_eq!(trial.c_source.matches(hinted).count(), 2);
        assert_eq!(plain.c_source, trial.c_source.replace(hinted, ordinary));
    }
    for opts in [
        EmitOptions {
            static_internal: false,
            ..Default::default()
        },
        EmitOptions {
            header_inline: true,
            ..Default::default()
        },
        EmitOptions {
            guard_loops: true,
            ..Default::default()
        },
    ] {
        let (trial, names) = emit_inline_records(&m, opts.clone());
        assert!(names.is_empty());
        assert_eq!(trial.c_source, emit_module(&m, opts).c_source);
    }
}

#[test]
fn all_callers_must_fit_including_cycles_and_nested_calls() {
    let selected = |src: &str| emit_inline_records(&module(src), Default::default()).1;
    let line = "let p=read(src:, i:)";
    let twice = SOURCE.replace(line, &format!("let q=read(src:, i:)\n    {line}"));
    assert_eq!(selected(&twice), ["read"]);
    let mut three = String::new();
    let (defs, caller) = SOURCE.split_once("pub fn").unwrap();
    for name in ["second", "third"] {
        three.push_str(&defs[defs.find("fn read").unwrap()..].replace("read", name));
    }
    let three = format!("{defs}{three}pub fn{caller}").replace(
        line,
        &format!("let a=second(src:, i:)\n    let b=third(src:, i:)\n    {line}"),
    );
    let recursive = SOURCE.replace(
        "let value=src[i]",
        "if i>0: return read(src:, i: i-1)\n  let value=src[i]",
    );
    let cycle = SOURCE.replace(
        "let value=src[i]",
        "if i>0: return via(src:, i: i-1)\n  let value=src[i]",
    ) + "\nfn via(src: Slice[u32], i: u32) -> Pair:\n  facets no_gc\n  return read(src:, i:)\n";
    for src in [
        three,
        recursive,
        cycle,
        twice.replace(line, &format!("let r=read(src:, i:)\n    {line}")),
        SOURCE.replace("fn read", "@export_abi\nfn read"),
        SOURCE.replace("pub fn write", "fn write"),
        SOURCE.replace(
            "  for i in",
            "  if dst.len>0:\n    let q=read(src:, i: 0)\n  for i in",
        ),
        SOURCE
            .replace(
                "let value=src[i]",
                "for j in 0..<i:\n    let v=src[j]\n  let value=src[i]",
            )
            .replace("no_gc\n", "no_gc, fuel\n"),
        SOURCE
            .replace("  next: u32", "  next: u32\n  pad: u64\n  tail: u32")
            .replace("next: value+1)", "next: value+1, pad: 0, tail: 0)"),
        SOURCE.replace("value+1)", &format!("value{}{}", "+%1".repeat(130), ")")),
    ] {
        assert!(selected(&src).is_empty(), "{src}");
    }
}

#[test]
fn checked_failures_preserve_prefix_and_suffix() {
    let m = module(SOURCE);
    let (trial, names) = emit_inline_records(
        &m,
        EmitOptions {
            force_all_checks: true,
            ..Default::default()
        },
    );
    assert_eq!(names, ["read"]);
    let driver = r#"
#include <assert.h>
int main(void) {
    uint32_t x[]={0,7,3}, y[]={77,77,77,77,77}, result=42;
    LaserMutSliceU32 dst={y+1,3};
    assert(laser_write((LaserSliceU32){x,2},dst,&result)==LASER_TRAP_BOUNDS);
    assert(y[0]==77 && y[1]==1 && y[2]==8 && y[3]==77 && y[4]==77);
    x[1]=UINT32_MAX;
    assert(laser_write((LaserSliceU32){x,3},dst,&result)==LASER_TRAP_OVERFLOW);
    assert(y[0]==77 && y[1]==1 && y[2]==8 && y[3]==77 && y[4]==77);
    x[1]=1;
    assert(laser_write((LaserSliceU32){x,3},dst,&result)==0 && result==3);
    assert(y[0]==77 && y[1]==1 && y[2]==2 && y[3]==4 && y[4]==77);
}
"#;
    let exe = std::env::temp_dir().join(format!("laser-inline-records-{}", std::process::id()));
    compile_c_to_executable(&(trial.c_source + driver), &exe, "-O3", true).unwrap();
    let status = std::process::Command::new(&exe).status().unwrap();
    std::fs::remove_file(exe).unwrap();
    assert!(status.success());
}

// @ref LLP 0046.010.000#review-revision — a placement request does
// not authorize any omission of a precondition or a bounds check.
const TAIL: &str = include_str!("../../../examples/direct/pair_tail.lsrk");

fn tail_module(src: &str) -> IrModule {
    let src = laser_syntax::compact::lower(src).unwrap();
    let m = laser_ir::elaborate_k("probe", &src, &[], None).0;
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    m
}

#[test]
fn inline_requirements_are_local_private_and_read_only() {
    let m = tail_module(TAIL);
    assert!(crate::inline_records::check_record(&m, &m.functions[0]).is_err());
    let mut emitter = crate::emit::CEmitter::new(&m, Default::default());
    assert!(crate::inline_records::apply_named(&mut emitter, "read").is_err());
    assert!(emit_inline_records(&m, Default::default()).1.is_empty());
    for src in [
        TAIL.replace("fn read", "pub fn read"),
        TAIL.replace("src.len>=2", "src.len>1"),
        TAIL.replace("src.len>=2", "2<=src.len"),
        TAIL.replace("src.len>=2", "mark.len>=1"),
        TAIL.replace("src.len>=2", "src.len>=mark.len"),
    ] {
        let m = tail_module(&src);
        assert!(
            crate::emit_named_record(&m, "read", Default::default()).is_err(),
            "{src}"
        );
    }
}

fn compare_calls(m: &IrModule, driver: &str, proved: bool) {
    for force_all_checks in [false, true] {
        let opts = EmitOptions {
            force_all_checks,
            ..Default::default()
        };
        let plain = emit_module(m, opts.clone());
        let trial = crate::emit_named_record(m, "read", opts).unwrap();
        assert_eq!(plain.c_header, trial.c_header);
        assert_eq!(plain.rust_ffi, trial.rust_ffi);
        assert_eq!(plain.checks_emitted, trial.checks_emitted);
        assert_eq!(plain.checks_elided, trial.checks_elided);
        assert_eq!(
            trial
                .c_source
                .matches("static LASER_ALWAYS_INLINE uint32_t laser_read(")
                .count(),
            2
        );
        for code in [plain.c_source, trial.c_source] {
            let guards = code.matches("return LASER_TRAP_CONTRACT;").count();
            if proved && !force_all_checks {
                assert_eq!(guards, 1);
            } else {
                assert!(guards >= 2);
            }
            let exe =
                std::env::temp_dir().join(format!("laser-tail-{}-{proved}", std::process::id()));
            compile_c_to_executable(&(code + driver), &exe, "-O3", true).unwrap();
            let status = std::process::Command::new(&exe).status().unwrap();
            std::fs::remove_file(exe).unwrap();
            assert!(status.success());
        }
    }
}

#[test]
fn proved_and_unproved_calls_keep_distinct_guards() {
    use laser_pilot::{ExecOutcome, PilotState, PilotTrap, Val};
    let mut m = tail_module(TAIL);
    let mut args = [
        Val::Slice(vec![Val::Int(5)]),
        Val::Slice(vec![Val::Int(88)]),
    ];
    let result = PilotState::new(&m, 10000).eval_fn("first", &mut args);
    assert!(matches!(
        result,
        ExecOutcome::Trap(PilotTrap::ContractViolation {
            kind: "requires",
            ..
        })
    ));
    // @ref LLP 0041#pilot-test-costs — Pilot withholds writeback on
    // traps. Native retains the first store and must not enter read.
    assert_eq!(args[1], Val::Slice(vec![Val::Int(88)]));
    args[0] = Val::Slice(vec![Val::Int(1), Val::Int(2)]);
    assert_eq!(
        PilotState::new(&m, 10000).eval_fn("first", &mut args),
        ExecOutcome::Return(Val::Int(3))
    );
    assert_eq!(args[1], Val::Slice(vec![Val::Int(7)]));
    let Some(bin) = laser_verify::find_lean_check_bin() else {
        return;
    };
    let path = std::env::temp_dir().join(format!("laser-tail-{}.lsrw", std::process::id()));
    let checked = laser_verify::CheckedModule::check(&mut m, &bin, &path, "ir", "spec").unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(checked.mask().approved_sites, 5);
    compare_calls(
        checked.module(),
        r#"
#include <assert.h>
int main(void) {
    uint32_t x[]={1,2,4,8}, y[]={88}, out=55;
    LaserMutSliceU32 mark={y,1};
    assert(laser_first((LaserSliceU32){x,1},mark,&out)==LASER_TRAP_CONTRACT);
    assert(y[0]==9 && out==55);
    assert(!laser_first((LaserSliceU32){x,2},mark,&out) && y[0]==7 && out==3);
    assert(!laser_walk((LaserSliceU32){x,4},mark,&out) && y[0]==7 && out==15);
    assert(!laser_walk((LaserSliceU32){x,3},mark,&out) && y[0]==7 && out==6);
    assert(laser_walk((LaserSliceU32){x,2},(LaserMutSliceU32){y,0},&out)==LASER_TRAP_BOUNDS);
    assert(y[0]==7 && out==6);
}
"#,
        true,
    );
}

#[test]
fn either_input_can_fail_before_the_first_helper_edit() {
    use laser_pilot::{ExecOutcome, PilotState, PilotTrap, Val};
    let mut src = TAIL.split_once("@export_abi").unwrap().0.to_owned();
    src.push_str(TAIL.split_once("  return acc\n").unwrap().1);
    src = src
        .replace("src:Slice", "extra:Slice[u32], src:Slice")
        .replace("read(src:,", "read(extra:,src:,")
        .replace("  mark[0]=7", "  requires extra.len>=1\n  mark[0]=7");
    let m = tail_module(&src);
    for (na, nb) in [(0, 2), (1, 1)] {
        let mut args = [
            Val::Slice(vec![Val::Int(1); na]),
            Val::Slice(vec![Val::Int(2); nb]),
            Val::Slice(vec![Val::Int(0)]),
        ];
        let result = PilotState::new(&m, 10000).eval_fn("first", &mut args);
        assert!(matches!(
            result,
            ExecOutcome::Trap(PilotTrap::ContractViolation {
                kind: "requires",
                ..
            })
        ));
        assert_eq!(args[2], Val::Slice(vec![Val::Int(0)]));
    }
    compare_calls(
        &m,
        r#"
#include <assert.h>
int main(void) {
    uint32_t a[]={5}, b[]={1,2}, y[]={88}, out=55;
    LaserMutSliceU32 mark={y,1};
    assert(laser_first((LaserSliceU32){a,0},(LaserSliceU32){b,2},mark,&out)==LASER_TRAP_CONTRACT);
    assert(y[0]==9 && out==55);
    y[0]=88;
    assert(laser_first((LaserSliceU32){a,1},(LaserSliceU32){b,1},mark,&out)==LASER_TRAP_CONTRACT);
    assert(y[0]==9 && out==55);
    assert(!laser_first((LaserSliceU32){a,1},(LaserSliceU32){b,2},mark,&out) && y[0]==7 && out==3);
}
"#,
        false,
    );
}
