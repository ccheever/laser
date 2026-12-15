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
