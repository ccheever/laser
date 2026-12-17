//! @ref LLP 0046.040.002.000#review-revision — one validation
//! establishes an ordered relation, never a property of a spelling.
use crate::{IrModule, elaborate_k};
use laser_syntax::compact::lower;

const HELPERS: &str = "fn fits(left,right:Slice[u32])->bool:
  facets no_gc, fuel
  return left.len<=right.len

fn read(a,b:Slice[u32])->u32:
  validated fits(left:a,right:b)
  facets no_gc, fuel
  if a.len==0: return 0
  return b[a.len-1]

fn relay(x,y:Slice[u32])->u32:
  validated fits(left:x,right:y)
  facets no_gc, fuel
  return read(a:x,b:y)

";

fn program(body: &str) -> String {
    format!(
        "{HELPERS}@export_abi\npub fn use_it(p,q:Slice[u32],flag:bool)->u32:\n  facets no_gc, fuel\n{body}\n"
    )
}

fn module(src: &str) -> IrModule {
    let beam = lower(src).unwrap();
    elaborate_k("guard", &beam, &[], None).0
}
fn ok(body: &str) {
    let m = module(&program(body));
    assert!(!m.has_errors(), "{body}\n{:?}", m.diagnostics);
    let relay = &m.functions[2];
    assert_eq!(
        relay.validated[0].describe(&m, relay),
        "fits(left: x, right: y)"
    );
}
fn refuse(src: &str, reason: &str) {
    let m = module(src);
    assert!(
        m.diagnostics
            .iter()
            .any(|d| d.code == "LSR0121" && d.message.contains(reason)),
        "{src}\n{:?}",
        m.diagnostics
    );
}

#[test]
fn validation_survives_only_the_right_edges() {
    ok("  if not fits(left:p,right:q): return 99\n  return relay(x:p,y:q)+%read(a:p,b:q)");
    ok("  if fits(left:p,right:q): return read(a:p,b:q)\n  return 99");
    ok(
        "  if flag:\n    if not fits(left:p,right:q): return 99\n  else:\n    if not fits(left:p,right:q): return 77\n  return relay(x:p,y:q)",
    );
    ok(
        "  if not fits(left:p,right:q): return 99\n  var total:u32=0\n  for i in 0..<p.len:\n    total=total+%read(a:p,b:q)\n  return total",
    );
    for body in [
        "  return read(a:p,b:q)",
        "  if flag: return read(a:p,b:q)\n  return 0",
        "  if fits(left:p,right:q): return 1\n  return read(a:p,b:q)",
        "  if not fits(left:q,right:p): return 1\n  return read(a:p,b:q)",
        "  if not fits(left:p,right:q): return 1\n  return relay(x:q,y:p)",
        "  if flag:\n    if not fits(left:p,right:q): return 1\n  return read(a:p,b:q)",
        "  for i in 0..<p.len:\n    if not fits(left:p,right:q): return 1\n  return read(a:p,b:q)",
        "  if fits(left:p,right:q) or flag: return read(a:p,b:q)\n  return 0",
        "  if not fits(left:p,right:q): return 1\n  return read(a:p,b:p)",
    ] {
        refuse(&program(body), "needs successful validation")
    }
    refuse(
        &program("  if not fits(left:p,right:q): return 1\n  return read(a:p,b:q.tail(0))"),
        "whole immutable",
    );
}

#[test]
fn validation_has_no_public_or_fabricated_source() {
    let good = program("  if not fits(left:p,right:q): return 1\n  return read(a:p,b:q)");
    for decl in ["pub fn fits", "@export_abi\nfn fits"] {
        refuse(&good.replace("fn fits", decl), "private validator");
    }
    for decl in ["pub fn read", "@export_abi\nfn read"] {
        refuse(&good.replace("fn read", decl), "private helper");
    }
    refuse(
        &good.replace("fits(left:a,right:b)", "fits(right:a,left:b)"),
        "use `left:`",
    );
    refuse(
        &good.replace("fits(left:a,right:b)", "true"),
        "Boolean validator",
    );
    refuse(
        &good.replace(
            "fits(left:a,right:b)",
            "fits(left:a,right:b)\n  validated fits(left:a,right:b)",
        ),
        "duplicate",
    );
    refuse(
        &format!(
            "fn yes()->bool:\n  facets no_gc, fuel\n  return true\n\n{}",
            good.replace("return left.len<=right.len", "return yes()")
        ),
        "Boolean leaf",
    );
    let with_asm = good.replace(
        "->bool:\n",
        "->bool:\n  unsafe asm arm64 \"mov {out}, {left}\"\n",
    );
    assert!(lower(&with_asm).unwrap_err().contains("assembly results"));
    let beam = lower(&good).unwrap();
    for m in [
        crate::elaborate_source("beam", &beam),
        crate::elaborate_joined_k("joined", &beam, "", None),
    ] {
        assert!(
            m.diagnostics.iter().any(|d| d.code == "LSR0121"),
            "{:?}",
            m.diagnostics
        );
    }
}

#[test]
fn validated_is_contextual() {
    for usage in ["validated=slots", "validated(slots)"] {
        let program = format!(
            "fn f(edit slots: Slice[u32])->u32:
  {usage}
  var q=slots.fixed_arena()
  return q.len
"
        );
        assert!(lower(&program).unwrap_err().contains("unused edit"));
    }
    let m = module(
        "fn validated()->u32:\n  return 2\nfn main()->u32:\n  var validated:u32=1\n  validated=2\n  return validated\n",
    );
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
}

#[test]
fn validation_binds_validator_and_slots_even_across_loops() {
    let second = "fn other(left,right:Slice[u32])->bool:
  facets no_gc, fuel
  return left.len==right.len

";
    let call = "  if not fits(left:p,right:q): return 1\n  return read(a:p,b:q)";
    let both = format!("{second}{}", program(call))
        .replace(
            "validated fits(left:a,right:b)",
            "validated fits(left:a,right:b)\n  validated other(left:a,right:b)",
        )
        .replace(
            "validated fits(left:x,right:y)",
            "validated fits(left:x,right:y)\n  validated other(left:x,right:y)",
        );
    refuse(&both, "other(left: p, right: q)");
    let m = module(&both.replace(
        "  return read(a:p,b:q)",
        "  if not other(left:p,right:q): return 0\n  return read(a:p,b:q)",
    ));
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    refuse(
        &program(
            "  if not fits(left:p,right:q): return 0\n  if flag:\n    let q=p.tail(0)\n    return read(a:p,b:q)\n  return 1",
        ),
        "whole immutable",
    );
    refuse(
        &program(call).replace(
            "use_it(p,q:Slice[u32]",
            "use_it(edit p:Slice[u32],q:Slice[u32]",
        ),
        "whole immutable",
    );
    ok(
        "  for i in 0..<p.len:\n    if not fits(left:p,right:q): continue\n    return read(a:p,b:q)\n  return 1",
    );
    // Compact K has no tailcall spelling. Exercise the lowered form.
    let beam = lower(&program("  return read(a:p,b:q)")).unwrap();
    let start = beam.rfind("return").unwrap();
    let tail = format!("{}tailcall{}", &beam[..start], &beam[start + 6..]);
    let m = elaborate_k("guard", &tail, &[], None).0;
    assert!(
        m.diagnostics
            .iter()
            .any(|d| d.code == "LSR0121" && d.message.contains("needs successful validation")),
        "{:?}",
        m.diagnostics
    );
}
