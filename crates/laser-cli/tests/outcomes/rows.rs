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
