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
