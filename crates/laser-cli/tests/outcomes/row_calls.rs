//! @ref LLP 0043.025.003#across-a-call — reordered identities,
//! padding, two hops and changes made before a false return.
use super::{LASER, Trial};
use laser_ir::{RecordId, load_k_program};
use laser_pilot::{ExecOutcome, PilotState, PilotTrap, Val};
use laser_sunfish::SunfishCache;

const TYPES: &str = r#"pub record Leaf:
  tag:u8
  stamp:u64
pub record Row:
  first:Leaf
  last:Leaf
"#;
const OPS: &str = r#"from "types.lsrk" import Leaf, Row
pub fn place(src:Slice[Row], edit dst:Slice[Row], at:u32) -> bool:
  requires dst.len>0 and at<src.len
  let r=src[at]
  dst[0]=Row(first:r.last,last:r.first)
  return false
"#;
const BRIDGE: &str = r#"from "types.lsrk" import Row, Leaf
from "ops.lsrk" import place
pub fn apply(src:Slice[Row], edit dst:Slice[Row], at:u32) -> bool:
  return place(src:,edit dst:,at:)
"#;
const APP: &str = r#"from "types.lsrk" import Row, Leaf
from "bridge.lsrk" import apply
pub fn copy(src:Slice[Row], edit dst:Slice[Row], at:u32) -> u64:
  if apply(src:,edit dst:,at:): return 0
  return dst[0].first.stamp
"#;

const BUILD: &[&str] = &[
    "build",
    "app.lsrk",
    "--lean",
    "--release",
    "--static-lib",
    "./libapp.a",
    "--emit-abi",
    ".",
];

fn trial(label: &str) -> Trial {
    let t = Trial::new(label);
    for (file, code) in [
        ("types", TYPES),
        ("ops", OPS),
        ("bridge", BRIDGE),
        ("app", APP),
    ] {
        t.write(&format!("{file}.lsrk"), code);
    }
    t
}

#[test]
fn forward_original_tags_and_preserve_suffix() {
    let t = trial("row-pilot");
    let p = load_k_program(&t.0.join("app.lsrk")).unwrap();
    assert!(!p.has_errors());
    let root = p.modules.last().unwrap();
    assert_eq!(root.record(RecordId(0)).name, "Row");
    let mut pilot = PilotState::new_program(root, &p.modules, 5000);
    let leaf = |x| Val::Record(RecordId(1), vec![Val::Int(4), Val::Int(x)]);
    let row = |a, b| Val::Record(RecordId(0), vec![leaf(a), leaf(b)]);
    let rows = Val::Slice(vec![row(3, 5), row(7, 9)]);
    for (i, stamp) in [(0, 5), (1, 9)] {
        let mut args = [rows.clone(), rows.clone(), Val::Int(i)];
        assert_eq!(
            pilot.eval_fn("copy", &mut args),
            ExecOutcome::Return(Val::Int(stamp))
        );
        assert_eq!(args[0], rows);
        assert_eq!(args[1], Val::Slice(vec![row(stamp, stamp - 2), row(7, 9)]));
    }
    let empty = Val::Slice(vec![]);
    for mut args in [
        [empty.clone(), rows.clone(), Val::Int(0)],
        [rows.clone(), empty, Val::Int(0)],
        [rows.clone(), rows.clone(), Val::Int(2)],
    ] {
        let saved = args.clone();
        assert!(matches!(
            pilot.eval_fn("copy", &mut args),
            ExecOutcome::Trap(PilotTrap::ContractViolation { .. })
        ));
        assert_eq!(args, saved);
    }
    // A bad tag in the second row distinguishes load-time translation
    // of input from eager scanning. Edits must check even that suffix.
    let bad = Val::Slice(vec![
        row(3, 5),
        Val::Record(RecordId(0), vec![leaf(7), row(2, 3)]),
    ]);
    let mut args = [bad.clone(), rows.clone(), Val::Int(0)];
    assert_eq!(
        pilot.eval_fn("copy", &mut args),
        ExecOutcome::Return(Val::Int(5))
    );
    for mut args in [
        [bad.clone(), rows.clone(), Val::Int(1)],
        [rows.clone(), bad, Val::Int(0)],
        [Val::Bytes(vec![0]), rows, Val::Int(0)],
    ] {
        let saved = args.clone();
        assert!(matches!(
            pilot.eval_fn("copy", &mut args),
            ExecOutcome::Trap(PilotTrap::Unsupported(_))
        ));
        assert_eq!(args, saved);
    }
}

#[test]
fn require_numeric_shared_rows_and_exclusive_edits() {
    let t = trial("row-laws");
    let reject = |code: &str, part: &str| {
        t.write("app.lsrk", code);
        let msg = t.run(LASER, &["check", "app.lsrk"], false);
        assert!(msg.contains(part), "{msg}");
    };
    reject(&APP.replace("Row, Leaf", "Row"), "missing type `Leaf`");
    reject(
        &format!("{APP}fn bad() -> bool:\n  var x:FixedArray[Row,1]=fixed_new()\n  var y:FixedArray[Row,1]=fixed_new()\n  return apply(at:0,edit dst:x.as_mut_slice(),src:y.as_slice())\n"),
        "LSR0109",
    );
    reject(&APP.replace("Row, Leaf", "Leaf"), "Import Row directly");
    reject(
        &APP.replace("src:Slice[Row]", "src:Slice[Twin]").replace(
            "pub fn copy",
            "record Twin:\n  first:Leaf\n  last:Leaf\npub fn copy",
        ),
        "LSR0105",
    );
    // An imported row is valid storage, but still needs the right identity.
    reject(
        &format!(
            "{APP}fn bad() -> u32:\n  var x:FixedArray[Leaf,2]=fixed_new()\n  var y:FixedArray[Row,2]=fixed_new()\n  if apply(src:y.as_slice(),edit dst:x.as_mut_slice(),at:0): return 1\n  return x.len\n"
        ),
        "LSR0105",
    );
    reject(
        &APP.replace("copy(src:", "copy(edit src:"),
        "expected `SlabView[Row]`",
    );
    reject(
        &APP.replace("edit dst:,at:", "edit dst:dst.tail_mut(1),at:"),
        "unknown method `tail_mut`",
    );
    t.write("types.lsrk", &TYPES.replace("tag:u8", "tag:bool"));
    reject(APP, "Row.first.tag");
    t.write("types.lsrk", TYPES);
    t.write(
        "ops.lsrk",
        r#"from "types.lsrk" import Leaf, Row
pub fn two(edit x:Slice[Row],edit y:Slice[Row])->bool:
  return true
"#,
    );
    reject(
        r#"from "types.lsrk" import Row, Leaf
from "ops.lsrk" import two
pub fn bad(edit rows:Slice[Row])->bool:
  return two(edit x:rows,edit y:rows)
"#,
        "aliasing conflict on `rows`",
    );
}

#[test]
fn imported_row_layout_is_a_public_dependency() {
    let t = trial("row-hash");
    let key = || {
        let p = load_k_program(&t.0.join("app.lsrk")).unwrap();
        assert!(!p.has_errors());
        p.modules
            .iter()
            .filter(|m| m.name != "types")
            .map(SunfishCache::compute_lsri_bytes)
            .collect::<Vec<_>>()
    };
    let old = key();
    assert_eq!(old.len(), 3);
    t.write("bridge.lsrk", &BRIDGE.replace("Row, Leaf", "Leaf, Row"));
    assert_eq!(old, key());
    t.run(LASER, BUILD, true);
    assert!(t.run(LASER, BUILD, true).contains("4/4 CAS hits"));
    t.write("types.lsrk", &TYPES.replace("tag:u8", "tag:u32"));
    assert!(old.iter().zip(key()).all(|(a, b)| *a != b));
    let log = t.run(LASER, BUILD, true);
    assert!(log.contains("0/4 CAS hits"), "{log}");
}

#[test]
fn native_and_wasm_forward_padded_rows() {
    let t = trial("row-host");
    t.run(LASER, BUILD, true);
    t.write(
        "both.c",
        r#"#include "bridge.h"
#include "app.h"
#include "types.h"
#include "ops.h"
#include <assert.h>
_Static_assert(sizeof(Row)==32 && offsetof(Leaf,stamp)==8,"row stride");
int main(void) {
    Row a[2]={{{1,4},{2,5}},{{3,8},{4,9}}};
    Row b[2]={0};
    b[1].last.stamp=123;
    SlabView_Row src={a,2};
    LaserMutRows_Row dst={b,2};
    uint64_t result=0;
    assert(laser_copy(src,dst,2,&result)!=0 && b[0].first.tag==0);
    assert(laser_copy(src,(LaserMutRows_Row){a+1,1},0,&result)!=0);
    assert(!laser_copy(src,dst,1,&result) && result==9);
    assert(b[0].first.tag==4 && b[0].last.stamp==8 && b[1].last.stamp==123);
}"#,
    );
    t.run(
        "cc",
        &["-std=c11", "both.c", "libapp.a", "-o", "both"],
        true,
    );
    t.run("./both", &[], true);
    t.write(
        "reverse.c",
        "#include \"ops.h\"\n#include \"types.h\"\n#include \"app.h\"\n#include \"bridge.h\"\n",
    );
    t.run("cc", &["-std=c11", "-fsyntax-only", "reverse.c"], true);
    t.write(
        "call.rs",
        r#"mod app;
fn main() {
    let mut src=[app::Row::default();2];
    src[1].first.stamp=8;
    src[1].last.stamp=9;
    let mut dst=[app::Row::default();2];
    assert!(app::copy(&[],&mut dst,0).is_err());
    assert_eq!(app::copy(&src,&mut dst,1),Ok(9));
    assert_eq!(dst[0].last.stamp,8);
    assert_eq!(dst[1],app::Row::default());
}"#,
    );
    t.run(
        "rustc",
        &["--edition=2024", "call.rs", "-L.", "-lstatic=app"],
        true,
    );
    t.run("./call", &[], true);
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
    t.write("check.js",r#"const assert=require('node:assert/strict')
const e=new WebAssembly.Instance(new WebAssembly.Module(require('node:fs').readFileSync('app.wasm'))).exports
const p=e.memory.grow(1)*65536
const words=new Uint32Array(e.memory.buffer,p)
const src=p+64,dst=p+128,out=p+32
words.set([src,2,dst,2])
words.set([3,0,8,0,4,0,9,0],24)
words[46]=123
assert.notEqual(e.laser_copy(p,p+8,2,out),0)
assert.equal(words[34],0)
words[2]=src+32
assert.notEqual(e.laser_copy(p,p+8,0,out),0)
words[2]=dst
assert.equal(e.laser_copy(p,p+8,1,out),0)
assert.equal(words[8],9)
assert.deepEqual([words[32],words[34],words[36],words[38],words[46]],[4,9,3,8,123])"#);
    t.run("node", &["check.js"], true);
}

#[test]
fn signature_checks_the_sibling_row_closure_independently() {
    use laser_ir::{ScalarTy, Ty, elaborate_k, native_k_interface};
    let t = trial("stale-row");
    let p = load_k_program(&t.0.join("app.lsrk")).unwrap();
    assert!(!p.has_errors());
    let mut imports = vec![
        (
            native_k_interface(&p.modules[0]),
            vec!["Row".to_owned(), "Leaf".to_owned()],
            Default::default(),
        ),
        (
            native_k_interface(&p.modules[1]),
            vec!["place".to_owned()],
            Default::default(),
        ),
    ];
    assert!(!elaborate_k("trial", "", &imports, None).0.has_errors());
    let fields = &mut imports[1]
        .0
        .native_slots
        .as_mut()
        .unwrap()
        .get_mut(&RecordId(0))
        .unwrap()
        .fields;
    fields[1].1 = Ty::Scalar(ScalarTy::I64);
    let m = elaborate_k("trial", "", &imports, None).0;
    assert!(
        m.diagnostics
            .iter()
            .any(|d| d.code == "LSR0203" && d.message.contains("inconsistent imported layout"))
    );
}

#[test]
fn mode_and_origin_are_part_of_the_row_interface() {
    let t = trial("row-mode");
    t.write("other.lsrk", TYPES);
    let key = |origin: &str, mode: &str| {
        t.write(
            "app.lsrk",
            &format!(
                "from \"{origin}.lsrk\" import Row, Leaf\npub fn op({mode}) -> u32:\n  return 1\n"
            ),
        );
        let p = load_k_program(&t.0.join("app.lsrk")).unwrap();
        assert!(!p.has_errors());
        SunfishCache::compute_lsri_bytes(p.modules.last().unwrap())
    };
    let read = key("types", "src:Slice[Row]");
    assert_ne!(read, key("other", "src:Slice[Row]"));
    assert_ne!(read, key("types", "edit src:Slice[Row]"));
    assert_ne!(read, key("types", "src:Row"));
}

#[test]
fn bounds_trap_after_a_sibling_edit_unwinds_pilot() {
    let t = trial("row-unwind");
    t.write(
        "ops.lsrk",
        &OPS.replace("  return false", "  dst[dst.len]=r\n  return false"),
    );
    let p = load_k_program(&t.0.join("app.lsrk")).unwrap();
    assert!(!p.has_errors());
    let mut pilot = PilotState::new_program(p.modules.last().unwrap(), &p.modules, 5000);
    let leaf = |x| Val::Record(RecordId(1), vec![Val::Int(4), Val::Int(x)]);
    let slice = |x| Val::Slice(vec![Val::Record(RecordId(0), vec![leaf(x), leaf(5)])]);
    let mut args = [slice(9), slice(1), Val::Int(0)];
    let saved = args.clone();
    assert!(matches!(
        pilot.eval_fn("copy", &mut args),
        ExecOutcome::Trap(PilotTrap::Bounds { .. })
    ));
    assert_eq!(args, saved);
}

// @ref LLP 0043.025.005#one-suspended-local — trace mode retains
// the copy path. Compare both paths at the same fuel and trap boundaries.
#[test]
fn read_length_before_the_move_and_restore_on_unwind() {
    let t = trial("row-order");
    t.write(
        "app.lsrk",
        r#"from "types.lsrk" import Row, Leaf
from "bridge.lsrk" import apply
pub fn length(src:Slice[Row], edit dst:Slice[Row]) -> bool:
  return apply(src:,edit dst:,at:dst.len)
pub fn late(src:Slice[Row], edit dst:Slice[Row], d:u32) -> bool:
  return apply(src:,edit dst:,at:1/d)
"#,
    );
    let p = load_k_program(&t.0.join("app.lsrk")).unwrap();
    assert!(!p.has_errors());
    let root = p.modules.last().unwrap();
    let leaf = |x| Val::Record(RecordId(1), vec![Val::Int(1), Val::Int(x)]);
    let row = |a, b| Val::Record(RecordId(0), vec![leaf(a), leaf(b)]);
    let src = Val::Slice(vec![row(3, 4), row(8, 9)]);
    let dst = Val::Slice(vec![row(1, 2)]);
    for fuel in 0..=3 {
        let mut plain = PilotState::new_program(root, &p.modules, fuel);
        let mut traced = PilotState::new_program(root, &p.modules, fuel);
        let mut args = [src.clone(), dst.clone()];
        let mut slow = args.clone();
        let result = plain.eval_fn("length", &mut args);
        assert_eq!(result, traced.eval_fn_with_trace("length", &mut slow).0);
        assert_eq!(args, slow);
        if fuel < 2 {
            assert_eq!(result, ExecOutcome::Trap(PilotTrap::FuelExhausted));
            assert_eq!(args[1], dst);
        } else {
            assert_eq!(result, ExecOutcome::Return(Val::Bool(false)));
            assert_eq!(args[1], Val::Slice(vec![row(9, 8)]));
        }
        assert_eq!(args[0], src);
    }
    let mut pilot = PilotState::new_program(root, &p.modules, 500);
    let mut args = [src.clone(), dst.clone(), Val::Int(0)];
    assert_eq!(
        pilot.eval_fn("late", &mut args),
        ExecOutcome::Trap(PilotTrap::DivByZero)
    );
    assert_eq!(args[1], dst);
    args[2] = Val::Int(1);
    assert_eq!(
        pilot.eval_fn("late", &mut args),
        ExecOutcome::Return(Val::Bool(false))
    );
    assert_eq!(args[1], Val::Slice(vec![row(9, 8)]));
}

#[test]
fn multiple_edits_keep_validation_atomic() {
    let t = trial("separate-row-edits");
    t.write(
        "ops.lsrk",
        r#"from "types.lsrk" import Leaf, Row
pub fn swap(edit a:Slice[Row],edit b:Slice[Row]) -> bool:
  let first=a[0]
  a[0]=b[0]
  b[0]=first
  return false
"#,
    );
    t.write(
        "app.lsrk",
        r#"from "types.lsrk" import Row, Leaf
from "ops.lsrk" import swap
pub fn exchange(edit a:Slice[Row],edit b:Slice[Row]) -> bool:
  return swap(edit a:,edit b:)
"#,
    );
    let p = load_k_program(&t.0.join("app.lsrk")).unwrap();
    assert!(!p.has_errors());
    let mut pilot = PilotState::new_program(p.modules.last().unwrap(), &p.modules, 500);
    let slice = |x| {
        Val::Slice(vec![Val::Record(
            RecordId(0),
            vec![Val::Record(RecordId(1), vec![Val::Int(1), Val::Int(x)]); 2],
        )])
    };
    let mut args = [slice(4), Val::Slice(vec![Val::Unit])];
    let saved = args.clone();
    assert!(matches!(
        pilot.eval_fn("exchange", &mut args),
        ExecOutcome::Trap(PilotTrap::Unsupported(_))
    ));
    assert_eq!(args, saved);
    args[1] = slice(7);
    assert_eq!(
        pilot.eval_fn("exchange", &mut args),
        ExecOutcome::Return(Val::Bool(false))
    );
    assert_eq!(args, [slice(7), slice(4)]);
}

// @ref LLP 0043.025.011#after-review — publish once after the forwarded
// writes, even if the result is false and the caller previously shared.
#[test]
fn local_rows_retag_repeated_children_in_both_directions() {
    let t = Trial::new("local-graph");
    let types = r#"pub record Stamp:
  n:u32
pub record Leaf:
  x:u8
  v:Stamp
pub record Row:
  a:Leaf
  b:Leaf
"#;
    t.write("types.lsrk", types);
    t.write(
        "ops.lsrk",
        r#"from "types.lsrk" import Stamp, Leaf, Row
pub fn middle(edit rows:Slice[Row])->bool:
  let r=rows[1]
  rows[1]=Row(a:r.b,b:Leaf(x:4,v:Stamp(n:r.b.v.n+%3)))
  return false
"#,
    );
    t.write(
        "bridge.lsrk",
        r#"from "types.lsrk" import Leaf, Row, Stamp
from "ops.lsrk" import middle
pub fn outer(edit rows:Slice[Row])->bool:
  let r=rows[1]
  rows[1]=Row(a:r.a,b:Leaf(x:3,v:Stamp(n:r.b.v.n+%2)))
  if middle(edit rows:): return true
  let s=rows[1]
  rows[1]=Row(a:s.a,b:Leaf(x:5,v:Stamp(n:s.b.v.n+%7)))
  return false
"#,
    );
    t.write(
        "app.lsrk",
        r#"from "types.lsrk" import Row, Stamp, Leaf
from "bridge.lsrk" import outer
fn last(rows:Slice[Row])->Stamp:
  return rows[1].b.v
pub fn test_graph()->bool:
  var x:FixedArray[Row,3]=fixed_new()
  if last(rows:x.as_slice()).n!=0: return false
  x[2]=Row(a:Leaf(x:6,v:Stamp(n:31)),b:x[0].b)
  if outer(edit rows:x.as_mut_slice()): return false
  if last(rows:x.as_slice()).n!=12: return false
  if outer(edit rows:x.as_mut_slice()): return false
  if x[0].a.v.n!=0 or x[2].a.v.n!=31 or x[2].a.x!=6: return false
  return x[1].a.v.n==14 and x[1].a.x==3 and x[1].b.v.n==24 and x[1].b.x==5
"#,
    );
    t.run(LASER, &["test", "app.lsrk", "--json"], true);
    t.run(LASER, BUILD, true);
    assert!(t.run(LASER, BUILD, true).contains("4/4 CAS hits"));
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
    t.write("graph.cjs", r#"
const e=new WebAssembly.Instance(new WebAssembly.Module(require('node:fs').readFileSync('app.wasm'))).exports
const p=e.__heap_base.value
e.memory.grow(1)
if(e.laser_test_graph(p)!==0 || new Uint8Array(e.memory.buffer)[p]!==1) throw Error('row edit')
"#);
    t.run("node", &["graph.cjs"], true);
    // Change the grandchild alignment without changing the top-level names.
    t.write("types.lsrk", &types.replace("n:u32", "n:u64"));
    let log = t.run(LASER, BUILD, true);
    assert!(log.contains("0/4 CAS hits"), "{log}");
    t.run(LASER, &["test", "app.lsrk", "--json"], true);
}
