//! @ref LLP 0043.041.001#disjoint-bindings — share types inside K
//! without expanding the set of calls supplied by the host.
use super::{LASER, Trial};
use std::fs;

const ENTRY: &str = r#"from "leaf.lsrk" import Leaf
// Both parents use this Leaf.
from "left.lsrk" import Left
from "right.lsrk" import Right
extern fn observe(x: u32) -> u32
fn invoke(l: Left, r: Right) -> u32:
  return observe(l.value.tag+r.value.tag)
pub fn run(x: u32) -> u32:
  let leaf=Leaf(tag: x, pad: 0)
  return invoke(l: Left(value: leaf), r: Right(value: leaf))
"#;
const LEAF: &str = "pub record Leaf:\n  tag: u32\n  pad: u32\n";
const NATIVE: &[&str] = &[
    "build",
    "driver.lsrk",
    "--host",
    "--release",
    "--emit-abi",
    ".",
    "--static-lib",
    "libdriver.a",
];
const WASM: &[&str] = &[
    "build",
    "driver.lsrk",
    "--host",
    "--release",
    "--target=wasm32",
    "-o",
    "driver.wasm",
];

fn graph(t: &Trial, module: &str, leaf: &str) {
    t.write(&format!("{module}.lsrk"), leaf);
    for (file, ty) in [("left", "Left"), ("right", "Right")] {
        t.write(
            &format!("{file}.lsrk"),
            &format!("from \"{module}.lsrk\" import Leaf\npub record {ty}:\n  value: Leaf\n"),
        );
    }
    t.write(
        "driver.lsrk",
        &ENTRY.replace("leaf.lsrk", &format!("{module}.lsrk")),
    );
}

#[test]
fn host_record_source_and_effects() {
    let t = Trial::new("host-scope");
    graph(&t, "leaf", LEAF);
    t.run(LASER, &["check", "driver.lsrk"], true);
    let fmt = ["fmt", "driver.lsrk", "--readable", "--stdout"];
    let shifted = ENTRY
        .replace("extern fn", "\n// operation\nextern fn")
        .replace("fn invoke", "\n// body\nfn invoke");
    t.write("driver.lsrk", &shifted);
    t.write("17-ops.lsrk", &shifted);
    t.run(LASER, &["check", "17-ops.lsrk"], true);
    let pretty = t.run(LASER, &fmt, true);
    t.write("driver.lsrk", &pretty);
    assert_eq!(pretty, t.run(LASER, &fmt, true));
    t.run(LASER, &["check", "driver.lsrk"], true);
    assert!(laser_syntax::compact::lower_host(ENTRY).is_err());
    for (from, to, why) in [
        ("  let leaf=", "  facets no_gc\n  let leaf=", "no_gc"),
        ("  let leaf=", "  facets fuel\n  let leaf=", "fuel"),
        ("  let leaf=", "  certify no_trap\n  let leaf=", "certify"),
        (
            "  let leaf=",
            "  let observe=x\n  let leaf=",
            "driver.lsrk:5: shadow",
        ),
        (
            "from \"left.lsrk\"",
            "from \"leaf.lsrk\" import Leaf\nfrom \"left.lsrk\"",
            "import",
        ),
        (
            "extern fn observe",
            "extern fn idle() -> bool\nextern fn observe",
            "driver.lsrk:5: unused host operation idle",
        ),
        (
            "extern fn observe",
            "extern fn Leaf() -> bool\nextern fn observe",
            "shadow",
        ),
        ("extern fn observe", "  extern fn observe", "line 5"),
        (
            "extern fn observe",
            "extern fn observe(i:u32) -> u32\nextern fn observe",
            "driver.lsrk:6: duplicate",
        ),
        (
            "observe(x: u32)",
            "observe(x: Leaf)",
            "driver.lsrk:5: expected",
        ),
        (
            "fn invoke",
            "owner Queue:\n  n:u32=0\nfn invoke",
            "cannot define an owner",
        ),
        (
            "from \"left.lsrk\"",
            "from \"std:fmt_bytes\" import fmt\nfrom \"left.lsrk\"",
            "host imports require",
        ),
        (
            "fn invoke",
            "from \"more.lsrk\" import A\nfn invoke",
            "line 6",
        ),
        ("observe(l.value", "missing(l.value", "driver.lsrk:7:"),
        ("observe(l.value", "observe(edit x: l.value", "LSR0107"),
        (
            "pub fn run(",
            "pub fn pass(row: Leaf) -> u32:\n  return row.tag\npub fn run(",
            "host inputs and results",
        ),
    ] {
        let s = ENTRY.replace(from, to);
        assert_ne!(s, ENTRY);
        t.write("driver.lsrk", &s);
        let msg = t.run(LASER, &["check", "driver.lsrk"], false);
        assert!(
            msg.contains(why) && !msg.contains("$host.lsrk"),
            "{why}: {msg}"
        );
        let msg = t.run(LASER, WASM, false);
        assert!(msg.contains(why), "{why}: {msg}");
    }
    // Even an unreachable operation must never become an ordinary call.
    t.write(
        "driver.lsrk",
        &ENTRY.replace("  return invoke", "  if true: return x\n  return invoke"),
    );
    t.run(LASER, &["check", "driver.lsrk"], true);
    for cmd in ["lower-k", "verify", "test", "build", "run"] {
        t.run(LASER, &[cmd, "driver.lsrk"], false);
    }
    for provider in [
        LEAF.replace("pub record", "record"),
        LEAF.replace("pad: u32", "pad: usize"),
        format!("{LEAF}pub fn helper() -> u32:\n  return 0\n"),
        format!("extern fn helper() -> u32\n{LEAF}"),
        format!("from \"driver.lsrk\" import run\n{LEAF}"),
        format!("from \"std:fmt_bytes\" import byte\n{LEAF}"),
        format!("from \"absent.lsrk\" import Gone\n{LEAF}"),
        format!("{LEAF}pub record More:\n  tag: u32\n"),
    ] {
        graph(&t, "leaf", &provider);
        if provider.contains("record More") {
            t.write(
                "driver.lsrk",
                &ENTRY.replace("import Leaf", "import Leaf, More"),
            );
        }
        t.run(LASER, &["check", "driver.lsrk"], false);
        t.run(LASER, NATIVE, false);
    }
    graph(&t, "leaf", LEAF);
    t.write("other.lsrk", LEAF);
    t.write(
        "right.lsrk",
        "from \"other.lsrk\" import Leaf\npub record Right:\n  value: Leaf\n",
    );
    let msg = t.run(LASER, &["check", "driver.lsrk"], false);
    assert!(msg.contains("shared type"), "{msg}");
}

#[test]
fn host_imports_keep_target_and_view_rules() {
    let t = Trial::new("host-width");
    graph(&t, "leaf", LEAF);
    let native = format!("--target=native{}", usize::BITS);
    let wide = ENTRY
        .replace("observe(x: u32) -> u32", "observe(x: u32) -> u64")
        .replace(
            "return observe(l.value.tag+r.value.tag)",
            "return as_u32(observe(l.value.tag+r.value.tag))",
        );
    t.write("driver.lsrk", &wide);
    t.run(LASER, NATIVE, true);
    let msg = t.run(LASER, WASM, false);
    assert!(msg.contains("driver.lsrk:5: wasm32 host results"), "{msg}");
    for (source, fits) in [
        (
            ENTRY.replace("fn invoke", "const BIG: usize=4294967296\nfn invoke"),
            usize::BITS == 64,
        ),
        (
            ENTRY.replace(
                "pub fn run(x: u32) -> u32:\n  let leaf",
                "pub fn run(xs: Slice[u32]) -> u32:\n  let x=xs[0]\n  let leaf",
            ),
            true,
        ),
    ] {
        t.write("driver.lsrk", &source);
        t.run(LASER, &["check", "driver.lsrk", &native], fits);
        t.run(LASER, &[NATIVE, &[native.as_str()]].concat(), fits);
        t.run(LASER, &["check", "driver.lsrk", "--target=wasm32"], false);
        t.run(LASER, WASM, false);
    }
}

// @ref LLP 0043.041.002#identity — the actual old adapters must
// stop working even if a provider edit preserves size and alignment.
#[test]
fn host_leaf_identity_on_both_targets() {
    let t = Trial::new("host-pair");
    let bytes = |file: &str| fs::read(t.0.join(file)).unwrap();
    let rust = [
        "--edition=2024",
        "main.rs",
        "-Lnative=.",
        "-lstatic=driver",
        "-O",
    ];
    t.write(
        "main.rs",
        r#"mod driver;
struct H;
impl driver::host::Host for H {
    type Error=();
    fn observe(&mut self,x:u32)->Result<u32,()>{assert_eq!(x,42);Ok(x+1)}
}
fn main(){assert_eq!(driver::host::run(&mut H,21),Ok(43))}
"#,
    );
    t.write(
        "visit.cjs",
        r#"
const a=require('node:assert/strict'), fs=require('node:fs'), W=WebAssembly
const load=p=>new W.Module(fs.readFileSync(p)), current=load('driver.wasm')
const [imp]=W.Module.imports(current)
a.deepEqual(W.Module.imports(current).map(i=>i.name),['observe'])
const host={observe(x){a.equal(x,42);return (1n<<48n)+43n}}
if(fs.existsSync('previous.wasm')){
 const old=W.Module.imports(load('previous.wasm'))[0]
 a.notEqual(old.module,imp.module)
 a.throws(()=>new W.Instance(current,{[old.module]:host}))
}
const x=new W.Instance(current,{[imp.module]:host}).exports
a.equal(x[imp.module+'run'](21),(1n<<48n)+43n)
"#,
    );
    graph(&t, "leaf", LEAF);
    t.run(LASER, NATIVE, true);
    t.run(LASER, WASM, true);
    let mut adapter = bytes("driver.rs");
    let mut wasm = bytes("driver.wasm");
    let moved = Trial::new("host-directory");
    graph(&moved, "leaf", LEAF);
    moved.run(LASER, NATIVE, true);
    moved.run(LASER, WASM, true);
    assert_eq!(fs::read(moved.0.join("driver.rs")).unwrap(), adapter);
    assert_eq!(fs::read(moved.0.join("driver.wasm")).unwrap(), wasm);
    t.run("rustc", &rust, true);
    t.run("./main", &[], true);
    t.run("node", &["visit.cjs"], true);
    t.write("leaf.lsrk", &format!("// comment\n{LEAF}"));
    t.run(LASER, NATIVE, true);
    t.run(LASER, WASM, true);
    assert_eq!(bytes("driver.rs"), adapter);
    assert_eq!(bytes("driver.wasm"), wasm);
    let before = bytes("libdriver.a");
    // A child type needs an explicit import even when a parent
    // brings its own declaration of that dependency.
    t.write("driver.lsrk", ENTRY.split_once('\n').unwrap().1);
    for args in [NATIVE, WASM] {
        let log = t.run(LASER, args, false);
        assert!(log.contains("LSR0203 missing type `Leaf`"), "{log}");
    }
    assert_eq!(bytes("libdriver.a"), before);
    assert_eq!(bytes("driver.rs"), adapter);
    assert_eq!(bytes("driver.wasm"), wasm);
    graph(&t, "leaf", LEAF);
    // Redirecting one edge cannot give the same name a second
    // origin. The old graph and both old outputs must survive.
    t.write("other.lsrk", LEAF);
    t.write(
        "left.lsrk",
        "from \"other.lsrk\" import Leaf\npub record Left:\n  value: Leaf\n",
    );
    for args in [NATIVE, WASM] {
        let log = t.run(LASER, args, false);
        assert!(log.contains("shared type"), "{log}");
    }
    graph(&t, "leaf", LEAF);
    t.write(
        "leaf.lsrk",
        &format!("{LEAF}fn body() -> u32:\n  return 0\n"),
    );
    for args in [NATIVE, WASM] {
        let log = t.run(LASER, args, false);
        assert!(log.contains("leaf.lsrk:4: host dependencies"), "{log}");
    }
    assert_eq!(bytes("libdriver.a"), before);
    assert_eq!(bytes("driver.rs"), adapter);
    assert_eq!(bytes("driver.wasm"), wasm);
    t.run("rustc", &rust, true);
    t.run("./main", &[], true);
    for (origin, source) in [
        ("moved", LEAF.to_owned()),
        ("moved", LEAF.replace("pad: u32", "pad: i32")),
    ] {
        graph(&t, origin, &source);
        fs::write(t.0.join("previous.wasm"), &wasm).unwrap();
        t.run(LASER, NATIVE, true);
        t.run(LASER, WASM, true);
        let fresh = bytes("driver.rs");
        assert_ne!(fresh, adapter);
        fs::write(t.0.join("driver.rs"), adapter).unwrap();
        let log = t.run("rustc", &rust, false);
        assert!(log.contains("laserk_host"), "{log}");
        fs::write(t.0.join("driver.rs"), &fresh).unwrap();
        t.run("rustc", &rust, true);
        t.run("./main", &[], true);
        t.run("node", &["visit.cjs"], true);
        adapter = fresh;
        wasm = bytes("driver.wasm");
    }
}
