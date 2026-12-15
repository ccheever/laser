//! @ref LLP 0041#module-graph-targets — exercise each public CLI path.
use super::{LASER, Trial};
use std::fs;

#[test]
fn a_complete_declaration_is_a_checkable_unit() {
    let t = Trial::new("declarations");
    for source in [
        "record Pair:\n  a: u32\n  b: i64\n",
        "sum Side:\n  Left\n  Right\n",
        "const WIDTH: u32=8\n",
    ] {
        t.write("layout.lsrk", source);
        t.run(LASER, &["check", "layout.lsrk"], true);
    }
    for source in [
        "",
        "// empty\n",
        "record Pair:\n",
        "record Pair:\n  a: Unknown\n",
        "fn incomplete() -> u32:\n",
        "const WIDTH: u32=8\nrecord Incomplete:\n",
    ] {
        t.write("empty.lsrk", source);
        t.run(LASER, &["check", "empty.lsrk"], false);
    }
}

const PROVIDER: &str = r#"fn local(x: u32) -> u32:
  return x+%x
pub fn twice(x: u32) -> u32:
  return local(x)
"#;
const ENTRY: &str = r#"from "provider.lsrk" import twice
fn local(x: u32) -> u32:
  return x+%1
@export_abi
pub fn answer(x: u32) -> u32:
  return local(twice(twice(x)))
pub fn test_answer() -> bool:
  return answer(3)==13
"#;

#[test]
fn explicit_graph_targets_keep_private_names_separate_and_replay_every_provider() {
    let t = Trial::new("targets");
    t.write("provider.lsrk", PROVIDER);
    t.write("app.lsrk", ENTRY);
    let native = format!("--target=native{}", usize::BITS);
    for target in [native.as_str(), "--target=wasm32"] {
        t.run(LASER, &["check", "app.lsrk", target], true);
        t.run(LASER, &["verify", "app.lsrk", target, "--lean"], true);
    }
    t.run(LASER, &["test", "app.lsrk", &native], true);
    let build = [
        "build",
        "app.lsrk",
        &native,
        "--lean",
        "--release",
        "--emit-abi",
        "out",
        "--static-lib",
        "./libapp.a",
    ];
    t.run(LASER, &build, true);
    let wasm = [
        "build",
        "app.lsrk",
        "--target",
        "wasm32",
        "--lean",
        "--release",
        "-o",
        "app.wasm",
    ];
    let log = t.run(LASER, &wasm, true);
    assert!(log.contains("LEAN 3/3"), "{log}");
    t.write(
        "check.js",
        r#"const fs = require('fs'), assert = require('node:assert')
const mod = new WebAssembly.Module(fs.readFileSync('app.wasm'))
assert.deepEqual(WebAssembly.Module.imports(mod), [])
const e = new WebAssembly.Instance(mod).exports
assert.equal(e.laser_local, undefined)
const p = e.memory.grow(1)*65536
const view = new DataView(e.memory.buffer)
for (const x of [0,1,3,0x40000000,0xffffffff]) {
  assert.equal(e.laser_answer(x,p),0)
  assert.equal(view.getUint32(p,true), (4*x+1)>>>0)
}"#,
    );
    t.run("node", &["check.js"], true);
    let bytes = fs::read(t.0.join("app.wasm")).unwrap();
    t.write(
        "provider.lsrk",
        &format!("{PROVIDER}\nfn missed(x: u32) -> u32:\n  certify no_trap\n  return x+1\n"),
    );
    for args in [build.as_slice(), wasm.as_slice()] {
        let err = t.run(LASER, args, false);
        assert!(err.contains("missed failed certify no_trap"), "{err}");
    }
    assert_eq!(fs::read(t.0.join("app.wasm")).unwrap(), bytes);
    t.write(
        "provider.lsrk",
        &format!("{PROVIDER}\nfn sized(x: usize) -> usize:\n  return x\n"),
    );
    for args in [build.as_slice(), wasm.as_slice()] {
        let err = t.run(LASER, args, false);
        assert!(err.contains("usize"), "{err}");
    }
}

#[test]
fn beam_wasm_graph_honors_explicit_exports_and_custom_sections() {
    let t = Trial::new("beam-wasm");
    t.write(
        "provider.lsr",
        "pub fn count(in x: u32) -> u32 { return x +% 7 }\n",
    );
    t.write(
        "app.lsr",
        "use provider.{count}\npub fn entry(in x: u32) -> u32 { return count(x) }\n",
    );
    t.write("stamp", "checked");
    t.run(
        LASER,
        &[
            "build",
            "app.lsr",
            "--target=wasm32",
            "--wasm-export",
            "laser_entry",
            "--wasm-custom-section",
            "label=stamp",
            "--lean",
            "-o",
            "out.wasm",
        ],
        true,
    );
    t.write(
        "read.js",
        r#"const fs = require('fs'), assert = require('node:assert')
const mod = new WebAssembly.Module(fs.readFileSync('out.wasm'))
assert.deepEqual(WebAssembly.Module.imports(mod), [])
const e = new WebAssembly.Instance(mod).exports
assert.equal(e.laser_count, undefined)
assert.equal(typeof e.laser_entry, "function")
assert.equal(Buffer.from(WebAssembly.Module.customSections(mod, "label")[0]).toString(), "checked")
const p = e.memory.grow(1)*65536
assert.equal(e.laser_entry(5,p),0)
assert.equal(new DataView(e.memory.buffer).getUint32(p,true),12)"#,
    );
    t.run("node", &["read.js"], true);
}

// @ref LLP 0043.015.000#controls — exercise the full target ABI even with
// a compiler that happens to inline every ordinary K multiplication.
#[test]
fn freestanding_product_is_lazy_and_preserves_both_limbs() {
    use laser_emit_c::wasm::{WasmBuildOptions, compile_graph_to_wasm32};
    let t = Trial::new("wide");
    let entry = r#"typedef unsigned __int128 W;
extern W __multi3(W,W);
typedef unsigned long long U;
void product(U a,U b,U c,U d,U *out) {
    W z=__multi3(((W)b<<64)|a,((W)d<<64)|c);
    out[0]=(U)z;
    out[1]=z>>64;
}"#;
    let opts = WasmBuildOptions {
        exports: vec!["product".into(), "other".into()],
        custom_sections: vec![("one".into(), vec![1])],
        ..Default::default()
    };
    let sibling = entry.replace("product(", "other(");
    let build = |opt: &str, source: &str, extra: &str| {
        compile_graph_to_wasm32(
            source,
            &[sibling.clone(), extra.into()],
            &t.0.join("out.wasm"),
            opt,
            &opts,
        )
    };
    t.write(
        "run.js",
        r#"
const a = require('node:assert/strict')
const m = new WebAssembly.Module(require('fs').readFileSync('out.wasm'))
a.deepEqual(WebAssembly.Module.imports(m), [])
a.equal(WebAssembly.Module.customSections(m,'one').length,1)
const e = new WebAssembly.Instance(m).exports
a.equal(e.__multi3,undefined)
const p = e.memory.grow(1)*65536
const v = new DataView(e.memory.buffer)
const vals = [0n,1n,2n,0xffffffffn,1n<<32n,(1n<<64n)-1n,1n<<64n,1n<<127n,(1n<<128n)-1n]
// Schoolbook base-65536 arithmetic, independent of a wide multiply.
const digit = (x,i)=>Number((x>>BigInt(16*i))&65535n)
for (const x of vals) for (const y of vals) for(const f of [e.product,e.other]){
  f(x,x>>64n,y,y>>64n,p)
  let carry = 0
  for(let i=0;i<8;++i) {
    for(let j=0;j<=i;++j) carry+=digit(x,j)*digit(y,i-j)
    const want=process.argv[2] ? (i===0?73:0) : carry%65536
    a.equal(v.getUint16(p+2*i,true),want)
    carry=Math.floor(carry/65536)
  }
}
"#,
    );
    for opt in ["-O0", "-Oz", "-O3"] {
        build(opt, entry, "").unwrap();
        t.run("node", &["run.js"], true);
    }
    let provided = "typedef unsigned __int128 W; W __multi3(W a,W b){return 73;}";
    build("-O3", entry, provided).unwrap();
    t.run("node", &["run.js", "provided"], true);
    let wrong = build("-O3", entry, "int __multi3(int a,int b){return a*b;}").unwrap_err();
    assert!(wrong.contains("__multi3"), "{wrong}");
    let missing = entry.replace(
        "out[0]=(U)z;",
        "extern unsigned unrelated(void); out[0]=unrelated();",
    );
    assert!(
        build("-O3", &missing, provided)
            .unwrap_err()
            .contains("unrelated")
    );
}

#[test]
fn optimized_k_limb_product_runs_without_a_shim() {
    let t = Trial::new("high");
    t.write(
        "wide.lsrk",
        r#"@export_abi
pub fn product_high(a,b: u64) -> u64:
  let lo=a&4294967295
  let hi=a>>32
  let x=b&4294967295
  let y=b>>32
  let t=(hi*%x)+%((lo*%x)>>32)
  let u=(lo*%y)+%(t&4294967295)
  return (hi*%y)+%(t>>32)+%(u>>32)
"#,
    );
    t.run(
        LASER,
        &[
            "build",
            "wide.lsrk",
            "--release",
            "--lean",
            "--target=wasm32",
            "-o",
            "wide.wasm",
        ],
        true,
    );
    t.run(
        "node",
        &[
            "-e",
            r#"
const a=require('node:assert/strict')
const m=new WebAssembly.Module(require('fs').readFileSync('wide.wasm'))
a.deepEqual(WebAssembly.Module.imports(m),[])
const e=new WebAssembly.Instance(m).exports
const p=e.memory.grow(1)*65536
a.equal(e.laser_product_high(-1n,-1n,p),0)
a.equal(new DataView(e.memory.buffer).getBigUint64(p,true),(1n<<64n)-2n)
"#,
        ],
        true,
    );
}
