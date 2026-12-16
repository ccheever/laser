//! @ref LLP 0043.012.002#tests — evidence must hold on the path that executes.
use super::{LASER, Trial};

const K: &str = "sum Decision:
  Compute
  Keep

fn fit(a,b,x:u32) -> u32:
  requires a<100
  requires b<100
  requires x<=a+b
  return x

fn decide(d: Decision, a,b,original: u32) -> u32:
  requires a<100
  requires b<100
  var value=original
  match d:
    Decision.Compute:
      value=a+b
    Decision.Keep: return fit(a:,b:,x:value)
  return value

pub fn run(a,b,n: u32) -> u32:
  requires a<100
  requires b<100
  return decide(d: Decision.Keep, a:, b:, original:n)
";

fn check(t: &Trial, name: &str, code: &str, error: Option<&str>) {
    t.write(name, code);
    let report = t.run(
        LASER,
        &["verify", name, "--tier1-only", "--json"],
        error.is_none(),
    );
    if let Some(kind) = error {
        assert!(report.contains(&format!("\"kind\":\"{kind}\"")), "{report}");
    }
}

#[test]
fn alternatives_and_loop_edges() {
    let t = Trial::new("branch-facts");
    let keeps_check = |code: &str| check(&t, "guard.lsrk", code, Some("callee_requires"));
    keeps_check(K);
    let (prefix, rest) = K.split_once("  match d:").unwrap();
    let (_, tail) = rest.split_once("\npub fn").unwrap();
    let call = "return fit(a:,b:,x:value)";
    for body in [
        "  match d:\n    Decision.Keep: return fit(a:,b:,x:value)\n    Decision.Compute: value=a+b",
        "  match d:\n    Decision.Keep: value=original\n    Decision.Compute: value=a+b",
        "  match d:\n    Decision.Compute:\n      value=a+b\n      return value\n    Decision.Keep: value=original",
        "  for i in 0..<a:\n    value=a+b",
        "  while value==0:\n    value=a+b\n    break",
        "  value=a+b\n  set(edit v:value, n:original)",
        "  value=a+b\n  for i in 0..<2:\n    match d:\n      Decision.Keep:\n        value=original\n        break\n      Decision.Compute: value=a+b",
    ] {
        keeps_check(&format!(
            "{prefix}{body}\n  {call}\n\npub fn{tail}\nfn set(edit v:u32,n:u32) -> unit:\n  v=n\n"
        ));
    }
    let joined = format!(
        "{prefix}  match d:\n    Decision.Keep: value=a+b\n    Decision.Compute: value=a+b\n  {call}\n\npub fn{tail}"
    );
    check(&t, "guard.lsrk", &joined, None);
    let padding: String = (0..38).map(|i| format!("  let local{i}=a\n")).collect();
    keeps_check(&format!(
        "{prefix}{padding}  for i in 0..<a:\n    value=a+b\n    break\n  {call}\n\npub fn{tail}"
    ));
    let post = K
        .replace("  var value", "  ensures result<=a+b\n  var value")
        .replace(call, "return value");
    check(&t, "guard.lsrk", &post, Some("postcondition"));
    let back = format!(
        "{prefix}  value=a+b
  for i in 0..<2:
    invariant value<=a+b
    if i==0:
      value=original
      continue
    value=a+b
  return value

pub fn{tail}"
    );
    check(&t, "guard.lsrk", &back, Some("loop_invariant_preservation"));
}

#[test]
fn integer_default_constructor_dependencies_and_live_back_edges() {
    let t = Trial::new("beam-paths");
    check(
        &t,
        "path.lsr",
        "fn fit(in a:u32,in b:u32,in x:u32) -> u32
  requires: a<100
  requires: b<100
  requires: x<=a+b
{
  return x
}
pub fn decide(in a:u32,in b:u32,in n:u32) -> u32
  requires: a<100
  requires: b<100
{
  var value=n
  match n {
    0 => { value=a+b }
    _ => { return fit(a:, b:, x:value) }
  }
  return value
}",
        Some("callee_requires"),
    );
    for body in [
        "var r=Answer.Skip\n  if n>0 { r=Answer.Pass(n:n) }\n  return r",
        "var x=n\n  let copy=Answer.Pass(n:x)\n  x=0\n  return copy",
    ] {
        check(
            &t,
            "path.lsr",
            &format!(
                "sum Answer {{
  Pass(n:u32)
  Skip
}}
pub fn pick(in n:u32) -> Answer
  ensures: when result is Answer.Pass(m) => (m<=3)
{{
  {body}
}}"
            ),
            Some("postcondition"),
        );
    }
    let countdown = "pub fn countdown(in n:u32) -> u32
  requires: n>=1
  requires: n<=2
{
  var i=n
  while i>0 {
    decreases i
    i=1
  }
  return i
}";
    check(&t, "path.lsr", countdown, Some("decreases_measure"));
    check(
        &t,
        "path.lsr",
        &countdown.replace("i=1", "if i==1 { continue }\n    i=i-1"),
        Some("decreases_measure"),
    );
    check(&t, "path.lsr", &countdown.replace("i=1", "i=i-1"), None);
}

#[test]
fn compiled_contract_protects_output_in_each_mode() {
    let t = Trial::new("compiled-paths");
    t.write("guard.lsrk", K);
    t.write(
        "caller.c",
        r#"#include "guard.h"
int main(void) {
    for (unsigned n = 0; n <= 9; ++n) {
        uint32_t out = 111;
        unsigned status = laser_run(2,3,n,&out);
        if (status != (n<=5 ? 0u : 4u) || out != (n<=5 ? n : 111u)) return 1;
    }
    return 0;
}
"#,
    );
    t.write(
        "caller.cjs",
        r#"const m = new WebAssembly.Instance(
    new WebAssembly.Module(require("fs").readFileSync("guard.wasm"))).exports;
const p = m.memory.grow(1)*65536;
const out = new Uint32Array(m.memory.buffer,p,1);
for(let n=0; n<=9; n++) {
    out[0]=111;
    const status=m.laser_run(2,3,n,p);
    if(status!==(n<=5?0:4) || out[0]!==(n<=5?n:111)) throw Error([n,status,out[0]]);
}
"#,
    );
    for mode in ["--tier1-only", "--force-all-checks", "--lean"] {
        t.run(
            LASER,
            &[
                "build",
                "guard.lsrk",
                "--release",
                mode,
                "--emit-abi",
                ".",
                "--static-lib",
                "./libguard.a",
            ],
            true,
        );
        t.run("cc", &["caller.c", "libguard.a", "-o", "caller"], true);
        t.run("./caller", &[], true);
        t.run(
            LASER,
            &[
                "build",
                "guard.lsrk",
                "--release",
                mode,
                "--target=wasm32",
                "-o",
                "guard.wasm",
            ],
            true,
        );
        t.run("node", &["caller.cjs"], true);
    }
}

#[test]
fn lock_initializers_and_field_writes_invalidate_facts() {
    let t = Trial::new("implicit-writes");
    check(
        &t,
        "path.lsr",
        "fn change(inout x:u32) -> u32 {
  x=9
  return 1
}
fn fit(in a:u32,in b:u32,in x:u32) -> u32
  requires: a<100
  requires: b<100
  requires: x<=a+b
{
  return x
}
pub fn caller(in a:u32,in b:u32) -> u32
  requires: a<100
  requires: b<100
{
  var v=a+b
  let y:u32=with item=change(inout v) {
    give item
  }
  return fit(a:,b:,x:v)
}
",
        Some("callee_requires"),
    );
    check(
        &t,
        "path.lsr",
        "record Entry {
  value:u32
}
sum Answer {
  Pass(data:Entry)
  Skip
}
pub fn pick(in n:u32) -> Answer
  ensures: when result is Answer.Pass(m) => (m.value<=3)
{
  var x=Entry(value:0)
  for i in 0..n {
    x.value=9
  }
  return Answer.Pass(data:x)
}
",
        Some("postcondition"),
    );
}

#[test]
fn contract_bindings_are_distinct_from_locals_with_the_same_name() {
    use laser_pilot::{ExecOutcome, PilotState, PilotTrap, Val};
    let t = Trial::new("contract-name");
    let code = "sum Answer {
  Pass(n:u32)
  Skip
}
pub fn pick(in n:u32) -> Answer
  ensures: when result is Answer.Pass(n) => (n<=3)
{
  let n=7
  return Answer.Pass(n:n)
}
";
    check(&t, "path.lsr", code, Some("postcondition"));
    check(&t, "path.lsr", &code.replace("let n=7", "let n=3"), None);
    let module = laser_ir::elaborate_source("path", code);
    assert!(!module.has_errors(), "{:?}", module.diagnostics);
    let mut pilot = PilotState::new(&module, 1000);
    assert!(matches!(
        pilot.eval_fn("pick", &mut [Val::Int(0)]),
        ExecOutcome::Trap(PilotTrap::ContractViolation {
            kind: "ensures",
            ..
        })
    ));
    for bad in ["Answer.Other(n)", "Bogus.Pass(n)", "Answer.Pass(n,m)"] {
        t.write(
            "path.lsr",
            &code.replace("Answer.Pass(n) =>", &format!("{bad} =>")),
        );
        let report = t.run(LASER, &["verify", "path.lsr", "--tier1-only"], false);
        assert!(
            report.contains("LSR0106") || report.contains("LSR1005"),
            "{report}"
        );
    }
}
