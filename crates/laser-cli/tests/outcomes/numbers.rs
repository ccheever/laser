//! @ref LLP 0044.005#reconstruction-after-review — cross-check
//! freestanding results with arbitrary precision integer arithmetic.
//! @ref LLP 0044.006#typed-operations — exercise both native paths.
use super::{LASER, Trial};
use laser_pilot::{ExecOutcome, PilotState, Val};

const SOURCE: &str = r#"pub fn rem_bits(a,b:u64) -> u64:
  return f64_to_bits(f64_fmod(f64_from_bits(a), f64_from_bits(b)))
pub fn floor_bits(a:u64) -> u64:
  return f64_to_bits(f64_floor(f64_from_bits(a)))
pub fn trunc_bits(a:u64) -> u64:
  return f64_to_bits(f64_trunc(f64_from_bits(a)))
pub fn narrow(a:u32) -> u32:
  return f32_to_bits(f64_to_f32(u32_to_f64(a)))
pub fn ones(a:u32) -> u32:
  return popcnt32(a)
pub fn wide(a:u64) -> u32:
  return popcnt64(a)
pub fn packed(x,y:u64) -> u64:
  let z=u8x8_add_wrap(u8x8_popcnt(x),y)
  return z^u8x8_sum(z)
pub fn test_packed() -> bool:
  let x=u8x8_popcnt(0xff7f3f1f0f070301)
  let y=u8x8_add_wrap(x,0xff00ff00ff00ffff)
  return x==0x0807060504030201 and y==0x0707050503030100 and u8x8_sum(0xffffffffffffffff)==2040
pub fn test_pairs() -> bool:
  let m:u64=0xffffffffffffffff
  let a=u8x8_pair_sum(0x8001400208031004)
  let b=u16x4_pair_sum(0xffff00010002ffff)
  let c=u16x4_add_wrap(m,0x0001000000020001)
  let d=u32x2_add_wrap(m,0x0000000100000002)
  return a==0x00810042000b0014 and b==0x0001000000010001 and c==0x0000ffff00010000 and d==1 and u16x4_sum(m)==262140 and u32x2_sum(m)==8589934590
pub fn test_numbers() -> bool:
  return f64_fmod(725.0,360.0)==5.0 and f64_floor(-0.25)== -1.0 and f64_trunc(-2.75)== -2.0 and ones(15)==4 and wide(0x8000000000000001)==2
"#;

const ORACLE: &str = r#"
const fs = require('node:fs'), assert = require('node:assert/strict')
const m = new WebAssembly.Module(fs.readFileSync('num.wasm'))
assert.deepEqual(WebAssembly.Module.imports(m), [])
const e = new WebAssembly.Instance(m).exports
const p = e.memory.grow(1)*65536
const view = new DataView(e.memory.buffer, p, 8)
const sign = 1n<<63n, inf=0x7ff0000000000000n, nan=0x7ff8000000000000n
const bit = 1n<<52n
// Express both finite magnitudes in units of the smallest subnormal.
// This oracle does one arbitrary-precision division with no chunking.
function units(x) {
    const exp = x>>52n
    return exp ? (bit+x%bit)<<(exp-1n) : x
}
function remainder(a,b) {
    let x=a%sign,y=b%sign
    if(x>=inf || y>inf || !y) return nan
    if(y===inf) return a
    const r = units(x)%units(y)
    const shift = BigInt(Math.max(0,r.toString(2).length-53))
    assert.equal(r>>shift<<shift,r)
    return (a&sign)+(r>>shift)+shift*bit
}
function rounded(a,fn) {
    view.setBigUint64(0,a,true)
    const x=fn(view.getFloat64(0,true))
    if(Number.isNaN(x)) return nan
    view.setFloat64(0,x,true)
    return view.getBigUint64(0,true)
}
const pop=x=>BigInt(x.toString(2).split('1').length-1)
const rows=[]
function run(x,y) {
    const low=Number(x&0xffffffffn)
    view.setFloat32(0,low,true)
    const narrow=BigInt(view.getUint32(0,true))
    const row=[x,y]
    for(const [name,args,want] of [
        ['rem_bits',[x,y],remainder(x,y)],
        ['floor_bits',[x],rounded(x,Math.floor)],
        ['trunc_bits',[x],rounded(x,Math.trunc)],
        ['ones',[low],pop(BigInt(low))],
        ['wide',[x],pop(x)],
        ['narrow',[low],narrow]
    ]) {
        assert.equal(e['laser_'+name](...args,p),0)
        const got=row.length<5 ? view.getBigUint64(0,true) : BigInt(view.getUint32(0,true))
        assert.equal(got,want,name+' '+x.toString(16)+' '+y.toString(16))
        row.push(want)
    }
    let z=0n, sum=0n
    for(let i=0n;i<64n;i+=8n) {
        const b=(pop((x>>i)&255n)+(y>>i))&255n
        sum+=b
        z|=b<<i
    }
    assert.equal(e.laser_packed(x,y,p),0)
    assert.equal(view.getBigUint64(0,true),z^sum)
    row.push(z^sum)
    rows.push(row.map(v=>v.toString(16)).join(' '))
}
assert.equal(e.laser_test_pairs(p),0)
assert.equal(view.getUint8(0),1)
const edges=[0n,1n,3n,bit-1n,bit,bit+1n,2n*bit-1n,2n*bit,7n*bit+11n,
    1022n*bit,1023n*bit-1n,1023n*bit,1023n*bit+1n,1075n*bit-1n,1075n*bit,
    inf-1n,inf,inf+1n,nan,0xaaaaaaaaaaaaaaaan,0x5555555555555555n]
for(const a of edges) for(const b of edges) for(const s of [0n,sign]) {
    run(a|s,b);run(a|s,b|sign)
}
for(let i=0n;i<64n;i++) run(1n<<i,3n)
for(const a of [16777215n,16777216n,16777217n,16777219n,4294967295n,2n*sign-1n]) run(a,1n)
let seed=77n
function next(){return seed=BigInt.asUintN(64,seed*6364136223846793005n+1n)}
for(let i=0;i<1024;i++) run(next(),next())
fs.writeFileSync('vectors',rows.join('\n')+'\n')
"#;

const DRIVER: &str = r#"
#include <stdio.h>
#include "num.c"
int main(void) {
    FILE *f=fopen("vectors","r");
    if(!f) return 1;
    _Bool ok=0;
    if(laser_test_pairs(&ok)||!ok) return 10;
    unsigned long long x,y,r,d,t,a,b,c,h;
    uint64_t z;
    uint32_t v;
    int n=0;
    while(fscanf(f,"%llx%llx%llx%llx%llx%llx%llx%llx%llx",&x,&y,&r,&d,&t,&a,&b,&c,&h)==9){
        if(laser_packed(x,y,&z)||z!=h) return 9;
        if(laser_rem_bits(x,y,&z)||z!=r) return 2;
        if(laser_floor_bits(x,&z)||z!=d) return 3;
        if(laser_trunc_bits(x,&z)||z!=t) return 4;
        if(laser_ones((uint32_t)x,&v)||v!=a) return 5;
        if(laser_wide(x,&v)||v!=b) return 6;
        if(laser_narrow((uint32_t)x,&v)||v!=c) return 7;
        n++;
    }
    fclose(f);
    return n==2858 ? 0 : 8;
}
"#;

#[test]
fn numbers_match_exact_results_on_both_targets_and_pilot() {
    let t = Trial::new("numbers");
    t.write("num.lsrk", SOURCE);
    t.run(LASER, &["test", "num.lsrk"], true);
    t.run(
        LASER,
        &[
            "build",
            "num.lsrk",
            "--release",
            "--lean",
            "--target=wasm32",
            "-o",
            "num.wasm",
        ],
        true,
    );
    t.write("exact.js", ORACLE);
    t.run("node", &["exact.js"], true);
    t.run(
        LASER,
        &[
            "build",
            "num.lsrk",
            "--release",
            "--lean",
            "--emit-abi",
            ".",
        ],
        true,
    );
    t.write("driver.c", DRIVER);
    for extra in [
        &[][..],
        &[
            "-DLASER_FREESTANDING",
            "-DLASER_SCALAR_FALLBACK",
            "-DLASER_FORCE_SCALAR_CLZ",
        ],
    ] {
        let mut flags = vec!["-std=c11", "-O3", "-ffp-contract=off"];
        flags.extend_from_slice(extra);
        flags.extend_from_slice(&["driver.c", "-lm", "-o", "driver"]);
        t.run("clang", &flags, true);
        t.run("./driver", &[], true);
    }
    let src = laser_syntax::compact::lower(SOURCE).unwrap();
    let m = laser_ir::elaborate_k("num", &src, &[], None).0;
    let mut pilot = PilotState::new(&m, 10_000_000);
    let vectors = std::fs::read_to_string(t.0.join("vectors")).unwrap();
    for line in vectors.lines() {
        let row: Vec<_> = line
            .split_whitespace()
            .map(|x| i128::from_str_radix(x, 16).unwrap())
            .collect();
        let [x, y, r, d, t, a, b, c, h] = row[..] else {
            panic!("{line}")
        };
        let low = x & 0xffff_ffff;
        let bits = |v: f64| {
            if v.is_nan() {
                0x7ff8000000000000
            } else {
                v.to_bits() as i128
            }
        };
        let u = f64::from_bits(x as u64);
        assert_eq!(r, bits(u % f64::from_bits(y as u64)));
        assert_eq!((d, t), (bits(u.floor()), bits(u.trunc())));
        assert_eq!(c, ((low as u32) as f32).to_bits() as i128);
        for (name, input, want) in [
            ("packed", x, h),
            ("rem_bits", x, r),
            ("floor_bits", x, d),
            ("trunc_bits", x, t),
            ("ones", low, a),
            ("wide", x, b),
            ("narrow", low, c),
        ] {
            let mut args = [Val::Int(input), Val::Int(y)];
            let n = if matches!(name, "rem_bits" | "packed") {
                2
            } else {
                1
            };
            assert_eq!(
                pilot.eval_fn(name, &mut args[..n]),
                ExecOutcome::Return(Val::Int(want)),
                "{name}: {line}"
            );
        }
    }
}

#[test]
fn numbers_respect_function_resolution_and_types() {
    let t = Trial::new("scalar-names");
    let code = "pub fn popcnt32(b:u32) -> u32:\n  return b+1\n";
    let caller = "pub fn test_shadow() -> bool:\n  return popcnt32(7)==8\n";
    t.write("dep.lsrk", code);
    for pre in [code, "from \"dep.lsrk\" import popcnt32\n"] {
        t.write("a.lsrk", &format!("{pre}{caller}"));
        t.run(LASER, &["test", "a.lsrk"], true);
    }
    for expr in [
        "popcnt32(w)",
        "popcnt64(n)",
        "popcnt64(n,w)",
        "u8x8_popcnt(n)",
        "u8x8_sum(w,w)",
        "u8x8_add_wrap(n,w)",
        "u8x8_pair_sum(n)",
        "u16x4_pair_sum(n)",
        "u16x4_sum(w,w)",
        "u32x2_sum(n)",
        "u16x4_add_wrap(n,w)",
        "u32x2_add_wrap(w,edit x:w)",
        "u8x8_add_wrap(w)",
        "u8x8_add_wrap(w,edit x:w)",
        "f64_floor(n)",
        "f64_trunc()",
        "popcnt32(edit x:n)",
    ] {
        t.write(
            "a.lsrk",
            &format!("pub fn f(n:u32,w:u64) -> bool:\n  let a={expr}\n  return true\n"),
        );
        t.run(LASER, &["check", "a.lsrk"], false);
    }
    t.write(
        "a.lsrk",
        &format!("pub fn popcnt32(x:u64,y:u32) -> u32:\n  return y\n{caller}"),
    );
    let log = t.run(LASER, &["check", "a.lsrk"], false);
    assert!(log.contains("LSR0106"), "{log}");
}

// @ref LLP 0044.007#revision-after-review — inject the floating argument
// from a different compilation unit and read raw outputs as integers.
#[test]
fn wasm_float_copies_preserve_incoming_payloads_and_canonicalize_on_observation() {
    let t = Trial::new("wasm-bits");
    t.write(
        "raw.lsrk",
        r#"pub fn from32(x:u32) -> f32:
  return f32_from_bits(x)
pub fn from64(x:u64) -> f64:
  return f64_from_bits(x)
pub fn observe32(x:f32) -> u32:
  return f32_to_bits(x)
pub fn observe64(x:f64) -> u64:
  return f64_to_bits(x)
"#,
    );
    t.run(
        LASER,
        &[
            "build",
            "raw.lsrk",
            "--release",
            "--lean",
            "--emit-abi",
            ".",
        ],
        true,
    );
    t.write(
        "inject.c",
        r#"#include <stdint.h>
extern uint32_t laser_observe32(float, uint32_t *);
extern uint32_t laser_observe64(double, uint64_t *);
uint32_t inject32(uint32_t x, uint32_t *p) {
    return laser_observe32(__builtin_bit_cast(float, x), p);
}
uint32_t inject64(uint64_t x, uint64_t *p) {
    return laser_observe64(__builtin_bit_cast(double, x), p);
}
"#,
    );
    t.run(
        &laser_emit_c::wasm::find_wasm_clang(),
        &[
            "--target=wasm32",
            "-O3",
            "-ffreestanding",
            "-DLASER_FREESTANDING",
            "-nostdlib",
            "-std=c11",
            "-Wl,--no-entry",
            "-Wl,--export-all",
            "-fno-fast-math",
            "-ffp-contract=off",
            "raw.c",
            "inject.c",
            "-o",
            "raw.wasm",
        ],
        true,
    );
    t.write("raw.js",r#"const assert=require('node:assert/strict')
const e=new WebAssembly.Instance(new WebAssembly.Module(require('fs').readFileSync('raw.wasm'))).exports
const p=e.memory.grow(1)*65536, v=new DataView(e.memory.buffer,p,8)
for(const n of [32,64]){
    const sign=1n<<BigInt(n-1)
    const inf=n===32 ? 0x7f800000n : 0x7ff0000000000000n
    const quiet=n===32 ? 0x7fc00000n : 0x7ff8000000000000n
    const read=()=>n===32 ? BigInt(v.getUint32(0,true)) : v.getBigUint64(0,true)
    const edge=[0n,1n,sign-inf-1n,sign-inf,inf-1n,inf,inf+1n,quiet-1n,quiet,quiet+1n,sign-1n]
    let seed=263n
    for(let i=0;i<1024;i++) edge.push(seed=(seed*6364136223846793005n+1n)%sign)
    for(const a of edge)for(const s of [0n,sign]){
        const word=a|s, x=n===32 ? Number(word) : word
        v.setBigUint64(0,~word,true)
        assert.equal(e['laser_from'+n](x,p),0)
        assert.equal(read(),word)
        v.setBigUint64(0,~word,true)
        assert.equal(e['inject'+n](x,p),0)
        assert.equal(read(),a>inf ? quiet : word)
    }
}
"#);
    t.run("node", &["raw.js"], true);
}

// @ref LLP 0043.010#one-width-rule — ties at 1 + 2^-24 and
// 1 + 3*2^-24 select the even significand in opposite directions.
#[test]
fn decimal_width_and_zero_sign_survive_codegen() {
    let t = Trial::new("decimal");
    let src = r#"const EVEN: f32=1.000000059604644775390625
fn bits(x:f32) -> u32:
  return f32_to_bits(x)
fn high() -> f32:
  return 1.000000178813934326171875

@export_abi
pub fn test_bits() -> bool:
  let tiny:f32=1.401298464324817e-45
  let z:f64= -0.0E-999999999999999999999
  if bits(tiny)!=1 or f64_to_bits(z)!=0x8000000000000000: return false
  if bits(EVEN)!=0x3f800000 or bits(high())!=0x3f800002: return false
  if bits(f64_to_f32(1.0000000596046448))!=0x3f800000: return false
  return bits(1.00000011920928955e0)==0x3f800001
"#;
    t.write("decimal.lsrk", src);
    t.run(LASER, &["test", "decimal.lsrk"], true);
    t.run(
        LASER,
        &[
            "build",
            "decimal.lsrk",
            "--target=wasm32",
            "--lean",
            "--release",
            "-o",
            "decimal.wasm",
        ],
        true,
    );
    t.run(
        "node",
        &[
            "-e",
            r#"
const moduleBytes = require('node:fs').readFileSync('decimal.wasm')
const e = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes)).exports
const p = e.memory.grow(1)*65536
if (e.laser_test_bits(p)!==0 || new Uint8Array(e.memory.buffer)[p]!==1) process.exit(1)
"#,
        ],
        true,
    );
    t.write(
        "decimal.lsrk",
        &src.replace("1.00000011920928955e0", "1.0000000596046448"),
    );
    let log = t.run(
        LASER,
        &[
            "build",
            "decimal.lsrk",
            "--target=wasm32",
            "--lean",
            "--release",
            "-o",
            "bad.wasm",
        ],
        false,
    );
    assert!(
        log.contains("0x3f800000") && log.contains("0x3f800001"),
        "{log}"
    );
    assert!(!t.0.join("bad.wasm").exists());
}

// @ref LLP 0043.036.000#contract — equality does not determine which
// zero to keep. Check the selected bits independently of host Rust min.
#[test]
fn extrema_follow_the_written_tie_rule_at_both_widths() {
    let t = Trial::new("extrema");
    let mut s = String::new();
    for width in [32, 64] {
        let shift = width - 1;
        for (name, cmp, op, table) in [
            ("low", "<", "|", [0, 1, 1, 1]),
            ("high", ">", "&", [0, 0, 0, 1]),
        ] {
            s.push_str(&format!(
                "fn {name}{width}(a,b:f{width},policy:u32) -> f{width}:
  if a!=a: return b
  if b!=b or a{cmp}b: return a
  if a==b:
    if policy==0: return f{width}_from_bits(f{width}_to_bits(a){op}f{width}_to_bits(b))
    if policy==1: return a
  return b
@export_abi
pub fn {name}_bits{width}(x,y:u{width},policy:u32) -> u{width}:
  return f{width}_to_bits({name}{width}(a:f{width}_from_bits(x),b:f{width}_from_bits(y),policy:))
"
            ));
            for (i, ordered) in table.iter().enumerate() {
                let (a, b) = (i >> 1, i & 1);
                s.push_str(&format!(
                    "pub fn test_{name}{width}_{i}() -> bool:
  let x=f{width}_from_bits({a}<<{shift})
  let y=f{width}_from_bits({b}<<{shift})
"
                ));
                for (rule, want) in [*ordered, a, b].into_iter().enumerate() {
                    s.push_str(&format!("  if f{width}_to_bits({name}{width}(a:x,b:y,policy:{rule}))!=({want}<<{shift}): return false\n"));
                }
                s.push_str("  return true\n");
            }
        }
    }
    t.write("extrema.lsrk", &s);
    let report = t.run(LASER, &["test", "extrema.lsrk", "--json"], true);
    assert!(report.contains(r#""passed":16,"#), "{report}");
    t.build(&s, true);
    t.write(
        "probe.c",
        r#"#include "decision.h"
#include <assert.h>
int main(int argc, char **argv) {
  volatile uint32_t neg32=UINT32_C(0x80000000);
  volatile uint64_t neg64=UINT64_C(0x8000000000000000);
  uint32_t u=1;
  uint64_t v=1;
  assert(laser_low_bits32(0,neg32,0,&u)==0 && u==neg32);
  assert(laser_high_bits64(neg64,0,0,&v)==0 && v==0);
  assert(laser_high_bits32(neg32,0,1,&u)==0 && u==neg32);
  assert(laser_low_bits64(neg64,0,2,&v)==0 && v==0);
  assert(laser_low_bits32(1,UINT32_C(0x7f800001),1,&u)==0 && u==1);
  assert(laser_high_bits64(UINT64_C(0x7ff0000000000001),1,2,&v)==0 && v==1);
}
"#,
    );
    t.run(
        "cc",
        &["-O3", "probe.c", "libdecision.a", "-o", "probe"],
        true,
    );
    t.run("./probe", &[], true);
    t.run(
        LASER,
        &[
            "build",
            "extrema.lsrk",
            "--target=wasm32",
            "--lean",
            "--release",
            "-o",
            "extrema.wasm",
        ],
        true,
    );
    t.run("node",&["-e",r#"
const a = require("node:assert/strict")
const e = new WebAssembly.Instance(new WebAssembly.Module(require("node:fs").readFileSync("extrema.wasm"))).exports
const p = e.memory.grow(1)*65536, bytes = new Uint8Array(e.memory.buffer)
for(const op of ['low','high']) for(const width of [32,64]) for(let i=0;i<4;i++) {
  const f = e['laser_test_'+op+width+'_'+i]
  bytes[p]=0
  a.equal(f(p),0)
  a.equal(bytes[p],1)
  const wide=width===64, sign=1n<<BigInt(width-1)
  const inputs=[BigInt(i>>1)*sign,BigInt(i&1)*sign]
  const expected=op==='low'?[0,1,1,1]:[0,0,0,1]
  const view=new DataView(e.memory.buffer)
  const check=(x,y,mode,want)=>{
    view.setBigUint64(p,123n,true)
    const fn=e['laser_'+op+'_bits'+width], arg=wide?BigInt:Number
    a.equal(fn(arg(x),arg(y),mode,p),0)
    a.equal(wide?view.getBigUint64(p,true):BigInt(view.getUint32(p,true)),want)
  }
  check(...inputs,0,BigInt(expected[i])*sign)
  check(...inputs,1,inputs[0])
  check(...inputs,2,inputs[1])
  const nan=wide?0x7ff0000000000001n:0x7f800001n
  check(nan,1n,0,1n)
  check(1n,nan,0,1n)
  check(nan,nan|sign,0,wide?0x7ff8000000000000n:0x7fc00000n)
}
"#],true);
}
