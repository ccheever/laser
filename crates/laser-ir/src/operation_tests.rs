//! @ref LLP 0043.025.006#concrete-obligations — check both call edges.
use crate::{IrModule, IrStmt, PointerWidth, elaborate_k};
use laser_syntax::compact;

fn module(src: &str) -> IrModule {
    let beam = compact::lower(src).unwrap();
    elaborate_k("ops", &beam, &[], Some(PointerWidth::W64)).0
}

fn ok(src: &str) -> IrModule {
    let m = module(src);
    assert!(!m.has_errors(), "{src}\n{:?}", m.diagnostics);
    m
}

fn reject(src: &str, expected: &str) {
    let m = module(src);
    assert!(
        m.has_errors()
            && m.diagnostics
                .iter()
                .any(|d| d.code == expected || d.message.contains(expected)),
        "{src}\n{:?}",
        m.diagnostics
    );
}

const APPLY: &str = "fn apply(f:fn(u32)->u32,x:u32) -> u32:
  return f(x)
fn identity(v:u32) -> u32:
  return v
fn start(x:u32) -> u32:
  return apply(identity,x)
";

#[test]
fn concrete_target_required_and_visible() {
    ok(APPLY);
    reject(&APPLY.replace("f(x)", "f(v:x)"), "LSR0109");
    ok(&APPLY
        .replace("fn(u32)", "fn(v:u32)")
        .replace("f(x)", "f(v:x)"));
    reject(&format!("{APPLY}{APPLY}"), "duplicate function");
    reject(
        &format!("{APPLY}fn apply() -> bool:\n  return true\n"),
        "duplicate function",
    );
    assert!(compact::lower(&APPLY.replace("identity", "__kfn_5_apply_identity")).is_err());
    assert!(compact::lower(&APPLY.replace("fn(u32)->u32", "__kFn[u32,u32]")).is_err());
    reject(
        &APPLY.replace("return f(x)", "requires f(x)==x\n  return x"),
        "LSR0107",
    );
    assert_eq!(ok(APPLY).functions[0].name, "identity");
    reject(&APPLY.replace("fn(u32)", "fn(v:u32)"), "LSR0108");
    for (from, to, reason) in [
        ("fn apply", "pub fn apply", "private function"),
        ("apply(identity,x)", "x", "concrete call"),
        ("f(x)", "x", "invoke operation"),
        ("f(x)", "f", "LSR0102"),
        ("identity,x", "1,x", "pass a named"),
        ("identity,x", "other,x", "unshadowed"),
        ("identity,x", "f:identity,z:x", "LSR0109"),
        ("identity,x", "identity", "LSR0106"),
        ("identity(v:u32)", "identity(v:i32)", "does not match"),
        (
            "u32) -> u32:\n  return v",
            "u32) -> bool:\n  return true",
            "does not match",
        ),
        (
            "  return apply",
            "  let identity=2\n  return apply",
            "unshadowed",
        ),
        ("  return f(x)", "  let f=2\n  return f(x)", "shadow"),
        ("return v", "return start(v)", "recursive call"),
        ("f(x)", "apply(f,x)", "ordinary unshadowed"),
        ("f:fn", "x:fn", "duplicate parameter"),
        ("fn(u32)", "fn(u32,u32)", "name every"),
        ("f:fn(u32)", "f:fn(v:u32)->u32, g:fn(u32)", "only one"),
        ("fn(u32)", "fn(w:u32)", "does not match"),
    ] {
        reject(&APPLY.replace(from, to), reason)
    }
    let facets = APPLY
        .replace("return f(x)", "facets no_gc\n  return f(x)")
        .replace("return v", "facets may_gc\n  return v");
    reject(&facets, "LSR1006");
}

#[test]
fn first_call_does_not_decide_proof_order() {
    let src = "pub fn call() -> u32:
  return apply(second,1)+apply(first,2)
fn apply(op:fn(u32)->u32,v:u32) -> u32:
  return op(v)
fn first(a:u32) -> u32:
  requires a<20
  return a+1
fn second(b:u32) -> u32:
  requires b<30
  return b+2
";
    let names = |s: &str| {
        ok(s)
            .functions
            .into_iter()
            .map(|f| f.name)
            .collect::<Vec<_>>()
    };
    let before = names(src);
    assert_eq!(
        before,
        names(&src.replace(
            "apply(second,1)+apply(first,2)",
            "apply(first,2)+apply(second,1)"
        ))
    );
    assert_eq!(
        before,
        [
            "first",
            "__kfn_5_apply_first",
            "second",
            "__kfn_5_apply_second",
            "call"
        ]
    );
}

#[test]
fn check_the_original_signature() {
    let src = "fn plus(a:u32,op:fn(u32)->u32,b:u32) -> u32:
  return a+op(b)
fn same(x:u32) -> u32:
  return x
fn go() -> u32:
  return plus(1,same,3)
";
    ok(src);
    reject(
        &src.replace("b:u32", "b:u32,c:bool")
            .replace("same,3", "same,3,true"),
        "LSR0108",
    );
    reject(
        &src.replace("op:fn(u32)->u32,b:u32", "b:u32,op:fn(u32)->u32")
            .replace("same,3", "3,same"),
        "LSR0108",
    );
}

#[test]
fn reuse_each_pair_once_with_interleaved_width_helpers() {
    let src = "fn one(n:u32) -> u32:
  requires n<100
  return n+1
fn two(n:u32) -> u32:
  requires n<200
  return n+2
fn app(f:fn(u32)->u32,n:u32) -> u32:
  return f(n)
pub fn start(n:usize) -> u32:
  let a=app(one,1)
  let b=u32_from_usize(n)
  let c=app(two,b)
  return app(one,c)+a
";
    for s in [
        src.to_string(),
        src.replace("one,1", "two,1").replace("two,b", "one,b"),
    ] {
        let m = ok(&s);
        assert_eq!(m.functions.len(), 6);
        let edges = |n: usize| {
            m.functions[n]
                .body
                .iter()
                .filter_map(|s| match s {
                    IrStmt::Call { callee, .. } => {
                        Some(m.functions[callee.0 as usize].name.as_str())
                    }
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(edges(3), ["one"]);
        assert_eq!(edges(4), ["two"]);
        assert_eq!(edges(5)[1], "u32_from_usize");
        assert_eq!(
            edges(5)[2],
            if s == src {
                "__kfn_3_app_two"
            } else {
                "__kfn_3_app_one"
            }
        );
        assert_eq!(edges(5)[3], "__kfn_3_app_one");
    }
}

// @ref LLP 0043.025.007#scope-of-the-loan — edit permission is never inferred.
#[test]
fn check_invocation_loans() {
    let src = "fn store(src:Slice[u32],edit dst:Slice[u32]) -> u32:
  if src.len==0 or dst.len==0: return 0
  dst[0]=src[0]
  return 1
fn visit(src:Slice[u32],edit dst:Slice[u32],f:fn(src:Slice[u32],edit dst:Slice[u32])->u32) -> u32:
  return f(src:,edit dst:)
fn run(src:Slice[u32],edit dst:Slice[u32]) -> u32:
  return visit(src:,edit dst:,f:store)
";
    ok(src);
    for (from, to, reason) in [
        ("f(src:,edit dst:)", "f(src:,dst:)", "LSR0107"),
        ("f(src:,edit dst:)", "f(src:,edit src:dst)", "LSR0109"),
        ("f(src:,edit dst:)", "f(src:dst,edit dst:)", "LSR1003"),
        ("visit(src:,edit dst:", "visit(src:dst,edit dst:", "LSR1003"),
        (
            "edit dst:Slice[u32])->",
            "dst:Slice[u32])->",
            "does not match",
        ),
    ] {
        reject(&src.replace(from, to), reason)
    }
    assert!(compact::lower(&src.replace("visit(src:,edit dst:", "visit(src:,dst:")).is_err());
}
