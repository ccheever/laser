//! @ref LLP 0043.043.000#explicit-root — the loan survives the call.
//! @ref LLP 0043.043.000#length-evidence — no unchecked length promise.
use super::{LASER, Trial};

#[test]
fn beam_project_checks_both_definition_and_consumer() {
    let t = Trial::new("beam-project");
    let pick = "fn pick(in a: Slice[u8], project in b: Slice[u8]) -> Slice[u8] { return b }\n";
    t.write("m.lsr", &pick.replace("return b", "return a"));
    let msg = t.run(LASER, &["check", "m.lsr"], false);
    assert!(msg.contains("LSR1002"), "{msg}");
    for body in [
        "let y=pick(a:x,b:x)\nx.set(0,5)\nreturn y.at(0)",
        "with y=pick(a:x,b:x) { x.set(0,5)\nreturn y.at(0) }",
    ] {
        let code = format!("{pick}fn get(inout x:MutSlice[u8])->u8 {{\n{body}\n}}\n");
        t.write("m.lsr", &code.replace("x.set(0,5)", ""));
        t.run(LASER, &["check", "m.lsr"], true);
        t.write("m.lsr", &code);
        let msg = t.run(LASER, &["check", "m.lsr"], false);
        assert!(msg.contains("LSR1003"), "{msg}");
    }
}

#[test]
fn beam_with_resolves_labels_executes_and_releases_its_temporary() {
    let t = Trial::new("beam-with");
    let code = r#"fn pick(in a: Slice[u8], project in b: Slice[u8]) -> Slice[u8] { return b }
fn id(project in a: Slice[u8]) -> Slice[u8] { return a }
fn get(inout x: MutSlice[u8]) -> u8 {
  with y=id(a:id(a:x)) { let n=y.at(0) }
  let other=b"abc"
  with v=pick(a:id(x),b:other) { x.set(0,v.at(0)) }
  x.set(0,5)
  return x.at(0)
}
pub fn test_with() -> bool {
  let x=b"abc"
  let z=b"xyz"
  with y=pick(a:x,b:z) { return y.at(0)==120 }
  return false
}
"#;
    t.write("m.lsr", code);
    t.run(LASER, &["test", "m.lsr"], true);
    wasm_bool(&t, "m.lsr", "laser_test_with");
    for (bad, why) in [
        (code.replace("a:x,b:z", "b:x,a:z"), "LSR0109"),
        (code.replace("a:x,b:z", "a:x"), "LSR0106"),
        (
            code.replace("let n=y.at(0)", "let n=y.at(0)\nx.set(0,5)"),
            "LSR1003",
        ),
        (code.replace("a:x,b:z", "a:x,b:b\"abc\""), "LSR1002"),
    ] {
        t.write("m.lsr", &bad);
        let msg = t.run(LASER, &["check", "m.lsr"], false);
        assert!(msg.contains(why), "{msg}");
    }
}

#[test]
fn only_the_declared_input_can_escape_on_any_path() {
    let t = Trial::new("view-origin");
    let head = "fn pick(a,b:Slice[u8])->Slice[u8] from b:\n";
    for bad in [
        "  return a\n",
        "  return b\"rom\"\n",
        "  if a.len>0: return a.take(1)\n  return b\n",
        "  for i in 0..<a.len:\n    return a.tail(i)\n  return b\n",
        "  var x:FixedArray[u8,2]=fixed_new()\n  return x.as_slice()\n",
        "  let x=a.tail(0)\n  return x\n",
        "  if a.len==1: return b\n",
    ] {
        t.write("m.lsrk", &format!("{head}{bad}"));
        let log = t.run(LASER, &["check", "m.lsrk"], false);
        assert!(log.contains("LSR1002"), "{bad} {log}");
    }
    let ok = format!("{head}  return b\n");
    for code in [
        format!("pub {ok}"),
        format!("@export_abi\n{ok}"),
        ok.replace("from b", "from missing"),
        ok.replace("a,b:", "a:Slice[u8],edit b:"),
        ok.replace("from b", "from a")
            .replace("a,b:", "a:Slice[u32],b:"),
    ] {
        t.write("m.lsrk", &code);
        t.run(LASER, &["check", "m.lsrk"], false);
    }
}

const LOCAL: &str = r#"fn pick(a,b:Slice[u32])->Slice[u32] from b:
  if a.len==0: return b
  return b.tail(0)

fn pass(x:Slice[u32])->Slice[u32] from x:
  let y=pick(a:x,b:x)
  return y

fn change(edit x:Slice[u32])->u32:
  x[0]=8
  return 1

fn read_at(x:Slice[u32],i:u32)->u32:
  return x[i]

@export_abi
pub fn test_views()->bool:
  var x:FixedArray[u32,4]=fixed_new()
  var y:FixedArray[u32,4]=fixed_new()
  x[2]=21
  let v=pick(a:y.as_slice(),b:x.as_slice().tail(1))
  y[0]=1
  let alias=v
  let w=pass(alias).tail(1)
  let a=w[0]
  x[0]=2
  return a==21 and x[0]==2 and y[0]==1
"#;

#[test]
fn actual_root_survives_alias_chain_until_last_use() {
    let t = Trial::new("view-chain");
    for text in [
        LOCAL.replace("  let a=w", "  x[0]=3\n  let a=w"),
        LOCAL.replace("  let a=w", "  if y[0]==1: x[0]=3\n  let a=w"),
        LOCAL.replace(
            "  x[2]=21",
            "  let c=read_at(pass(x.as_slice()),change(edit x:x.as_mut_slice()))\n  x[2]=21",
        ),
        LOCAL
            .replace("a:y.as_slice()", "a:x.as_slice()")
            .replace("  y[0]=1", "  x[0]=1"),
        LOCAL.replace(
            "  let a=w",
            "  let c=change(edit x:x.as_mut_slice())\n  let a=w",
        ),
    ] {
        t.write("m.lsrk", &text);
        let msg = t.run(LASER, &["check", "m.lsrk"], false);
        assert!(msg.contains("LSR1003"), "{msg}");
    }
    t.write(
        "m.lsrk",
        &LOCAL.replace("  x[2]=21", "  pass(x.as_slice())\n  x[2]=21"),
    );
    let msg = t.run(LASER, &["check", "m.lsrk"], false);
    assert!(msg.contains("must return unit"), "{msg}");
    // Changing both the declared and actual root leaves the signature
    // types unchanged, but makes the existing write to y conflict.
    t.write("m.lsrk", LOCAL);
    let build = [
        "build",
        "m.lsrk",
        "--release",
        "--lean",
        "--static-lib",
        "lib.a",
    ];
    t.run(LASER, &build, true);
    t.run(LASER, &build, true);
    t.write("m.lsrk", &LOCAL.replace("from b:", "from a:"));
    let wrong = t.run(LASER, &build, false);
    assert!(wrong.contains("LSR1002"), "{wrong}");
    let switched = LOCAL
        .replace("from b:", "from a:")
        .replace("return b", "return a");
    t.write("m.lsrk", &switched);
    let log = t.run(LASER, &build, false);
    assert!(log.contains("LSR1003"), "{log}");
    t.write("m.lsrk", LOCAL);
    t.run(LASER, &["test", "m.lsrk"], true);
    wasm_bool(&t, "m.lsrk", "laser_test_views");
}

fn wasm_bool(t: &Trial, source: &str, name: &str) {
    t.run(
        LASER,
        &[
            "build",
            source,
            "--lean",
            "--release",
            "--target=wasm32",
            "-o",
            "m.wasm",
        ],
        true,
    );
    t.write("run.cjs",r#"
const e=new WebAssembly.Instance(new WebAssembly.Module(require("fs").readFileSync("m.wasm"))).exports
const out=e.memory.grow(1)*65536
require("assert").equal(e[process.argv[2]](out),0)
require("assert").equal(new Uint8Array(e.memory.buffer)[out],1)
"#);
    t.run("node", &["run.cjs", name], true);
}

const PAIR: &str = r#"const TABLE:Slice[u8]=b"abcd"
fn pair(data:Slice[u8], off:u32)->Slice[u8] from data:
  requires data.len>=2
  requires off<=data.len-2
  ensures result.len==2
  return data.tail(off).take(2)

pub fn probe()->u32:
  certify bounds_eliminated
  let got=pair(TABLE,1)
  return as_u32(got[0])+%as_u32(got[1])
"#;

#[test]
fn actual_return_lengths_drive_call_checks_and_replay() {
    use laser_pilot::{ExecOutcome, PilotState, Val};
    let t = Trial::new("length-proof");
    t.write("m.lsrk", PAIR);
    let log = t.run(LASER, &["verify", "m.lsrk", "--explain"], true);
    assert!(log.contains("5/5 sites Lean-certified"), "{log}");
    let beam = laser_syntax::compact::lower(PAIR).unwrap();
    let m = laser_ir::elaborate_k("m", &beam, &[], None).0;
    assert!(!m.has_errors());
    let sched = laser_verify::build_module_trace_schedules(&m);
    let (witness, _, _) = laser_verify::build_module_lsrw_with_diags(&m, "view", "pair");
    let (result, trace, _) =
        PilotState::new(&m, 1000).eval_fn_with_schedule("probe", &mut [], sched);
    assert_eq!(result, ExecOutcome::Return(Val::Int(197)));
    t.write("m.lsrw", &witness);
    t.write("trace", &trace);
    let bin = laser_verify::find_lean_check_bin()
        .unwrap()
        .canonicalize()
        .unwrap();
    let msg = t.run(
        bin.to_str().unwrap(),
        &["m.lsrw", "--eval-trace", "trace", "1"],
        true,
    );
    assert_eq!(msg.trim(), "OK 197");
    let build = [
        "build",
        "m.lsrk",
        "--lean",
        "--release",
        "--static-lib",
        "lib.a",
        "--json",
    ];
    t.run(LASER, &build, true);
    let warm = t.run(LASER, &build, true);
    assert!(warm.contains(r#""cache_hit":true"#), "{warm}");
    for bad in [
        PAIR.replace(
            "  return data.tail",
            "  if off==1: return data.take(1)\n  return data.tail",
        ),
        PAIR.replace("  ensures result.len==2\n", ""),
        PAIR.replace("  return data.tail(off).take(2)", "  return TABLE"),
    ] {
        t.write("m.lsrk", &bad);
        let msg = t.run(LASER, &build, false);
        assert!(
            msg.contains("bounds_eliminated") || msg.contains("LSR1002"),
            "{msg}"
        );
    }
}

// @ref LLP 0049.015.001#independent-bounds — the same two bytes
// must fit whether the caller names the suffix or passes it on.
#[test]
fn inline_window_keeps_both_bounds_across_calls() {
    use laser_verify::{build_module_lsrw_with_diags, find_lean_check_bin, run_lean_check};
    let t = Trial::new("window-bounds");
    let code = WINDOWS;
    let beam = laser_syntax::compact::lower(code).unwrap();
    let m = laser_ir::elaborate_k("windows", &beam, &[], None).0;
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    let (witness, total, table) = build_module_lsrw_with_diags(&m, "window", "bounds");
    t.write("bounds.lsrw", &witness);
    let checker = find_lean_check_bin().unwrap();
    let mask = run_lean_check(&checker, &t.0.join("bounds.lsrw"), total, None).unwrap();
    assert!(mask.fn_masks.iter().all(|f| f.cutpoints_ok));
    // Each of pass_on and changed calls offset as well as first.
    // Both producer calls must pass. Only the changed consumer fails.
    assert_eq!(
        (mask.total_sites, mask.approved_sites),
        (24, 21),
        "{mask:?}"
    );
    assert_eq!(table.sites.len(), 24);
    let callee_id = |name: &str| m.functions.iter().find(|f| f.name == name).unwrap().id.0;
    for (name, callee, expected) in [
        ("direct", None, true),
        ("named", None, true),
        ("wider", None, false),
        ("shorter", None, false),
        ("pass_on", Some("offset"), true),
        ("pass_on", Some("first"), true),
        ("changed", Some("offset"), true),
        ("changed", Some("first"), false),
    ] {
        let kind = if callee.is_some() {
            "call_requires"
        } else {
            "slice_take"
        };
        let target = callee.map(callee_id);
        let mut sites = table
            .sites
            .values()
            .filter(|s| s.fn_name == name && s.site_kind == kind && s.callee == target);
        let site = sites
            .next()
            .unwrap_or_else(|| panic!("{name} {kind} {callee:?}"));
        assert!(sites.next().is_none());
        if !expected {
            let (base, off) = match name {
                "shorter" => (511, "__t0 <= 510"),
                "wider" => (512, "__t0 <= 511"),
                "changed" => (512, "off <= 511"),
                _ => unreachable!(),
            };
            assert!(
                site.detail.contains(&format!("table.len >= {base}")),
                "{site:?}"
            );
            assert!(site.detail.contains(off), "{site:?}");
        }
        let row = mask
            .fn_masks
            .iter()
            .find(|r| r.fn_id == site.fn_id)
            .unwrap();
        assert_eq!(
            row.approved_sites.contains(&site.site_id),
            expected,
            "{name}"
        );
    }
}

const WINDOWS: &str = r#"fn offset(wire:u8)->u32:
  facets no_gc, fuel
  certify no_alloc
  ensures result<=510
  let idx=as_u32(wire)<<1
  if idx>510: return 0
  return idx

fn loose(wire:u8)->u32:
  facets no_gc, fuel
  certify no_alloc
  ensures result<=511
  return offset(wire)

fn first(data:Slice[u8])->u32:
  facets no_gc, fuel
  certify no_alloc
  requires data.len>=2
  return data.read_u16_le(0)

@export_abi
pub fn direct(table:Slice[u8],wire:u8)->u32:
  facets no_gc, fuel
  certify no_alloc
  requires table.len>=512
  let row=table.tail(offset(wire)).take(2)
  return row.read_u16_le(0)

@export_abi
pub fn named(table:Slice[u8],wire:u8)->u32:
  facets no_gc, fuel
  certify no_alloc
  requires table.len>=512
  let off=offset(wire)
  let rest=table.tail(off)
  let row=rest.take(2)
  return row.read_u16_le(0)

@export_abi
pub fn wider(table:Slice[u8],wire:u8)->u32:
  facets no_gc, fuel
  certify no_alloc
  requires table.len>=512
  let row=table.tail(loose(wire)).take(2)
  return row.read_u16_le(0)

@export_abi
pub fn shorter(table:Slice[u8],wire:u8)->u32:
  facets no_gc, fuel
  certify no_alloc
  requires table.len>=511
  let row=table.tail(offset(wire)).take(2)
  return row.read_u16_le(0)

@export_abi
pub fn pass_on(table:Slice[u8],wire:u8)->u32:
  facets no_gc, fuel
  certify no_alloc
  requires table.len>=512
  return first(table.tail(offset(wire)))

@export_abi
pub fn changed(table:Slice[u8],wire:u8)->u32:
  facets no_gc, fuel
  certify no_alloc
  requires table.len>=512
  var off=offset(wire)
  off=511
  return first(table.tail(off))
"#;

#[test]
fn short_window_and_reassigned_offset_still_trap_in_native_calls() {
    let t = Trial::new("window-guards");
    t.write("windows.lsrk", WINDOWS);
    t.write(
        "guard.c",
        r#"#include "windows.h"
#include <assert.h>
int main(void) {
    uint8_t data[513] = {0};
    data[510] = 7;
    data[511] = 2;
    data[512] = 9;
    LaserSliceU8 whole = { data, 512 };
    LaserSliceU8 small = { data, 511 };
    LaserSliceU8 large = { data, 513 };
    uint32_t word = 0;
    assert(laser_direct(whole,255,&word)==LASER_OK && word==519);
    assert(laser_named(whole,255,&word)==LASER_OK && word==519);
    assert(laser_pass_on(whole,255,&word)==LASER_OK && word==519);
    assert(laser_wider(whole,255,&word)==LASER_OK && word==519);
    assert(laser_shorter(whole,255,&word)==LASER_OK && word==519);
    assert(laser_shorter(small,255,&word)==LASER_TRAP_BOUNDS);
    assert(laser_changed(large,255,&word)==LASER_OK && word==2306);
    assert(laser_changed(whole,255,&word)==LASER_TRAP_CONTRACT);
    return 0;
}
"#,
    );
    for forced in [false, true] {
        let mut args = vec![
            "build",
            "windows.lsrk",
            "--release",
            "--lean",
            "--emit-abi",
            ".",
            "--static-lib",
            "lib.a",
            "--json",
        ];
        if forced {
            args.push("--force-all-checks");
        }
        let log = t.run(LASER, &args, true);
        assert!(log.contains(r#""lean_approved":21"#), "{log}");
        if forced {
            assert!(log.contains(r#""checks_elided":0"#), "{log}");
        }
        t.run(
            "clang",
            &["-std=c11", "-O3", "guard.c", "lib.a", "-o", "probe"],
            true,
        );
        t.run("./probe", &[], true);
    }
}
