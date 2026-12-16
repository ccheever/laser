//! @ref LLP 0041#scalar-operators
use super::{LASER, Trial};

#[test]
fn k_diagnoses_non_numeric_operations_and_implicit_width_changes() {
    let t = Trial::new("bad-operators");
    for stmt in [
        "let b:u32=-1",
        "let b:u32=-(1)",
        "let b:bool=-true",
        "let b:bool=~true",
        "let b=~y",
        "let b=x+y",
        "let b=x==y",
        "let b=z==y",
        "let b=y%y",
        "let b=true+true",
        "let b=x<<true",
        "var b=true\n  b+=true",
        "for i in 0..<n:\n    if i==1: return false",
        "for i in n..<2:\n    if i==1: return false",
        "var a:Arena[u32]=arena_new(-1)",
        "requires x<y",
    ] {
        t.write(
            "bad.lsrk",
            &format!("pub fn f(x:u32, y:f32, z:f64, n:u64) -> bool:\n  {stmt}\n  return true\n"),
        );
        let log = t.run(LASER, &["check", "bad.lsrk"], false);
        assert!(log.contains("LSR0105"), "{stmt} {log}");
    }
}

#[test]
fn k_unsigned_negation_keeps_an_overflow_site_until_zero_is_proved() {
    let t = Trial::new("unsigned-minus");
    const GOOD: &str = "pub fn neg8(x:u8) -> u8:
  return -x
pub fn neg32(x:u32) -> u32:
  return -x
pub fn neg64(x:u64) -> u64:
  return -x
pub fn guarded(x:u32) -> u32:
  facets no_gc
  certify no_alloc, no_trap
  if x!=0: return 99
  return -x
pub fn test_zero() -> bool:
  let lo:i32=-2147483648
  return neg8(0)==0 and neg32(0)==0 and neg64(0)==0 and guarded(0)==0 and guarded(1)==99 and lo<0
";
    t.write("neg.lsrk", GOOD);
    t.run(LASER, &["test", "neg.lsrk"], true);
    t.run(
        LASER,
        &[
            "build",
            "neg.lsrk",
            "--lean",
            "--release",
            "--target=wasm32",
            "-o",
            "neg.wasm",
        ],
        true,
    );
    t.write("check.js",r#"
const assert = require('node:assert/strict')
const e=new WebAssembly.Instance(new WebAssembly.Module(require('fs').readFileSync('neg.wasm'))).exports
const p=e.memory.grow(1)*65536
const bytes=new Uint8Array(e.memory.buffer,p,8)
for (const size of [8,32,64]) {
    const call=e['laser_neg'+size]
    bytes.fill(0xff)
    assert.equal(call(size===64 ? 0n : 0,p),0)
    assert(bytes.subarray(0,size/8).every(x=>x===0))
    for(const n of [1n, (1n<<BigInt(size))-1n]) {
        bytes.fill(0xac)
        assert.equal(call(size===64 ? n : Number(n),p),2)
        assert(bytes.every(x=>x===0xac))
    }
}
"#);
    t.run("node", &["check.js"], true);
    let mut fail = GOOD.split("pub fn test_zero").next().unwrap().to_string();
    for size in [8, 32, 64] {
        fail += &format!("pub fn test_fail{size}() -> bool:\n  return neg{size}(1)==0\n");
    }
    t.write("neg.lsrk", &fail);
    let log = t.run(LASER, &["test", "neg.lsrk"], false);
    for size in [8, 32, 64] {
        assert!(
            log.lines().any(|line| line.contains("Trap(Overflow")
                && line.matches(&format!("test_fail{size} 2 0")).count() == 2),
            "{log}"
        );
    }
    t.write(
        "neg.lsrk",
        &GOOD.replace("if x!=0: return 99", "if x==0: return 99"),
    );
    let log = t.run(LASER, &["verify", "neg.lsrk", "--lean"], false);
    assert!(log.contains("no_trap"), "{log}");
}

// @ref LLP 0043.007#bounded-trial — check count arithmetic before masking.
#[test]
fn shift_counts_use_the_literal_peer_without_retyping_existing_counts() {
    use laser_pilot::{ExecOutcome, PilotState, PilotTrap, Val};
    use std::fmt::Write;
    let t = Trial::new("shift-counts");
    let src = r#"
const ONE:u32=1
@export_abi
pub fn sh(v:u64,n:u32) -> u64:
  return v>>(8*(n))
@export_abi
pub fn left(v:u64,n:u32) -> u64:
  return v<<(64-n)
@export_abi
pub fn signed(v:u8,n:i32) -> u8:
  return v<<(0-n)
pub fn nested(v:u64,n:u32) -> u64:
  return v<<((1<<40)>>n)
pub fn wide(v:u64) -> u64:
  return v>>(4294967295+1)
pub fn named(v:u64) -> u64:
  return v>>(4294967295+ONE)
pub fn test_counts() -> bool:
  if nested(v:1,n:40)!=2 or wide(17)!=17: return false
  if sh(v:65280,n:1)!=255 or signed(v:1,n:1)!=128: return false
  return left(v:7,n:0)==7
@export_abi
pub fn guarded(v:u64,n:u32) -> u64:
  requires (v<<(64-n))==v
  return v
"#;
    t.build(src, true);
    t.run(LASER, &["test", "decision.lsrk", "--json"], true);
    let beam = laser_syntax::compact::lower(src).unwrap();
    let m = laser_ir::elaborate_k("decision", &beam, &[], None).0;
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    let mut pilot = PilotState::new(&m, 1_000_000);
    let mut native = String::from(
        r#"#include "decision.h"
#include <assert.h>
int main(void){
  uint64_t v;
  uint8_t b;
  assert(laser_named(7,&v)==LASER_TRAP_OVERFLOW);
  assert(laser_guarded(0,65,&v)==LASER_TRAP_CONTRACT);
  assert(laser_signed(1,1,&b)==0 && b==128);
  assert(laser_signed(1,INT32_MIN,&b)==LASER_TRAP_OVERFLOW);
  assert(laser_nested(1,40,&v)==0 && v==2);
  assert(laser_wide(17,&v)==0 && v==17);
"#,
    );
    let mut wasm = String::from(
        r#"const assert=require("node:assert/strict");
const k=new WebAssembly.Instance(new WebAssembly.Module(require("node:fs").readFileSync("test.wasm"))).exports;
const p=k.memory.grow(1)*65536;
const u=new BigUint64Array(k.memory.buffer,p,1);
assert.equal(k.laser_named(7n,p),2);
assert.equal(k.laser_guarded(0n,65,p),4);
assert.equal(k.laser_signed(1,1,p),0);
assert.equal(new Uint8Array(k.memory.buffer)[p],128);
assert.equal(k.laser_signed(1,-2147483648,p),2);
assert.equal(k.laser_nested(1n,40,p),0);
assert.equal(u[0],2n);
assert.equal(k.laser_wide(17n,p),0);
assert.equal(u[0],17n);
"#,
    );
    let x = 0xf1e2d3c4b5a69788u64;
    for n in (0u32..=65).chain([u32::MAX / 8, u32::MAX / 8 + 1, u32::MAX]) {
        for (name, expected) in [
            ("sh", 8u32.checked_mul(n).map(|c| x.wrapping_shr(c))),
            ("left", 64u32.checked_sub(n).map(|c| x.wrapping_shl(c))),
        ] {
            let got = pilot.eval_fn(name, &mut [Val::Int(x.into()), Val::Int(n.into())]);
            let status = if expected.is_some() { 0 } else { 2 };
            writeln!(native, "assert(laser_{name}({x}ull,{n}u,&v)=={status});").unwrap();
            writeln!(wasm, "assert.equal(k.laser_{name}({x}n,{n},p),{status});").unwrap();
            if let Some(y) = expected {
                assert_eq!(got, ExecOutcome::Return(Val::Int(y.into())));
                writeln!(native, "assert(v=={y}ull);").unwrap();
                writeln!(wasm, "assert.equal(u[0],{y}n);").unwrap();
            } else {
                assert!(matches!(got, ExecOutcome::Trap(PilotTrap::Overflow { .. })));
            }
        }
    }
    native.push_str("}\n");
    t.write("check.c", &native);
    t.run("cc", &["check.c", "libdecision.a", "-o", "check"], true);
    t.run("./check", &[], true);
    t.run(
        LASER,
        &[
            "build",
            "decision.lsrk",
            "--release",
            "--lean",
            "--target=wasm32",
            "-o",
            "test.wasm",
        ],
        true,
    );
    t.write("run.cjs", &wasm);
    t.run("node", &["run.cjs"], true);
    for expr in ["8+n+v", "n+v", "4294967296+n"] {
        t.write(
            "bad.lsrk",
            &format!("pub fn f(v:u64,n:u32) -> u64:\n  return v>>({expr})\n"),
        );
        t.run(LASER, &["check", "bad.lsrk"], false);
    }
}

// @ref LLP 0041#missing-fields-and-literal-lengths — a missing field
// cannot be emitted as a plausible constant. Count decoded bytes.
#[test]
fn k_field_access_never_turns_recovery_into_zero() {
    let t = Trial::new("missing-field");
    let ok = r#"const WORD:Slice[u8]=b"a\0c"
@export_abi
pub fn count() -> u32:
  return b"a\0c".len
pub fn test_literal() -> bool:
  return count()==3 and WORD.len==3 and b"".len==0 and b"abc".len==3
"#;
    t.build(ok, true);
    t.run(LASER, &["test", "decision.lsrk", "--json"], true);
    t.run(
        LASER,
        &[
            "build",
            "decision.lsrk",
            "--release",
            "--lean",
            "--target=wasm32",
            "-o",
            "c.wasm",
        ],
        true,
    );
    t.write("verify.cjs",r#"
const assert=require("node:assert/strict")
const e=new WebAssembly.Instance(new WebAssembly.Module(require("node:fs").readFileSync("c.wasm"))).exports
const p=e.memory.grow(1)*65536
assert.equal(e.laser_count(p),0)
assert.equal(new Uint32Array(e.memory.buffer,p,1)[0],3)
"#);
    t.run("node", &["verify.cjs"], true);
    for expr in [
        "n.missing",
        "n.len",
        "xs.count",
        "xs[0].missing",
        "b\"abc\".cap",
        "as_u32(xs)",
        "as_i32(1.0)",
        "sext_i8_i32(true)",
    ] {
        t.write(
            "bad.lsrk",
            &format!("pub fn bad(n:u32,xs:Slice[u8])->bool:\n  let unused={expr}\n  return true\n"),
        );
        let log = t.run(LASER, &["check", "bad.lsrk", "--json"], false);
        assert!(
            log.contains("LSR0106") || log.contains("LSR0105"),
            "{expr} {log}"
        );
    }
    for bad in [
        "pub fn wrong(n:u32) -> u32:\n  return n.missing\n",
        "pub fn wrong(n:u32) -> u32:\n  requires n.missing==0\n  return n\n",
        "pub fn wrong(n:u32) -> u32:\n  ensures result.missing==0\n  return n\n",
    ] {
        let log = t.build(bad, false);
        assert!(log.contains("missing") || log.contains("LSR0102"), "{log}");
        t.run(
            LASER,
            &[
                "build",
                "decision.lsrk",
                "--target=wasm32",
                "--tier1-only",
                "-o",
                "bad.wasm",
            ],
            false,
        );
        assert!(!t.0.join("bad.wasm").exists());
    }
    t.build(ok, true);
}

// @ref LLP 0041#storage-read-indices — both native arms formerly
// read element 1 at 1.5, even though Pilot could not execute it.
#[test]
fn storage_reads_require_unsigned_offsets() {
    let t = Trial::new("read-index");
    for call in [
        "a[i]",
        "a.read_u16_le(i)",
        "xs[i]",
        "xs.read_u32_le(i)",
        "xs.take(i).len",
        "xs.tail(i).len",
        "b.get(i)",
        "rows[i].x",
        "handles.get(i)",
        "v128_movemask_msb(v128_load_u(xs,i))",
    ] {
        let src = format!(
            "record Row:\n  x:u32\nfn get_one(xs:Slice[u8],i:u32) -> bool:\n  var a:FixedArray[u8,8]=fixed_new()\n  var b:Arena[u8]=arena_new(0)\n  var rows:Arena[Row]=arena_new(0)\n  var handles:Arena[Handle[Row]]=arena_new(0)\n  let item={call}\n  return true\n"
        );
        t.write("index.lsrk", &src);
        t.run(LASER, &["check", "index.lsrk"], true);
        for ty in ["f64", "u64", "i32", "bool"] {
            t.write("index.lsrk", &src.replace("i:u32", &format!("i:{ty}")));
            let log = t.run(LASER, &["check", "index.lsrk"], false);
            assert!(
                log.contains("LSR0105")
                    && log.contains("storage index or extent")
                    && log.contains(ty),
                "{call} {log}"
            );
        }
    }
    let source = "pub fn from_array(i:u8) -> u8:\n  var a:FixedArray[u8,3]=fixed_new()\n  a[1]=71\n  return a[i]\n";
    t.build(source, true);
    let bad = source.replace("i:u8", "i:f64");
    assert!(t.build(&bad, false).contains("LSR0105"));
    assert!(
        t.run(
            LASER,
            &[
                "build",
                "decision.lsrk",
                "--target=wasm32",
                "--release",
                "-o",
                "index.wasm"
            ],
            false
        )
        .contains("LSR0105")
    );
    t.build(source, true);
}
