//! @ref LLP 0040.002.000#trial-contract
use super::{LASER, Trial};
use laser_pilot::{ExecOutcome, PilotState, Val};

const POSE: &str = "record Inner:
  stamp:u64
  mark:u8
record Pose:
  t:Inner
  odd:u8
  x:f32
  w:f64
fn bump(edit rows:Slice[Pose],i:u32) -> u32:
  var p=rows[i]
  var t=p.t
  t.mark=t.mark+%1
  p.t=t
  rows[i]=p
  return as_u32(rows[i].t.mark)
pub fn read(rows:Slice[Pose],i:u32) -> u32:
  return as_u32(rows[i].t.mark)
pub fn edit_one(edit rows:Slice[Pose],i:u32) -> u32:
  return bump(edit rows:,i:)
pub fn total(rows:Slice[Pose]) -> u32:
  facets no_gc
  certify no_alloc, no_trap
  var sum:u32=0
  for i in 0..<rows.len:
    sum=sum+%as_u32(rows[i].t.mark)
  return sum
pub fn replace(edit dst:Slice[Pose],src:Slice[Pose]) -> u32:
  dst[0]=src[0]
  dst[1]=src[1]
  return dst.len
pub fn both(a,b:Slice[Pose]) -> u32:
  return a.len+%b.len
pub fn change(edit rows:Slice[Pose]) -> u32:
  var acc:u32=0
  for i in 0..<rows.len:
    acc=acc+%bump(edit rows:,i:)
  return acc
";

#[test]
fn nested_rows_keep_identity_and_diagnose_the_rejected_path() {
    let t = Trial::new("row-shapes");
    for (text, expected) in [
        (POSE.replace("rows[i]=p", "rows[i]=t"), "LSR0105"),
        (
            POSE.replace(
                "rows:Slice[Pose],i:u32) -> u32:\n  return as_u32(rows",
                "rows:Slice[Pose],i:u64) -> u32:\n  return as_u32(rows",
            ),
            "row index",
        ),
        (POSE.replace("record Inner:", "slab Inner:"), "nested field"),
        (
            POSE.replace("record Pose:", "slab Pose:"),
            "Slice requires an ordinary row",
        ),
        (
            format!(
                "{POSE}pub fn bad(edit a:Slice[Pose]) -> u32:\n  return replace(edit dst:a,src:a)\n"
            ),
            "LSR0105",
        ),
        (
            format!("{POSE}pub fn bad(a:Slice[Pose]) -> u32:\n  a[0]=a[1]\n  return 0\n"),
            "LSR0107",
        ),
        (
            format!("{POSE}pub fn bad(a:Slice[Pose]) -> Slice[Pose]:\n  return a\n"),
            "LSR1002",
        ),
        (
            format!(
                "{POSE}fn two(edit a:Slice[Pose],edit b:Slice[Pose]) -> u32:\n  return 0\npub fn bad(edit a:Slice[Pose]) -> u32:\n  return two(edit a:,edit b:a)\n"
            ),
            "LSR1003",
        ),
        (
            format!(
                "{POSE}record Twin:\n  t:Inner\n  odd:u8\n  x:f32\n  w:f64\npub fn bad(a:Slice[Twin]) -> u32:\n  return total(a)\n"
            ),
            "LSR0105",
        ),
    ] {
        t.write("bad.lsrk", &text);
        let log = t.run(LASER, &["check", "bad.lsrk"], false);
        assert!(log.contains(expected), "{expected} {log}");
    }
    let mut huge = String::from("record R0:\n  n:u64\n");
    for j in 1..=31 {
        let i = j - 1;
        huge += &format!("record R{j}:\n  a:R{i}\n  b:R{i}\n");
    }
    huge += "pub fn count(a:Slice[R31]) -> u32:\n  return a.len\n";
    t.write("huge.lsrk", &huge);
    assert!(
        t.run(LASER, &["check", "huge.lsrk"], false)
            .contains("row stride")
    );
    for view in ["Slice", "SlabView"] {
        t.write("bad.lsrk",&format!("record Bad:\n  flag:bool\nrecord Outer:\n  inner:Bad\npub fn get(rows:{view}[Outer])->u32:\n  return rows.len\n"));
        let log = t.run(LASER, &["check", "bad.lsrk"], false);
        assert!(
            log.contains(&format!("{view}[Outer]")) && log.contains("Outer.inner.flag"),
            "{log}"
        );
    }
    t.write(
        "bad.lsrk",
        &POSE.replace("rows[i].t.mark", "rows[rows.len].t.mark"),
    );
    let log = t.run(LASER, &["verify", "bad.lsrk", "--lean"], false);
    assert!(log.contains("no_trap"), "{log}");
}

#[test]
fn pilot_forwards_the_whole_row_loan_and_preserves_other_fields() {
    let beam = laser_syntax::compact::lower(POSE).unwrap();
    let m = laser_ir::elaborate::elaborate_k("pose", &beam, &[], None).0;
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    let mut pilot = PilotState::new(&m, 10000);
    for bits in [
        (-0.0f64).to_bits(),
        0x7ff8_0000_0000_0123,
        0x7ff0_0000_0000_0123,
    ] {
        let row = |v| {
            Val::Record(
                m.records[1].id,
                vec![
                    Val::Record(m.records[0].id, vec![Val::Int(11), Val::Int(v)]),
                    Val::Int(8),
                    Val::Float(-0.0),
                    Val::Float(f64::from_bits(bits)),
                ],
            )
        };
        let mut a = [Val::Slice(vec![row(7), row(255)]), Val::Int(1)];
        assert_eq!(
            pilot.eval_fn("read", &mut a),
            ExecOutcome::Return(Val::Int(255))
        );
        let (out, _) = pilot.eval_fn_with_trace("edit_one", &mut a);
        assert_eq!(out, ExecOutcome::Return(Val::Int(0)));
        let Val::Slice(rows) = &a[0] else { panic!() };
        for (i, r) in rows.iter().enumerate() {
            let Val::Record(_, f) = r else { panic!() };
            let Val::Record(_, t) = &f[0] else { panic!() };
            assert_eq!(t, &[Val::Int(11), Val::Int(if i == 0 { 7 } else { 0 })]);
            assert_eq!(f[1], Val::Int(8));
            let (Val::Float(x), Val::Float(w)) = (&f[2], &f[3]) else {
                panic!()
            };
            assert_eq!(x.to_bits(), (-0.0f64).to_bits());
            assert_eq!(w.to_bits(), bits);
        }
    }
}

#[test]
fn actual_exports_check_stride_aliases_and_nested_updates() {
    let t = Trial::new("row-abi");
    t.write("pose.lsrk", POSE);
    t.run(
        LASER,
        &[
            "build",
            "pose.lsrk",
            "--lean",
            "--release",
            "--static-lib",
            "./libpose.a",
            "--emit-abi",
            ".",
        ],
        true,
    );
    t.run(
        LASER,
        &[
            "build",
            "pose.lsrk",
            "--lean",
            "--release",
            "--target=wasm32",
            "-o",
            "pose.wasm",
        ],
        true,
    );
    t.write(
        "host.rs",
        r#"
mod k { include!("pose.rs"); }
fn main(){
    let mut p=[k::Pose::default();2];
    for bits in [0x80000000,0x7fc00123,0x7f800123] {
        p[1].t.mark=255;
        p[1].odd=89;
        p[1].x=f32::from_bits(bits);
        p[1].w=-0.0;
        assert_eq!(k::read(&p,1),Ok(255));
        assert_eq!(k::edit_one(&mut p,1),Ok(0));
        assert_eq!(p[1].odd,89);
        assert_eq!(p[1].x.to_bits(),bits);
        assert_eq!(p[1].w.to_bits(),(-0.0f64).to_bits());
    }
    assert_eq!(k::total(&[]),Ok(0));
    assert!(k::edit_one(&mut p,2).is_err());
}"#,
    );
    t.run(
        "rustc",
        &[
            "--edition=2024",
            "-O",
            "host.rs",
            "-Lnative=.",
            "-lstatic=pose",
            "-o",
            "host",
        ],
        true,
    );
    t.write(
        "alias.rs",
        r#"mod k {include!("pose.rs");}
fn main(){
    let mut p=[k::Pose::default();2];
    let _=k::replace(&mut p,&p);
}"#,
    );
    assert!(
        t.run(
            "rustc",
            &["--edition=2024", "--emit=metadata", "alias.rs"],
            false
        )
        .contains("E0502")
    );
    t.run("./host", &[], true);
    t.write("check.js",r#"
const fs=require('node:fs'),assert=require('node:assert/strict')
const m=new WebAssembly.Module(fs.readFileSync("pose.wasm"))
assert.deepEqual(WebAssembly.Module.imports(m),[])
const e=new WebAssembly.Instance(m).exports
const start=e.memory.grow(1)*65536, d=new DataView(e.memory.buffer)
const p=start+32,rows=start+128,rhs=rows+64
const out=start+64
function write(p,x){d.setUint32(p,x,true)}
function u(p){return d.getUint32(p,true)}
function desc(p,b,n){write(p,b);write(p+4,n)}
desc(p,rows,2)
desc(p+8,rhs,2)
function fill(at,m,f,w){
 d.setBigUint64(at,12345678n,true)
 d.setUint8(at+8,m);d.setUint8(at+16,57);write(at+20,f);d.setBigUint64(at+24,w,true)
}
function check(at,m,f,w){
 assert.equal(d.getBigUint64(at,true),12345678n)
 assert.equal(d.getUint8(at+8),m);assert.equal(d.getUint8(at+16),57)
 assert.equal(u(at+20),f);assert.equal(d.getBigUint64(at+24,true),w)
}
for(let [f,w] of [[0x80000000,0x8000000000000000n],[0x7fc00123,0x7ff8000000000123n],[0x7f800123,0x7ff0000000000123n]]) {
 fill(rows,11,f,w);fill(rows+32,255,f,w)
 assert.equal(e.laser_read(p,1,out),0);assert.equal(u(out),255)
 assert.equal(e.laser_edit_one(p,1,out),0);assert.equal(u(out),0)
 check(rows,11,f,w);check(rows+32,0,f,w)
 assert.equal(e.laser_change(p,out),0);assert.equal(u(out),13)
 check(rows,12,f,w);check(rows+32,1,f,w)
}
assert.equal(e.laser_total(p,out),0);assert.equal(u(out),13)
assert.equal(e.laser_both(p,p,out),0);assert.equal(u(out),4)
assert.equal(e.laser_replace(p,p,out),4)
assert.equal(e.laser_total(p,rows+32),4)
assert.equal(e.laser_edit_one(p,2,out),1)
fill(rhs,45,0,0n)
desc(p+8,rhs,1)
assert.equal(e.laser_replace(p,p+8,out),1)
check(rows,45,0,0n)
desc(p,0,0);assert.equal(e.laser_total(p,out),0);assert.equal(u(out),0)
for(let [a,n] of [[0,1],[rows+1,1],[rows,67108864],[rows,134217728],[0xfffffff0,1]]){
 desc(p,a,n)
 assert.equal(e.laser_total(p,out),4)
}
"#);
    t.run("node", &["check.js"], true);

    t.write("same.lsrk","record Inner:\n  stamp:u64\n  mark:u8\npub fn sample(a:Slice[Inner]) -> u32:\n  return a.len\n");
    t.run(
        LASER,
        &[
            "build",
            "same.lsrk",
            "--release",
            "--lean",
            "--emit-abi",
            ".",
        ],
        true,
    );
    for (first, last) in [("pose", "same"), ("same", "pose")] {
        t.write(
            "pair.c",
            &format!("#include \"{first}.h\"\n#include \"{last}.h\"\n"),
        );
        let log = t.run("clang", &["-std=c11", "-fsyntax-only", "pair.c"], false);
        assert!(log.contains("Inner"), "{log}");
    }
}

// @ref LLP 0040.002.001#final-bounds-on-the-trial — evaluate the index,
// then the replacement and finally the write. A view borrows its backing.
const LOCAL: &str = r#"
record Private:
  value:u64
pub fn test_private() -> bool:
  var left:FixedArray[Private,4]=fixed_new()
  var right:FixedArray[Private,4]=fixed_new()
  left[2]=Private(value:77)
  right[2]=left[2]
  left[2]=Private(value:1)
  let p=right.as_slice()
  return p[2].value==77
record Point:
  x: u8
  y: u64
  z: f32
fn read(p:Slice[Point],i:u32) -> Point:
  return p[i]
fn via(p:Slice[Point],i:u32) -> Point:
  return read(p:,i:)
@export_abi
pub fn fetch(i:u32) -> u64:
  var a:FixedArray[Point,4]=fixed_new()
  let b=a[1]
  a[1]=Point(x:7,y:11,z:2.0)
  a[2]=via(p:a.as_slice(),i:1)
  let view=a.as_slice()
  let c=via(p:view,i:)
  if b.y!=0 or b.x!=0 or f32_to_bits(b.z)!=0 or view.len!=4: return 999
  return c.y
pub fn test_local() -> bool:
  return fetch(1)==11 and fetch(2)==11 and fetch(3)==0
fn side(edit rows:Slice[Point], edit counter: Slice[u32], x:u32) -> Point:
  rows[0]=Point(x:1,y:6,z:0.0)
  counter[0]=1
  return Point(x:1,y:as_u64(8/x),z:0.0)
@export_abi
pub fn replace_at(edit counter: Slice[u32], i:u32, x:u32) -> u64:
  var data:FixedArray[Point,2]=fixed_new()
  data[i+1]=side(edit rows:data.as_mut_slice(),edit counter:,x:x+(x>>31))
  return data[0].y+%data[1].y
pub fn test_reset() -> bool:
  let empty: FixedArray[Point,1]=fixed_new()
  for i in 0..<4:
    var a: FixedArray[Point,2]=fixed_new()
    if a[0].x!=0 or a.len!=2: return false
    if i>0:
      let r=a.as_slice()
      if r[0].y!=0: return false
    a[0]=Point(x:2,y:3,z:4.0)
    a[0].x=8
    if a[0].x!=8 or a[0].y!=3 or a[0].z!=4.0: return false
  return empty[0].y==0
"#;

#[test]
fn fixed_rows_zero_copy_borrow_and_check_in_order() {
    use laser_pilot::PilotTrap;
    let t = Trial::new("local-row");
    t.build(LOCAL, true);
    let header = std::fs::read_to_string(t.0.join("decision.h")).unwrap();
    assert!(!header.contains("SlabView_Private"));
    t.run(LASER, &["test", "decision.lsrk", "--json"], true);
    let beam = laser_syntax::compact::lower(LOCAL).unwrap();
    let m = laser_ir::elaborate_k("decision", &beam, &[], None).0;
    let mut pilot = PilotState::new(&m, 1_000_000);
    for (i, x, st) in [
        (0, 2, 0),
        (1, 1, 1),
        (u32::MAX, 0, 2),
        (1, 0, 3),
        (0, u32::MAX, 2),
    ] {
        let mut args = [
            Val::Slice(vec![Val::Int(0)]),
            Val::Int(i.into()),
            Val::Int(x.into()),
        ];
        let got = pilot.eval_fn("replace_at", &mut args);
        assert_eq!(args[0], Val::Slice(vec![Val::Int(i128::from(st == 0))]));
        match st {
            0 => assert_eq!(got, ExecOutcome::Return(Val::Int(10))),
            1 => assert!(matches!(got, ExecOutcome::Trap(PilotTrap::Bounds { .. }))),
            2 => assert!(matches!(got, ExecOutcome::Trap(PilotTrap::Overflow { .. }))),
            _ => assert!(matches!(got, ExecOutcome::Trap(PilotTrap::DivByZero))),
        }
    }
    t.write(
        "local.c",
        r#"#include "decision.h"
#include <assert.h>
int main(void){
  uint64_t v=0;
  uint32_t counter=0;
  LaserMutSliceU32 c={&counter,1};
  assert(laser_fetch(4,&v)==LASER_TRAP_BOUNDS);
  assert(laser_replace_at(c,0,UINT32_MAX,&v)==LASER_TRAP_OVERFLOW && counter==0);
  assert(laser_replace_at(c,UINT32_MAX,0,&v)==LASER_TRAP_OVERFLOW && counter==0);
  assert(laser_replace_at(c,1,0,&v)==LASER_TRAP_DIVZERO && counter==1);
  counter=0;
  assert(laser_replace_at(c,1,1,&v)==LASER_TRAP_BOUNDS && counter==1);
  assert(laser_replace_at(c,0,2,&v)==0 && v==10);
}"#,
    );
    t.run("cc", &["local.c", "libdecision.a", "-o", "local"], true);
    t.run("./local", &[], true);
    t.run(
        LASER,
        &[
            "build",
            "decision.lsrk",
            "--target=wasm32",
            "--release",
            "--lean",
            "-o",
            "local.wasm",
        ],
        true,
    );
    t.write("local.cjs",r#"
const assert=require("node:assert/strict")
const e=new WebAssembly.Instance(new WebAssembly.Module(require("node:fs").readFileSync("local.wasm"))).exports
const p=e.memory.grow(1)*65536,u=new Uint32Array(e.memory.buffer,p,6)
u.set([p+8,1])
for (const [i,x,st] of [[0,2,0],[1,1,1],[0xffffffff,0,2],[0,0xffffffff,2],[1,0,3]]) {
 u[2]=0
 assert.equal(e.laser_replace_at(p,i,x,p+16),st)
 assert.equal(u[2],st===2?0:1)
 if(!st)assert.equal(u[4],10)
}
for(const [i,n] of [0,11,11,0].entries()) {
 assert.equal(e.laser_fetch(i,p+16),0)
 assert.equal(u[4],n)
}
assert.equal(e.laser_fetch(4,p+16),1)
assert.equal(e.laser_test_reset(p+16),0)
assert.equal(new Uint8Array(e.memory.buffer)[p+16],1)
"#);
    t.run("node", &["local.cjs"], true);
}

#[test]
fn fixed_rows_enforce_scope_shape_identity_and_padded_bytes() {
    let t = Trial::new("row-limits");
    let base = "record Row:\n  a:u64\n  b:u8\nrecord Twin:\n  a:u64\n  b:u8\n";
    let decl = "var a:FixedArray[Row,256]=fixed_new()";
    let source = |body: &str| format!("{base}pub fn probe()->u32:\n  {body}\n  return 0\n");
    let valid = source(decl);
    t.build(&valid, true);
    for bad in [
        "let b=a",
        "a=a",
        "a=fixed_new()",
        "a[0]=Twin(a:0,b:0)",
        "let x=a.as_mut_slice()",
        "let x=a.as_slice(1)",
        "let x=a.as_slice()\n  let y=x",
        "let x=a.as_slice()\n  a[0]=a[1]",
        "let x=a[true]",
        "let x=as_u32(a.as_slice())",
        "let x=a.other",
        "var b:FixedArray[Row,1]=fixed_new()",
    ] {
        t.write("bad.lsrk", &source(&format!("{decl}\n  {bad}")));
        t.run(LASER, &["check", "bad.lsrk"], false);
    }
    for bad in [
        valid.replace("256", "0"),
        valid.replace("256", "257"),
        valid.replace("256", "1048576"),
        valid.replace("fixed_new()", "fixed_new(1)"),
        valid
            .replace("var a:", "let a:")
            .replace("return 0", "a[0]=a[1]\n  return 0"),
        valid.replacen("b:u8", "b:bool", 1),
        valid.replacen("b:u8", "b:Twin", 1),
        valid
            .replace("probe()->u32", "probe()->Slice[Row]")
            .replace("return 0", "return a.as_slice()"),
        format!("{base}pub fn f(a:FixedArray[Row,1]) -> u32:\n  return a.len\n"),
    ] {
        t.write("bad.lsrk", &bad);
        t.run(LASER, &["check", "bad.lsrk"], false);
    }
    let bigger = valid.replacen("b:u8", "b:u8\n  c:u64", 1);
    assert!(t.build(&bigger, false).contains("4096"));
    t.build(&valid, true);
}

// @ref LLP 0043.025.010#construction — count occurrences, not type IDs.
#[test]
fn fixed_rows_bound_construction_separately_from_storage() {
    let t = Trial::new("row-cost");
    let mut types = String::from("record R1:\n  x:u8\n");
    for i in 2..=9 {
        types.push_str(&format!("record R{i}:\n  x:R{}\n", i - 1));
    }
    types.push_str("record Pair:\n  x:R1\n  y:R1\n");
    let check = |ty: &str, n: u32, other: &str, ok: bool| {
        t.write("cost.lsrk", &format!("{types}pub fn size()->u32:\n  let a:FixedArray[{ty},{n}]=fixed_new()\n  {other}return a.len\n"));
        t.run(LASER, &["check", "cost.lsrk"], ok)
    };
    check("R8", 1, "", true);
    let deep = format!(
        "{types}pub fn test_deep()->bool:\n  let a:FixedArray[R8,1]=fixed_new()\n  return a[0].x.x.x.x.x.x.x.x==0\n"
    );
    t.write("cost.lsrk", &deep);
    t.run(LASER, &["test", "cost.lsrk", "--json"], true);
    t.write("cost.lsrk", &deep.replace("x:u8", "x:bool"));
    assert!(
        t.run(LASER, &["check", "cost.lsrk"], false)
            .contains("R8.x.x.x.x.x.x.x.x")
    );
    assert!(check("R9", 1, "", false).contains("8 levels"));
    check("R1", 4096, "", true);
    // 2,730 wrappers cost 8,190 values. The extra R2 costs three.
    check("R2", 2730, "let b:FixedArray[R1,1]=fixed_new()\n  ", true);
    assert!(check("R2", 2730, "let b:FixedArray[R2,1]=fixed_new()\n  ", false).contains("8192"));
    check("Pair", 1638, "", true);
    assert!(check("Pair", 1639, "", false).contains("8192"));
    let branches = format!(
        "{types}pub fn size(x:bool)->u32:
  if x:
    let a:FixedArray[R2,1500]=fixed_new()
    return a.len
  else:
    let b:FixedArray[R2,1500]=fixed_new()
    return b.len
"
    );
    t.write("cost.lsrk", &branches);
    assert!(
        t.run(LASER, &["check", "cost.lsrk"], false)
            .contains("8192")
    );
}

const WRITE_LOCAL: &str = r#"record Leaf:
  x:f32
  n:u32
record Row:
  a:Leaf
  b:Leaf
fn put(edit rows:Slice[Row],i,n:u32)->bool:
  let old=rows[i]
  rows[i]=Row(a:old.b,b:Leaf(x:1.0,n:old.b.n+%n))
  return false
fn both(edit l:Slice[Row],edit r:Slice[Row])->bool:
  let a=put(edit rows:l,i:0,n:4)
  return put(edit rows:r,i:0,n:9)
fn copy(s:Slice[Row],edit d:Slice[Row])->bool:
  d[0]=s[0]
  return true
fn read(s:Slice[Row])->u32:
  return s[1].b.n
pub fn test_write()->bool:
  var y:FixedArray[Row,2]=fixed_new()
  for i in 0..<3:
    var x:FixedArray[Row,2]=fixed_new()
    let old=x[1]
    if read(s:x.as_slice())!=0: return false
    if f32_to_bits(x[1].b.x)!=0: return false
    if put(edit rows:x.as_mut_slice(),i:1,n:3): return false
    if put(edit rows:x.as_mut_slice(),i:1,n:5): return false
    if both(edit l:x.as_mut_slice(),edit r:y.as_mut_slice()): return false
    if (i==0 and y[0].b.n!=9) or (i!=0 and y[0].b.n!=13): return false
    if old.b.n!=0 or x[0].b.n!=4 or x[1].a.n!=3 or x[1].b.n!=8: return false
    if f32_to_bits(x[1].a.x)!=0x3f800000: return false
    if not copy(s:x.as_slice(),edit d:y.as_mut_slice()): return false
    if y[0].b.n!=4 or y[1].b.n!=0: return false
    x[1]=Row(a:old.a,b:Leaf(x:f32_from_bits(0x80000000),n:7))
    if f32_to_bits(x[1].b.x)!=0x80000000: return false
  return true
"#;

#[test]
fn fixed_rows_synchronous_edits_require_an_exclusive_place() {
    let t = Trial::new("row-edits");
    t.build(WRITE_LOCAL, true);
    t.run(LASER, &["test", "decision.lsrk", "--json"], true);
    let call = "put(edit rows:x.as_mut_slice(),i:1,n:3)";
    for bad in [
        "put(edit rows:x.as_mut_slice(),i:1,n:x[0].b.n)",
        "put(edit rows:x.as_mut_slice(),i:1,n:read(s:x.as_slice()))",
        "put(edit rows:x.as_mut_slice(0),i:1,n:3)",
        "put(rows:x.as_mut_slice(),i:1,n:3)",
        "put(i:1,edit rows:x.as_mut_slice(),n:3)",
        "put(edit rows:x.as_mut_slice(),n:3,i:1)",
        "both(edit l:x.as_mut_slice(),edit r:x.as_mut_slice())",
        "copy(s:x.as_slice(),edit d:x.as_mut_slice())",
        "put(edit rows:x.as_mut_slice(),i:1,n:read(s:y.as_slice())+x[0].b.n)",
    ] {
        t.write("decision.lsrk", &WRITE_LOCAL.replace(call, bad));
        t.run(LASER, &["check", "decision.lsrk"], false);
    }
    for bad in [
        WRITE_LOCAL.replace("var x:", "let x:"),
        WRITE_LOCAL.replace("let old=x[1]", "let old=x[1]\n    let active=x.as_slice()"),
        WRITE_LOCAL.replace(
            "let old=x[1]",
            "let old=x[1]\n    let alias=x.as_mut_slice()",
        ),
        WRITE_LOCAL
            .replace(
                "fn put(edit rows:Slice[Row]",
                "record Twin:\n  a:Leaf\n  b:Leaf\nfn put(edit rows:Slice[Twin]",
            )
            .replace("rows[i]=Row(", "rows[i]=Twin("),
    ] {
        t.write("decision.lsrk", &bad);
        t.run(LASER, &["check", "decision.lsrk"], false);
    }
}
