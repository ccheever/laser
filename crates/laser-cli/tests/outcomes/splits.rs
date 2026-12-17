//! @ref LLP 0049.001#revision — a cut divides only its immediate parent.
use super::{LASER, Trial};

const CHECK: &str = r#"fn stamp(edit x, edit y:Slice[u8]) -> bool:
  if x.len==0 or y.len==0: return false
  y[0]=20
  x[x.len-1]=10
  return true

@export_abi
pub fn reverse(edit s:Slice[u8], k:u32) -> bool:
  return stamp(edit x:s.tail_mut(k),edit y:s.take_mut(k))

fn both(edit s:Slice[u8], k:u8) -> bool:
  if not stamp(edit x:s.take_mut(k),edit y:s.tail_mut(k)): return false
  return s[1]==10 and s[2]==20

@export_abi
pub fn test_split() -> bool:
  var a:Arena[u8]=arena_new(0)
  if not a.fill(8,99): return false
  let s=a.as_mut_slice()
  if not both(edit s:,k:2): return false
  let right=s.tail_mut(4)
  let left=s.take_mut(4)
  let p=right.take_mut(1)
  let q=right.tail_mut(1)
  q[2]=17
  p[0]=14
  if not stamp(edit x:q,edit y:left): return false
  p[0]=15
  if q[2]!=10 or left[0]!=20 or p[0]!=15: return false
  let head=s.take(4)
  let copy=head
  let rest=s.tail_mut(4)
  rest[1]=copy[1]
  if copy[2]!=20: return false
  if not a.push(100): return false
  return a.as_slice().eq_at(0,b"\x14\x0a\x14\x63\x0f\x0a\x63\x0a\x64")

@export_abi
pub fn test_loop() -> bool:
  var x:FixedArray[u8,8]=fixed_new()
  let s=x.as_mut_slice()
  for i in 0..<9:
    let a=s.take_mut(i)
    let b=s.tail_mut(i)
    if a.len>0: a[a.len-1]=44
    if b.len>0: b[0]=33
    for j in 0..<8:
      if j<i:
        if s[j]!=44: return false
      else:
        if j==i:
          if s[j]!=33: return false
        else:
          if s[j]!=0: return false
    if i==4: continue
    if i==7 and s[7]!=33: return false
  if not (x[0]==44 and x[4]==44 and x[7]==44): return false
  let v=x.as_mut_slice()
  if reverse(edit s:v,k:0) or reverse(edit s:v,k:8): return false
  let p=v.tail_mut(4).take_mut(1)
  let l=v.take_mut(4)
  p[0]=91
  let r=v.tail(4)
  let c=r
  l[1]=c[0]
  return x[1]==91 and x[4]==91
"#;

#[test]
fn follow_both_views_through_nested_edits_and_release() {
    let t = Trial::new("siblings");
    t.write("decision.lsrk", CHECK);
    let log = t.run(LASER, &["test", "decision.lsrk", "--json"], true);
    assert!(log.contains(r#""passed":2"#), "{log}");
    use laser_pilot::{ExecOutcome::Trap, PilotState, PilotTrap, Val};
    let beam = laser_syntax::compact::lower(CHECK).unwrap();
    let mut module = laser_ir::elaborate_k("decision", &beam, &[], None).0;
    assert!(!module.has_errors());
    let mut args = [Val::Bytes(vec![3, 4]), Val::Int(3)];
    let Trap(PilotTrap::Bounds { detail }) =
        PilotState::new(&module, 10000).eval_fn("reverse", &mut args)
    else {
        panic!()
    };
    assert!(detail.contains("tail"), "{detail}");
    // Rechecking raw IR without the K source context stays conservative.
    laser_ir::check_tier0(&mut module);
    assert!(module.diagnostics.iter().any(|d| d.code == "LSR1003"));
    t.build(CHECK, true);
    t.write(
        "host.c",
        r#"#include "decision.h"
int main(void) {
    bool a=0,b=0;
    uint8_t x[2]={3,4};
    LaserMutSliceU8 s={x,2}, empty={0,0};
    if (laser_reverse(s,UINT32_MAX,&a)!=LASER_TRAP_BOUNDS || x[0]!=3 || x[1]!=4) return 1;
    if (laser_reverse(s,0,&a) || a || laser_reverse(s,2,&a) || a) return 2;
    if (laser_reverse(empty,0,&a) || a) return 3;
    if (laser_reverse(s,1,&a) || !a || x[0]!=20 || x[1]!=10) return 4;
    return laser_test_split(&a) || !a || laser_test_loop(&b) || !b;
}"#,
    );
    t.run(
        "clang",
        &[
            "-std=c11",
            "-Werror",
            "host.c",
            "libdecision.a",
            "-o",
            "run",
        ],
        true,
    );
    t.run("./run", &[], true);
    t.run(
        LASER,
        &[
            "build",
            "decision.lsrk",
            "--lean",
            "--release",
            "--target=wasm32",
            "-o",
            "test.wasm",
        ],
        true,
    );
    t.run("node",&["-e",r#"
const assert=require('node:assert/strict')
const e=new WebAssembly.Instance(new WebAssembly.Module(require("fs").readFileSync("test.wasm"))).exports
const p=e.memory.grow(1)*65536
for (const name of ['split','loop']) {
  new Uint8Array(e.memory.buffer)[p]=0
  assert.equal(e['laser_test_'+name](p),0)
  assert.equal(new Uint8Array(e.memory.buffer)[p],1)
}
"#],true);
}

#[test]
fn check_only_the_k_part_of_a_mixed_program() {
    let src = "pub fn parts(edit a:Slice[u32]) -> u32:
  let h=a.take_mut(2)
  let t=a.tail_mut(2)
  return h.len+t.len
";
    let beam = laser_syntax::compact::lower(src).unwrap();
    let conflict = |m: &laser_ir::IrModule| m.diagnostics.iter().any(|d| d.code == "LSR1003");
    let accepted = laser_ir::elaborate_joined_k("mixed", &beam, "", None);
    assert!(!accepted.has_errors(), "{:?}", accepted.diagnostics);
    assert!(conflict(&laser_ir::elaborate_source("beam", &beam)));
    assert!(conflict(&laser_ir::elaborate_joined_k(
        "mixed", "", &beam, None
    )));
}

#[test]
fn require_same_stable_cut_and_respect_ancestors() {
    let t = Trial::new("overlapping-splits");
    let pre = r#"fn change(edit n:u32) -> u32:
  n+=1
  return n

fn call(edit x:Slice[u8],mid:u32,edit y:Slice[u8]) -> bool:
  return x.len==mid and y.len==mid

pub fn probe(k,m:u32,edit arg:u32) -> bool:
  var a:Arena[u8]=arena_new(0)
  if not a.fill(8,99): return false
  let s=a.as_mut_slice()
"#;
    let reject = |body: &str| {
        t.write("bad.lsrk", &format!("{pre}  {body}\n"));
        let out = t.run(LASER, &["check", "bad.lsrk"], false);
        assert!(out.contains("LSR1003"), "{body} {out}");
        out
    };
    for (x, y) in [("k", "m"), ("1", "2"), ("k+1", "k+1"), ("arg", "arg")] {
        let out = reject(&format!(
            "return call(edit x:s.take_mut({x}),mid:0,edit y:s.tail_mut({y}))"
        ));
        assert!(out.contains("bind the cut once"), "{out}");
    }
    for body in [
        "let n=k\n  return call(edit x:s.tail_mut(n),mid:change(edit n:),edit y:s.take_mut(n))",
        "return call(edit x:s.tail_mut(k),mid:change(edit n:k),edit y:s.take_mut(k))",
        "let l=s.take(2)\n  let r=s.take(3)\n  let q=s.tail_mut(2)\n  return l[0]==r[0] and q[0]==1",
        "let r=s.take(3)\n  let l=s.take(2)\n  let q=s.tail_mut(2)\n  return l[0]==r[0] and q[0]==1",
        "let l=s.tail_mut(k)\n  if k>0:\n    let k=m\n    let r=s.take_mut(k)\n    return r.len==l.len\n  return true",
        "let l=s.take(k)\n  let c=l\n  for i in 0..<2:\n    if c[0]!=1: return false\n    s[0]=3\n  return true",
        "var n=k\n  return call(edit x:s.tail_mut(n),mid:change(edit n:),edit y:s.take_mut(n))",
        "var n=k\n  let l=s.tail_mut(n)\n  n=m\n  return l.len==s.take_mut(n).len",
        "return call(edit x:s.take_mut(k),mid:0,edit y:s.take_mut(k))",
        "return call(edit x:s.tail_mut(k),mid:0,edit y:s.tail_mut(k))",
        "let l=s.take(k)\n  let c=l\n  let r=s.tail_mut(k)\n  r[0]=7\n  s[0]=3\n  return c[0]==3",
        "let l=s.take_mut(k)\n  let r=s.tail_mut(k)\n  let c=l.tail_mut(0)\n  r[0]=5\n  let p=s.take_mut(k)\n  return c[0]==p[0]",
        "let l=s.take_mut(k)\n  let r=s.tail_mut(k)\n  l[0]=3\n  let ok=a.push(1)\n  return r[0]==3",
        "let l=s.take_mut(k)\n  let r=s.tail_mut(k)\n  l[0]=3\n  let moved=a\n  return r[0]==3",
        "let l=s.take_mut(k)\n  let r=s.tail_mut(k)\n  let stolen=l\n  return stolen[0]==r[0]",
        "let l=s.take_mut(k)\n  let r=s.tail_mut(k)\n  r[0]=1\n  return call(edit x:l,mid:k,edit y:l)",
        "let l=s.take_mut(k)\n  let r=s.tail_mut(k)\n  for i in 0..<2:\n    l[0]=r[0]\n    s[0]=1\n  return true",
    ] {
        reject(body);
    }
}
