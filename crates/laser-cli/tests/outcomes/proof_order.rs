//! @ref LLP 0043.029.000#acceptance — declaration order is independent
//! of which checks are safe to omit on acyclic K calls.
use super::{LASER, Trial};

fn verify(t: &Trial, source: &str, width: &str, ok: bool) -> String {
    t.write("calls.lsrk", source);
    t.run(
        LASER,
        &["verify", "calls.lsrk", "--lean", "--json", width],
        ok,
    )
}

#[test]
fn requirements_and_result_facts_travel_both_ways() {
    let t = Trial::new("proof-order");
    let caller = "pub fn start(x:u32)->u32:\n  certify no_trap\n  return leaf(x)-1\n";
    let leaf = "fn leaf(x:u32)->u32:\n  ensures result>=1\n  if x<1: return 1\n  return x\n";
    let sized = "fn narrow(x:u64)->usize:\n  return usize_from_u64(x)\n";
    t.write(
        "rows.cjs",
        r#"const a=require('node:assert/strict')
const v=require('./report.json')
const rows=v.lean_functions
for(const [i,r] of rows.entries()) a.equal(r.fn_id,i)
a.equal(rows.find(r=>r.fn==='start').approved_sites,2)
a.equal(rows.some(r=>r.fn==='usize_from_u64'),v.pointer_width===32)
a.equal(v.postconditions_ok,true)"#,
    );
    for width in ["--target=native64", "--target=wasm32"] {
        for source in [
            format!("{caller}{leaf}{sized}"),
            format!("{leaf}{caller}{sized}"),
        ] {
            let beam = laser_syntax::compact::lower(&source).unwrap();
            let ptr = if width.ends_with("32") {
                laser_ir::PointerWidth::W32
            } else {
                laser_ir::PointerWidth::W64
            };
            let m = laser_ir::elaborate_k("calls", &beam, &[], Some(ptr)).0;
            let schedule = laser_verify::build_module_trace_schedules(&m);
            let start = m.functions.iter().find(|f| f.name == "start").unwrap();
            let dst = start
                .body
                .iter()
                .find_map(|s| match s {
                    laser_ir::IrStmt::Call { dst, .. } => *dst,
                    _ => None,
                })
                .unwrap();
            assert!(schedule[&start.id].tracked_locals.contains(&dst));
            let log = verify(&t, &source, width, true);
            t.write("report.json", &log);
            t.run("node", &["rows.cjs"], true);
            let bad = source.replace("  if x<1: return 1\n", "");
            let log = verify(&t, &bad, width, false);
            assert!(log.contains(r#""postconditions_ok":false"#), "{log}");
        }
    }
    let leaf = "fn leaf(n:u32)->u32:\n  requires n<=5\n  return n\n";
    let caller = "pub fn start()->u32:\n  certify no_trap\n  return leaf(5)\n";
    for text in [format!("{caller}{leaf}"), format!("{leaf}{caller}")] {
        verify(&t, &text, "--target=native64", true);
        let bad = verify(
            &t,
            &text.replace("leaf(5)", "leaf(6)"),
            "--target=native64",
            false,
        );
        assert!(bad.contains("LEAN_CERT_MISSING"), "{bad}");
        let opaque = verify(
            &t,
            &text.replace("n<=5", "n%2==0"),
            "--target=native64",
            false,
        );
        assert!(opaque.contains("LEAN_CONSERVATIVE_OP"), "{opaque}");
    }
}

#[test]
fn mixed_and_indeterminate_failures() {
    let t = Trial::new("proof-failures");
    let direct = r#"pub fn start(x:u32)->u32:
  if x==0: return 0
  return leaf(x-1)
fn leaf(x:u32)->u32:
  if x==0: return 0
  return leaf(x-1)
"#;
    let log = verify(&t, direct, "--target=native64", false);
    assert!(
        log.contains("LEAN_DIRECT_RECURSION") && log.contains("LEAN_INDETERMINATE"),
        "{log}"
    );
    assert!(!log.contains("LEAN_FAILED_DEPENDENCY"), "{log}");
    let mixed = format!("{direct}fn ok()->u32:\n  return 1\n");
    let log = verify(&t, &mixed, "--target=native64", false);
    assert!(
        log.contains("LEAN_FAILED_DEPENDENCY") && log.contains("`start` calls `leaf` (function 1)"),
        "{log}"
    );
    assert!(!log.contains("Strengthen the enclosing loop"), "{log}");
    assert!(!t.build(&mixed, false).is_empty());
}

#[test]
fn mutual_edits_keep_a_checked_boundary_beside_a_diamond() {
    let t = Trial::new("proof-cycle");
    let source = r#"fn first(n:u32,edit dst:Slice[u32])->u32:
  requires n<=9
  if n==0: return 0
  if dst.len==0: return 0
  dst[0]=n
  return second(n-1,edit dst:)
fn second(n:u32,edit dst:Slice[u32])->u32:
  requires n<=9
  if n==0: return 0
  if dst.len==0: return 0
  dst[0]=n
  return first(n-1,edit dst:)
pub fn test_cycle()->bool:
  var a:FixedArray[u32,1]=fixed_new()
  let z=first(9,edit dst:a.as_mut_slice())
  return z==0 and a[0]==1
pub fn diamond(x:u32)->u32:
  certify no_trap
  if x==0: return left()
  return right()
fn left()->u32:
  return leaf(0)
fn right()->u32:
  return leaf(1)
fn leaf(n:u32)->u32:
  requires n<2
  return n
"#;
    let log = verify(&t, source, "--target=native64", true);
    assert_eq!(log.matches("LEAN_CALL_CYCLE").count(), 1, "{log}");
    assert!(!log.contains("LEAN_RECURSIVE_OR_FORWARD_CALL"), "{log}");
    t.run(LASER, &["test", "calls.lsrk", "--json"], true);
    let bad = source.replace("  requires n<=9", "  certify no_trap\n  requires n<=9");
    verify(&t, &bad, "--target=native64", false);
}

#[test]
fn retained_entry_check_and_warm_provider_change() {
    let t = Trial::new("proof-guard");
    let source = r#"pub fn entry(x:u32)->u32:
  return leaf(x)-1
fn leaf(x:u32)->u32:
  requires x<=3
  ensures result>=1
  return x+1
"#;
    let log = verify(&t, source, "--target=wasm32", true);
    assert!(log.contains("LEAN_CERT_MISSING"), "{log}");
    t.run(
        LASER,
        &[
            "build",
            "calls.lsrk",
            "--release",
            "--lean",
            "--target=wasm32",
            "-o",
            "check.wasm",
        ],
        true,
    );
    t.run("node",&["-e",r#"const a=require('node:assert/strict')
const e=new WebAssembly.Instance(new WebAssembly.Module(require('node:fs').readFileSync('check.wasm'))).exports
const p=e.memory.grow(1)*65536
const view=new DataView(e.memory.buffer)
a.equal(e.laser_entry(3,p),0)
a.equal(view.getUint32(p,true),3)
a.notEqual(e.laser_entry(4,p),0)
a.equal(view.getUint32(p,true),3)"#],true);
    let valid = source.replace("  return leaf(x)", "  certify no_trap\n  return leaf(3)");
    t.build(&valid, true);
    t.build(&valid, true);
    t.build(&valid.replace("x<=3", "x<3"), false);
    t.build(&valid.replace("  return x+1", "  return x"), false);
    t.build(&valid, true);
}

#[test]
fn failed_loop_revokes_the_caller_but_not_a_sibling() {
    let t = Trial::new("proof-branches");
    let padding = (0..36)
        .map(|i| format!("  let x{i}:u32={i}\n"))
        .collect::<String>();
    let source = format!(
        "record PlanTest:
  width:u32
pub fn outer(t:PlanTest,x:u32)->u32:
  if x==0: return 0
  let y=x-1
  return plan_loop(t)
fn plan_loop(t:PlanTest)->u32:
{padding}  var x:u32=0
  for j in 0..<t.width:
    x+=j
  return x
pub fn other(x:u32)->u32:
  if x==0: return 0
  return x-1
"
    );
    let log = verify(&t, &source, "--target=native64", false);
    t.write("report.json", &log);
    t.run("node",&["-e",r#"const a=require('node:assert/strict')
const v=require('./report.json')
a.deepEqual(v.lean_functions.map(f=>[f.fn,f.cutpoints_ok,f.approved_sites,f.total_sites]),
 [['outer',false,0,2],['plan_loop',false,0,1],['other',true,1,1]])
a.ok(v.lean_residuals.some(r=>r.fn==='outer'&&r.reason_code==='LEAN_FAILED_DEPENDENCY'&&r.detail.includes('plan_loop')))
a.ok(v.lean_residuals.some(r=>r.fn==='plan_loop'&&r.reason_code==='LEAN_CUTPOINT_FAIL'))"#],true);
}

#[test]
fn a_result_theorem_does_not_waive_an_overlapping_loan() {
    let t = Trial::new("proof-alias");
    let caller = "pub fn entry(edit x:Slice[u32])->u32:\n  return leaf(x,edit dst:x)\n";
    let callee =
        "fn leaf(src:Slice[u32],edit dst:Slice[u32])->u32:\n  ensures result>=1\n  return 1\n";
    for text in [format!("{caller}{callee}"), format!("{callee}{caller}")] {
        assert!(t.build(&text, false).contains("LSR1003"));
    }
}
