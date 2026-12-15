//! @ref LLP 0041.007#scope — order, lifetime, and proof across growth.
use super::{LASER, Trial};

const TRIAL: &str = r#"fn size(bytes:Slice[u8]) -> u32:
  return bytes.len

fn after_push(done:bool, bytes:Slice[u8]) -> bool:
  return done and bytes.len==1025 and bytes[1024]==99

fn before_push(n:u32, done:bool) -> bool:
  return n==1025 and done

fn change(n:u32, edit bytes:Slice[u8]) -> bool:
  if n==bytes.len and n>=2:
    bytes[0]=66
    bytes[n-1]=77
    return true
  return false

@export_abi
pub fn test_loans() -> bool:
  var a:Arena[u8]=arena_new(0)
  if size(a.as_slice())!=0: return false
  if not a.as_slice().eq_at(0,b""): return false
  if not a.fill(1024,12): return false
  if not after_push(a.push(99),a.as_slice()): return false
  if not before_push(size(a.as_slice().take(1025)),a.push(98)): return false
  if not change(a.len,edit bytes:a.as_mut_slice()): return false
  if a.at(0)!=66 or a.at(1025)!=77: return false
  if true:
    let v=a.as_mut_slice()
    if true:
      let w=v.tail_mut(1).take_mut(5)
      w[0]=42
      if not change(3,edit bytes:w.tail_mut(1).take_mut(3)): return false
      if w[1]!=66 or w[3]!=77: return false
    if v[1]!=42 or v[2]!=66 or v[4]!=77: return false
    v[5]=88
  if a.at(5)!=88 or a.at(3)!=12: return false
  if not a.as_slice().eq_at(1,b"*B"): return false
  if not a.push(22): return false
  for i in 0..<4:
    a.clear()
    if not a.fill(2+i,33): return false
    if true:
      let v=a.as_mut_slice()
      if v.len!=2+i: return false
      v[i]=90
      if i==3: break
    if a.at(i)!=90: return false
  return a.at(3)==90 and a.len==5

@export_abi
pub fn test_temporary() -> bool:
  var a:Arena[u8]=arena_new(0)
  if not a.push(9): return false
  let n=a.as_slice().len
  let done=a.as_mut_slice().set(0,11)
  let first=a.as_slice().at(0)
  if not a.push(12): return false
  return n==1 and first==11 and a.at(1)==12

record Pair:
  left:u32
  right:u32

fn advance(edit n:u32) -> u32:
  n+=1
  return n

fn seen(left,right:u32) -> bool:
  return left==11 and right==12

fn before(n:u32,b:bool) -> bool:
  return n==0 and b

@export_abi
pub fn test_order() -> bool:
  var a:Arena[u8]=arena_new(0)
  if not before(a.len, a.push(1)): return false
  var n:u32=10
  if n==advance(edit n:): return false
  if not seen(left:n, right:advance(edit n:)): return false
  let p=Pair(left:n, right:advance(edit n:))
  if p.left!=12 or p.right!=13: return false
  var slots:FixedArray[u32,16]=fixed_new()
  slots[n]=advance(edit n:)
  if slots[13]!=14 or slots[14]!=0: return false
  var b:Arena[u32]=arena_new(0)
  if not b.fill(n, advance(edit n:)): return false
  return b.len==14 and b.at(13)==15
"#;

#[test]
fn inline_grown_and_reborrowed_bytes_observe_left_to_right_order() {
    let t = Trial::new("loan");
    t.write("loan.lsrk", TRIAL);
    let log = t.run(LASER, &["test", "loan.lsrk", "--json"], true);
    assert!(log.contains(r#""passed":3"#), "{log}");
    t.run(
        LASER,
        &[
            "build",
            "loan.lsrk",
            "--lean",
            "--release",
            "--target=wasm32",
            "-o",
            "trial.wasm",
        ],
        true,
    );
    t.write(
        "trial.cjs",
        r#"
const assert=require('node:assert/strict')
const m=new WebAssembly.Module(require('node:fs').readFileSync("trial.wasm"))
const e=new WebAssembly.Instance(m).exports
const out=e.memory.grow(1)*65536
for (const name of ['loans','temporary','order']) {
  new Uint8Array(e.memory.buffer)[out]=0
  assert.equal(e['laser_test_'+name](out),0)
  assert.equal(new Uint8Array(e.memory.buffer)[out],1)
}
"#,
    );
    t.run("node", &["trial.cjs"], true);
}

#[test]
fn only_the_current_length_can_prove_a_loan_access() {
    let t = Trial::new("loan-proof");
    let src = r#"pub fn bounded(n:u32) -> u8:
  facets no_gc
  certify no_trap
  var a:Arena[u8]=arena_new(0)
  if not a.fill(n,42): return 0
  if a.len<1: return 0
  let b=a.as_slice()
  return b[0]
"#;
    let ok = t.build(src, true);
    assert!(ok.contains(r#""lean_approved":1"#), "{ok}");
    for replacement in ["a.clear()", "let ok=a.pop()", "let ok=a.fill(0,0)"] {
        let bad = src.replace("let b=", &format!("{replacement}\n  let b="));
        let log = t.build(&bad, false);
        assert!(log.contains("failed certify no_trap"), "{log}");
    }
}

#[test]
fn owner_and_sibling_locks_last_exactly_through_the_borrow() {
    let t = Trial::new("loan-errors");
    let prefix = r#"fn grow(edit a:Arena[u8]) -> bool:
  return a.push(2)
fn later(b:Slice[u8], ok:bool) -> bool:
  return ok
fn late(edit x:Slice[u8],n:u32) -> bool:
  return n>0
fn size(s:Slice[u8]) -> u32:
  return s.len
pub fn probe() -> bool:
  var a:Arena[u8]=arena_new(0)
  if not a.push(1): return false
"#;
    let reject = |src: &str, code: &str| {
        t.write("fail.lsrk", src);
        let log = t.run(LASER, &["check", "fail.lsrk", "--json"], false);
        assert!(log.contains(code), "{src} {log}");
    };
    let check =
        |stmt: &str, code: &str| reject(&format!("{prefix}  {stmt}\n  return true\n"), code);
    for op in [
        "let ok=a.push(1)",
        "let ok=a.pop()",
        "a.clear()",
        "let ok=a.fill(5,7)",
        "let ok=a.set(0,42)",
        "let b=a",
        "let v=a.as_mut_slice()",
        "let e=grow(edit a:)",
        "let ok=s.set(0,7)",
        "let k=size(a.as_slice())\n  a.clear()",
    ] {
        check(&format!("let s=a.as_slice()\n  {op}"), "LSR1003");
    }
    for op in [
        "let r=a.len",
        "let r=a.at(0)",
        "let v=a.as_slice()",
        "let c=s.tail_mut(1)\n  let e=s.at(1)",
        "let c=s.tail_mut(1)\n  let e=s.take_mut(0)",
        "let c=s.tail(1)\n  let ok=s.set(1,9)",
    ] {
        check(&format!("let s=a.as_mut_slice()\n  {op}"), "LSR1003");
    }
    check("let s=a.as_slice(1)", "LSR0106");
    check("let t=a\n  let s=a.as_slice()", "LSR1005");
    check("var s=a.as_slice()", "LSR1013");
    check("let ok=later(a.as_slice().tail(0),a.push(1))", "LSR1003");
    check("let ok=late(edit x:a.as_mut_slice(),n:a.len)", "LSR1003");
    check(
        "let v=a.as_slice()\n  let c=v.take(1)\n  let ok=size(c)\n  a.clear()",
        "LSR1003",
    );
    reject(
        "pub fn bad(a:Arena[u8]) -> u32:\n  return a.as_slice().len\n",
        "LSR1003",
    );
    reject(
        "pub fn bad() -> u32:\n  let a:Arena[u8]=arena_new(0)\n  return a.as_mut_slice().len\n",
        "LSR1003",
    );
    reject(
        "pub fn bad() -> u32:\n  var a:Arena[u32]=arena_new(0)\n  return a.as_slice().len\n",
        "LSR0107",
    );
    for use_ in [
        "let v=pass(a.as_slice())\n  a.clear()\n  return v.len",
        "return size(pass(a.as_slice()))",
    ] {
        reject(
            &format!(
                "fn pass(s:Slice[u8]) -> Slice[u8]:\n  return s\nfn size(s:Slice[u8]) -> u32:\n  return s.len\npub fn bad() -> u32:\n  var a:Arena[u8]=arena_new(0)\n  {use_}\n"
            ),
            "LSR1002",
        );
    }
}

#[test]
fn ownership_hints_lead_to_checked_k() {
    let t = Trial::new("loan-hints");
    for (bad, good, code, hint) in [
        (
            "record Run:\n  data: Slice[u8]\n",
            "record Run:\n  start: u32\n  count: u32\n",
            "LSR1001",
            "offset and length",
        ),
        (
            "fn f() -> bool:\n  var a: FixedArray[u8,4]=fixed_new()\n  let v=a.as_slice()\n  if v.len==0: return false\n  a[0]=1\n  return true\n",
            "fn f() -> bool:\n  var a: FixedArray[u8,4]=fixed_new()\n  if true:\n    let v=a.as_slice()\n    if v.len==0: return false\n  a[0]=1\n  return true\n",
            "LSR1003",
            "smaller block",
        ),
        (
            "record C:\n  pos:u32\nfn step(edit c:C, by:u32) -> bool:\n  c.pos+=by\n  return true\nfn f(edit c:C) -> bool:\n  return step(edit c:, by:c.pos)\n",
            "record C:\n  pos:u32\nfn step(edit c:C, by:u32) -> bool:\n  c.pos+=by\n  return true\nfn f(edit c:C) -> bool:\n  let delta=c.pos\n  return step(edit c:, by:delta)\n",
            "LSR1003",
            "local before the call",
        ),
    ] {
        t.write("hints.lsrk", bad);
        let log = t.run(LASER, &["check", "hints.lsrk"], false);
        assert!(log.contains(code) && log.contains(hint), "{log}");
        t.write("hints.lsrk", good);
        t.run(LASER, &["check", "hints.lsrk"], true);
    }
}
