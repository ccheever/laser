//! @ref LLP 0046.047.004#revision — test the entire boundary, including
//! emitted failure order, matching positions and checked execution.
use crate::{EmitOptions, compile_c_to_executable, emit_module};
use laser_ir::IrModule;
use laser_pilot::{ExecOutcome, PilotState, PilotTrap, Val};
use laser_verify::{CheckedModule, build_module_trace_schedules, find_lean_check_bin};
use std::{fs, process::Command};

const RANGE: &str = r#"record Range:
  start:u32
  stop:u32

fn fetch(data:Slice[u32], at:Range)->u32:
  facets no_gc, fuel
  requires at.start<at.stop
  requires at.stop<=data.len
  return data[at.start]

fn forward(data:Slice[u32], at:Range)->u32:
  facets no_gc, fuel
  requires at.start<at.stop
  requires at.stop<=data.len
  return fetch(data:,at:)

@export_abi
pub fn read(data:Slice[u32], i:u32, end:u32)->u32:
  facets no_gc, fuel
  if i>=end or end>data.len: return 0
  return forward(data:,at:Range(start:i,stop:end))
"#;

fn module(src: &str) -> IrModule {
    let beam = laser_syntax::compact::lower(src).unwrap();
    let m = laser_ir::elaborate_k("projection", &beam, &[], None).0;
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    m
}

fn scratch(id: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("k-projection-{id}-{}", std::process::id()))
}

#[test]
fn project_only_checked_formals() {
    let schedule = |s: &str| build_module_trace_schedules(&module(s));
    let jobs = schedule(RANGE);
    assert_eq!(jobs[&laser_ir::FnId(0)].records.len(), 1);
    assert_eq!(jobs[&laser_ir::FnId(1)].records.len(), 1);
    assert_eq!(jobs[&laser_ir::FnId(2)].projected_calls.len(), 1);
    let rec = &jobs[&laser_ir::FnId(0)].records[&laser_ir::LocalId(1)];
    assert_eq!(rec.fields.len(), 2);
    let u32t = laser_ir::Ty::Scalar(laser_ir::ScalarTy::U32);
    assert_ne!(rec.slot(rec.record, 0, u32t), rec.slot(rec.record, 1, u32t));
    assert!(rec.slot(rec.record, 2, u32t).is_none());
    assert!(
        rec.slot(rec.record, 0, laser_ir::Ty::Scalar(laser_ir::ScalarTy::I32))
            .is_none()
    );
    assert!(rec.slot(laser_ir::RecordId(99), 0, u32t).is_none());
    let public = RANGE.replace("fn fetch", "pub fn fetch");
    assert!(schedule(&public)[&laser_ir::FnId(0)].records.is_empty());
    let extra = (0..30)
        .map(|i| format!("  let n{i}:u32={i}\n"))
        .collect::<String>();
    let full = RANGE.replace("  return data", &(extra + "  return data"));
    assert!(schedule(&full)[&laser_ir::FnId(0)].records.is_empty());
    let mut m = module(RANGE);
    m.functions[0].locals[1].is_mut = true;
    assert!(
        build_module_trace_schedules(&m)[&laser_ir::FnId(0)]
            .records
            .is_empty()
    );
}

#[test]
fn require_corresponding_guards_and_replay() {
    let Some(bin) = find_lean_check_bin() else {
        return;
    };
    let dir = scratch("range");
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("range.lsrw");
    for (src, pass) in [
        (RANGE.to_string(), true),
        (RANGE.replace("i>=end or ", ""), false),
        (RANGE.replace(" or end>data.len", ""), false),
        (RANGE.replace("start:i,stop:end", "start:end,stop:i"), false),
        (
            RANGE
                .replace("end>data.len", "end>other.len")
                .replace("fn read(data:", "fn read(other:Slice[u32],data:"),
            false,
        ),
        (
            RANGE.replace("at:Range(start:i,stop:end)", "at:r").replace(
                "  return forward",
                "  let r=Range(start:i,stop:end)\n  return forward",
            ),
            false,
        ),
        (
            RANGE
                .replace("data:Slice[u32], at:Range", "at:Range, data:Slice[u32]")
                .replace("fetch(data:,at:)", "fetch(at:,data:)")
                .replace(
                    "forward(data:,at:Range(start:i,stop:end))",
                    "forward(at:Range(start:i,stop:end),data:)",
                ),
            true,
        ),
    ] {
        let mut m = module(&src);
        let checked = CheckedModule::check(&mut m, &bin, &path, "ir", "spec").unwrap();
        let mask = checked.mask();
        assert_eq!(mask.total_sites, 3);
        assert_eq!(
            mask.approved_sites,
            if pass { 3 } else { 2 },
            "{src} {mask:?}"
        );
        assert_eq!(
            mask.fn_masks
                .iter()
                .find(|f| f.fn_id == 2)
                .unwrap()
                .approved_sites
                .contains(&2),
            pass
        );
        let out = emit_module(checked.module(), Default::default());
        assert_eq!(out.checks_emitted, 0);
        assert_eq!(out.c_source.contains("bool _cok_"), !pass, "{src}");
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn record_trace_replays_checked_arithmetic_in_order() {
    let src = RANGE
        .replace("start:i,stop:end", "start:i+1,stop:end+1")
        .replace("i>=end or end>data.len", "i>=end or end>=data.len");
    let m = module(&src);
    let (wire, sites) = laser_verify::build_module_lsrw(&m, "ir", "spec");
    assert_eq!(sites, 5);
    let mut args = [
        Val::Slice(vec![Val::Int(11), Val::Int(22), Val::Int(33)]),
        Val::Int(0),
        Val::Int(1),
    ];
    let (result, trace, _) = PilotState::new(&m, 1000).eval_fn_with_schedule(
        "read",
        &mut args,
        build_module_trace_schedules(&m),
    );
    assert_eq!(result, ExecOutcome::Return(Val::Int(22)));
    assert_eq!(trace, "I 22\nI 22\nI 22");
    let Some(bin) = find_lean_check_bin() else {
        return;
    };
    let dir = scratch("trace");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("range.lsrw"), wire).unwrap();
    fs::write(dir.join("record.trace"), trace).unwrap();
    let replay = Command::new(bin)
        .current_dir(&dir)
        .args([
            "range.lsrw",
            "--eval-trace",
            "record.trace",
            "2",
            "3",
            "0",
            "1",
        ])
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&replay.stdout).trim(),
        "OK 22",
        "{replay:?}"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn missing_proof_keeps_native_contract_and_prefix() {
    let src = RANGE
        .replace("fn read(data:", "fn read(edit mark:Slice[u32],data:")
        .replace("  if i>=end or end>data.len: return 0", "  mark[0]=9");
    let mut m = module(&src);
    let mut args = [
        Val::Slice(vec![Val::Int(0)]),
        Val::Slice(vec![Val::Int(44)]),
        Val::Int(0),
        Val::Int(2),
    ];
    let outcome = PilotState::new(&m, 1000).eval_fn("read", &mut args);
    assert!(matches!(
        outcome,
        ExecOutcome::Trap(PilotTrap::ContractViolation {
            kind: "requires",
            ..
        })
    ));
    let Some(bin) = find_lean_check_bin() else {
        return;
    };
    let path = scratch("prefix").with_extension("lsrw");
    let checked = CheckedModule::check(&mut m, &bin, &path, "ir", "spec").unwrap();
    fs::remove_file(path).unwrap();
    assert_eq!(checked.mask().approved_sites, 2);
    let driver = r#"
#include <assert.h>
int main(void) {
    uint32_t x[]={44}, y[]={0}, out=55;
    LaserSliceU32 data={x,1};
    LaserMutSliceU32 mark={y,1};
    assert(laser_read(mark,data,0,2,&out)==LASER_TRAP_CONTRACT);
    assert(y[0]==9 && out==55);
    assert(laser_read(mark,data,1,1,&out)==LASER_TRAP_CONTRACT);
    assert(laser_read(mark,data,0,1,&out)==LASER_OK && out==44);
    return 0;
}"#;
    for force_all_checks in [false, true] {
        let out = emit_module(
            checked.module(),
            EmitOptions {
                force_all_checks,
                ..Default::default()
            },
        );
        let exe = scratch("prefix");
        compile_c_to_executable(&(out.c_source + driver), &exe, "-O3", false).unwrap();
        assert!(Command::new(&exe).status().unwrap().success());
        fs::remove_file(exe).unwrap();
    }
}

// @ref LLP 0048.000#revision — compare against the declared field
// order and an independent array read, not just interpreter agreement.
const UNIT: &str = r#"record Row:
  ordinal:u32
fn checked(i,n:u32)->Row:
  facets no_gc, fuel
  requires i<n
  ensures result.ordinal<n
  ensures result.ordinal==i
  return Row(ordinal:i)
fn load(at:Row, data:Slice[u32])->u32:
  facets no_gc, fuel
  requires at.ordinal<data.len
  return data[at.ordinal]
@export_abi
pub fn read(data:Slice[u32],i:u32)->u32:
  facets no_gc, fuel
  if i>=data.len: return 0
  return load(at:checked(i:,n:data.len),data:)
"#;

#[test]
fn projected_return_requires_every_clause_at_every_exit() {
    let Some(bin) = find_lean_check_bin() else {
        return;
    };
    let path = scratch("unit").with_extension("lsrw");
    let bad_exit = UNIT.replace(
        "  return Row(ordinal:i)",
        "  if i==0: return Row(ordinal:i)\n  return Row(ordinal:0)",
    );
    let other = UNIT
        .replace("fn read(data:", "fn read(other:Slice[u32],data:")
        .replace("i>=data.len", "i>=other.len")
        .replace("n:data.len", "n:other.len");
    for (s, proves) in [
        (UNIT.to_owned(), true),
        (bad_exit.replace("ordinal:0", "ordinal:i"), true),
        (bad_exit, false),
        (UNIT.replace("ordinal:i)", "ordinal:n)"), false),
        (UNIT.replace("==i\n", "==i and (i&1)==0\n"), false),
        (
            UNIT.replace(
                "  ensures result.ordinal<n\n  ensures result.ordinal==i\n",
                "",
            ),
            false,
        ),
        (other, false),
    ] {
        let mut m = module(&s);
        let checked = CheckedModule::check(&mut m, &bin, &path, "ir", "spec").unwrap();
        assert_eq!(
            checked.mask().approved_sites,
            if proves { 3 } else { 2 },
            "{s}"
        );
        let out = emit_module(checked.module(), Default::default());
        assert_eq!(out.c_source.contains("bool _cok_"), !proves, "{s}");
    }
    fs::remove_file(path).unwrap();
}

#[test]
fn fresh_result_on_each_iteration_including_skipped_calls() {
    let Some(bin) = find_lean_check_bin() else {
        return;
    };
    let path = scratch("iteration").with_extension("lsrw");
    let mut src = UNIT.split("@export_abi").next().unwrap().to_owned();
    src.push_str(
        r#"pub fn scan(data,other:Slice[u32])->u32:
  facets no_gc, fuel
  var s:u32=0
  for i in 0..<data.len:
    if i==1: continue
    s=s^load(at:checked(i:,n:data.len),data:)
    if i>=other.len: continue
    s=s^load(at:checked(i:,n:data.len),data:other)
  return s
"#,
    );
    for (s, missing) in [
        (src.clone(), false),
        (src.replace("    if i>=other.len: continue\n", ""), true),
    ] {
        let mut m = module(&s);
        let checked = CheckedModule::check(&mut m, &bin, &path, "ir", "spec").unwrap();
        let mask = checked.mask();
        assert_eq!(
            mask.total_sites - mask.approved_sites,
            u32::from(missing),
            "{mask:?}"
        );
    }
    fs::remove_file(path).unwrap();
}

#[test]
fn inspect_field_order_and_replay_result() {
    let original = module(RANGE);
    let (wire, _) = laser_verify::build_module_lsrw(&original, "ir", "spec");
    let expected = "(call 2 1 ((var 0 u32) (var 1 u32) (var 2 u32))";
    assert!(wire.contains(expected));
    assert!(wire.contains("(chk 0 (var 1 u32) 1 0 false)"));
    let reversed = module(&RANGE.replace("start:i,stop:end", "start:end,stop:i"));
    let (swapped, _) = laser_verify::build_module_lsrw(&reversed, "ir", "spec");
    assert!(!swapped.contains(expected));
    let mut m = module(UNIT);
    let (wire, _) = laser_verify::build_module_lsrw(&m, "ir", "spec");
    assert!(wire.contains("(call 1 0 ((var 1 u32) (var 0 u32)) 2 ()"));
    assert!(wire.contains("(call 2 1 ((var 2 u32) (var 0 u32)) _ ()"));
    let mut args = [Val::Slice(vec![Val::Int(37), Val::Int(81)]), Val::Int(1)];
    let (answer, trace, _) = PilotState::new(&m, 1000).eval_fn_with_schedule(
        "read",
        &mut args,
        build_module_trace_schedules(&m),
    );
    assert_eq!(answer, ExecOutcome::Return(Val::Int(81)));
    let Some(bin) = find_lean_check_bin() else {
        return;
    };
    let dir = scratch("returned");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("read.trace"), trace).unwrap();
    let checked = CheckedModule::check(&mut m, &bin, &dir.join("read.lsrw"), "ir", "spec").unwrap();
    let replay = Command::new(bin)
        .current_dir(&dir)
        .args(["read.lsrw", "--eval-trace", "read.trace", "2", "2", "1"])
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&replay.stdout).trim(),
        "OK 81",
        "{replay:?}"
    );
    for force_all_checks in [false, true] {
        let out = emit_module(
            checked.module(),
            EmitOptions {
                force_all_checks,
                ..Default::default()
            },
        );
        let exe = dir.join("read");
        let driver = r#"
#include <assert.h>
int main(void) {
    uint32_t x[]={37,81}, y=0;
    LaserSliceU32 a={x,2};
    assert(laser_read(a,1,&y)==LASER_OK && y==81);
    assert(laser_read(a,0,&y)==LASER_OK && y==37);
    assert(laser_read(a,2,&y)==LASER_OK && y==0);
    return 0;
}"#;
        compile_c_to_executable(&(out.c_source + driver), &exe, "-O3", false).unwrap();
        assert!(Command::new(&exe).status().unwrap().success());
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn nested_argument_has_an_opaque_value_and_no_hidden_havoc() {
    let src=UNIT.replace("fn checked(i,n:u32)", "record Outer:\n  row:Row\nfn checked(prev:Row,i,n:u32)")
        .replace("  requires i<n","  requires prev.ordinal<n\n  requires i<n")
        .replace("  return load(at:checked(i:,n:data.len),data:)",
            "  let w=Outer(row:Row(ordinal:i))\n  return load(at:checked(prev:w.row,i:,n:data.len),data:)");
    let m = module(&src);
    let (wire, _) = laser_verify::build_module_lsrw(&m, "ir", "spec");
    assert!(!wire.contains("(havoc"), "{wire}");
    assert!(wire.contains("(call 1 0 ((opaque u32)"), "{wire}");
    let mut args = [Val::Slice(vec![Val::Int(3), Val::Int(11)]), Val::Int(1)];
    let (answer, trace, _) = PilotState::new(&m, 1000).eval_fn_with_schedule(
        "read",
        &mut args,
        build_module_trace_schedules(&m),
    );
    assert_eq!(answer, ExecOutcome::Return(Val::Int(11)));
    assert!(trace.starts_with("I 1\nI 11"), "{trace}");
    let Some(bin) = find_lean_check_bin() else {
        return;
    };
    let dir = scratch("nested");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("read.trace"), trace).unwrap();
    fs::write(dir.join("read.lsrw"), wire).unwrap();
    let replay = Command::new(bin)
        .current_dir(&dir)
        .args(["read.lsrw", "--eval-trace", "read.trace", "2", "2", "1"])
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&replay.stdout).trim(),
        "OK 11",
        "{replay:?}"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn preserve_opaque_siblings_and_checked_arithmetic_order() {
    let opaque = module(&RANGE.replace(
        "  return forward(data:,at:Range(start:i,stop:end))",
        "  let r=Range(start:i,stop:end)\n  return forward(data:,at:r)",
    ));
    let mut args = [
        Val::Slice(vec![Val::Int(3), Val::Int(11), Val::Int(23)]),
        Val::Int(1),
        Val::Int(3),
    ];
    let (answer, trace, _) = PilotState::new(&opaque, 1000).eval_fn_with_schedule(
        "read",
        &mut args,
        build_module_trace_schedules(&opaque),
    );
    assert_eq!(answer, ExecOutcome::Return(Val::Int(11)));
    assert!(trace.starts_with("I 1\nI 3\nI 11"), "{trace}");
    let src = RANGE
        .replace("  if i>=end or end>data.len: return 0\n", "")
        .replace("start:i,stop:end", "start:i+1,stop:end+1");
    let mut m = module(&src);
    let mut traps = vec![];
    for (i, end) in [(u32::MAX, 0), (0, u32::MAX), (u32::MAX, u32::MAX)] {
        let mut args = [Val::Slice(vec![]), Val::Int(i.into()), Val::Int(end.into())];
        let (answer, _, trap) = PilotState::new(&m, 1000).eval_fn_with_schedule(
            "read",
            &mut args,
            build_module_trace_schedules(&m),
        );
        assert!(matches!(answer, ExecOutcome::Trap(_)));
        traps.push(trap);
    }
    assert_ne!(traps[0], traps[1]);
    assert_eq!(traps[0], traps[2]);
    let Some(bin) = find_lean_check_bin() else {
        return;
    };
    let path = scratch("siblings").with_extension("lsrw");
    let checked = CheckedModule::check(&mut m, &bin, &path, "ir", "spec").unwrap();
    fs::remove_file(path).unwrap();
    for force_all_checks in [false, true] {
        let out = emit_module(
            checked.module(),
            EmitOptions {
                force_all_checks,
                ..Default::default()
            },
        );
        let driver = r#"
#include <assert.h>
int main(void) {
    uint32_t x[]={4,17}, y=9;
    LaserSliceU32 a={x,2};
    assert(laser_read(a,UINT32_MAX,0,&y)==LASER_TRAP_OVERFLOW && y==9);
    assert(laser_read(a,0,UINT32_MAX,&y)==LASER_TRAP_OVERFLOW && y==9);
    assert(laser_read(a,UINT32_MAX,UINT32_MAX,&y)==LASER_TRAP_OVERFLOW && y==9);
    assert(laser_read(a,0,1,&y)==LASER_OK && y==17);
    return 0;
}"#;
        let exe = scratch("siblings");
        compile_c_to_executable(&(out.c_source + driver), &exe, "-O3", false).unwrap();
        assert!(Command::new(&exe).status().unwrap().success());
        fs::remove_file(exe).unwrap();
    }
}

#[test]
fn byte_fields_match_all_pairs() {
    let Some(bin) = find_lean_check_bin() else {
        return;
    };
    let mut m = module(
        "record Pair:
  a:u8
  b:u8
fn succ(p:Pair)->u8:
  facets no_gc, fuel
  requires p.a<p.b
  return p.a+1
@export_abi
pub fn trial(a,b:u8)->u8:
  facets no_gc, fuel
  if a>=b: return 0
  return succ(Pair(a:,b:))
",
    );
    let path = scratch("u8").with_extension("lsrw");
    let checked = CheckedModule::check(&mut m, &bin, &path, "ir", "spec").unwrap();
    fs::remove_file(path).unwrap();
    assert_eq!(checked.mask().approved_sites, 2);
    let driver = r#"
#include <assert.h>
int main(void) {
    for (int i=0; i<256; i++) for (int j=0; j<256; j++) {
        uint8_t y=42;
        assert(laser_trial(i,j,&y)==LASER_OK);
        assert(y==(i<j ? i+1 : 0));
    }
    return 0;
}"#;
    for force_all_checks in [false, true] {
        let out = emit_module(
            checked.module(),
            EmitOptions {
                force_all_checks,
                ..Default::default()
            },
        );
        let exe = scratch("bytes");
        compile_c_to_executable(&(out.c_source + driver), &exe, "-O3", false).unwrap();
        assert!(Command::new(&exe).status().unwrap().success());
        fs::remove_file(exe).unwrap();
    }
}

#[test]
fn callers_can_require_identity_or_just_a_bound() {
    let Some(bin) = find_lean_check_bin() else {
        return;
    };
    // A consumer that needs the actual row must say so. Carry
    // identity across a field input and a field result.
    let src = UNIT
        .replace("fn checked(i,n:u32)", "fn checked(p:Row,n:u32)")
        .replace("requires i<n", "requires p.ordinal<n")
        .replace("==i", "==p.ordinal")
        .replace("ordinal:i)", "ordinal:p.ordinal)")
        .replace("checked(i:,n:", "checked(p:Row(ordinal:i),n:")
        .replace(
            "fn load(at:Row, data:Slice[u32])",
            "fn load(at:Row, data:Slice[u32],i:u32)",
        )
        .replace("  return data[", "  requires at.ordinal==i\n  return data[")
        .replace("),data:)", "),data:,i:)");
    let no_identity = src
        .replace("  ensures result.ordinal==p.ordinal\n", "")
        .replace("return Row(ordinal:p.ordinal)", "return Row(ordinal:0)");
    let no_bound = src.replace("  ensures result.ordinal<n\n", "");
    let path = scratch("identity").with_extension("lsrw");
    for (s, pass) in [(src, true), (no_identity, false), (no_bound, true)] {
        let mut m = module(&s);
        let checked = CheckedModule::check(&mut m, &bin, &path, "ir", "spec").unwrap();
        assert_eq!(
            checked.mask().approved_sites,
            if pass { 3 } else { 2 },
            "{s}"
        );
    }
    fs::remove_file(path).unwrap();
}

#[test]
fn second_coordinate_is_not_the_first() {
    let Some(bin) = find_lean_check_bin() else {
        return;
    };
    let src = "record Pair:
  first:u32
  second:u32
record Row:
  ordinal:u32
fn select(p:Pair,n:u32)->Row:
  facets no_gc, fuel
  requires p.second<n
  ensures result.ordinal==p.second
  ensures result.ordinal<n
  return Row(ordinal:p.second)
fn consume(r:Row,data:Slice[u32],i:u32)->u32:
  facets no_gc, fuel
  requires r.ordinal==i
  requires r.ordinal<data.len
  return data[r.ordinal]
fn forward(p:Pair,data:Slice[u32])->u32:
  facets no_gc, fuel
  requires p.second<data.len
  return consume(r:select(p:,n:data.len),data:,i:p.second)
pub fn direct(data:Slice[u32],i:u32)->u32:
  facets no_gc, fuel
  if i>=data.len: return 0
  return consume(r:select(p:Pair(first:0,second:i),n:data.len),data:,i:)
";
    let bound = src.replace("  ensures result.ordinal==p.second\n", "");
    let path = scratch("second").with_extension("lsrw");
    for (s, remaining) in [
        (src.to_owned(), 0),
        (src.replace("i:p.second)", "i:p.first)"), 1),
        (src.replace("first:0,second:i", "first:i,second:0"), 1),
        (bound.clone(), 2),
        (bound.replace("  requires r.ordinal==i\n", ""), 0),
    ] {
        let mut m = module(&s);
        let checked = CheckedModule::check(&mut m, &bin, &path, "ir", "spec").unwrap();
        let mask = checked.mask();
        assert_eq!(mask.total_sites, 5);
        assert_eq!(mask.total_sites - mask.approved_sites, remaining, "{s}");
    }
    fs::remove_file(path).unwrap();
}
