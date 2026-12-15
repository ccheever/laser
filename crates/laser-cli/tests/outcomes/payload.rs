//! @ref LLP 0043.012#second-revision — trace the selected binding on every visit.
use super::{LASER, Trial};
use laser_pilot::{ExecOutcome, PilotState, PilotTrap, Val};
use std::fs;

const QUEUE: &str = r#"
sum Event:
  Quit
  Send(raw:i32)
  Wait(ticks:i32)

sum Count:
  One(value:i32)

fn bump(edit x:i32) -> i32:
  x=x+1
  return x

fn read(e:Event) -> i32:
  match e:
    Event.Quit: return 0
    Event.Send(raw): return raw
    Event.Wait(raw):
      match Count.One(raw):
        Count.One(v): return v

@export_abi
pub fn twice(last:i32) -> i32:
  var raw:i32=0
  var e=Event.Send(raw:)
  var value:i32=0
  for i in 0..<3:
    match e:
      Event.Quit: break
      Event.Wait(raw): return raw
      Event.Send(raw):
        value=raw+1
        if i==0:
          e=Event.Send(last)
          continue
        break
    return -2
  return value

@export_abi
pub fn test_queue() -> bool:
  var n:i32=10
  let e=Event.Send(raw: bump(edit x:n))
  let copy=e
  if n!=11 or read(copy)!=11: return false
  if read(Event.Wait(ticks:-7))!=-7: return false
  if read(Event.Quit)!=0: return false
  return twice(9)==10
"#;

fn module(source: &str) -> laser_ir::IrModule {
    let beam = laser_syntax::compact::lower(source).unwrap();
    let m = laser_ir::elaborate_k("queue", &beam, &[], None).0;
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    m
}

#[test]
fn revisit_and_trap() {
    let t = Trial::new("events");
    let reordered = QUEUE.replace("  Quit\n  Send(raw:i32)", "  Send(raw:i32)\n  Quit");
    let mut last = None;
    for (src, hits) in [(QUEUE, false), (reordered.as_str(), false), (QUEUE, true)] {
        let log = t.build(src, true);
        assert!(log.contains(&format!(r#""cache_hit":{hits}"#)), "{log}");
        let hash = log
            .split(r#""ir_hash":""#)
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap();
        assert_ne!(last.as_deref(), Some(hash));
        last = Some(hash.to_owned());
    }
    for file in ["decision.h", "decision.rs"] {
        let abi = fs::read_to_string(t.0.join(file)).unwrap();
        assert!(!abi.contains("Event") && !abi.contains("Count"), "{abi}");
    }
    t.run(LASER, &["test", "decision.lsrk"], true);
    t.write(
        "call.c",
        r#"#include "decision.c"
#include <assert.h>
int main(void) {
    int32_t n=77;
    assert(laser_read((Event){.tag=99},&n)==LASER_TRAP_CONTRACT && n==77);
    assert(laser_twice(INT32_MAX,&n)==LASER_TRAP_OVERFLOW && n==77);
    assert(laser_twice(-11,&n)==0 && n==-10);
    return 0;
}
"#,
    );
    t.run("cc", &["-std=c11", "-O3", "call.c", "-o", "call"], true);
    t.run("./call", &[], true);
    let c = fs::read_to_string(t.0.join("decision.c")).unwrap();
    let rt = fs::read_to_string(t.0.join("laser_rt.h")).unwrap();
    let mut probe = c.replace("#include \"laser_rt.h\"", &rt);
    probe.push_str(
        r#"
uint32_t bad_event(uint32_t tag) {
    int32_t n=77;
    uint32_t st=laser_read((Event){.tag=tag},&n);
    return st==LASER_TRAP_CONTRACT && n==77;
}
"#,
    );
    laser_emit_c::wasm::compile_c_to_wasm32(&probe, &t.0.join("tag.wasm"), "-O3", true).unwrap();
    t.run("node",&["-e",r#"
const e=new WebAssembly.Instance(new WebAssembly.Module(require('fs').readFileSync('tag.wasm'))).exports
if(e.bad_event(99)!==1 || e.bad_event(0)!==0) process.exit(1)
"#],true);
    t.run(
        LASER,
        &[
            "build",
            "decision.lsrk",
            "--release",
            "--lean",
            "--target=wasm32",
            "-o",
            "decision.wasm",
        ],
        true,
    );
    t.run("node",&["-e",r#"
const assert=require('node:assert/strict')
const e=new WebAssembly.Instance(new WebAssembly.Module(require('fs').readFileSync('decision.wasm'))).exports
const p=e.memory.grow(1)*65536
const out=new Int32Array(e.memory.buffer,p,1)
out[0]=77
assert.equal(e.laser_twice(2147483647,p),2)
assert.equal(out[0],77)
assert.equal(e.laser_twice(-11,p),0)
assert.equal(out[0],-10)
assert.equal(e.laser_test_queue(p),0)
assert.equal(new Uint8Array(e.memory.buffer)[p],1)
"#],true);
    let r = t.build(
        &QUEUE.replace("  var raw:i32", "  certify no_trap\n  var raw:i32"),
        false,
    );
    assert!(r.contains("failed certify no_trap"), "{r}");
    t.write(
        "bad.lsrk",
        &QUEUE.replace("  var raw:i32", "  ensures result==last\n  var raw:i32"),
    );
    let r = t.run(LASER, &["verify", "bad.lsrk", "--lean"], false);
    assert!(
        r.contains("ensures #1: Unproved")
            && r.contains("raw#")
            && r.contains("LEAN POSTCONDITION INCOMPLETE"),
        "{r}"
    );
}

#[test]
fn witness_and_pilot_cover_the_second_visit() {
    let t = Trial::new("revisit");
    let m = module(QUEUE);
    let (lsrw, _) = laser_verify::build_module_lsrw(&m, "queue_ir", "queue_spec");
    assert!(
        lsrw.contains("(havoc ((") && lsrw.contains("-2147483648 2147483647"),
        "{lsrw}"
    );
    t.write("queue.lsrw", &lsrw);
    let mut p = PilotState::new(&m, 10000);
    let id = m.sums[0].id;
    for bad in [Val::Sum(id, 99, vec![]), Val::Sum(id, 1, vec![])] {
        assert!(matches!(
            p.eval_fn("read", &mut [bad]),
            ExecOutcome::Trap(PilotTrap::ContractViolation { .. })
        ));
    }
    assert!(matches!(
        p.eval_fn("twice", &mut [Val::Int(i32::MAX as i128)]),
        ExecOutcome::Trap(PilotTrap::Overflow { .. })
    ));
    let lean = laser_verify::find_lean_check_bin()
        .unwrap()
        .canonicalize()
        .unwrap();
    let twice = m.functions.iter().find(|f| f.name == "twice").unwrap().id.0;
    for x in [-11, 0, 13, 2147483646, 2147483647] {
        let (v, trace) = p.eval_fn_with_trace("twice", &mut [Val::Int(x)]);
        assert_eq!(trace, format!("B 0\nB 0\nB 1\nI 0\nB 0\nB 0\nB 1\nI {x}"));
        t.write("queue.trace", &trace);
        t.write("batch", &format!("{twice} queue.trace {x}"));
        let r = t.run(
            lean.to_str().unwrap(),
            &["queue.lsrw", "--eval-trace-batch", "batch"],
            true,
        );
        if x == i32::MAX as i128 {
            assert!(matches!(v, ExecOutcome::Trap(PilotTrap::Overflow { .. })));
            assert!(r.starts_with("TRAP overflow "), "{r}");
        } else {
            assert_eq!(v, ExecOutcome::Return(Val::Int(x + 1)));
            assert_eq!(r.trim(), format!("OK {}", x + 1), "{trace}\n{lsrw}");
        }
    }
    for n in 0..4 {
        let mut bad = m.clone();
        let laser_ir::IrStmt::Match { arms, .. } = &mut bad.functions[1].body[0] else {
            panic!()
        };
        match n {
            0 => arms[1].bindings[0] = laser_ir::LocalId(u32::MAX),
            1 => arms[1].variant = arms[2].variant,
            2 => arms[1].bindings.clear(),
            _ => arms[1].bindings.push(laser_ir::LocalId(0)),
        }
        assert!(bad.validate_record_slots().is_err());
        assert!(
            laser_verify::build_module_lsrw(&bad, "bad", "spec")
                .0
                .is_empty()
        );
    }
}

#[test]
fn payloads_stay_private_and_have_one_immutable_binding() {
    let t = Trial::new("private");
    for (old, new, reason) in [
        ("sum Event:", "pub sum Event:", "must be private"),
        ("fn read(", "pub fn read(", "cannot cross"),
        ("fn read(", "@export_abi\nfn read(", "cannot cross"),
        (
            "fn read(",
            "pub fn expose() -> Event:\n  return Event.Quit\nfn read(",
            "cannot cross",
        ),
        (
            "sum Event:",
            "record Row:\n  e:Event\nsum Event:",
            "cannot be stored",
        ),
        (
            "sum Event:",
            "owner Queue:\n  e:Event=Event.Quit\n  fn get() -> i32:\n    return 1\nsum Event:",
            "owner state",
        ),
        ("Send(raw:i32)", "Send(raw:i64)", "Variant(field: i32)"),
        (
            "Send(raw:i32)",
            "Send(raw:i32,y:i32)",
            "Variant(field: i32)",
        ),
        (
            "Event.Send(raw): return raw",
            "Event.Send: return 2",
            "expected 1 binding",
        ),
        (
            "Event.Send(raw): return raw",
            "Event.Send(_): return 2",
            "explicitly",
        ),
        (
            "Event.Send(raw): return raw",
            "Event.Send(out): return 2",
            "expected pattern binding",
        ),
        (
            "Event.Send(raw): return raw",
            "Event.Send(raw): raw=2",
            "immutable",
        ),
        (
            "Event.Send(raw): return raw",
            "Event.Quit: return 2",
            "duplicate",
        ),
        (
            "Event.Send(raw): return raw",
            "Event.Send(raw): let a=raw",
            "fall through",
        ),
        ("Event.Send(last)", "Event.Send", "expects 1 argument"),
        ("Event.Send(last)", "Event.Send(true)", "expected `i32`"),
        ("Event.Send(last)", "Event.Send(edit raw:last)", "by value"),
        (
            "Event.Send(last)",
            "Event.Send(x:last)",
            "expected constructor field",
        ),
        (
            "return twice(9)==10",
            "return e==copy",
            "cannot be used as a scalar",
        ),
        ("return twice(9)==10", "return e.raw==11", "no field"),
        (
            "return twice(9)==10",
            "return raw==11",
            "unknown identifier",
        ),
        (
            "  var n:i32=10",
            "  var c: Arena[Event]=arena_new(2)\n  var n:i32=10",
            "Arena requires",
        ),
    ] {
        assert!(QUEUE.contains(old));
        t.write("invalid.lsrk", &QUEUE.replacen(old, new, 1));
        let r = t.run(
            LASER,
            &["check", "invalid.lsrk", "--target=native64"],
            false,
        );
        assert!(r.contains(reason), "{new} {r}");
    }
    t.write(
        "types.lsrk",
        "sum Event:\n  Send(raw:i32)\npub fn make(x:i32) -> Event:\n  return Event.Send(x)\n",
    );
    t.write(
        "app.lsrk",
        "from \"types.lsrk\" import make\npub fn f(x:i32) -> i32:\n  let a=make(x)\n  return x\n",
    );
    let r = t.run(LASER, &["check", "app.lsrk", "--target=native64"], false);
    assert!(r.contains("cannot cross"), "{r}");
}

// @ref LLP 0043.012.000#revised-guards — a high bit is data in a u32
// case even when another case and a nested binding have the same name.
const MIXED: &str = r#"sum Width:
  Empty
  Signed(raw:i32)
  Offset(raw:u32)

fn widen(w:Width)->u64:
  match w:
    Width.Empty: return 0
    Width.Signed(raw): return as_u64(as_u32(raw))
    Width.Offset(raw):
      let copy=raw
      match Width.Signed(-1):
        Width.Empty: return 0
        Width.Signed(raw):
          if raw!=-1: return 0
        Width.Offset(raw): return as_u64(raw)
      if raw!=copy: return 0
      if raw<0x80000000: return as_u64(raw)
      if (raw>>31)!=1 or raw/2<0x40000000: return 0
      if raw%2!=(raw&1): return 0
      return as_u64(raw)
pub fn offset(x:u32)->u64:
  return widen(Width.Offset(raw:x))
pub fn test_width()->bool:
  if widen(Width.Signed(raw:-1))!=4294967295: return false
  if widen(Width.Empty)!=0 or offset(2147483648)!=2147483648: return false
  return offset(4294967295)==4294967295
"#;

#[test]
fn unsigned_payload_preserves_type_through_shadowing() {
    let t = Trial::new("payload-width");
    let (w, _) = laser_verify::build_module_lsrw(&module(MIXED), "mixed_ir", "mixed_spec");
    let widen = w.split("(fn \"offset\"").next().unwrap();
    // Check the binding actually entering each arm and the empty
    // alternative in both nested and outer selections.
    for part in [
        "(if opaque ((havoc ((0 -2147483648 2147483647)))",
        "(if opaque ((havoc ((1 0 4294967295))) (assign 2 u32 (var 1 u32))",
        "(if opaque ((havoc ((3 -2147483648 2147483647)))",
        "(if opaque ((havoc ((4 0 4294967295))) (ret (cast (var 4 u32) u64))) ()",
        "(ret (cast (var 1 u32) u64))) ()",
    ] {
        assert!(widen.contains(part), "{part} missing in {widen}");
    }
    t.build(MIXED, true);
    t.run(LASER, &["test", "decision.lsrk", "--json"], true);
    for file in ["decision.h", "decision.rs"] {
        assert!(
            !fs::read_to_string(t.0.join(file))
                .unwrap()
                .contains("Width")
        );
    }
    t.write(
        "mixed.c",
        r#"#include "decision.c"
#include <assert.h>
int main(void) {
    uint64_t n=23;
    assert(laser_widen((Width){.tag=3},&n)==LASER_TRAP_CONTRACT && n==23);
    assert(laser_offset(UINT32_MAX,&n)==0 && n==UINT32_MAX);
}"#,
    );
    t.run("cc", &["-std=c11", "-O3", "mixed.c", "-o", "mixed"], true);
    t.run("./mixed", &[], true);
    t.run(
        LASER,
        &[
            "build",
            "decision.lsrk",
            "--release",
            "--lean",
            "--target=wasm32",
            "-o",
            "mixed.wasm",
        ],
        true,
    );
    t.run("node",&["-e",r#"
const assert=require('node:assert/strict')
const e=new WebAssembly.Instance(new WebAssembly.Module(require('fs').readFileSync('mixed.wasm'))).exports
const p=e.memory.grow(1)*65536
const out=new BigUint64Array(e.memory.buffer,p,1)
for(const x of [0,1,2147483647,2147483648,2147483649,4294967294,4294967295]) {
 assert.equal(e.laser_offset(x,p),0)
 assert.equal(out[0],BigInt(x))
}
assert.equal(e.laser_test_width(p),0)
assert.equal(new Uint8Array(e.memory.buffer)[p],1)
"#],true);
    let omitted = MIXED.replace(
        "Width.Offset(raw): return as_u64(raw)",
        "Width.Offset: return 1",
    );
    t.write("bad.lsrk", &omitted);
    let msg = t.run(LASER, &["check", "bad.lsrk"], false);
    assert!(msg.contains("expected 1 binding"), "{msg}");
    for (before, after) in [
        ("Offset(raw:u32)", "Offset(raw:usize)"),
        ("Offset(raw:x)", "Offset(raw:-1)"),
        ("Offset(raw:x)", "Offset(raw:4294967296)"),
        ("Offset(raw:x)", "Offset(raw:as_i32(x))"),
        ("Offset(raw:x)", "Offset(wrong:x)"),
        ("fn widen(", "pub fn widen("),
        ("sum Width:", "record Boxed:\n  value:Width\nsum Width:"),
        ("Offset(raw:x)", "Signed(raw:x)"),
        ("    Width.Empty: return 0\n", ""),
    ] {
        t.write("bad.lsrk", &MIXED.replacen(before, after, 1));
        t.run(LASER, &["check", "bad.lsrk"], false);
    }
}

#[test]
fn unsigned_arm_revisit_keeps_the_full_range() {
    let t = Trial::new("payload-revisit");
    let src = QUEUE
        .replace("i32", "u32")
        .replace("-2", "2")
        .replace("-7", "7");
    let m = module(&src);
    let (w, _) = laser_verify::build_module_lsrw(&m, "queue_ir", "queue_spec");
    let twice = w
        .split("(fn \"twice\"")
        .nth(1)
        .unwrap()
        .split("(fn ")
        .next()
        .unwrap();
    assert!(
        twice.contains("(if opaque ((havoc ((4 0 4294967295))) (ret (var 4 u32)))"),
        "{twice}"
    );
    assert!(
        twice.contains(
            "(if opaque ((havoc ((5 0 4294967295))) (assign 3 u32 (bin 1 add (var 5 u32)"
        ) && twice.contains("brk) ()"),
        "{twice}"
    );
    t.write("events.lsrw", &w);
    let mut p = PilotState::new(&m, 10000);
    let id = m.functions.iter().find(|f| f.name == "twice").unwrap().id.0;
    let lean = laser_verify::find_lean_check_bin()
        .unwrap()
        .canonicalize()
        .unwrap();
    for x in [0x80000000u32, u32::MAX - 1, u32::MAX] {
        let (value, trace) = p.eval_fn_with_trace("twice", &mut [Val::Int(x.into())]);
        t.write("events.trace", &trace);
        t.write("batch", &format!("{id} events.trace {x}"));
        let result = t.run(
            lean.to_str().unwrap(),
            &["events.lsrw", "--eval-trace-batch", "batch"],
            true,
        );
        if x == u32::MAX {
            assert!(matches!(
                value,
                ExecOutcome::Trap(PilotTrap::Overflow { .. })
            ));
            assert!(result.starts_with("TRAP overflow "), "{result}");
        } else {
            assert_eq!(value, ExecOutcome::Return(Val::Int(i128::from(x) + 1)));
            assert_eq!(result.trim(), format!("OK {}", x + 1));
        }
    }
    t.build(&src, true);
    t.write(
        "revisit.c",
        r#"#include "decision.h"
#include <assert.h>
int main(void){
    uint32_t v=23;
    assert(laser_twice(UINT32_MAX,&v)==LASER_TRAP_OVERFLOW && v==23);
    assert(laser_twice(UINT32_MAX-1,&v)==0 && v==UINT32_MAX);
}"#,
    );
    t.run("cc", &["revisit.c", "libdecision.a", "-o", "revisit"], true);
    t.run("./revisit", &[], true);
    t.run(
        LASER,
        &[
            "build",
            "decision.lsrk",
            "--release",
            "--lean",
            "--target=wasm32",
            "-o",
            "revisit.wasm",
        ],
        true,
    );
    t.run("node", &["-e", r#"
const assert=require("node:assert/strict")
const e=new WebAssembly.Instance(new WebAssembly.Module(require("fs").readFileSync("revisit.wasm"))).exports
const p=e.memory.grow(1)*65536
const out=new Uint32Array(e.memory.buffer,p,1)
out[0]=23
assert.equal(e.laser_twice(0xffffffff,p),2)
assert.equal(out[0],23)
assert.equal(e.laser_twice(0xfffffffe,p),0)
assert.equal(out[0],0xffffffff)
"#], true);
    assert!(
        t.build(
            &src.replace("  var raw:u32", "  certify no_trap\n  var raw:u32"),
            false
        )
        .contains("failed certify no_trap")
    );
}
