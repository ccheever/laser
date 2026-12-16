//! @ref LLP 0043.027#ordinary-code — named views and record initializers.
use super::{LASER, Trial};

const VIEWS: &str = r#"
fn read(edit buf:Slice[u8]) -> u32:
  let w=buf.take(1)
  let n=w.len
  buf[0]=1
  return n
fn running(i:u32) -> bool:
  return i<3
@export_abi
pub fn test_views() -> bool:
  var buf:FixedArray[u8,4]=fixed_new()
  let n=read(edit buf:buf.as_mut_slice())
  if buf[0]!=1: return false
  let root=buf.as_mut_slice()
  let child=root.tail_mut(1).take_mut(2)
  child[0]=7
  root[0]=3
  buf[3]=4
  let a=buf.as_slice()
  let b=a
  let c=b.tail(1)
  if c[0]!=7 or n!=1: return false
  if buf[0]!=3 or buf[1]!=7: return false
  buf[1]=6
  if buf[1]!=6: return false
  var i:u32=0
  while running(i):
    let v=buf.as_mut_slice().take_mut(3)
    v[i]=as_u8(i)
    buf[3]+=1
    i+=1
    continue
  return buf[0]==0 and buf[1]==1 and buf[2]==2 and buf[3]==7
@export_abi
pub fn test_arena() -> bool:
  facets fuel
  var a:Arena[u8]=arena_new(0)
  if not a.push(3): return false
  let s=a.as_mut_slice()
  let c=s.tail_mut(0)
  c[0]=9
  let b=s.take(1)
  if b[0]!=9: return false
  if a.at(0)!=9: return false
  a.clear()
  if not a.push(8): return false
  return a.at(0)==8
"#;

#[test]
fn named_views_end_after_the_statement_and_write_back() {
    let t = Trial::new("view-ends");
    t.write("a.lsrk", VIEWS);
    t.run(LASER, &["test", "a.lsrk", "--json"], true);
    t.run(
        LASER,
        &[
            "build",
            "a.lsrk",
            "--lean",
            "--release",
            "--target=wasm32",
            "-o",
            "a.wasm",
        ],
        true,
    );
    t.write("run.cjs",r#"const a=require("node:assert/strict")
const w=new WebAssembly.Instance(new WebAssembly.Module(require("fs").readFileSync("a.wasm"))).exports
for(const f of ['test_views','test_arena']){
  const p=w.memory.grow(1)*65536
  a.equal(w['laser_'+f](p),0)
  a.equal(new Uint8Array(w.memory.buffer)[p],1)
}"#);
    t.run("node", &["run.cjs"], true);
}

#[test]
fn last_use_survives_branch_exits() {
    let t = Trial::new("view-exits");
    t.write(
        "a.lsrk",
        r#"sum Pick:
  First
  Last
fn update(edit a:Slice[u8],p:Pick)->u8:
  match p:
    Pick.First:
      let s=a.take_mut(2)
      s[0]=2
      a[1]=3
      return a[0]
    Pick.Last:
      let unused=a.take(1)
      a[0]=7
      return a[0]
pub fn test_exits()->bool:
  var a:FixedArray[u8,2]=fixed_new()
  if update(edit a:a.as_mut_slice(),p:Pick.First)!=2: return false
  if a[1]!=3: return false
  for i in 0..<2:
    let b=a.as_mut_slice()
    if i==0:
      b[i]=7
    a[i]+=1
    break
  if a[0]!=8: return false
  return update(edit a:a.as_mut_slice(),p:Pick.Last)==7
"#,
    );
    t.run(LASER, &["test", "a.lsrk"], true);
}

#[test]
fn descendants_and_siblings_cannot_release_a_live_view() {
    let t = Trial::new("live-views");
    for body in [
        "let v=a.as_slice()\n  let copy=v\n  let child=copy.tail(0)\n  let other=copy.take(1)\n  let n=child.len\n  a[0]=1\n  return other[0]==1",
        "let v=a.as_slice()\n  let w=a.as_slice()\n  let n=w.len\n  a[0]=1\n  return v.len==2",
        "let v=a.as_mut_slice()\n  let child=v.take_mut(1)\n  v[0]=1\n  return child.len>0",
        "let v=a.as_slice()\n  if v[0]==0:\n    a[0]=1\n  return true",
        "let v=a.as_slice()\n  for i in 0..<2:\n    let n=v.len\n    a[i]=1\n  return true",
        "let v=a.as_slice()\n  for i in 0..<2:\n    invariant i<=v.len\n    a[i]=1\n  return true",
        "let v=a.as_slice()\n  let b=v\n  if has(b):\n    let c=b.take(1)\n    a[0]=1\n    return c[0]==1\n  return true",
        "let v=a.as_slice()\n  while has(v):\n    a[0]=1\n    continue\n  return true",
        "let v=a.as_slice()\n  let n=use_both(v.len,bump(edit a:a.as_mut_slice()))\n  return n",
    ] {
        t.write("b.lsrk",&format!("fn has(v:Slice[u8])->bool:\n  return v.len>0\nfn bump(edit a:Slice[u8])->bool:\n  a[0]=1\n  return true\nfn use_both(n:u32,ok:bool)->bool:\n  return ok and n>0\npub fn run()->bool:\n  var a:FixedArray[u8,2]=fixed_new()\n  {body}\n"));
        let s = t.run(LASER, &["check", "b.lsrk"], false);
        assert!(s.contains("LSR1003"), "{body} {s}");
    }
}

#[test]
fn later_load_cannot_reuse_the_previous_value() {
    let t = Trial::new("new-index");
    t.write(
        "b.lsrk",
        r#"pub fn test_change()->u8:
  var a:FixedArray[u8,2]=fixed_new()
  let v=a.as_slice()
  let i=v[0]
  if i>=2: return 0
  a[0]=3
  return a[as_u32(a[0])]
"#,
    );
    let s = t.run(LASER, &["test", "b.lsrk", "--json"], false);
    assert!(s.contains("test_change 1 ") && s.contains("Bounds"), "{s}");
    t.write(
        "b.lsrk",
        &std::fs::read_to_string(t.0.join("b.lsrk"))
            .unwrap()
            .replace("  var a:", "  certify no_trap\n  var a:"),
    );
    let s = t.run(LASER, &["verify", "b.lsrk", "--lean", "--json"], false);
    assert!(s.contains("failed certify no_trap"), "{s}");
}

const PAIRS: &str = r#"record Pair:
  left:u32
  right:u32
record Outer:
  pair:Pair
  small:u8
fn bump(edit a:Slice[u32])->u32:
  let old=a[0]
  a[0]+=1
  return old
fn increment(edit x:u32)->u32:
  x+=1
  return x
pub fn test_capture()->bool:
  var x:u32=41
  let p=Pair(right:x,left:increment(edit x:))
  if p.right!=41 or p.left!=42 or x!=42: return false
  let q=Pair(left:x,right:increment(edit x:))
  return q.left==42 and q.right==43 and x==43
@export_abi
pub fn edit_then_trap(edit a:Slice[u32],x:u32)->u32:
  let p=Pair(right:bump(edit a:),left:4/x)
  return p.left
pub fn test_nested_length()->bool:
  var a:FixedArray[u8,2]=fixed_new()
  let v=a.as_mut_slice().take_mut(2)
  let p=Pair(right:v.take(1).len+1,left:0)
  a[0]=7
  return p.right==2 and a[0]==7
pub fn test_written()->bool:
  var a:FixedArray[u32,1]=fixed_new()
  let small:u8=7
  let p=Outer(small:,pair:Pair(right:bump(edit a:a.as_mut_slice()),left:bump(edit a:a.as_mut_slice())))
  return p.small==7 and p.pair.right==0 and p.pair.left==1 and a[0]==2
"#;

#[test]
fn every_field_once_in_source_order() {
    let t = Trial::new("labels");
    t.write("ok.lsrk", PAIRS);
    t.run(LASER, &["test", "ok.lsrk"], true);
    for (raw, code) in [
        ("right:2,right:3", "LSR0109"),
        ("right:2,lost:3", "LSR0109"),
        ("right:2", "LSR0106"),
        ("", "LSR0106"),
        ("right:2,3", "LSR0109"),
        ("right:false,left:2", "LSR0105"),
        ("edit right:2,left:3", "LSR0109"),
    ] {
        t.write(
            "err.lsrk",
            &format!("{PAIRS}\nfn bad()->Pair:\n  return Pair({raw})\n"),
        );
        let s = t.run(LASER, &["check", "err.lsrk"], false);
        assert!(s.contains(code), "{raw} {s}");
    }
    t.write("trap.lsrk",&format!("{PAIRS}\nfn make(x:u32)->Pair:\n  return Pair(right:4/x,left:x-1)\npub fn test_first()->u32:\n  let p=make(0)\n  return p.left\n"));
    let s = t.run(LASER, &["test", "trap.lsrk", "--json"], false);
    assert!(s.contains("test_first 3 ") && s.contains("Div"), "{s}");
    t.run(
        LASER,
        &[
            "build",
            "trap.lsrk",
            "--release",
            "--lean",
            "--target=wasm32",
            "-o",
            "order.wasm",
        ],
        true,
    );
    t.write("order.cjs",r#"const a=require("node:assert/strict")
const k=new WebAssembly.Instance(new WebAssembly.Module(require("fs").readFileSync("order.wasm"))).exports
const p=k.memory.grow(1)*65536
for (const f of [k.laser_test_written,k.laser_test_capture]) {
  new Uint8Array(k.memory.buffer)[p]=0
  a.equal(f(p),0)
  a.equal(new Uint8Array(k.memory.buffer)[p],1)
}
a.equal(k.laser_test_first(p),3)
const w=new Uint32Array(k.memory.buffer,p,4)
w.set([p+8,1,14,99])
a.equal(k.laser_edit_then_trap(p,0,p+12),3)
a.equal(w[2],15)
a.equal(w[3],99)"#);
    t.run("node", &["order.cjs"], true);
}

#[test]
fn only_offer_a_complete_shift_fix() {
    let t = Trial::new("shift-fix");
    for body in [
        "let a:bool=x>>2==y\n  return a",
        "var a=false\n  a=x>>2==y\n  return a",
        "if x>>2==y: return true\n  return false",
        "if x>>2==y:\n    return true\n  return false",
    ] {
        let program = format!("fn top(x,y:u32)->bool:\n  {body}\n");
        t.write("s.lsrk", &program);
        let log = t.run(LASER, &["check", "s.lsrk"], false);
        assert!(log.contains("Write `(x>>2)==y`"), "{body} {log}");
        t.write("s.lsrk", &program.replace("x>>2", "(x>>2)"));
        t.run(LASER, &["check", "s.lsrk"], true);
    }
    for (source, fix) in [
        ("x>>2==y", "(x>>2)==y"),
        ("x<<1==y>>1", "(x<<1)==(y>>1)"),
        ("x==y>>1", "x==(y>>1)"),
        ("x&1==y", ""),
        ("x>>2==y // comment", ""),
        ("x>>2+1==y", ""),
    ] {
        let write = |s: &str| t.write("s.lsrk", &format!("fn top(x,y:u32)->bool:\n  return {s}\n"));
        write(source);
        let log = t.run(LASER, &["check", "s.lsrk"], false);
        assert!(log.contains("LSR0010"), "{log}");
        if fix.is_empty() {
            assert!(!log.contains("Write `"), "{log}");
        } else {
            assert!(log.contains(&format!("Write `{fix}`")), "{log}");
            write(fix);
            t.run(LASER, &["check", "s.lsrk"], true);
        }
    }
}

#[test]
fn shift_value_and_beam_controls() {
    let t = Trial::new("shift-beam");
    t.write("k.lsrk","fn top(x,y:u32)->bool:\n  return (x>>2)==y\npub fn test_group()->bool:\n  return top(x:9,y:2) and not top(x:9,y:9)\n");
    t.run(LASER, &["test", "k.lsrk"], true);
    t.write(
        "beam.lsr",
        "pub fn top(x:u32,y:u32) -> bool { return x>>2==y; }\n",
    );
    let log = t.run(LASER, &["check", "beam.lsr"], false);
    assert!(log.contains("LSR0010") && !log.contains("Write `"), "{log}");
}
