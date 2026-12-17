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
        ("f(x)", "apply(f,x)", "recursive call"),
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

// @ref LLP 0043.027.000#function-order — a different function with the
// same binder IDs and suffix length must not split the call at v[0].
#[test]
fn source_groups_follow_function_ids() {
    let collision = r#"pub fn test_conflict()->bool:
  var a:FixedArray[u8,2]=fixed_new()
  let v=a.as_slice()
  let n=use_both(v[0],bump(edit x:a.as_mut_slice()))
  return n
fn donor()->bool:
  var a:FixedArray[u8,2]=fixed_new()
  let v=a.as_slice()
  let v0:u32=0
  let v1:u32=1
  let v2:u32=2
  let v3:u32=3
  let v4:u32=4
  return true
fn bump(edit x:Slice[u8])->bool:
  x[0]=1
  return true
fn use_both(x:u8, ok:bool)->bool:
  return x==0 and ok
fn narrow(x:u64)->usize:
  return usize_from_u64(x)
"#;
    let reordered = r#"pub fn test_live()->bool:
  var a:FixedArray[u8,2]=fixed_new()
  let v=a.as_mut_slice()
  v[0]=2
  a[1]=4
  return apply(a[1],four) and a[0]==2
fn apply(x:u8,op:fn(u8)->bool)->bool:
  return op(x)
fn four(x:u8)->bool:
  return x==4
"#;
    let ordinary = r#"pub fn test_live()->bool:
  var a:FixedArray[u8,2]=fixed_new()
  let v=a.as_mut_slice()
  v[0]=2
  a[1]=4
  return a[0]==2
fn narrow(x:u64)->usize:
  return usize_from_u64(x)
"#;
    let separated = collision.replace(
        "  let n=use_both(v[0],",
        "  let x=v[0]\n  let n=use_both(x,",
    );
    for width in [PointerWidth::W32, PointerWidth::W64] {
        let check = |s: &str| {
            let beam = compact::lower(s).unwrap();
            elaborate_k("group", &beam, &[], Some(width)).0
        };
        let mixed = reordered.replace("  return op(x)", "  let ok=op(x)\n  return ok");
        let (caller, helpers) = mixed.split_once("fn apply").unwrap();
        for extra in [
            String::new(),
            mixed.clone(),
            format!("fn apply{helpers}{caller}"),
        ] {
            let bad = check(&format!("{collision}{extra}"));
            assert!(
                bad.diagnostics.iter().any(|d| d.code == "LSR1003"
                    && bad.source[d.span.start as usize..d.span.end as usize]
                        .contains("as_mut_slice")),
                "{:?}",
                bad.diagnostics
            );
            let good = check(&format!("{separated}{extra}"));
            assert!(!good.has_errors(), "{:?}", good.diagnostics);
        }
        let instance = reordered.replace(
            "  return op(x)",
            "  var dst:FixedArray[u8,2]=fixed_new()\n  let w=dst.as_mut_slice()\n  w[0]=x\n  return op(dst[0])",
        );
        let joined = format!("{ordinary}{}", instance.replace("test_live", "test_op"));
        let dup = check(&format!("{joined}{ordinary}"));
        assert!(
            dup.diagnostics
                .iter()
                .any(|d| d.message.contains("duplicate function"))
        );
        assert_eq!(
            dup.functions
                .iter()
                .filter(|f| f.name == "test_live")
                .count(),
            1
        );
        for source in [ordinary, reordered, &separated, &joined] {
            let m = check(source);
            assert!(!m.has_errors(), "{source}\n{:?}", m.diagnostics);
        }
    }
}

// @ref LLP 0043.028.000#closure — bound by declarations, including
// diamonds, alternate targets in ordinary helpers and malformed leaves.
#[test]
fn forward_a_resolved_target_once_per_pair() {
    let src = r#"fn leaf(op:fn(u32)->u32,n:u32)->u32:
  return op(n)
fn left(op:fn(u32)->u32,n:u32)->u32:
  return leaf(op,n)
fn right(op:fn(u32)->u32,n:u32)->u32:
  return leaf(op,n)
fn diamond(f:fn(u32)->u32,n:u32)->u32:
  let a=n
  return left(f,a)+right(f,n)
fn a(x:u32)->u32:
  return x
fn b(x:u32)->u32:
  return diamond(a,x)
pub fn both()->u32:
  return diamond(b,1)+diamond(a,2)
"#;
    for text in [
        src.to_string(),
        src.replace("diamond(b,1)+diamond(a,2)", "diamond(a,2)+diamond(b,1)"),
    ] {
        let m = ok(&text);
        let origins: std::collections::BTreeSet<_> = m
            .functions
            .iter()
            .filter_map(|f| f.operation.as_ref())
            .map(|op| (&op.template, &op.target))
            .collect();
        assert_eq!(origins.len(), 8);
        assert_eq!(m.functions.len(), 11);
    }
    reject(
        &src.replace("return x", "return diamond(b,x)"),
        "recursive call",
    );
    reject(&src.replace("leaf(op,n)", "leaf(b,n)"), "exact operation");
    reject(
        &src.replace("leaf(op:fn(u32)", "leaf(op:fn(x:u32)"),
        "exact operation",
    );
    reject(
        &src.replace("leaf(op:fn(u32)->u32", "leaf(op:fn(u32)->i32"),
        "exact operation",
    );
    reject(
        &src.replace("return op(n)", "return left(op,n)"),
        "recursive call",
    );
    let bad = module(&src.replace("return op(n)", "return missing(n)"));
    assert_eq!(bad.functions.len(), 11);
    assert_eq!(
        bad.diagnostics
            .iter()
            .filter(|d| d.message.contains("missing"))
            .count(),
        1,
        "{:?}",
        bad.diagnostics
    );
    assert!(
        !bad.diagnostics
            .iter()
            .any(|d| d.message.contains("invoke operation"))
    );
}

#[test]
fn deep_operation_chain() {
    let mut s = String::from(
        "fn zero(x:u32)->u32:\n  return x\npub fn start()->u32:\n  return link0(zero,1)\n",
    );
    for n in 0..256 {
        s += &format!(
            "fn link{n}(op:fn(u32)->u32,x:u32)->u32:\n  return link{}(op,x)\n",
            n + 1
        );
    }
    s += "fn link256(op:fn(u32)->u32,x:u32)->u32:\n  return op(x)\n";
    assert_eq!(ok(&s).functions.len(), 259);
}

#[test]
fn records_are_nominal_and_checked_after_layout() {
    let source = r#"fn apply(x:Row,op:fn(Row)->bool)->bool:
  return op(x)
fn relay(x:Row,select:fn(Row)->bool)->bool:
  return apply(x,select)
fn even(x:Row)->bool:
  return (x.id&1)==0
record Other:
  id:u32
record Row:
  id:u32
pub fn test_even()->bool:
  return relay(Row(id:2),even)
"#;
    ok(source);
    reject(
        &source.replace("even(x:Row)", "even(x:Other)"),
        "does not match",
    );
    reject(&source.replace("fn(Row)", "fn(Row,Row)"), "name every");
    reject(
        &source.replace("select:fn(Row)", "select:fn(x:Row)"),
        "exact operation",
    );
    reject(
        &source.replace(
            "record Row:\n  id:u32",
            "record Row:\n  id:u32\n  bytes:FixedArray[u8,4]",
        ),
        "nonempty Copy",
    );
    reject(
        "record Empty:\n  a:FixedArray[u32,2]\nfn run(op:fn(Empty)->bool)->bool:\n  return true\n",
        "nonempty Copy",
    );
    reject(&source.replace("fn(Row)", "fn(usize)"), "fixed-width");
    for invalid in [
        "fn(edit x:Row)->bool",
        "fn(Slice[Row])->bool",
        "fn(Row)->Slice[u32]",
    ] {
        assert!(compact::lower(&source.replace("fn(Row)->bool", invalid)).is_err());
    }
}

#[test]
fn operation_marker_cannot_widen_the_k_interface() {
    let beam = compact::lower(APPLY).unwrap();
    for forged in [
        "__kFn[Slice[u32],u32]",
        "__kFn[u32,__kEdit[v,u32]]",
        "__kFn[u32,Slice[usize]]",
    ] {
        let source = beam.replace("__kFn[u32,u32]", forged);
        assert_ne!(source, beam);
        let m = elaborate_k("raw", &source, &[], Some(PointerWidth::W64)).0;
        assert!(
            m.has_errors()
                && m.diagnostics
                    .iter()
                    .any(|d| d.message.contains("fixed-width")),
            "{:?}",
            m.diagnostics
        );
    }
}

// @ref LLP 0048.000#revision — result identity is nominal even
// when two concrete producers have identical physical layouts.
#[test]
fn static_copy_results() {
    let src = "record Pair:
  a:u32
  b:u32
record Other:
  a:u32
  b:u32
fn read(i:u32)->Pair:
  return Pair(a:i,b:0)
fn visit(op:fn(u32)->Pair,i:u32)->u32:
  let pair=op(i)
  return pair.a
pub fn run(i:u32)->u32:
  return visit(read,i)
";
    ok(src);
    reject(
        &src.replace("fn(u32)->Pair", "fn(u32)->Other"),
        "does not match",
    );
    reject(
        "record Bad:\n  a:FixedArray[u32,2]\nfn unused(op:fn(u32)->Bad)->bool:\n  return true\n",
        "nonempty Copy",
    );
    reject(
        &src.replace("fn(u32)->Pair", "fn(u32)->usize"),
        "fixed-width",
    );
}
