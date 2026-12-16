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
