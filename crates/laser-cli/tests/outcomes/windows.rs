//! @ref LLP 0041.005#checked-windows — cross-check contents, status, and loan duration.
use super::{LASER, Trial};

const WINDOW: &str = r#"@export_abi
pub fn compare(a, b: Slice[u8], p: u32) -> bool:
  facets no_gc
  certify no_alloc
  return a.eq_at(p,b)

@export_abi
pub fn empty(a: Slice[u8], p: u32) -> bool:
  facets no_gc
  certify no_alloc
  return a.eq_at(p,b"")

@export_abi
pub fn test_compare() -> bool:
  let a=b"xyz"
  if not a.eq_at(a.len,b""): return false
  if not a.eq_at(3,a.tail(3)): return false
  if not a.eq_at(1,a.tail(1)): return false
  if not a.eq_at(0,a): return false
  if a.eq_at(0,a.tail(1)): return false
  if false and a.eq_at(4294967295,a): return false
  var buf: FixedArray[u8,4]=fixed_new()
  buf[2]=255
  if not buf.eq_at(0,buf.as_slice()): return false
  if buf.eq_at(1,buf.as_slice().take(2)): return false
  buf[2]=0
  return buf.eq_at(1,buf.as_slice().take(2))
"#;

#[test]
fn compare_real_contents_and_reject_a_same_length_mutation() {
    let t = Trial::new("windows");
    t.write("window.lsrk", WINDOW);
    let run = || ["test", "window.lsrk", "--json"];
    let good = t.run(LASER, &run(), true);
    for arm in ["native-o3", "native-asan-ubsan", "pilot"] {
        assert!(good.contains(arm), "{good}");
    }
    t.write("window.lsrk", &WINDOW.replace("buf[2]=0", "buf[2]=1"));
    assert!(t.run(LASER, &run(), false).contains("\"failed\":1"));
}

#[test]
fn native_windows_preserve_failure_and_never_dereference_an_empty_view() {
    let t = Trial::new("boundary");
    t.build(WINDOW, true);
    let hit = t.build(WINDOW, true);
    assert!(hit.contains("\"cache_hit\":true"), "{hit}");
    t.write(
        "compare.c",
        r#"#include <assert.h>
#include <stddef.h>
#include "decision.h"
int main(void) {
    uint8_t x[257], y[256];
    for (unsigned i=0;i<256;i++) x[i+1]=y[i]=(uint8_t)i;
    LaserSliceU8 a={x,257}, b={y,256}, nil={NULL,0};
    bool v=false;
    assert(!laser_compare(nil,nil,0,&v) && v);
    assert(!laser_empty(nil,0,&v) && v);
    assert(!laser_compare(a,nil,257,&v) && v);
    assert(!laser_empty(a,257,&v) && v);
    assert(!laser_compare(a,b,1,&v) && v);
    for (unsigned i=0;i<256;i++){
        y[i]^=1;
        assert(!laser_compare(a,b,1,&v) && !v);
        y[i]^=1;
    }
    v=true;
    assert(laser_empty(a,258,&v)==LASER_TRAP_BOUNDS && v);
    assert(laser_compare(a,b,2,&v)==LASER_TRAP_BOUNDS && v);
    assert(laser_compare(a,nil,UINT32_MAX,&v)==LASER_TRAP_BOUNDS && v);
    assert(laser_empty(a,UINT32_MAX,&v)==LASER_TRAP_BOUNDS && v);
    return 0;
}
"#,
    );
    t.run(
        "cc",
        &["-O3", "compare.c", "libdecision.a", "-o", "compare"],
        true,
    );
    t.run("./compare", &[], true);
    t.run(
        LASER,
        &[
            "build",
            "decision.lsrk",
            "--release",
            "--lean",
            "--force-all-checks",
            "--emit-abi",
            ".",
        ],
        true,
    );
    t.run(
        "cc",
        &[
            "-O1",
            "-fsanitize=address,undefined",
            "-fno-sanitize-recover=all",
            "compare.c",
            "decision.c",
            "-o",
            "compare",
        ],
        true,
    );
    t.run("./compare", &[], true);
}

// @ref LLP 0043.031.002#correcting-a-displaced-proof — do not pay for
// an enclosing byte comparison with a proof inside its body.
#[test]
fn guarded_byte_windows_keep_their_own_bounds_and_leave_room_for_an_index() {
    let t = Trial::new("byte-guard");
    let verify = |body: &str, pass| {
        t.write("x.lsrk", &format!(
            "pub fn f(s, b: Slice[u8], i: u32) -> bool:\n  facets no_gc\n  certify no_trap, bounds_eliminated\n  {body}\n"
        ));
        let json = t.run(LASER, &["verify", "x.lsrk", "--lean", "--json"], pass);
        if !pass {
            assert!(json.contains("bounds_check") && json.contains("failed certify no_trap"), "{json}");
        }
        json
    };
    verify(r#"return s.len==4 and s.eq_at(0,b"word")"#, true);
    verify(r#"return s.len==3 and s.eq_at(0,b"word")"#, false);
    verify(r#"return b.len==4 and s.eq_at(0,b"word")"#, false);
    verify("return i<=s.len and b.len<=s.len-i and s.eq_at(i,b)", true);
    verify("return i<=s.len and s.eq_at(i,b)", false);
    verify("return b.len<=s.len and s.eq_at(i,b)", false);
    verify("if s.len<4 or not s.eq_at(0,b\"word\"): return false\n  return true", true);
    for n in [31, 32, 33] {
        let chain = "b.len>=1 and ".repeat(n);
        for needle in ["", "word"] {
            let body = format!(
                "if s.len==4 and s.eq_at(0,b\"{needle}\"):\n    return {chain}b[0]==0\n  return false"
            );
            let result = verify(&body, n <= 32);
            if n == 33 {
                assert!(result.contains(r#""lean_residuals":[{"fn":"f","loc":"line 5:"#), "{result}");
                assert!(result.contains(r#""site_id":1,"site_kind":"bounds_check""#), "{result}");
            }
        }
    }
}

#[test]
fn a_grouped_byte_guard_runs_its_offset_once_per_taken_visit() {
    let t = Trial::new("byte-visits");
    t.write("x.lsrk", r#"fn visit(edit n: u32, i: u32) -> u32:
  n+=1
  return i

pub fn test_visits() -> bool:
  facets fuel
  let s=b"aaa"
  var calls:u32=0
  var i:u32=0
  while (i<s.len and s.eq_at(visit(edit n:calls,i:),b"a")):
    i+=1
    continue
  return calls==3 and i==3
"#);
    t.run(LASER, &["test", "x.lsrk", "--json"], true);
    for (cond, code) in [
        ("false and i.eq_at(0,b\"a\")", "LSR0107"),
        ("i or s.eq_at(0,b\"a\")", "LSR0105"),
        ("s.len>0 and i and s.eq_at(0,b\"a\")", "LSR0105"),
        ("s.len>0 and s.eq_at(0,b\"a\") and i", "LSR0105"),
    ] {
        t.write("x.lsrk", &format!("pub fn f(s: Slice[u8], i:u32) -> bool:\n  return {cond}\n"));
        let json = t.run(LASER, &["check", "x.lsrk", "--json"], false);
        assert!(json.contains(code), "{json}");
    }
}

#[test]
fn an_empty_window_cannot_certify_a_read_and_temporary_loans_end_only_for_temporaries() {
    let t = Trial::new("empty");
    let check = |tail: &str, success| {
        t.write("x.lsrk",&format!("pub fn f(a: Slice[u8]) -> bool:\n\tfacets no_gc\n\tcertify no_alloc, no_trap\n\t{tail}\n"));
        t.run(LASER, &["verify", "x.lsrk", "--lean", "--json"], success)
    };
    check("return a.eq_at(a.len,b\"\")", true);
    for needle in ["b\"\"", "a.take(0)"] {
        let s = check(
            &format!("let ok=a.eq_at(0,{needle})\n\treturn a.at(0)==0"),
            false,
        );
        assert!(s.contains("failed certify no_trap"), "{s}");
    }
    for name in ["view", "__testing", "__t1"] {
        t.write(
            "x.lsrk",
            &format!(
                "pub fn f() -> bool:
\tvar buf: FixedArray[u8,2]=fixed_new()
\tlet {name}=buf.as_slice()
\tlet ok={name}.eq_at(0,{name})
\tbuf[0]=1
\treturn ok and {name}.at(0)==1
"
            ),
        );
        let s = t.run(LASER, &["check", "x.lsrk", "--json"], false);
        assert!(s.contains("LSR1003"), "{s}");
    }
}

#[test]
fn unknown_names_and_invalid_operands_must_not_disappear() {
    let t = Trial::new("closed");
    for provider in ["", "fn missing_update(edit y:u32) -> u32:\n  y+=1\n  return y\n"] {
        t.write("score.lsrk", &format!(
            "{provider}pub fn score(x:u32) -> u32:\n  var y=x\n  let _=missing_update(edit y:)\n  return y\n"
        ));
        let output = std::process::Command::new(LASER)
            .args(["lower-k", "score.lsrk"])
            .current_dir(&t.0)
            .output()
            .unwrap();
        assert_eq!(output.status.success(), !provider.is_empty(), "{output:?}");
        if provider.is_empty() {
            let err = String::from_utf8_lossy(&output.stderr);
            assert!(err.contains("LSR0102") && err.contains("missing_update"), "{err}");
            assert!(output.stdout.is_empty());
        } else {
            assert!(String::from_utf8_lossy(&output.stdout).contains("fn score"));
        }
    }
    t.build(
        "pub fn f(x: u32) -> u32:\n\tfacets no_gc\n\treturn x\n",
        true,
    );
    let unknown = "pub fn f(x: u32) -> u32:\n\tfacets no_gc\n\treturn panic_any(x)\n";
    t.build(unknown, false);
    for cmd in ["check", "verify", "test", "build"] {
        let s = t.run(LASER, &[cmd, "decision.lsrk", "--json"], false);
        assert!(
            s.contains("LSR0102") && s.contains("panic_any"),
            "{cmd}: {s}"
        );
    }
    t.run(
        LASER,
        &[
            "build",
            "decision.lsrk",
            "--target=wasm32",
            "--lean",
            "-o",
            "bad.wasm",
        ],
        false,
    );
    assert!(!t.0.join("bad.wasm").exists());
    for (body, code) in [
        ("a.eq_at(0,b)", ""),
        ("a.take(edit y: b.len).eq_at(0,b)", "LSR0106"),
        ("a.eq_at(0)", "LSR0106"),
        ("a.eq_at(0,b,0)", "LSR0106"),
        ("a.eq_at(0,1)", "LSR0105"),
        ("a.eq_at(wide,b)", "LSR0105"),
        ("a.eq_at(0,edit b: b)", "LSR0106"),
        ("a.eq_at(0,needle: b)", "LSR0106"),
        ("a.eq_at(0,unknown())", "LSR0102"),
        ("a.eq_at(0,other)", "LSR0105"),
        ("other.eq_at(0,b)", "LSR0107"),
        ("a.ctz32()", "LSR0107"),
        ("a.bogus(b)", "LSR0107"),
        ("a.at(0,unknown())==0", "LSR0106"),
        ("a.eq_at(0,b.take(0,unknown()))", "LSR0106"),
    ] {
        t.write(
            "x.lsrk",
            &format!(
                "pub fn f(a,b: Slice[u8],wide: u64,other: Slice[u32]) -> bool:\n\treturn {body}\n"
            ),
        );
        let log = t.run(LASER, &["check", "x.lsrk", "--json"], code.is_empty());
        assert!(log.contains(code), "{body} {log}");
    }
}

const ORDER: &str = r#"const ROM: Slice[u8]=b"xy"

fn advance(edit p: u32) -> u32:
  p+=1
  return 0

fn set_byte(edit buf: FixedArray[u8,2]) -> u32:
  buf[0]=120
  return 0

fn edited(edit a: Slice[u8],edit b: Slice[u8]) -> bool:
  a[0]=120
  b[0]=120
  return a.eq_at(0,b) and b.eq_at(0,a)

@export_abi
pub fn offset_first(p: u32,zero: u32) -> bool:
  let a=ROM
  return a.eq_at(p+1,a.tail(1/zero))

@export_abi
pub fn needle_first(p: u32,zero: u32) -> bool:
  let a=ROM
  return a.eq_at(p,a.tail(1/zero))

@export_abi
pub fn test_order() -> bool:
  let a=ROM
  var p: u32=0
  if not a.eq_at(p,a.tail(advance(edit p:))): return false
  if p!=1: return false
  if p==0 and a.eq_at(advance(edit p:),b"xy"): return false
  if p!=1 or not a.eq_at(advance(edit p:),b"xy"): return false
  if p!=2: return false
  var buf: FixedArray[u8,2]=fixed_new()
  buf[1]=121
  if not buf.eq_at(0,a.tail(set_byte(edit buf:))): return false
  if not buf.eq_at(0,b"xy"): return false
  if not buf.as_slice().take(2).eq_at(0,b"xy"): return false
  buf[0]=0
  var alt: FixedArray[u8,2]=fixed_new()
  alt[1]=121
  if not edited(edit a:buf.as_mut_slice(),edit b:alt.as_mut_slice()): return false
  if not ROM.eq_at(0,buf.as_mut_slice()): return false
  if not buf.as_mut_slice().eq_at(0,ROM): return false
  buf[0]=0
  return not ROM.eq_at(0,buf.as_slice())
"#;

fn module(src: &str) -> laser_ir::IrModule {
    let beam = laser_syntax::compact::lower(src).unwrap();
    let m = laser_ir::elaborate_k("windows", &beam, &[], None).0;
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    m
}

#[test]
fn evaluation_order_and_first_failure_agree() {
    use laser_pilot::{ExecOutcome::Trap, PilotState, PilotTrap, Val};
    let t = Trial::new("order");
    let src = format!("{WINDOW}\n{ORDER}");
    let m = module(&src);
    let mut pilot = PilotState::new(&m, 10000);
    let args = || [Val::Int(u32::MAX.into()), Val::Int(0)];
    assert!(matches!(
        pilot.eval_fn("offset_first", &mut args()),
        Trap(PilotTrap::Overflow { .. })
    ));
    assert_eq!(
        pilot.eval_fn("needle_first", &mut args()),
        Trap(PilotTrap::DivByZero)
    );
    let mut failed_site = |p, operation: &str| {
        let args = &mut [Val::Bytes(vec![0]), Val::Bytes(vec![1]), Val::Int(p)];
        let Trap(PilotTrap::Bounds { detail }) = pilot.eval_fn("compare", args) else {
            panic!()
        };
        assert!(detail.contains(operation), "{detail}");
        pilot.last_trap_site().unwrap()
    };
    assert_ne!(failed_site(2, "tail"), failed_site(1, "take"));
    t.build(&src, true);
    t.run(LASER, &["test", "decision.lsrk", "--json"], true);
    t.write(
        "order.c",
        r#"#include "decision.h"
#include <assert.h>
int main(void) {
    bool v=true;
    assert(laser_offset_first(UINT32_MAX,0,&v)==LASER_TRAP_OVERFLOW);
    assert(laser_needle_first(UINT32_MAX,0,&v)==LASER_TRAP_DIVZERO);
    assert(!laser_test_order(&v) && v);
}
"#,
    );
    t.run(
        "cc",
        &["-O3", "order.c", "libdecision.a", "-o", "order"],
        true,
    );
    t.run("./order", &[], true);
    t.run(
        LASER,
        &[
            "build",
            "decision.lsrk",
            "--target=wasm32",
            "--lean",
            "--release",
            "-o",
            "check.wasm",
        ],
        true,
    );
    t.write(
        "run.cjs",
        r#"const assert = require("node:assert/strict");
const m = new WebAssembly.Module(require("node:fs").readFileSync("check.wasm"));
assert.deepEqual(WebAssembly.Module.imports(m), []);
const k = new WebAssembly.Instance(m).exports;
const p = k.memory.grow(1)*65536;
const bytes = new Uint8Array(k.memory.buffer, p);
const words = new Uint32Array(k.memory.buffer, p, 6);
words.set([p+25,3,p+26,2,0,0]);
bytes.set([0,255,1],25);
const out = p+32;
assert.equal(k.laser_compare(p,p+8,1,out),0);
assert.equal(bytes[32],1);
assert.equal(k.laser_compare(p,p+8,0,out),0);
assert.equal(bytes[32],0);
assert.equal(k.laser_compare(p,p+8,2,out),1);
assert.equal(k.laser_compare(p,p+16,3,out),0);
assert.equal(bytes[32],1);
assert.equal(k.laser_empty(p,3,out),0);
assert.equal(bytes[32],1);
assert.equal(k.laser_empty(p,4,out),1);
assert.equal(k.laser_empty(p+16,0,out),0);
assert.equal(k.laser_offset_first(-1,0,out),2);
assert.equal(k.laser_needle_first(-1,0,out),3);
bytes[32]=0;
assert.equal(k.laser_test_order(out),0);
assert.equal(bytes[32],1);
"#,
    );
    t.run("node", &["run.cjs"], true);
}

#[test]
fn sibling_loans_survive_temporary_chains_in_either_order() {
    let t = Trial::new("sibling");
    for expr in [
        "s.eq_at(0,buf.as_slice().tail(0))",
        "buf.as_slice().take(2).eq_at(0,s)",
        "s.tail(0).eq_at(0,s.take(2))",
        "buf.as_slice().tail(0).eq_at(0,b\"xy\")",
        "s.eq_at(0,buf.as_mut_slice())",
    ] {
        let src = format!(
            "pub fn f() -> bool:
  var buf: FixedArray[u8,2]=fixed_new()
  let s=buf.as_slice()
  let ok={expr}
  buf[0]=1
  return ok and s[0]==1
"
        );
        t.write("f.lsrk", &src);
        let s = t.run(LASER, &["check", "f.lsrk", "--json"], false);
        assert!(s.contains("LSR1003") && s.contains("buf"), "{expr} {s}");
    }
    for expr in [
        "buf.eq_at(0,buf.as_mut_slice())",
        "buf.as_slice().eq_at(0,a.tail(set_byte(edit buf:)))",
    ] {
        t.write("f.lsrk",&format!("{ORDER}\npub fn f() -> bool:\n  let a=ROM\n  var buf: FixedArray[u8,2]=fixed_new()\n  return {expr}\n"));
        let s = t.run(LASER, &["check", "f.lsrk", "--json"], false);
        assert!(s.contains("LSR1003"), "{expr} {s}");
    }
}

#[test]
fn spilled_windows_cannot_prove_a_different_read() {
    let t = Trial::new("spill");
    // @ref LLP 0043.002#revision — use every alias so this still
    // forces a spill when unused descriptor copies consume no slots.
    let aliases = (0..35)
        .map(|i| format!("  let y{i}=x\n  let keep{i}=y{i}\n"))
        .collect::<String>();
    for needle in ["b\"\"", "b\"x\"", "b"] {
        let src = format!(
            "pub fn f(x,a,b: Slice[u8]) -> bool:
  facets no_gc
  certify no_trap
{aliases}  let z=a.tail(0)
  let ok=z.eq_at(0,{needle})
  return x.at(0)==0
"
        );
        let unused = src
            .lines()
            .filter(|line| !line.contains("let keep"))
            .collect::<Vec<_>>()
            .join("\n");
        t.write("spill.lsrk", &unused);
        let live = t.run(LASER, &["verify", "spill.lsrk", "--lean", "--json"], false);
        assert!(
            live.contains("\"site_id\":2,\"site_kind\":\"bounds_check\""),
            "{live}"
        );
        t.write("spill.lsrk", &src);
        let r = t.run(LASER, &["verify", "spill.lsrk", "--lean", "--json"], false);
        assert!(
            r.contains("LEAN_CONSERVATIVE_OP")
                && r.contains("\"lean_approved_sites\":1")
                && r.contains("\"lean_total_sites\":3"),
            "{r}"
        );
        assert!(
            r.contains("\"site_id\":2,\"site_kind\":\"bounds_check\""),
            "{r}"
        );
    }
}

#[test]
fn reject_unresolved_calls_in_modules_and_missing_backend_handlers() {
    use laser_pilot::{ExecOutcome, PilotState, PilotTrap, Val};
    let t = Trial::new("imports");
    t.write(
        "app.lsrk",
        "from \"lib.lsrk\" import inc\npub fn run(x: u32) -> u32:\n  return inc(x)\n",
    );
    for value in ["x+1", "absent(x)"] {
        t.write(
            "lib.lsrk",
            &format!("pub fn inc(x: u32) -> u32:\n  facets no_gc\n  return {value}\n"),
        );
        let valid = value == "x+1";
        let graph = laser_ir::load_program_from_disk(&t.0.join("app.lsrk")).unwrap();
        assert!(graph.modules.iter().all(|m| m.closed_calls));
        for args in [
            &["check", "app.lsrk", "--json"][..],
            &["check", ".", "--k-modules", "--json"],
            &["lower-k", "app.lsrk"],
        ] {
            let s = t.run(LASER, args, valid);
            if !valid {
                assert!(s.contains("LSR0102") && s.contains("absent"), "{s}");
            }
        }
    }
    let s = t.run(
        LASER,
        &["build", "app.lsrk", "--lean", "--emit-abi", "out"],
        false,
    );
    assert!(
        s.contains("absent") && !t.0.join("out/app.c").exists(),
        "{s}"
    );
    let src = "pub fn f(x: u32) -> u32:\n  return ctz32(x)\n";
    let mut m = module(src);
    let laser_ir::IrStmt::BuiltinCall { name, .. } = &mut m.functions[0].body[0] else {
        panic!()
    };
    *name = "no_handler".into();
    assert!(
        matches!(PilotState::new(&m,100).eval_fn("f",&mut [Val::Int(2)]),
        ExecOutcome::Trap(PilotTrap::Unsupported(s)) if s.contains("no_handler"))
    );
    assert!(
        matches!(laser_emit_c::try_emit_module(&m,Default::default()),Err(s) if s.contains("no_handler"))
    );
    assert!(
        matches!(laser_emit_c::emit_c_source_only(&m,Default::default()),Err(s) if s.contains("no_handler"))
    );
    assert!(
        laser_syntax::compact::lower(&src.replace("ctz32(x)", "$equal_bytes(x,x)"))
            .unwrap_err()
            .to_string()
            .contains("unexpected token")
    );
    let graph = laser_ir::elaborate_program(&std::collections::BTreeMap::from([
        ("defs".into(), "pub const N: u32 = 1\n".into()),
        (
            "app".into(),
            r#"use defs.{N}

pub fn send(move f: FrameBuffer[u64]) -> SharedBytes {
  return publish(move f, N)
}
pub fn lease(inout vm: IbexRealm, move raw: Own[ByteBuf], inout alloc: AllocCap) -> HostArenaLease {
  return lease_arena(inout vm, move raw, inout alloc)
}
"#
            .into(),
        ),
    ]));
    assert!(
        !graph.has_errors() && graph.modules.iter().all(|m| !m.closed_calls),
        "{graph:?}"
    );
}

#[test]
fn guarded_windows_keep_every_unproved_check() {
    let t = Trial::new("guard");
    let guarded = "@export_abi
pub fn fits(a,b: Slice[u8],p: u32) -> bool:
  facets no_gc
  certify no_alloc
  if p>a.len: return false
  if b.len>a.len-p: return false
  return a.eq_at(p,b)
";
    let report = t.build(guarded, true);
    assert!(report.contains("\"checks_emitted\":1"), "{report}");
    let certified = guarded.replace("no_alloc", "no_alloc, no_trap");
    t.write("fits.lsrk", &certified);
    let r = t.run(LASER, &["verify", "fits.lsrk", "--lean", "--json"], false);
    assert!(
        r.contains("slice_take") && r.contains("failed certify no_trap"),
        "{r}"
    );
    let zero = certified
        .replace("p>a.len", "0>a.len")
        .replace("a.len-p", "a.len")
        .replace("eq_at(p", "eq_at(0");
    t.write("fits.lsrk", &zero);
    t.run(LASER, &["verify", "fits.lsrk", "--lean", "--json"], true);
}
