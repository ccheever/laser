//! @ref LLP 0043.025.007#revised-comparisons — loans, stopping and contract identity.
use super::{LASER, Trial};

const SOURCE: &str = r#"fn each(n:u32, edit log:Slice[u32], hit:fn(i:u32,edit log:Slice[u32])->bool) -> u32:
  facets no_gc, fuel
  for i in 0..<n:
    if hit(i:,edit log:): return i
  return n
fn stop(i:u32,edit log:Slice[u32]) -> bool:
  facets no_gc, fuel
  requires i<3
  log[i]=i+1
  return i==2
fn all_ids(i:u32,edit log:Slice[u32]) -> bool:
  facets no_gc, fuel
  requires i<4
  log[i]=i+10
  return false
pub fn test_visit() -> bool:
  facets no_gc, fuel
  var a:FixedArray[u32,5]=fixed_new()
  a[4]=55
  let first=each(4,edit log:a.as_mut_slice(),hit:stop)
  if first!=2 or a[0]!=1 or a[1]!=2 or a[2]!=3 or a[3]!=0: return false
  let second=each(4,edit log:a.as_mut_slice(),hit:all_ids)
  if second!=4 or a[3]!=13 or a[4]!=55: return false
  let third=each(1,edit log:a.as_mut_slice(),hit:stop)
  return third==1 and a[0]==1 and a[1]==11
fn permit(j:u32) -> bool:
  requires j!=7
  return j>1
fn take(id:u32,pred:fn(u32)->bool,j:u32) -> bool:
  if j==id: return true
  return pred(j)
pub fn test_contact() -> bool:
  return take(7,permit,7) and not take(7,permit,1) and take(7,permit,2)
"#;

#[test]
fn operation_checks_are_charged_to_the_concrete_visit() {
    let t = Trial::new("static-visitors");
    t.write("visitor.lsrk", SOURCE);
    let log = t.run(LASER, &["test", "visitor.lsrk", "--json"], true);
    assert!(log.contains(r#""passed":2"#), "{log}");
    let proof = t.run(LASER, &["verify", "visitor.lsrk", "--lean"], true);
    assert!(!proof.contains("LEAN_RECURSIVE_OR_FORWARD_CALL"), "{proof}");
    t.write(
        "visitor.lsrk",
        &SOURCE.replace("return i==2", "return false"),
    );
    let bad = t.run(LASER, &["test", "visitor.lsrk", "--json"], false);
    assert!(bad.contains("precondition failed on `stop`"), "{bad}");
    assert_eq!(bad.matches("test_visit 4 0").count(), 2, "{bad}");
}

// @ref LLP 0043.028.001#trial — the earlier argument must survive a
// mutation during the next one even for a record passed indirectly.
#[test]
fn imported_record_snapshot_before_a_later_edit() {
    let t = Trial::new("forward-records");
    t.write(
        "fields.lsrk",
        r#"pub record Leaf:
  x:u64
  y:u64
pub record Wide:
  leaf:Leaf
  mark:u64
"#,
    );
    t.write(
        "capture.lsrk",
        r#"from "fields.lsrk" import Wide, Leaf
fn increment(edit w:Wide)->u64:
  w.mark+=1
  return w.mark
fn frozen(a:Wide,b:u64)->bool:
  return a.mark==41 and b==42 and a.leaf.y==7
fn check(x:Wide,cmp:fn(a:Wide,b:u64)->bool)->bool:
  var w=x
  let ok=cmp(a:w,b:increment(edit w:))
  return ok and w.mark==42
fn outer(x:Wide,pred:fn(a:Wide,b:u64)->bool)->bool:
  return check(x,pred)
@export_abi
pub fn test_capture()->bool:
  let x=Wide(leaf:Leaf(x:6,y:7),mark:41)
  return outer(x,frozen) and x.mark==41

"#,
    );
    let tests = t.run(LASER, &["test", "capture.lsrk", "--json"], true);
    assert!(tests.contains(r#""passed":1"#), "{tests}");
    let proof = t.run(LASER, &["verify", "capture.lsrk", "--lean", "--json"], true);
    assert!(
        proof.contains(r#""template":"check","target":"frozen""#),
        "{proof}"
    );
    assert!(!proof.contains(r#""module":"fields""#), "{proof}");
    t.run(
        LASER,
        &[
            "build",
            "capture.lsrk",
            "--lean",
            "--release",
            "--target=wasm32",
            "-o",
            "capture.wasm",
        ],
        true,
    );
    t.write("run.cjs",r#"const assert=require('node:assert/strict')
const e=new WebAssembly.Instance(new WebAssembly.Module(require('node:fs').readFileSync('capture.wasm'))).exports
const p=e.memory.grow(1)*65536
assert.equal(e.laser_test_capture(p),0)
assert.equal(new Uint8Array(e.memory.buffer)[p],1)"#);
    t.run("node", &["run.cjs"], true);
}

// @ref LLP 0043.028.002#reconciliation — identical spans, different
// requirements. Count sites even if the concrete no_trap claim fails.
#[test]
fn distinguish_the_same_source_at_different_targets() {
    let t = Trial::new("check-owners");
    let src = r#"fn check(n:u32,pred:fn(u32)->bool)->bool:
  return pred(n)
fn relay(n:u32,op:fn(u32)->bool)->bool:
  return check(n,op)
fn odd(n:u32)->bool:
  requires n!=0
  return (n&1)==1
fn plain(n:u32)->bool:
  return n==0
pub fn test_proof()->bool:
  return relay(1,odd) and relay(0,plain)
fn narrow(x:u64)->usize:
  return usize_from_u64(x)

"#;
    t.write(
        "read.cjs",
        r#"const assert=require('node:assert/strict')
const v=JSON.parse(require('node:fs').readFileSync('report.json','utf8'))
const rows=v.lean_functions
assert.equal(rows.length,v.pointer_width===32?9:8)
assert.equal(rows.some(r=>r.fn==='usize_from_u64'),v.pointer_width===32)
for(const [i,r] of rows.entries()){
  assert.equal(r.fn_id,i)
  assert.equal(r.module,'proof')
  assert.equal(r.cutpoints_ok,true)
  assert.equal(r.residual_sites,r.total_sites-r.approved_sites)
}
for(const key of ['approved_sites','total_sites']){
  assert.equal(rows.reduce((n,r)=>n+r[key],0),v['lean_'+key])
}
assert.ok(rows.some(r=>r.fn==='plain' && r.template===null && r.target===null && !r.total_sites))
for(const target of ['odd','plain']){
  const matches=rows.filter(r=>r.target===target&&r.template==='check')
  assert.equal(matches.length,1)
  const [r]=matches
  assert.equal(r.total_sites,1)
  assert.equal(r.residual_sites,Number(target==='odd'))
  if (!v.ok && target==='odd') assert.equal(v.certification_details[0].fn_id,r.fn_id)
}"#,
    );
    for width in ["--target=native64", "--target=wasm32"] {
        for text in [
            src.to_string(),
            src.replace(
                "relay(1,odd) and relay(0,plain)",
                "relay(0,plain) and relay(1,odd)",
            ),
        ] {
            for claim in [false, true] {
                let s = if claim {
                    text.replace("return pred(n)", "certify no_trap\n  return pred(n)")
                } else {
                    text.clone()
                };
                t.write("proof.lsrk", &s);
                let report = t.run(
                    LASER,
                    &["verify", "proof.lsrk", width, "--lean", "--json"],
                    !claim,
                );
                t.write("report.json", &report);
                t.run("node", &["read.cjs"], true);
            }
        }
    }
    t.write("proof.lsrk", src);
    let tier = t.run(
        LASER,
        &[
            "verify",
            "proof.lsrk",
            "--target=native64",
            "--tier1-only",
            "--json",
        ],
        false,
    );
    assert!(!tier.contains("lean_functions"));
}

// @ref LLP 0041#operand-order — check the original value, a later edit
// and a failing first operand independently of backend agreement.
#[test]
fn arithmetic_shift_reads_the_value_before_the_count() {
    let t = Trial::new("shift-order");
    let src = r#"record Signed:
  v:i32
fn change(edit w:Signed)->u32:
  w.v=8
  return 1
fn compare(x:Signed)->bool:
  var w=x
  let val=shr_arith(w.v,change(edit w:))
  return val==2 and w.v==8
fn apply(x:Signed,op:fn(Signed)->bool)->bool:
  return op(x)
fn relay(x:Signed,op:fn(Signed)->bool)->bool:
  return apply(x,op)
pub fn test_order()->bool:
  return relay(Signed(v:4),compare)
fn count(edit a:Slice[u32])->u32:
  a[0]=9
  return 1
@export_abi
pub fn shifted(edit a:Slice[u32], x:i64)->i64:
  return shr_arith(8/x,count(edit a:))
"#;
    t.write("arithmetic.lsrk", src);
    t.run(LASER, &["test", "arithmetic.lsrk"], true);
    t.run(
        LASER,
        &[
            "build",
            "arithmetic.lsrk",
            "--target=wasm32",
            "--lean",
            "--release",
            "-o",
            "order.wasm",
        ],
        true,
    );
    t.write("check.cjs",r#"const assert=require('node:assert/strict')
const e=new WebAssembly.Instance(new WebAssembly.Module(require('node:fs').readFileSync('order.wasm'))).exports
const p=e.memory.grow(1)*65536
assert.equal(e.laser_test_order(p),0)
assert.equal(new Uint8Array(e.memory.buffer)[p],1)
const w=new Uint32Array(e.memory.buffer,p,6)
w.set([p+8,1,12,0,71,0])
assert.equal(e.laser_shifted(p,0n,p+16),3)
assert.equal(w[2],12)
assert.equal(w[4],71)
assert.equal(e.laser_shifted(p,2n,p+16),0)
assert.equal(w[2],9)
assert.equal(w[4],2)"#);
    t.run("node", &["check.cjs"], true);
}
