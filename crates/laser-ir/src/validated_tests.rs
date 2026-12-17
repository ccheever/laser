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
    let m = module(&program(call).replace(
        "use_it(p,q:Slice[u32]",
        "use_it(edit p:Slice[u32],q:Slice[u32]",
    ));
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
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

// @ref LLP 0049.009.002#revision — permission alone is a possible edit.
// Require every refusal to be caused by the lost fact in a well-typed program.
#[test]
fn edit_facts_respect_views_joins_and_backedges() {
    let guard = "  if not fits(left:p,right:q): return 0\n";
    let use_fact = "  return read(a:p,b:q)";
    let check = |body: &str, accepted: bool| {
        let src = format!(
            "{HELPERS}fn touch(edit data:Slice[u32])->u32:
  facets no_gc, fuel
  return data.len

pub fn run_it(edit p:Slice[u32],q:Slice[u32],edit extra:Slice[u32],flag:bool)->u32:
  facets no_gc, fuel
{guard}{body}
{use_fact}
"
        );
        let m = module(&src);
        let problems: Vec<_> = m
            .diagnostics
            .iter()
            .filter(|d| d.severity == crate::Severity::Error)
            .collect();
        assert_eq!(accepted, problems.is_empty(), "{body}: {problems:?}");
        for d in problems {
            assert!(
                d.code == "LSR0121" && d.message.contains("possible edit"),
                "{body}: {d:?}"
            );
        }
    };
    for ok in [
        "  extra[0]=0",
        "  let changed=touch(edit data:extra)",
        "  if flag:\n    p[0]=0\n    return 1",
        "  if flag:\n    p[0]=0\n    if not fits(left:p,right:q): return 1",
        "  for i in 0..<extra.len:\n    extra[i]=0\n    let x=read(a:p,b:q)",
        "  for i in 0..<p.len:\n    p[i]=0\n    if not fits(left:p,right:q): continue\n    let x=read(a:p,b:q)\n  if not fits(left:p,right:q): return 0",
    ] {
        check(ok, true);
    }
    for bad in [
        "  let saved=fits(left:p,right:q)\n  p[0]=0\n  if not saved: return 0",
        "  p[0]=0",
        "  let changed=touch(edit data:p)",
        "  if flag:\n    p[0]=0",
        "  if flag:\n    let changed=touch(edit data:p)",
        "  let tail=p.tail_mut(0)\n  tail[0]=0",
        "  let changed=touch(edit data:p.take_mut(1))",
        "  for i in 0..<p.len:\n    let x=read(a:p,b:q)\n    if flag:\n      p[i]=0\n      continue\n  if not fits(left:p,right:q): return 0",
        "  for i in 0..<p.len:\n    if flag:\n      p[i]=0\n      break",
        "  for i in 0..<p.len:\n    let x=read(a:p,b:q)\n    for j in 0..<p.len:\n      p[j]=0\n  if not fits(left:p,right:q): return 0",
        "  while flag:\n    let x=read(a:p,b:q)\n    p[0]=0\n  if not fits(left:p,right:q): return 0",
    ] {
        check(bad, false);
    }
}

// Exercise the lowered containers directly. Some lock / sum combinations
// are unavailable from compact source today. Only the control edges of
// those synthetic nodes participate in the recheck.
#[test]
fn final_flow_check_visits_all_exits() {
    use crate::{IrIntArm, IrMatchArm, IrStmt::*, PureExpr, SumId};
    use laser_syntax::Span;
    let src = program("  if not fits(left:p,right:q): return 0\n  p[0]=1\n  return read(a:p,b:q)")
        .replace(
            "use_it(p,q:Slice[u32]",
            "use_it(edit p:Slice[u32],q:Slice[u32]",
        );
    let mut m = module(&src);
    let f = m.functions.last_mut().unwrap();
    let root = f.params[0];
    let binding = f.params[2];
    let pos = f
        .body
        .iter()
        .position(|s| matches!(s, SliceStore { .. }))
        .unwrap();
    let store = f.body.remove(pos);
    let span = Span::default();
    let cond = PureExpr::Bool(true, span);
    let containers = [
        While {
            cond: cond.clone(),
            guard_len: 1,
            invariants: vec![],
            decreases: None,
            body: vec![store.clone()],
            span,
        },
        WithLock {
            root,
            binding,
            mutable: false,
            init_call: None,
            out_dst: None,
            body: vec![store.clone()],
            span,
        },
        WithLock {
            root,
            binding,
            mutable: true,
            init_call: None,
            out_dst: None,
            body: vec![],
            span,
        },
        Match {
            scrutinee: cond.clone(),
            sum: SumId(0),
            arms: vec![IrMatchArm {
                variant: None,
                bindings: vec![],
                body: vec![store.clone()],
                span,
            }],
            span,
        },
        SwitchInt {
            scrutinee: cond.clone(),
            arms: vec![IrIntArm {
                values: vec![0],
                body: vec![store.clone()],
                span,
            }],
            default: vec![],
            span,
        },
        SwitchInt {
            scrutinee: cond,
            arms: vec![],
            default: vec![store],
            span,
        },
    ];
    assert!(crate::validated::recheck(&m).is_ok());
    for stmt in containers {
        m.functions.last_mut().unwrap().body.insert(pos, stmt);
        assert!(
            crate::validated::recheck(&m)
                .unwrap_err()
                .contains("possible edit")
        );
        m.functions.last_mut().unwrap().body.remove(pos);
    }
}

// @ref LLP 0049.010.001#revision — validate exact views and invalidate
// by storage, including aliases and all inputs of multi-argument guards.
#[test]
fn stable_sibling_loans_keep_only_the_unedited_half() {
    let make = |body: &str| {
        format!(
            "{HELPERS}fn touch(edit data:Slice[u32])->u32:
  facets no_gc, fuel
  return data.len

pub fn split(edit buf:Slice[u32],q:Slice[u32],k:u32)->u32:
  facets no_gc, fuel
{body}
"
        )
    };
    let left = "  let left=buf.take_mut(k)\n";
    let right = "  let right=buf.tail_mut(k)\n";
    let guard = "  if not fits(left:,right:q): return 0\n";
    let read = "  return read(a:left,b:q)";
    let edit = "  let ignored=touch(edit data:right)\n";
    let ok = |s: &str| {
        let m = module(&make(s));
        assert!(!m.has_errors(), "{s} {:?}", m.diagnostics);
        assert!(crate::validated::recheck(&m).is_ok());
    };
    ok(&format!("{left}{guard}{read}"));
    ok(&format!("{left}{right}{guard}{edit}{read}"));
    ok(&format!("{left}{guard}{right}{edit}{read}"));
    ok(&format!("{left}{right}{guard}{edit}{read}")
        .replace("take_mut", "TEMP")
        .replace("tail_mut", "take_mut")
        .replace("TEMP", "tail_mut"));
    for write in [
        "  left[0]=0",
        "  let ignored=touch(edit data:left)",
        "  let child=left.tail_mut(0)\n  child[0]=0",
        "  for i in 0..<left.len:\n    let v=read(a:left,b:q)\n    left[i]=0\n  if not fits(left:,right:q): return 0",
    ] {
        refuse(
            &make(&format!("{left}{guard}{write}\n{read}")),
            "possible edit",
        );
    }
    refuse(
        &make(&format!(
            "{left}{right}  if not fits(left:,right:): return 0\n{edit}  return read(a:left,b:right)"
        )),
        "possible edit",
    );
    refuse(
        &make(&format!(
            "{left}{guard}  let again=buf.take_mut(k)\n  return read(a:again,b:q)"
        )),
        "needs successful validation",
    );
    refuse(
        &make(
            "  for i in 0..<buf.len:\n    let left=buf.take_mut(k)\n    if not fits(left:,right:q): return 0\n    return read(a:left,b:q)\n  return 0",
        ),
        "stable named split",
    );
    for cut in ["k+%1", "0"] {
        let m = module(&make(
            &format!("{left}{right}{guard}{edit}{read}")
                .replace("tail_mut(k)", &format!("tail_mut({cut})")),
        ));
        assert!(
            m.diagnostics.iter().any(|d| d.code == "LSR1003"),
            "{:?}",
            m.diagnostics
        );
    }
}

// A transformed body must establish the same single definition and
// temporary use as the original. Exercise shapes the frontend forbids.
#[test]
fn split_recheck_rejects_reused_bindings() {
    use crate::{IrStmt::*, PureExpr};
    let src = format!(
        "{HELPERS}pub fn split(edit buf:Slice[u32],q:Slice[u32],k:u32)->u32:
  facets no_gc, fuel
  let left=buf.take_mut(k)
  if not fits(left:,right:q): return 0
  return read(a:left,b:q)
"
    );
    let mut m = module(&src);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    assert!(crate::validated::recheck(&m).is_ok());
    let f = m.functions.last_mut().unwrap();
    let pos = f
        .body
        .iter()
        .position(|s| matches!(s, SliceTake { .. }))
        .unwrap();
    let root = f.params[0];
    let span = laser_syntax::Span::default();
    let duplicate = f.body[pos].clone();
    let Let { dst, value, .. } = &f.body[pos + 1] else {
        panic!()
    };
    let named = *dst;
    let read = value.clone();
    let fresh = crate::LocalId(f.locals.len() as u32);
    f.locals.push(f.locals[dst.0 as usize].clone());
    let ty = f.locals[root.0 as usize].ty;
    let cut = f.params[2];
    let scalar = f.locals[cut.0 as usize].ty;
    let via_call = |mode, id, ty| BuiltinCall {
        dst: None,
        name: "rewritten".into(),
        args: vec![(mode, PureExpr::Local(id, ty, span))],
        on_err_drops: vec![],
        requires_unchecked: false,
        site_id: u32::MAX,
        span,
    };
    use laser_syntax::ParamMode;
    let extra = [
        duplicate,
        f.body[pos + 1].clone(),
        Assign {
            dst: named,
            value: PureExpr::Local(named, ty, span),
            span,
        },
        Assign {
            dst: cut,
            value: PureExpr::Local(cut, scalar, span),
            span,
        },
        via_call(ParamMode::Out, root, ty),
        via_call(ParamMode::Out, named, ty),
        via_call(ParamMode::Move, named, ty),
        via_call(ParamMode::InOut, cut, scalar),
        Let {
            dst: fresh,
            value: read,
            span,
        },
        Assign {
            dst: root,
            value: PureExpr::Local(root, ty, span),
            span,
        },
    ];
    for stmt in extra {
        m.functions.last_mut().unwrap().body.insert(pos + 2, stmt);
        assert!(crate::validated::recheck(&m).is_err());
        m.functions.last_mut().unwrap().body.remove(pos + 2);
    }
}
