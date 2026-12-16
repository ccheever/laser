//! @ref LLP 0043.035.001#falsification — verify permutations and observe
//! source-order effects, including on failure and on the next visit.
use super::{LASER, Trial};
use laser_pilot::{ExecOutcome, PilotState, PilotTrap, Val};

const PROGRAM: &str = r#"fn bump(edit v:u32) -> u32:
  v=v+1
  return v

fn read(s:Packet) -> u64:
  match s:
    Packet.Empty: return 0
    Packet.Full(flag: valid, wide: high, switch: low):
      if not valid: return as_u64(low)
      return high

sum Packet:
  Empty
  Full(switch:u8,wide:u64,flag:bool)
sum Result:
  Bad
  Pair(first,second:u32)
sum Signed:
  Some(value:i64)

@export_abi
pub fn copied(v:u64, f:bool) -> u64:
  return read(Packet.Full(wide:v,flag:f,switch:17))

@export_abi
pub fn signed_copy(n:i64) -> i64:
  match Signed.Some(n):
    Signed.Some(v): return v

@export_abi
pub fn retry(n:u64) -> u64:
  var p=Packet.Full(switch:0,wide:0,flag:false)
  for i in 0..<2:
    match p:
      Packet.Empty: return 0
      Packet.Full(wide:v,flag:,switch:byte):
        if not flag:
          p=Packet.Full(wide:n,switch:1,flag:true)
          continue
        return v+as_u64(byte)
  return 0

@export_abi
pub fn order(edit v:u32,z:u32,mode:u32) -> u32:
  var p=Result.Bad
  if mode==0: p=Result.Pair(first:10/z,second:bump(edit v:))
  if mode==1: p=Result.Pair(second:10/z,first:bump(edit v:))
  if mode==2: p=Result.Pair(first:bump(edit v:),second:10/z)
  if mode==3: p=Result.Pair(second:bump(edit v:),first:10/z)
  if mode==4: p=Result.Pair(second:v,first:bump(edit v:))
  if mode==5: p=Result.Pair(first:v,second:bump(edit v:))
  match p:
    Result.Bad: return 0
    Result.Pair(second:b,first:a): return a*10+b

pub fn test_choices() -> bool:
  var v:u32=3
  if order(edit v:,z:2,mode:4)!=43: return false
  if order(edit v:,z:2,mode:5)!=45: return false
  if copied(v:18446744073709551615,f:true)!=18446744073709551615: return false
  if signed_copy(-9223372036854775808)!=-9223372036854775808: return false
  return retry(9223372036854775808)==9223372036854775809
"#;

fn module(s: &str) -> laser_ir::IrModule {
    let beam = laser_syntax::compact::lower(s).unwrap();
    let m = laser_ir::elaborate_k("choices", &beam, &[], None).0;
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    m
}

#[test]
fn field_order_and_width() {
    let t = Trial::new("choice");
    let mut s = PROGRAM.to_owned();
    let orders = ["abc", "acb", "bac", "bca", "cab", "cba"];
    s.push_str("\nsum Triple:\n  Item(a,b,c:u32)\n");
    for make in orders {
        let args = make
            .chars()
            .map(|c| format!("{c}:{}", u32::from(c) - 96))
            .collect::<Vec<_>>()
            .join(",");
        for take in orders {
            let pattern = take
                .chars()
                .map(|c| format!("{c}:"))
                .collect::<Vec<_>>()
                .join(",");
            s.push_str(&format!(
                "pub fn test_{make}_{take}() -> bool:
  let a=0
  match Triple.Item({args}):
    Triple.Item({pattern}): return a==1 and b==2 and c==3
"
            ));
        }
    }
    for layout in [
        laser_syntax::compact::Layout::Compact,
        laser_syntax::compact::Layout::Readable,
    ] {
        let formatted = laser_syntax::compact::format(&s, layout).unwrap();
        assert_eq!(
            laser_syntax::compact::lower(&s),
            laser_syntax::compact::lower(&formatted)
        );
    }
    t.write("decision.lsrk", &s);
    let r = t.run(LASER, &["test", "decision.lsrk", "--json"], true);
    assert!(r.contains("\"passed\":37"), "{r}");
    t.build(&s, true);
    let m = module(&s);
    // Check the actual slot used by each return, including after the
    // reordered pattern. The boolean has no numeric slot.
    for name in ["read", "signed_copy"] {
        let mut one = m.clone();
        one.functions.retain(|f| f.name == name);
        one.functions[0].id = laser_ir::FnId(0);
        let (w, _) = laser_verify::build_module_lsrw(&one, "choice", "choice");
        if name == "read" {
            assert!(
                w.contains("(havoc ((0 0 255))) (havoc ((1 0 18446744073709551615)))"),
                "{w}"
            );
            assert!(
                w.contains("(ret (cast (var 0 u8) u64))") && w.contains("(ret (var 1 u64))"),
                "{w}"
            );
            assert_eq!(w.matches("(havoc ").count(), 2);
        } else {
            assert!(
                w.contains(
                    "(havoc ((1 -9223372036854775808 9223372036854775807))) (ret (var 1 i64))"
                ),
                "{w}"
            );
        }
    }
    let mut p = PilotState::new(&m, 100000);
    assert!(matches!(
        p.eval_fn("retry", &mut [Val::Int(u64::MAX as i128)]),
        ExecOutcome::Trap(PilotTrap::Overflow { .. })
    ));
    assert!(matches!(
        p.eval_fn("read", &mut [Val::Sum(m.sums[0].id, 7, vec![])]),
        ExecOutcome::Trap(PilotTrap::ContractViolation { .. })
    ));
    t.write(
        "call.c",
        r#"#include "decision.c"
#include <assert.h>
int main(void) {
    uint64_t x=77;
    int64_t y=0;
    assert(laser_copied(UINT64_MAX,1,&x)==0 && x==UINT64_MAX);
    assert(laser_copied(UINT64_MAX,0,&x)==0 && x==17);
    assert(laser_signed_copy(INT64_MIN,&y)==0 && y==INT64_MIN);
    assert(laser_retry(UINT64_MAX,&x)==2 && x==17);
    assert(laser_read((Packet){.tag=9},&x)==4 && x==17);
    for(unsigned mode=0;mode<4;mode++){
        uint32_t state=4, out=111;
        assert(laser_order(&state,0,mode,&out)==3 && out==111);
        assert(state==(mode<2?4:5));
    }
}
"#,
    );
    t.run("cc", &["-std=c11", "-O3", "call.c", "-o", "call"], true);
    t.run("./call", &[], true);
    for mode in ["--lean", "--tier1-only"] {
        t.run(
            LASER,
            &[
                "build",
                "decision.lsrk",
                "--target=wasm32",
                "--release",
                mode,
                "-o",
                "check.wasm",
            ],
            true,
        );
        t.run("node",&["-e",r#"
const a=require('node:assert/strict')
const e=new WebAssembly.Instance(new WebAssembly.Module(require('fs').readFileSync('check.wasm'))).exports
const p=e.memory.grow(1)*65536, buf=new DataView(e.memory.buffer)
for(const make of ['abc','acb','bac','bca','cab','cba'])
 for(const take of ['abc','acb','bac','bca','cab','cba']){
   buf.setUint8(p,0)
   a.equal(e['laser_test_'+make+'_'+take](p),0)
   a.equal(buf.getUint8(p),1)
 }
a.equal(e.laser_copied(-1n,1,p),0)
a.equal(buf.getBigUint64(p,true),(1n<<64n)-1n)
a.equal(e.laser_signed_copy(-(1n<<63n),p),0)
a.equal(buf.getBigInt64(p,true),-(1n<<63n))
a.equal(e.laser_retry(-1n,p),2)
a.equal(buf.getBigInt64(p,true),-(1n<<63n))
for(let i=0;i<4;i++) {
 buf.setUint32(p,4,true);buf.setUint32(p+8,111,true)
 a.equal(e.laser_order(p,0,i,p+8),3)
 a.equal(buf.getUint32(p,true),i<2?4:5)
 a.equal(buf.getUint32(p+8,true),111)
}
"#],true);
    }
}

#[test]
fn invalid_fields_and_visibility() {
    let t = Trial::new("choice-errors");
    for (old, new, msg) in [
        ("flag:bool", "flag:f32", "fixed-width"),
        ("flag:bool", "flag:usize", "fixed-width"),
        ("flag:bool", "wide:bool", "distinct"),
        ("wide:v,flag:f,switch:17", "17,v,f", "label every field"),
        (
            "wide:v,flag:f,switch:17",
            "switch:17,wide:v,f",
            "label every field",
        ),
        (
            "wide:v,flag:f,switch:17",
            "switch:17,edit wide:v,flag:f",
            "by value",
        ),
        (
            "wide:v,flag:f,switch:17",
            "wide:v,flag:f,flag:f",
            "duplicate",
        ),
        ("wide:v,flag:f,switch:17", "flag:f,switch:17", "missing"),
        (
            "wide:v,flag:f,switch:17",
            "wide:as_u32(v),flag:f,switch:17",
            "expected",
        ),
        ("wide:v,flag:f,switch:17", "wide:v,flag:1,switch:17", "bool"),
        ("wide:v,flag:f,switch:17", "wide:v,flag:f,switch:true", "u8"),
        ("sum Packet:", "pub sum Packet:", "private"),
        (
            "sum Packet:",
            "sum Packet:\n  More\nsum Packet:",
            "duplicate sum",
        ),
        (
            "(flag: valid, wide: high, switch: low)",
            "",
            "label every binding",
        ),
        (
            "flag: valid, wide: high, switch: low",
            "flag: valid, switch: low",
            "missing field",
        ),
        (
            "flag: valid, wide: high, switch: low",
            "flag: valid, wide: high, wide: low",
            "repeated",
        ),
        (
            "flag: valid, wide: high, switch: low",
            "flag: valid, wide: high, switch: valid",
            "distinct",
        ),
    ] {
        let s = PROGRAM.replace(old, new);
        assert_ne!(PROGRAM, s);
        t.write("choice.lsrk", &s);
        let r = t.run(LASER, &["check", "choice.lsrk"], false);
        assert!(r.contains(msg), "{new}: {r}");
    }
}

#[test]
fn untracked_payload_and_changed_declaration_keep_checks() {
    let t = Trial::new("choice-spill");
    // Keep index and induction variables hot. Consume the remaining
    // ordinary integer slots before binding either integer in this arm.
    let pad: String = (0..36).map(|i| format!("  let local{i}=n\n")).collect();
    let src = PROGRAM.replace("  var p=Packet.Full", &format!("{pad}  var p=Packet.Full"));
    let m = module(&src);
    let retry = m.functions.iter().find(|f| f.name == "retry").unwrap();
    let mut only = m.clone();
    only.functions = vec![retry.clone()];
    only.functions[0].id = laser_ir::FnId(0);
    let (w, _) = laser_verify::build_module_lsrw(&only, "choice", "choice");
    assert!(!w.is_empty() && !w.contains("(havoc (("), "{w}");
    let mut p = PilotState::new(&m, 10000);
    assert!(matches!(
        p.eval_fn("retry", &mut [Val::Int(u64::MAX as i128)]),
        ExecOutcome::Trap(PilotTrap::Overflow { .. })
    ));
    let swapped = src.replace(
        "switch:u8,wide:u64,flag:bool",
        "flag:bool,wide:u64,switch:u8",
    );
    for (input, hit) in [(&src, false), (&swapped, false), (&src, true)] {
        let report = t.build(input, true);
        assert!(report.contains(&format!("\"cache_hit\":{hit}")), "{report}");
        t.write(
            "spill.c",
            r#"#include "decision.h"
#include <assert.h>
int main(void){
    uint64_t v=333;
    assert(laser_retry(UINT64_MAX,&v)==2 && v==333);
    assert(laser_retry(UINT64_MAX-1,&v)==0 && v==UINT64_MAX);
}
"#,
        );
        t.run("cc", &["spill.c", "libdecision.a", "-o", "spill"], true);
        t.run("./spill", &[], true);
    }
}

#[test]
fn exhaustive_match_proofs_do_not_hide_a_zero_divisor() {
    let t = Trial::new("choice-proof");
    for n in [0, 36] {
        let pad: String = (0..n).map(|i| format!("  let local{i}=x\n")).collect();
        for divisor in [1, 0] {
            let body = format!(
                "sum T:
  Void
  Both(a,b:u64)
@export_abi
pub fn probe(x:u64) -> u32:
  var d:u32=0
{pad}  var t=T.Void
  if x>0: t=T.Both(b:x,a:x)
  match t:
    T.Void: d=1
    T.Both(a:,b:): d={divisor}
  return 1/d
"
            );
            t.write("decision.lsrk", &body);
            let proof = t.run(
                LASER,
                &["verify", "decision.lsrk", "--lean", "--json"],
                true,
            );
            assert!(
                proof.contains(r#""site_id":0,"site_kind":"div_zero""#),
                "{proof}"
            );
            assert!(
                proof.contains(&format!(r#""errors":{}"#, 1 - divisor)),
                "{proof}"
            );
            for mode in ["--lean", "--tier1-only"] {
                t.run(
                    LASER,
                    &[
                        "build",
                        "decision.lsrk",
                        "--release",
                        mode,
                        "--emit-abi",
                        ".",
                        "--static-lib",
                        "./libdecision.a",
                    ],
                    true,
                );
                let c = std::fs::read_to_string(t.0.join("decision.c")).unwrap();
                assert_eq!(
                    c.contains("laser_u32_div_checked("),
                    mode == "--lean" || divisor == 0,
                    "{mode} {c}"
                );
            }
        }
    }
}
