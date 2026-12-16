//! @ref LLP 0043.019#revised-writeback — inspect backing storage,
//! including edits made before returning false.
use super::{Trial, LASER};
use laser_ir::{load_k_program, RecordId};
use laser_pilot::{ExecOutcome, PilotState, PilotTrap, Val};
use laser_sunfish::SunfishCache;

const TYPES: &str = "pub record Part:
  n:u32
pub record Pair:
  key:Part
  limit:u32
";
const PROVIDER: &str = r#"from "types.lsrk" import Part, Pair
pub fn bump(edit p:Pair, by:u32) -> bool:
  requires p.key.n<=p.limit
  requires by<=p.limit-p.key.n
  p.key=Part(n:p.key.n+by)
  return false
pub fn put(p:Pair, edit dst:Slice[u32]) -> bool:
  requires dst.len>0
  dst[0]=p.key.n
  return p.key.n==1
pub fn head(a,b:u32) -> Pair:
  requires a==0 or a+b>1
  return Pair(key:Part(n:a),limit:b)
"#;
const CALLER: &str = r#"from "types.lsrk" import Pair, Part
from "ops.lsrk" import bump, put, head
pub fn checked(edit p:Pair, by:u32) -> bool:
  return bump(edit p:,by:)
fn advance(edit x:u32) -> u32:
  x+=1
  return x
pub fn capture(n:u32) -> Pair:
  var x=n
  return head(a:x+1,b:advance(edit x:))
pub fn order(n:u32, edit side:u32) -> Pair:
  return head(a:n+1,b:advance(edit x:side))
pub fn test_edits() -> bool:
  var p=head(a:1,b:5)
  var a:FixedArray[u32, 2]=fixed_new()
  if not put(p:,edit dst:a.as_mut_slice()): return false
  if a.at(0)!=1: return false
  if checked(edit p:,by:3): return false
  if put(p:,edit dst:a.as_mut_slice()): return false
  if a.at(0)!=4 or a.at(1)!=0: return false
  if checked(edit p:,by:1): return false
  let v=capture(1)
  return v.key.n==2 and v.limit==2 and p.key.n==5
"#;

const BUILD: &[&str] = &[
    "build",
    "app.lsrk",
    "--release",
    "--lean",
    "--static-lib",
    "./libapp.a",
    "--emit-abi",
    ".",
];
fn graph(t: &Trial, provider: &str, caller: &str) {
    t.write("types.lsrk", TYPES);
    t.write("ops.lsrk", provider);
    t.write("app.lsrk", caller);
}

#[test]
fn checked_before_effects_and_recursively_translated() {
    let t = Trial::new("edit-import");
    graph(&t, PROVIDER, CALLER);
    let p = load_k_program(&t.0.join("app.lsrk")).unwrap();
    t.run(LASER, &["test", "app.lsrk", "--json"], true);
    let mut pilot = PilotState::new_program(&p.modules[2], &p.modules, 5000);
    let pair = |n| {
        Val::Record(
            RecordId(0),
            vec![Val::Record(RecordId(1), vec![Val::Int(n)]), Val::Int(5)],
        )
    };
    for (n, by) in [(1, 4), (5, 1), (6, 0)] {
        let mut args = [pair(n), Val::Int(by)];
        let outcome = pilot.eval_fn("checked", &mut args);
        if n + by <= 5 {
            assert_eq!(outcome, ExecOutcome::Return(Val::Bool(false)));
            assert_eq!(args[0], pair(n + by));
        } else {
            assert!(matches!(
                outcome,
                ExecOutcome::Trap(PilotTrap::ContractViolation { .. })
            ));
            assert_eq!(args[0], pair(n));
        }
    }
    assert!(matches!(
        pilot.eval_fn("capture", &mut [Val::Int(u32::MAX as i128)]),
        ExecOutcome::Trap(PilotTrap::Overflow { .. })
    ));
    t.run(LASER, BUILD, true);
    t.write(
        "call.rs",
        r#"#[repr(C)]
#[derive(Clone,Copy,Debug,PartialEq)]
struct Pair(u32,u32);
unsafe extern "C" {
    fn laser_bump(p:*mut Pair, by:u32, out:*mut bool)->u32;
    fn laser_checked(p:*mut Pair, by:u32, out:*mut bool)->u32;
    fn laser_head(a:u32,b:u32,out:*mut Pair)->u32;
    fn laser_order(n:u32,side:*mut u32,out:*mut Pair)->u32;
}
fn main(){unsafe{
    for f in [laser_bump,laser_checked] {
        let mut p=Pair(3,5);
        let mut out=true;
        assert_ne!(f(&mut p,3,&mut out),0);
        assert!(out);
        assert_eq!(p,Pair(3,5));
        assert_eq!(f(&mut p,2,&mut out),0);
        assert!(!out);
        assert_eq!(p,Pair(5,5));
    }
    let mut r=Pair(0,0);
    let mut side=4;
    assert_ne!(laser_order(u32::MAX,&mut side,&mut r),0);
    assert_eq!(side,4);
    assert_eq!(laser_head(0,u32::MAX,&mut r),0);
    assert_ne!(laser_head(1,u32::MAX,&mut r),0);
    assert_eq!(r,Pair(0,u32::MAX));
}}"#,
    );
    t.run(
        "rustc",
        &["--edition=2024", "call.rs", "-L.", "-lstatic=app"],
        true,
    );
    t.run("./call", &[], true);
    assert!(t.run(LASER, BUILD, true).contains("3/3 CAS hits"));
    t.write("ops.lsrk", &PROVIDER.replace("n<=p.limit", "n< p.limit"));
    let stricter = t.run(LASER, BUILD, true);
    assert!(stricter.contains("app: compiled"), "{stricter}");
    // The provider cannot rescue a caller that still applies the stronger guard.
    t.write("ops.lsrk", PROVIDER);
    t.run(LASER, BUILD, true);
    t.write(
        "relaxed.c",
        r#"#include "types.h"
#include "app.h"
#include <assert.h>
int main(void){
    Pair p={{5},5};
    bool out=true;
    assert(!laser_checked(&p,0,&out));
    assert(!out && p.key.n==5);
}"#,
    );
    t.run("cc", &["relaxed.c", "libapp.a", "-o", "relaxed"], true);
    t.run("./relaxed", &[], true);
    t.run(
        LASER,
        &[
            "build",
            "app.lsrk",
            "--lean",
            "--release",
            "--target=wasm32",
            "-o",
            "app.wasm",
        ],
        true,
    );
    t.write(
        "check.js",
        r#"const assert=require("node:assert/strict")
const m=new WebAssembly.Module(require("node:fs").readFileSync("app.wasm"))
const e=new WebAssembly.Instance(m).exports
const p=e.memory.grow(1)*65536
const v=new Uint32Array(e.memory.buffer,p,3)
for(const f of [e.laser_bump,e.laser_checked]){
  v.set([3,5,1])
  assert.notEqual(f(p,3,p+8),0)
  assert.deepEqual([...v],[3,5,1])
  assert.equal(f(p,2,p+8),0)
  assert.deepEqual([...v],[5,5,0])
}
v.set([4,6,7])
assert.notEqual(e.laser_order(-1,p,p+4),0)
assert.deepEqual([...v],[4,6,7])
assert.equal(e.laser_test_edits(p),0)
assert.equal(v[0],1)"#,
    );
    t.run("node", &["check.js"], true);
}

const STORE: &str = r#"from "types.lsrk" import Part, Pair
pub fn fill(edit rows:Arena[Pair], n:u32) -> bool:
  requires rows.len==0
  for i in 0..<n:
    if not rows.push(Pair(key:Part(n:i),limit:n)): return false
  return true
pub fn read(rows:Arena[Pair]) -> u32:
  return rows.at(rows.len-1).key.n
pub fn push(edit nums:Arena[u32]) -> bool:
  return nums.push(7)
pub fn unused(nums:Arena[u32]) -> u32:
  return nums.len
"#;
const CLIENT: &str = r#"from "types.lsrk" import Pair, Part
from "ops.lsrk" import fill, read, push
pub fn test_storage() -> bool:
  var rows:Arena[Pair]=arena_new(2400)
  if fill(edit rows:,n:301): return false
  if rows.len!=300 or rows.at(299).limit!=301: return false
  if read(rows)!=299: return false
  var nums:Arena[u32]=arena_new(4)
  if not push(edit nums:): return false
  if push(edit nums:): return false
  return nums.len==1 and nums.at(0)==7
"#;

#[test]
fn arena_calls_track_only_the_nominal_closure_and_preserve_partial_writes() {
    let t = Trial::new("arena-import");
    graph(&t, STORE, CLIENT);
    t.run(LASER, &["test", "app.lsrk", "--json"], true);
    let key = || {
        let p = load_k_program(&t.0.join("app.lsrk")).unwrap();
        assert!(!p.has_errors());
        SunfishCache::compute_lsri_bytes(&p.modules[1])
    };
    let first = key();
    t.run(LASER, BUILD, true);
    t.write(
        "growth.c",
        r#"#include "app.h"
#include <assert.h>
int main(void) {
    bool out=false;
    assert(!laser_test_storage(&out) && out);
}"#,
    );
    t.run("cc", &["growth.c", "libapp.a", "-o", "growth"], true);
    t.run("./growth", &[], true);
    assert!(t.run(LASER, BUILD, true).contains("3/3 CAS hits"));
    t.write("ops.lsrk", &STORE.replace("Part, Pair", "Pair, Part"));
    assert_eq!(first, key());
    t.write("other.lsrk", TYPES);
    graph(
        &t,
        &STORE.replace("types.lsrk", "other.lsrk"),
        &CLIENT.replace("types.lsrk", "other.lsrk"),
    );
    assert_ne!(first, key());
    let moved = t.run(LASER, BUILD, true);
    assert!(moved.contains("app: compiled"), "{moved}");
    t.run("cc", &["growth.c", "libapp.a", "-o", "moved"], true);
    t.run("./moved", &[], true);
    t.run(
        LASER,
        &[
            "build",
            "app.lsrk",
            "--release",
            "--lean",
            "--target=wasm32",
            "-o",
            "app.wasm",
        ],
        true,
    );
    t.write(
        "check.js",
        r#"const assert=require("node:assert/strict")
const m=new WebAssembly.Module(require("node:fs").readFileSync("app.wasm"))
const e=new WebAssembly.Instance(m).exports
const name=process.argv[2]+'test_storage'
assert.deepEqual(Object.keys(e).sort(),['__heap_base','memory',name].sort())
const p=e.memory.grow(1)*65536
for(let i=0;i<5;i++){
  assert.equal(e[name](p),0)
  assert.equal(new Uint8Array(e.memory.buffer,p,1)[0],1)
}"#,
    );
    t.run("node", &["check.js", "laser_"], true);
    for (option, value, expected) in [
        ("--symbol-prefix", "scene_", Some("scene_")),
        ("--wasm-export", "laser_test_storage", Some("laser_")),
        ("--wasm-export", "laser_fill", None),
        ("--wasm-export", "laser_push", None),
        ("--wasm-ld-arg", "--export-all", None),
        ("--wasm-shim", "other.c", None),
    ] {
        let log = t.run(
            LASER,
            &[
                "build",
                "app.lsrk",
                "--target=wasm32",
                option,
                value,
                "-o",
                "app.wasm",
            ],
            expected.is_some(),
        );
        if let Some(prefix) = expected {
            t.run("node", &["check.js", prefix], true);
        } else {
            assert!(log.contains("arena"), "{log}");
        }
    }
}

#[test]
fn reject_aliases_missing_labels_and_unjustified_resource_claims() {
    let t = Trial::new("borrow-import");
    let unsupported = STORE.replace(
        "  return nums.len",
        "  ensures result>=0\n  return nums.len",
    );
    graph(&t, &unsupported, CLIENT);
    let log = t.run(
        LASER,
        &["build", "app.lsrk", "--target=wasm32", "-o", "app.wasm"],
        false,
    );
    assert!(
        log.contains("ops.unused") && log.contains("must stay inside a call"),
        "{log}"
    );
    let twice = "pub fn twice(edit left:Arena[u32], edit right:Arena[u32]) -> bool:
  return left.push(right.len)
";
    graph(
        &t,
        &format!("{STORE}{twice}"),
        r#"from "ops.lsrk" import twice
pub fn blocked(edit a:Arena[u32]) -> bool:
  return twice(edit left:a,edit right:a)
"#,
    );
    assert!(t
        .run(LASER, &["check", "app.lsrk"], false)
        .contains("LSR1003"));
    t.write(
        "app.lsrk",
        r#"from "ops.lsrk" import push
pub fn attempt(edit nums:Arena[u32]) -> bool:
  certify no_alloc
  return push(edit nums:)
"#,
    );
    assert!(t
        .run(LASER, &["verify", "app.lsrk", "--lean", "--json"], false)
        .contains("no_alloc"));
    graph(
        &t,
        PROVIDER,
        &CALLER.replace("head(a:x+1,b:", "head(b:x+1,a:"),
    );
    assert!(t
        .run(LASER, &["check", "app.lsrk"], false)
        .contains("LSR0109"));
    graph(
        &t,
        PROVIDER,
        &CALLER.replace(
            "bump(edit p:,by:)",
            "bump(edit p:Pair(key:p.key,limit:p.limit),by:)",
        ),
    );
    assert!(t
        .run(LASER, &["check", "app.lsrk"], false)
        .contains("LSR1003"));
}

#[test]
fn unwind_discards_private_arena_tags_after_partial_growth() {
    let t = Trial::new("arena-trap");
    let provider = r#"from "types.lsrk" import Part, Pair
pub fn add(edit rows:Arena[Pair], index:u32) -> u32:
  if not rows.push(Pair(key:Part(n:7),limit:3)): return 0
  return rows.at(index).key.n
"#;
    let caller = r#"from "types.lsrk" import Pair, Part
from "ops.lsrk" import add
pub fn root(edit rows:Arena[Pair], index:u32) -> u32:
  return add(edit rows:,index:)
"#;
    graph(&t, provider, caller);
    let p = load_k_program(&t.0.join("app.lsrk")).unwrap();
    assert!(!p.has_errors());
    let mut pilot = PilotState::new_program(&p.modules[2], &p.modules, 1000);
    let empty = Val::Arena {
        items: vec![],
        budget_bytes: 16,
        elem_bytes: 8,
    };
    let mut args = [empty.clone(), Val::Int(1)];
    assert!(matches!(
        pilot.eval_fn("root", &mut args),
        ExecOutcome::Trap(PilotTrap::Bounds { .. })
    ));
    assert_eq!(args[0], empty);
    args[1] = Val::Int(0);
    assert_eq!(
        pilot.eval_fn("root", &mut args),
        ExecOutcome::Return(Val::Int(7))
    );
    let saved = args[0].clone();
    args[1] = Val::Int(2);
    assert!(matches!(
        pilot.eval_fn("root", &mut args),
        ExecOutcome::Trap(PilotTrap::Bounds { .. })
    ));
    assert_eq!(args[0], saved);
    assert!(t
        .run(
            LASER,
            &["build", "app.lsrk", "--target=wasm32", "-o", "app.wasm"],
            false
        )
        .contains("must stay inside a call"));
}
