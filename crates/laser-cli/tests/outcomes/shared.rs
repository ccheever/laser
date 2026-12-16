//! @ref LLP 0043.017#observable-identity — independent cases for each
//! change, plus a complete nested, padded call in both directions.
use super::{LASER, Trial};
use laser_ir::{RecordId, load_k_program};
use laser_pilot::{ExecOutcome, PilotState, Val};
use laser_sunfish::SunfishCache;
use std::fs;

const BUILD: &[&str] = &[
    "build",
    "app.lsrk",
    "--lean",
    "--release",
    "--emit-abi",
    ".",
    "--static-lib",
    "./libapp.a",
];
const LEAF: &str = "pub record Leaf:\n  x:u32\n";
const PAIR: &str = "from \"leaf.lsrk\" import Leaf\npub record Pair:\n  a:Leaf\n  b:Leaf\n";
const ROOT: &str = r#"from "pair.lsrk" import Pair
from "leaf.lsrk" import Leaf
pub record Quad:
  left:Pair
  right:Pair
"#;
const CALL: &str = r#"from "leaf.lsrk" import Leaf
from "quad.lsrk" import Quad
from "pair.lsrk" import Pair
pub fn swap(q:Quad) -> Quad:
  return Quad(left:q.right, right:q.left)
"#;
const APP: &str = r#"from "call.lsrk" import swap
from "quad.lsrk" import Quad
from "pair.lsrk" import Pair
from "leaf.lsrk" import Leaf
pub fn rotate(q:Quad) -> Quad:
  return swap(q)
"#;

fn graph(t: &Trial, leaf: &str) {
    for (name, src) in [
        ("app", APP),
        ("leaf", leaf),
        ("pair", PAIR),
        ("quad", ROOT),
        ("call", CALL),
    ] {
        t.write(&format!("{name}.lsrk"), src);
    }
}

#[test]
fn numeric_diamond_is_nominal_and_transitively_invalidated() {
    let t = Trial::new("diamond");
    graph(&t, LEAF);
    let keys = || {
        let p = load_k_program(&t.0.join("app.lsrk")).unwrap();
        assert!(
            !p.has_errors(),
            "{:?}",
            p.modules
                .iter()
                .flat_map(|m| &m.diagnostics)
                .collect::<Vec<_>>()
        );
        p.modules
            .iter()
            .map(SunfishCache::compute_lsri_bytes)
            .collect::<Vec<_>>()
    };
    let original = keys();
    t.write(
        "quad.lsrk",
        &ROOT.replace(
            "from \"pair.lsrk\" import Pair\nfrom \"leaf.lsrk\" import Leaf",
            "from \"leaf.lsrk\" import Leaf\nfrom \"pair.lsrk\" import Pair",
        ),
    );
    assert_eq!(original, keys());
    graph(&t, LEAF);
    t.run(LASER, BUILD, true);
    assert!(t.run(LASER, BUILD, true).contains("5/5 CAS hits"));
    t.write(
        "leaf.lsrk",
        &format!("{LEAF}fn helper() -> u32:\n  return 2\n"),
    );
    assert_eq!(original, keys());
    assert!(t.run(LASER, BUILD, true).contains("4/5 CAS hits"));
    t.write("leaf.lsrk", &LEAF.replace("u32", "i32"));
    assert!(original.iter().zip(keys()).all(|(a, b)| *a != b));
    assert!(t.run(LASER, BUILD, true).contains("0/5 CAS hits"));
    t.write(
        "app.lsrk",
        &APP.replace("from \"leaf.lsrk\" import Leaf\n", ""),
    );
    assert!(t.run(LASER, &["check", "app.lsrk"], false).contains("Leaf"));
    t.write(
        "app.lsrk",
        "record Private:\n  x:u32\npub record Bad:\n  field:Private\n",
    );
    assert!(
        t.run(LASER, &["check", "app.lsrk"], false)
            .contains("LSR0203")
    );
}

#[test]
fn stale_nested_descriptors_cannot_hide_behind_local_slot_numbers() {
    use laser_ir::{ScalarTy, Ty, elaborate_k, extract_interface};
    let t = Trial::new("stale-leaf");
    graph(&t, LEAF);
    let p = load_k_program(&t.0.join("app.lsrk")).unwrap();
    assert!(!p.has_errors());
    let mut imports = Vec::new();
    for (m, sym) in p.modules.iter().zip(["Leaf", "Pair", "Quad", "swap"]) {
        let mut iface = extract_interface(m);
        let slots = m
            .records
            .iter()
            .map(|r| {
                let origin = p
                    .modules
                    .iter()
                    .find(|o| o.name == r.origin(&m.name))
                    .unwrap();
                let mut d = extract_interface(origin).records.remove(&r.name).unwrap();
                for (f, field) in d.fields.iter_mut().zip(&r.fields) {
                    f.1 = field.ty;
                }
                (r.id, d)
            })
            .collect();
        iface.native_slots = Some(slots);
        imports.push((iface, vec![sym.to_owned()], Default::default()));
    }
    assert!(!elaborate_k("test", "", &imports, None).0.has_errors());
    for change in 0..7 {
        let mut bad = imports.clone();
        let slots = bad[3].0.native_slots.as_mut().unwrap();
        let leaf = &RecordId(0);
        match change {
            0 => slots.get_mut(leaf).unwrap().fields[0].1 = Ty::Scalar(ScalarTy::I32),
            1 => slots.get_mut(leaf).unwrap().defining_mod = "other".into(),
            2 => slots.get_mut(&RecordId(2)).unwrap().fields[0].1 = Ty::Record(RecordId(42)),
            3 => slots.get_mut(&RecordId(2)).unwrap().fields[0].1 = Ty::Record(RecordId(2)),
            4 => bad[3].0.native_slots = None,
            5 => bad[0].0.native_slots = None,
            _ => {
                slots.insert(RecordId(99), slots[leaf].clone());
            }
        }
        let m = elaborate_k("test", "", &bad, None).0;
        assert!(
            m.diagnostics.iter().any(|d| d.code == "LSR0203"),
            "case {change}"
        );
    }
}

#[test]
fn booleans_are_typed_values_and_never_numeric_rows() {
    let t = Trial::new("boolean");
    let input = "pub record Flag:\n  active:bool\npub fn echo(x:Flag) -> Flag:\n  return x\n";
    let key = |s: &str| {
        t.write("app.lsrk", s);
        let p = load_k_program(&t.0.join("app.lsrk")).unwrap();
        assert!(!p.has_errors());
        SunfishCache::compute_lsri_bytes(&p.modules[0])
    };
    let _ = key(&input.replace("pub record", "record"));
    t.run(LASER, BUILD, true);
    t.write(
        "flag.c",
        r#"#include "app.h"
#include <assert.h>
int main(void) {
    Flag x={true}, y={false};
    assert(!laser_echo(x,&y) && y.active);
    x.active=false;
    assert(!laser_echo(x,&y) && !y.active);
}"#,
    );
    t.run(
        "cc",
        &["-std=c11", "flag.c", "libapp.a", "-o", "flag"],
        true,
    );
    t.run("./flag", &[], true);
    assert_ne!(key(input), key(&input.replace("bool", "u8")));
    for edit in ["", "edit "] {
        t.write("app.lsrk",&format!("{input}pub record Row:\n  flag:Flag\npub fn length({edit}rows:Slice[Row]) -> u32:\n  return rows.len\n"));
        assert!(
            t.run(LASER, &["check", "app.lsrk"], false)
                .contains("Row.flag.active")
        );
    }
}

#[test]
fn repeated_boolean_children_round_trip_on_all_three_engines() {
    let t = Trial::new("padded");
    graph(&t, "pub record Leaf:\n  flag:bool\n  x:u32\n");
    let p = load_k_program(&t.0.join("app.lsrk")).unwrap();
    assert!(!p.has_errors());
    let app = p.modules.last().unwrap();
    let mut pilot = PilotState::new_program(app, &p.modules, 1000);
    let leaf = |x| Val::Record(RecordId(2), vec![Val::Bool(x % 2 == 0), Val::Int(x)]);
    let pair = |x| Val::Record(RecordId(1), vec![leaf(x), leaf(x + 1)]);
    let quad = |a, b| Val::Record(RecordId(0), vec![pair(a), pair(b)]);
    assert_eq!(
        pilot.eval_fn("rotate", &mut [quad(1, 3)]),
        ExecOutcome::Return(quad(3, 1))
    );
    for bad in [Val::Int(2), Val::Bool(false)] {
        let id = if bad == Val::Int(2) { 2 } else { 1 };
        let nested = Val::Record(RecordId(id), vec![bad, Val::Int(4)]);
        let right = Val::Record(RecordId(1), vec![leaf(3), nested]);
        let q = Val::Record(RecordId(0), vec![pair(1), right]);
        assert!(matches!(
            pilot.eval_fn("rotate", &mut [q]),
            ExecOutcome::Trap(_)
        ));
    }
    t.run(LASER, BUILD, true);
    t.write(
        "check.c",
        r#"#include "quad.h"
#include "leaf.h"
#include "app.h"
#include "call.h"
#include <assert.h>
_Static_assert(sizeof(Leaf)==8 && offsetof(Leaf,x)==4 && sizeof(Quad)==32,"layout");
int main(void) {
    Quad q={{{false,1},{true,2}},{{true,3},{false,4}}}, r={0};
    assert(!laser_rotate(&q,&r));
    assert(r.left.a.flag && r.left.a.x==3 && !r.left.b.flag && r.left.b.x==4);
    assert(!r.right.a.flag && r.right.a.x==1 && r.right.b.flag && r.right.b.x==2);
}"#,
    );
    t.run(
        "cc",
        &["-std=c11", "check.c", "libapp.a", "-o", "check"],
        true,
    );
    t.run("./check", &[], true);
    t.write("caller.rs",r#"mod app;
#[repr(C)]
#[derive(Copy,Clone)]
struct Cell { flag:bool, x:u32 }
#[repr(C)]
struct Four { cells:[Cell;4] }
unsafe extern "C" {fn laser_rotate(q:*const Four,r:*mut Four)->u32;}
fn main(){
    assert_eq!(size_of::<app::Leaf>(),8);
    assert_eq!(align_of::<app::Quad>(),4);
    assert_eq!(std::mem::offset_of!(app::Leaf,x),4);
    let a=app::Leaf{flag:true,x:42};
    let b=app::Leaf{flag:false,x:0};
    let left=app::Pair{a,b};
    let right=app::Pair{a:b,b:a};
    let r=app::rotate(&app::Quad{left,right}).unwrap();
    assert_eq!(r,app::Quad{left:right,right:left});
    let q=Four{cells:[Cell{flag:false,x:5},Cell{flag:true,x:6},Cell{flag:true,x:7},Cell{flag:false,x:8}]};
    let mut out=Four{cells:[Cell{flag:false,x:0};4]};
    assert_eq!(unsafe{laser_rotate(&q,&mut out)},0);
    assert_eq!(out.cells.map(|c|(c.flag,c.x)),[(true,7),(false,8),(false,5),(true,6)]);
}"#);
    t.run(
        "rustc",
        &["--edition=2024", "caller.rs", "-Lnative=.", "-lstatic=app"],
        true,
    );
    t.run("./caller", &[], true);
    t.run(
        LASER,
        &[
            "build",
            "app.lsrk",
            "--target=wasm32",
            "--lean",
            "--release",
            "-o",
            "app.wasm",
        ],
        true,
    );
    t.write(
        "run.cjs",
        r#"const assert=require('node:assert/strict');
const m=new WebAssembly.Module(require('node:fs').readFileSync('app.wasm'));
const k=new WebAssembly.Instance(m).exports;
const a=k.memory.grow(1)*65536;
const words=new Uint32Array(k.memory.buffer,a,16);
words.set([1,5,0,6,0,7,1,8]);
assert.equal(k.laser_rotate(a,a+32),0);
const bytes=new Uint8Array(k.memory.buffer,a+32,32);
assert.deepEqual([0,8,16,24].map(i=>bytes[i]),[0,1,1,0]);
assert.deepEqual([9,11,13,15].map(i=>words[i]),[7,8,5,6]);"#,
    );
    t.run("node", &["run.cjs"], true);
}

#[test]
fn owner_accepts_only_a_checked_record_closure_and_pairs_by_origin() {
    let t = Trial::new("record-owner");
    let src = r#"from "leaf.lsrk" import Leaf
owner Store:
  rows:Arena[Leaf]=arena_new(0)
  fn add() -> bool:
    return rows.push(Leaf(x:7))
"#;
    let cmd = &[
        "build",
        "app.lsrk",
        "--owner",
        "Store",
        "--release",
        "--lean",
        "--emit-abi",
        ".",
        "--static-lib",
        "./libapp.a",
    ];
    t.write("leaf.lsrk", LEAF);
    t.write("app.lsrk", src);
    t.run(LASER, cmd, true);
    fs::copy(t.0.join("app.rs"), t.0.join("first.rs")).unwrap();
    t.write(
        "client.rs",
        r#"mod first;
fn main() {
    let mut s=first::host::Session::new(1).unwrap();
    s.create(0).unwrap();
    assert!(s.add(0).unwrap());
}"#,
    );
    let link = &["--edition=2024", "client.rs", "-Lnative=.", "-lstatic=app"];
    t.run("rustc", link, true);
    t.run("./client", &[], true);
    t.write("other.lsrk", LEAF);
    t.write("app.lsrk", &src.replace("leaf.lsrk", "other.lsrk"));
    t.run(LASER, cmd, true);
    assert!(t.run("rustc", link, false).contains("host__ko5_Store_"));
    t.write("app.lsrk", src);
    t.write("leaf.lsrk", &LEAF.replace("u32", "i32"));
    t.run(LASER, cmd, true);
    assert!(t.run("rustc", link, false).contains("host__ko5_Store_"));
    t.write(
        "leaf.lsrk",
        "from \"other.lsrk\" import Child\npub record Leaf:\n  x:Child\n",
    );
    t.write(
        "other.lsrk",
        "pub record Child:\n  x:u32\nfn hidden() -> u32:\n  return 0\n",
    );
    assert!(t.run(LASER, cmd, false).contains("only public records"));
    t.write(
        "other.lsrk",
        "from \"leaf.lsrk\" import Leaf\npub record Child:\n  x:Leaf\n",
    );
    assert!(t.run(LASER, cmd, false).contains("cyclic"));
    t.write("leaf.lsrk", &format!("{LEAF}pub record Spare:\n  n:u32\n"));
    t.write(
        "app.lsrk",
        &src.replace("import Leaf", "import Leaf, Spare"),
    );
    assert!(t.run(LASER, cmd, false).contains("LSR0202"));
}

#[test]
fn public_children_keep_one_c_identity_even_when_used_as_local_rows() {
    let t = Trial::new("row-guard");
    let provider = format!(
        "{LEAF}{}pub fn size(rows:Slice[Pair]) -> u32:\n  return rows.len\n",
        PAIR.lines().skip(1).collect::<Vec<_>>().join("\n") + "\n"
    );
    t.write("leaf.lsrk", &provider);
    t.write(
        "app.lsrk",
        "from \"leaf.lsrk\" import Pair, Leaf\npub fn echo(p:Pair) -> Pair:\n  return p\n",
    );
    t.run(LASER, BUILD, true);
    let compile = |a: &str, b: &str, ok: bool| {
        t.write(
            "headers.c",
            &format!("#include \"{a}.h\"\n#include \"{b}.h\"\n"),
        );
        t.run("cc", &["-std=c11", "-fsyntax-only", "headers.c"], ok)
    };
    compile("leaf", "app", true);
    compile("app", "leaf", true);
    t.write("other.lsrk", LEAF);
    t.run(
        LASER,
        &[
            "build",
            "other.lsrk",
            "--lean",
            "--release",
            "--emit-abi",
            ".",
        ],
        true,
    );
    assert!(compile("other", "app", false).contains("conflicting shared K record"));
    assert!(compile("app", "other", false).contains("conflicting shared K record"));
    t.write("leaf.lsrk", &provider.replace("x:u32", "x:i32"));
    t.run(
        LASER,
        &[
            "build",
            "leaf.lsrk",
            "--lean",
            "--release",
            "--emit-abi",
            ".",
        ],
        true,
    );
    assert!(compile("leaf", "app", false).contains("Leaf.x type"));
    assert!(compile("app", "leaf", false).contains("Leaf.x type"));
}

// @ref LLP 0043.032.000#result-delivery — an imported schema must
// invalidate the host even if its field widths and total size agree.
const OWNER_BUILD: &[&str] = &[
    "build",
    "app.lsrk",
    "--owner",
    "Store",
    "--release",
    "--lean",
    "--emit-abi",
    ".",
    "--static-lib",
    "./libapp.a",
];
const LINK_OWNER: &[&str] = &["--edition=2024", "client.rs", "-Lnative=.", "-lstatic=app"];

#[test]
fn owner_result_rejects_stale_same_width_provider_in_both_directions() {
    let t = Trial::new("result-pair");
    let src = r#"from "leaf.lsrk" import Leaf
owner Store:
  n:u32=7
  fn read() -> Leaf:
    return Leaf(x:n, y:19)
"#;
    t.write("app.lsrk", src);
    t.write(
        "client.rs",
        r#"mod app;
fn main() {
    let mut s=app::host::Session::new(1).unwrap();
    s.create(0).unwrap();
    let p:app::host::values::Leaf=s.read(0).unwrap();
    assert_eq!((p.x,p.y),(7,19));
}"#,
    );
    for (i, fields) in ["x:u32\n  y:u32", "y:u32\n  x:u32"].iter().enumerate() {
        t.write("leaf.lsrk", &format!("pub record Leaf:\n  {fields}\n"));
        t.run(LASER, OWNER_BUILD, true);
        t.run("rustc", LINK_OWNER, true);
        t.run("./client", &[], true);
        for file in ["app.rs", "libapp.a"] {
            fs::copy(t.0.join(file), t.0.join(format!("{file}{i}"))).unwrap();
        }
    }
    for (provider, ty) in [("other", "u32"), ("leaf", "i32")] {
        t.write(
            "app.lsrk",
            &src.replace("leaf.lsrk", &format!("{provider}.lsrk")),
        );
        t.write(
            &format!("{provider}.lsrk"),
            &format!("pub record Leaf:\n  x:u32\n  y:{ty}\n"),
        );
        t.run(LASER, OWNER_BUILD, true);
        fs::copy(t.0.join("libapp.a"), t.0.join("changed.a")).unwrap();
        fs::copy(t.0.join("libapp.a0"), t.0.join("libapp.a")).unwrap();
        assert!(
            t.run("rustc", LINK_OWNER, false)
                .contains("host__ko5_Store_")
        );
        fs::copy(t.0.join("changed.a"), t.0.join("libapp.a")).unwrap();
        fs::copy(t.0.join("app.rs0"), t.0.join("app.rs")).unwrap();
        assert!(
            t.run("rustc", LINK_OWNER, false)
                .contains("host__ko5_Store_")
        );
    }
    for i in 0..2 {
        fs::copy(t.0.join(format!("app.rs{i}")), t.0.join("app.rs")).unwrap();
        fs::copy(t.0.join(format!("libapp.a{}", 1 - i)), t.0.join("libapp.a")).unwrap();
        assert!(
            t.run("rustc", LINK_OWNER, false)
                .contains("host__ko5_Store_")
        );
    }
}

const OWNER_VALUES: &str = r#"record Reading:
  present:bool
  n:u32
  total:u64
owner Store:
  rows:Arena[Reading]=arena_new(0)
  n:u32=6
  record Ticket:
    code:u32
  fn issue() -> Ticket:
    return Ticket(code:n)
  fn redeem(t:Ticket) -> u32:
    return t.code
  fn read() -> Reading:
    return Reading(present:true, n:n, total:91)
  fn update(divisor:u32) -> Reading:
    n+=1
    return Reading(present:false, n:n/divisor, total:0)
"#;

#[test]
fn owner_result_is_one_checked_copy_independent_of_the_issuing_session() {
    let t = Trial::new("result-copy");
    t.write("app.lsrk", OWNER_VALUES);
    t.write(
        "client.rs",
        r#"mod app;
use app::host::{Session, Error, values::Reading};
fn main() {
    let mut s=Session::new(2).unwrap();
    let mut other=Session::new(1).unwrap();
    other.create(0).unwrap();
    assert_eq!(s.read(2), Err(Error::Bounds));
    assert_eq!(s.read(0), Err(Error::Closed));
    s.create(0).unwrap();
    let ticket=s.issue(0).unwrap();
    assert_eq!(other.redeem(0,&ticket), Err(Error::WrongSession));
    assert_eq!(s.redeem(0,&ticket), Ok(6));
    let p:app::ffi::Reading=s.read(0).unwrap();
    assert_eq!(s.update(0,1), Ok(Reading{present:false,n:7,total:0}));
    assert_eq!(s.update(0,0), Err(Error::Trap));
    assert_eq!(s.read(0), Err(Error::Trap));
    s.restart();
    s.create(0).unwrap();
    assert_eq!(s.redeem(0,&ticket), Err(Error::WrongSession));
    assert_eq!(s.read(0), Ok(p));
    s.destroy(0).unwrap();
    assert_eq!(s.read(0), Err(Error::Closed));
    drop(s);
    assert_eq!(p, Reading{present:true,n:6,total:91});
}"#,
    );
    for paged in [false, true] {
        let mut args = OWNER_BUILD.to_vec();
        if paged {
            args.push("--paged");
        }
        t.run(LASER, &args, true);
        let rs = fs::read_to_string(t.0.join("app.rs")).unwrap();
        assert_eq!(rs.matches("pub struct Reading ").count(), 1);
        assert!(rs.contains("align_of::<Reading>() == 8"));
        assert!(rs.contains("offset_of!(Reading, total) == 8"));
        assert!(!rs.contains("pub use super::super::ffi::Ticket"));
        let c = fs::read_to_string(t.0.join("app.c")).unwrap();
        assert!(c.contains("Reading.present type"));
        assert!(c.contains("offsetof(Reading, total) == 8u"));
        t.run("rustc", LINK_OWNER, true);
        t.run("./client", &[], true);
    }
}

#[test]
fn owner_result_rejects_input_and_unsupported_record_shapes() {
    let t = Trial::new("result-shape");
    for (src, message) in [
        (
            format!("{OWNER_VALUES}  fn put(r:Reading) -> u32:\n    return r.n\n"),
            "private messages",
        ),
        (OWNER_VALUES.replace("Reading", "LaserError"), "reserved"),
        (
            format!(
                "record Boxed:\n  data:Reading\n{OWNER_VALUES}  fn view() -> Boxed:\n    return Boxed(data:Reading(present:true,n:n,total:1))\n"
            ),
            "fixed-width",
        ),
    ] {
        t.write("app.lsrk", &src);
        let log = t.run(LASER, OWNER_BUILD, false);
        assert!(log.contains(message), "{log}");
    }
}

#[test]
fn owner_result_reuses_an_export_even_with_mapped_label_collisions() {
    let t = Trial::new("result-export");
    t.write(
        "app.lsrk",
        r#"record Reading:
  loop:u32
  laser_field_loop:u32
  default:bool
  laser_field_default:bool
pub fn export_reading() -> Reading:
  return Reading(loop:5, laser_field_loop:7, default:true, laser_field_default:false)
owner Store:
  n:u32=8
  fn read() -> Reading:
    return export_reading()
"#,
    );
    t.run(LASER, OWNER_BUILD, true);
    let rs = fs::read_to_string(t.0.join("app.rs")).unwrap();
    assert_eq!(rs.matches("pub struct Reading ").count(), 1);
    t.write(
        "client.rs",
        r#"mod app;
fn main() {
    let mut s=app::host::Session::new(1).unwrap();
    s.create(0).unwrap();
    let p:app::host::values::Reading=s.read(0).unwrap();
    assert_eq!((p.laser_field_0,p.laser_field_loop),(5,7));
    assert!(p.default && !p.laser_field_default);
    assert_eq!(p,app::ffi::export_reading().unwrap());
}"#,
    );
    t.run("rustc", LINK_OWNER, true);
    t.run("./client", &[], true);
}
