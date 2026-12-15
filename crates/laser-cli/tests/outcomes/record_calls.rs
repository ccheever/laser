//! @ref LLP 0040.001.000#calls-with-an-explicit-shared-declaration
//! Exercise two parameter classes and three different slot assignments.
use super::{LASER, Trial};
use laser_ir::{RecordId, Ty, k_interface, load_k_program};
use laser_pilot::{ExecOutcome, PilotState, Val};
use laser_sunfish::SunfishCache;
use std::fs;

const FIELDS: &str = "pub record Wide:
  lo: u64
  hi: u64
  len: u64
pub record Pair:
  x: u64
  y: u64
";

const MATH: &str = r#"from "fields.lsrk" import Pair, Wide
pub fn expand(p: Pair) -> Wide:
  return Wide(lo:p.x, hi:p.y, len:p.x+%p.y)
pub fn step(w: Wide) -> Wide:
  return Wide(lo:w.lo+%1, hi:w.hi+1, len:w.len)
pub fn reduce(w: Wide) -> Pair:
  return Pair(x:w.lo+%w.len, y:w.hi)
"#;

const APP: &str = r#"from "math.lsrk" import expand, step, reduce
from "fields.lsrk" import Wide, Pair
@export_abi
pub fn one(x,y: u64) -> Wide:
  let p=Pair(x:,y:)
  var w=expand(p)
  let saved=w
  w=step(w)
  let outp=reduce(w)
  return Wide(lo:outp.x, hi:outp.y, len:saved.lo)
pub fn test_record_call() -> bool:
  let r=one(x:5,y:7)
  return r.lo==18 and r.hi==8 and r.len==5
"#;

fn graph(t: &Trial, fields: &str, math: &str, app: &str) {
    t.write("fields.lsrk", fields);
    t.write("math.lsrk", math);
    t.write("app.lsrk", app);
}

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

#[test]
fn slot_remap_and_record_publication_use_the_same_abi_on_both_sides() {
    let t = Trial::new("slots");
    graph(&t, FIELDS, MATH, APP);
    let p = load_k_program(&t.0.join("app.lsrk")).unwrap();
    assert!(
        !p.has_errors(),
        "{:?}",
        p.modules
            .iter()
            .flat_map(|m| &m.diagnostics)
            .collect::<Vec<_>>()
    );
    let provider = &p.modules[1];
    assert!(!k_interface(provider).functions.contains_key("step"));
    let entry = &p.modules[2];
    assert_eq!(entry.functions[0].ret_ty, Ty::Record(RecordId(0)));
    assert_eq!(provider.functions[0].ret_ty, Ty::Record(RecordId(1)));
    let mut pilot = PilotState::new_program(entry, &p.modules, 1000);
    assert_eq!(
        pilot.eval_fn("one", &mut [Val::Int(5), Val::Int(7)]),
        ExecOutcome::Return(Val::Record(
            RecordId(0),
            vec![Val::Int(18), Val::Int(8), Val::Int(5)]
        ))
    );
    assert!(matches!(
        pilot.eval_fn("one", &mut [Val::Int(5), Val::Int(u64::MAX as i128)]),
        ExecOutcome::Trap(_)
    ));
    t.run(LASER, &["test", "app.lsrk", "--json"], true);
    t.run(LASER, BUILD, true);
    let h = fs::read_to_string(t.0.join("math.h")).unwrap();
    assert!(
        h.contains("laser_expand(Pair p, Wide *out_ret)") && h.contains("laser_step(const Wide *"),
        "{h}"
    );
    t.write(
        "call.c",
        r#"#include "app.h"
#include "math.h"
#include "fields.h"
#include <assert.h>
int main(void) {
    Wide w={71,72,73};
    assert(laser_one(5,UINT64_MAX,&w)!=0);
    assert(w.lo==71 && w.hi==72 && w.len==73);
    assert(laser_one(5,7,&w)==0 && w.lo==18 && w.hi==8 && w.len==5);
    return 0;
}
"#,
    );
    t.run(
        "cc",
        &["-std=c11", "call.c", "libapp.a", "-o", "call"],
        true,
    );
    t.run("./call", &[], true);
    t.write(
        "caller.rs",
        r#"mod app;
fn main(){
    let w=app::one(5,7).unwrap();
    assert_eq!((w.lo,w.hi,w.len),(18,8,5));
    assert!(app::one(5,u64::MAX).is_err());
}"#,
    );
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
            "--lean",
            "--release",
            "--target=wasm32",
            "-o",
            "test.wasm",
        ],
        true,
    );
    t.write(
        "check.js",
        r#"const assert=require('node:assert')
const m=new WebAssembly.Module(require('fs').readFileSync('test.wasm'))
assert.deepEqual(WebAssembly.Module.imports(m),[])
const e=new WebAssembly.Instance(m).exports
const p=e.memory.grow(1)*65536
const w=new BigUint64Array(e.memory.buffer,p,3)
w.set([71n,72n,73n])
assert.notEqual(e.laser_one(5n,-1n,p),0)
assert.deepEqual([...w],[71n,72n,73n])
assert.equal(e.laser_one(5n,7n,p),0)
assert.deepEqual([...w],[18n,8n,5n])"#,
    );
    t.run("node", &["check.js"], true);
}

#[test]
fn require_the_declaring_sibling_and_immutable_uncontracted_records() {
    let t = Trial::new("nominal");
    graph(&t, FIELDS, MATH, APP);
    let reject = |body: &str| {
        t.write("app.lsrk", body);
        let log = t.run(LASER, &["check", "app.lsrk"], false);
        assert!(
            log.contains("LSR0203") || log.contains("conflicts"),
            "{log}"
        );
    };
    reject(&APP.replace("Wide, Pair", "Pair"));
    reject(&APP.replace("from \"fields.lsrk\" import Wide, Pair", FIELDS));
    reject(&APP.replace("fields.lsrk", "math.lsrk"));
    t.write("other.lsrk", FIELDS);
    reject(&APP.replace("fields.lsrk", "other.lsrk"));
    for candidate in [
        MATH.replace("step(w:", "step(edit w:"),
        MATH.replace(
            "  return Wide(lo:w.lo",
            "  requires w.lo>0\n  return Wide(lo:w.lo",
        ),
        MATH.replace(
            "  return Wide(lo:w.lo",
            "  ensures result.lo>0\n  return Wide(lo:w.lo",
        ),
    ] {
        t.write("math.lsrk", &candidate);
        reject(APP);
    }
    t.write(
        "math.lsrk",
        &format!(
            "{}pub fn leak(p: Pair) -> u64:\n  return p.x\n",
            FIELDS.replace("pub record", "record")
        ),
    );
    reject(
        "from \"math.lsrk\" import leak\nrecord Pair:\n  x: u64\n  y: u64\npub fn local(p: Pair) -> u64:\n  return leak(p)\n",
    );
    t.write("math.lsrk", MATH);
    t.write("app.lsrk", &APP.replace("step(w)", "step(Pair(x:,y:))"));
    assert!(
        t.run(LASER, &["check", "app.lsrk"], false)
            .contains("LSR0105")
    );
}

#[test]
fn canonical_signatures_follow_the_origin_and_layout_across_warm_builds() {
    let t = Trial::new("record-cache");
    graph(&t, FIELDS, MATH, APP);
    let key = || {
        let p = load_k_program(&t.0.join("app.lsrk")).unwrap();
        assert!(
            !p.has_errors(),
            "{:?}",
            p.modules
                .iter()
                .flat_map(|m| &m.diagnostics)
                .collect::<Vec<_>>()
        );
        SunfishCache::compute_lsri_bytes(&p.modules[1])
    };
    let first = key();
    t.write("math.lsrk", &MATH.replace("Pair, Wide", "Wide, Pair"));
    assert_eq!(key(), first);
    t.write("math.lsrk", MATH);
    t.run(LASER, BUILD, true);
    assert!(t.run(LASER, BUILD, true).contains("3/3 CAS hits"));
    t.write("other.lsrk", FIELDS);
    graph(
        &t,
        FIELDS,
        &MATH.replace("fields.lsrk", "other.lsrk"),
        &APP.replace("fields.lsrk", "other.lsrk"),
    );
    assert_ne!(key(), first);
    assert!(!t.run(LASER, BUILD, true).contains("3/3 CAS hits"));
    for shape in [
        FIELDS.replace("lo: u64\n  hi: u64", "hi: u64\n  lo: u64"),
        FIELDS.replace("  x: u64", "  pad: u64\n  x: u64"),
    ] {
        let pad = |s: &str| {
            if shape.contains("pad:") {
                s.replace("Pair(", "Pair(pad: 0,")
            } else {
                s.replace("lo:p.x, hi:p.y", "hi:p.y, lo:p.x")
                    .replace("lo:w.lo+%1, hi:w.hi+1", "hi:w.hi+1, lo:w.lo+%1")
                    .replace("lo:outp.x, hi:outp.y", "hi:outp.y, lo:outp.x")
            }
        };
        graph(&t, &shape, &pad(MATH), &pad(APP));
        assert_ne!(key(), first);
        assert!(!t.run(LASER, BUILD, true).contains("3/3 CAS hits"));
        t.run(LASER, &["test", "app.lsrk", "--json"], true);
    }
    graph(&t, FIELDS, MATH, APP);
    t.run(LASER, BUILD, true);
    t.write(
        "math.lsrk",
        &format!("{MATH}fn private_check(x: u32) -> u32:\n  certify no_trap\n  return x+1\n"),
    );
    assert!(
        t.run(LASER, BUILD, false)
            .contains("private_check failed certify no_trap")
    );
    graph(&t, FIELDS, MATH, APP);
    let mut p = load_k_program(&t.0.join("app.lsrk")).unwrap();
    let app = &mut p.modules[2];
    app.imported_fns[0].params[0].2 = Ty::Record(RecordId(500));
    assert!(laser_emit_c::try_emit_module(app, Default::default()).is_err());
    app.imported_fns[0].params[0].2 = Ty::Record(RecordId(0));
    app.records[0].size = 0;
    assert!(laser_emit_c::try_emit_module(app, Default::default()).is_err());
}

#[test]
fn provider_declares_its_record_and_client_only_infers_the_result() {
    let t = Trial::new("direct");
    t.write(
        "fields.lsrk",
        &format!("{FIELDS}pub fn make(x,y:u64) -> Pair:\n  return Pair(x:,y:)\n"),
    );
    t.write("app.lsrk", "from \"fields.lsrk\" import make, Pair\npub fn test_field() -> bool:\n  let r=make(x:5,y:6)\n  return r.y==6\n");
    t.run(LASER, &["test", "app.lsrk", "--json"], true);
    let ir = load_k_program(&t.0.join("app.lsrk")).unwrap();
    let mut schema = laser_ir::extract_interface(&ir.modules[0]);
    let pair = schema.records.get_mut("Pair").unwrap();
    pair.size = 24;
    let id = ir.modules[0]
        .records
        .iter()
        .find(|r| r.name == "Pair")
        .unwrap()
        .id;
    schema.native_slots = Some([(id, pair.clone())].into_iter().collect());
    let (bad, _) = laser_ir::elaborate_k(
        "app",
        "",
        &[(schema, vec!["Pair".into()], Default::default())],
        None,
    );
    assert!(
        bad.diagnostics
            .iter()
            .any(|d| d.code == "LSR0203" && d.message.contains("inconsistent imported layout"))
    );
}
