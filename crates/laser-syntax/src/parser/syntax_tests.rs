use super::*;

fn parse(src: &str) -> File {
    let mut d = Diagnostics::new();
    let (file, _) = parse_file(FileId(1), src, 17, &mut d);
    assert!(
        d.items.is_empty(),
        "source:\n{src}\ndiagnostics: {:#?}",
        d.items
    );
    file
}

pub(super) fn roundtrip(src: &str) {
    let original = parse(src);
    let printed = crate::print_file(&original);
    let again = parse(&printed);
    assert_eq!(crate::print_file(&again), printed, "source:\n{src}");
    assert_eq!(
        structure(&original),
        structure(&again),
        "AST changed on printing:\n{src}\nprinted:\n{printed}"
    );
    assert!(printed.ends_with('\n'));
    assert!(printed.lines().all(|l| l.trim_end() == l));
}

// Span and id changes are expected after formatting; all other AST data must
// survive. This compares the complete derived representation without teaching
// the test a second, potentially incomplete list of AST variants.
pub(super) fn structure(file: &File) -> String {
    let debug = format!("{file:?}");
    let mut rest = debug.as_str();
    let mut result = String::new();
    while !rest.is_empty() {
        if rest.starts_with("Span {") {
            let end = rest.find('}').unwrap();
            rest = &rest[end + 1..];
            result.push_str("Span");
        } else if rest.starts_with("NodeId(") {
            let end = rest.find(')').unwrap();
            rest = &rest[end + 1..];
            result.push_str("NodeId");
        } else {
            let c = rest.chars().next().unwrap();
            result.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    result
}

#[test]
fn prelude_roundtrips() {
    roundtrip(include_str!("../../../../std/prelude.lsr"));
}

#[test]
fn full_declarations_and_types() {
    roundtrip(
        r#"#[profile(systems)]
/// Account docs
#[id("stable")]
#[derive(Eq, Ord)]
pub value type Account<T: Codec + Eq> = {
  id: u64
  values: List<Map<string, Option<T>>>
  read: []T
  write: []mut T
  fixed: [16]u8
  callback: async fn(T, fn() -> ()) -> List<T> ! {io, async} + E
}
type Empty = {}
type Alias = (i53, string)
type Single = (i53,)
type Unit = ()
type Id = u64 as newtype
type Name = string where self.scalar_len() <= 64
type R = Data @r
#[builtin("opaque")] type Hidden<T>
enum Event<T> { Empty, One(T), Two(T, i53), Named { value: T } }
trait Trait<T>: Eq + Other<T> {
  #[id("assoc")] type Item
  type Default = T
  pub fn read(self) -> Self.Item
  fn update(inout self, own x: T) ! {alloc} {}
}
impl<T: Eq> Trait<T> for Account<T> {
  type Item = T
  type Unknown
  fn read(self) -> T todo
}
resource R<T> {
  values: List<T>
  count: size
  fn close(own self) ! {io}
}
impl R<T> { fn value(self) -> T todo }
#[flag]
#[alignment(16)]
const N: size = 16
const NAME = "name"
import a.b.c.{x, y}
import a.b.c as k
pub async fn f<T: Eq>(#[noescape] callback: fn(T) -> bool, own x: T, inout out: []mut T) -> Result<(), E> ! {io, async} + E uses net, clock requires x == x ensures result.is_ok() todo
fn contracts(x: i53) -> i53
  requires x >= 0
  requires x <= 100
  ensures result >= old(x)
{ x }
"#,
    );
}

#[test]
fn expressions_patterns_statements() {
    roundtrip(
        r#"fn all() {
  let mut x: i53 = 1
  let (a, b) = (1, 2)
  let singleton = (a,)
  let unit = ()
  using sub = open()?
  provide (caps.net as Net) as net, caps.clock as clock {
    region scratch {
      let rows = promote(decode<Message>(scratch, b"\xFF\n"))
      x += rows[0].value
    }
  }
  x -= 1
  x *= 2
  x /= 3
  x %= 4
  x = -x + 2 * 3 / (4 - 2) % 5 << 1 >> 2 & 3 ^ 4 | 5
  assert !(x < 0) && x <= 1 || x > 2 && x >= 3 && x != 4 && x == 5, "message"
  let r = 0..10
  let inclusive = (0..=9)
  let f = |a, b: T| a + b
  let empty = || { 1 }
  let rec = lower { a, b: 2 }
  let namespaced = pkg.Type { value: 1 }
  if x { x } else if true { 2 } else { 3 }
  if (Record { value: true }).value { 1 }
  while x { x = false }
  for (a, b) in [(1, 2)] { continue }
  'outer: loop {
    for x in 0..10 { break 'outer x }
    continue 'outer
  }
  match value {
    -1 => 0
    -9..=-2 => 1,
    0..9 => 2,
    true => 3,
    "hello" => 4,
    b"bytes" => 5,
    (a, b) => a,
    x @ Some(y) if y > 0 => y,
    Value.Null => 0,
    Link.Ended { reason: why } => why,
    { id, rows, .. } => rows,
    _ => 0,
  }
  let b = async { await f() }
  await b?
  unsafe { call() }
  let text = `🔥 ${x} ${f("}", `nested ${x}`)} \${literal} \``
  let num = 1_000.5 + 2e10
  foo.bar<T>(x)[0].field?
  (a + b)(x)
  return (a as i64) + b
}
"#,
    );
}

#[test]
fn continuations_and_nested_blocks() {
    let file = parse(
        "fn f() {\nlet a =\n  1 +\n  2\nlet b = f(\n  a,\n  [\n    1,\n    2\n  ]\n)\nlet c = foo\n  .bar()\nif a {\n  a\n}\nelse {\n  b\n}\nf(async {\n  first()\n  second()\n})\nlet d = 3 >\n  2\nlet e = 3 >>\n  1\n}",
    );
    let ItemKind::Fn(f) = &file.items[0].kind else {
        panic!()
    };
    let FnBody::Block(b) = &f.body else { panic!() };
    assert_eq!(b.stmts.len(), 7);
    let StmtKind::Expr(Expr {
        kind: ExprKind::Call { args, .. },
        ..
    }) = &b.stmts[4].kind
    else {
        panic!()
    };
    let ExprKind::Async(b) = &args[0].kind else {
        panic!()
    };
    assert_eq!(b.stmts.len(), 2);
    roundtrip(&crate::print_file(&file));
}

#[test]
fn precedence_and_await_propagation() {
    let file = parse("const X = a || b && c..d == e + f * g\nfn f() { await work()? }");
    let ItemKind::Const(c) = &file.items[0].kind else {
        panic!()
    };
    let ExprKind::Range { lo, hi, .. } = &c.value.kind else {
        panic!()
    };
    let ExprKind::Binary {
        op: BinOp::Or, rhs, ..
    } = &lo.kind
    else {
        panic!()
    };
    assert!(matches!(rhs.kind, ExprKind::Binary { op: BinOp::And, .. }));
    assert!(matches!(hi.kind, ExprKind::Binary { op: BinOp::Eq, .. }));
    let ItemKind::Fn(f) = &file.items[1].kind else {
        panic!()
    };
    let FnBody::Block(b) = &f.body else { panic!() };
    let StmtKind::Expr(Expr {
        kind: ExprKind::Try(e),
        ..
    }) = &b.stmts[0].kind
    else {
        panic!()
    };
    assert!(matches!(e.kind, ExprKind::Await(_)));
    roundtrip(
        "fn f() {\n(a + b) * c\na - (b - c)\n(a || b) && c\n(a..b)..c\na..(b..c)\nawait (f()?)\n(await f()).field\n}",
    );
}

#[test]
fn node_ids_are_unique_preorder_with_template_holes() {
    let source = "#[profile(systems)]\n#[derive(Eq)] type T = { value: i53 }\nfn f(x: T) {\n`a ${x.value} b ${f(T { value: 1 })}`\n}\n";
    let mut d = Diagnostics::new();
    let (mut file, next) = parse_file(FileId(4), source, 123, &mut d);
    assert!(d.items.is_empty());
    let mut expected = 123;
    nodes::file(&mut file, &mut |id| {
        assert_eq!(id.0, expected);
        expected += 1;
    });
    assert_eq!(next, expected);
    let ItemKind::Fn(f) = &file.items[1].kind else {
        panic!()
    };
    let FnBody::Block(b) = &f.body else { panic!() };
    let StmtKind::Expr(Expr {
        kind: ExprKind::Template(parts),
        ..
    }) = &b.stmts[0].kind
    else {
        panic!()
    };
    let TemplatePart::Expr(e) = &parts[1] else {
        panic!()
    };
    assert_eq!(
        &source[e.span.start as usize..e.span.end as usize],
        "x.value"
    );
}

#[test]
fn profile_placement_and_eof() {
    let mut d = Diagnostics::new();
    let (file, _) = parse_file(
        FileId(0),
        "#[profile(systems)]\nfn a() {}\n#[profile(portable)]\nfn b() {}\nimpl A { #[profile(systems)] fn c() {} }\nconst X =",
        0,
        &mut d,
    );
    assert_eq!(file.items.len(), 3);
    assert_eq!(
        d.items.iter().map(|d| d.code).collect::<Vec<_>>(),
        [
            "E_PROFILE_NOT_FIRST",
            "E_PROFILE_NOT_FIRST",
            "E_UNEXPECTED_EOF"
        ]
    );
}

#[test]
fn operator_tree_roundtrips() {
    let ops = [
        "+", "-", "*", "/", "%", "==", "!=", "<", "<=", ">", ">=", "&&", "||", "&", "|", "^", "<<",
        ">>", "..", "..=",
    ];
    for a in ops {
        for b in ops {
            roundtrip(&format!(
                "const X = (a {a} b) {b} c\nconst Y = a {a} (b {b} c)\n"
            ));
        }
    }
}

#[test]
fn compound_expression_roundtrips() {
    let atoms = [
        "a",
        "1",
        "true",
        "()",
        "(a,)",
        "[a]",
        "X { value: a }",
        "lower { value: a }",
        "pkg.X<T> { value: a }",
        "f<T>",
        "-a",
        "!a",
        "await a",
        "a?",
        "a as i53",
        "a + b",
        "a..b",
        "|x| x",
        "|| 1",
        "if a { b } else { c }",
        "{ a }",
        "async { a }",
        "match a { _ => b }",
        "loop { break 1 }",
        "`hello ${a}`",
    ];
    for atom in atoms {
        for expression in [
            format!("({atom})"),
            format!("({atom})?"),
            format!("({atom})(b)"),
            format!("({atom}).field"),
            format!("({atom}).method<T>(b)"),
            format!("({atom})[0]"),
            format!("if ({atom}) {{ a }}"),
            format!("while ({atom}) {{ break }}"),
            format!("match ({atom}) {{ _ => 0 }}"),
            format!("({atom}) as i53"),
            format!("await ({atom})"),
            format!("-({atom})"),
        ] {
            roundtrip(&format!("fn f() {{\n{expression}\n}}\n"));
        }
    }
}

#[test]
fn nested_generic_spans_and_end_of_line() {
    let src = "type A = List<Map<T>>\nresource R {\nx: List<T>\ny: Map<T>\nfn close(own self)\n}\n";
    let file = parse(src);
    let ItemKind::Type(t) = &file.items[0].kind else {
        panic!()
    };
    let TypeDef::Alias(Type {
        kind: TypeKind::Path(p),
        ..
    }) = &t.def
    else {
        panic!()
    };
    let inner = &p.segments[0].args[0];
    assert_eq!(
        &src[inner.span.start as usize..inner.span.end as usize],
        "Map<T>"
    );
    roundtrip(src);
}

#[test]
fn deterministic_malformed_token_corpus_recovers_without_panics() {
    let pieces = [
        "fn", "type", "const", "impl", "test", "pub", "x", "self", "1", "let", "async", "@", "#",
        "(", ")", "[", "]", "{", "}", "<", ">>", "+", "-", "?", "=", "..", "=>", ":", ",", "\n",
        "|", "\"text\"", "struct", "use", "dyn", "where", "mut", "&", "!", "::", "'", ";",
    ];
    let mut state = 0x6174_3a2bu32;
    for _ in 0..1000 {
        let mut src = String::new();
        for _ in 0..24 {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            src.push_str(pieces[state as usize % pieces.len()]);
            src.push(' ');
        }
        let mut d = Diagnostics::new();
        let (file, _) = parse_file(FileId(0), &src, 0, &mut d);
        roundtrip(&crate::print_file(&file));
        for diag in &d.items {
            assert!(diag.span.end as usize <= src.len(), "{src}");
            assert!(src.is_char_boundary(diag.span.start as usize));
            assert!(src.is_char_boundary(diag.span.end as usize));
        }
    }
}

#[test]
fn refinement_expression_boundaries() {
    roundtrip(
        "fn f() {\n(a as T where x) + y\ny + (a as T where x)\n(a as T where x)?\n(a as T where x).f()\nlet bound @ -1 = x\nlet Upper @ Some(y) = x\n}\n",
    );
}

#[test]
fn mechanical_path_rewrite_and_parameter_profile() {
    let source = "const X = Foo::Bar\n";
    let mut d = Diagnostics::new();
    parse_file(FileId(0), source, 0, &mut d);
    assert_eq!(d.error_count(), 1);
    let edit = &d.items[0].rewrite.as_ref().unwrap().edits[0];
    let fixed = format!(
        "{}{}{}",
        &source[..edit.span.start as usize],
        edit.text,
        &source[edit.span.end as usize..]
    );
    roundtrip(&fixed);
    d.items.clear();
    parse_file(FileId(0), "fn f(#[profile(systems)] x: T) {}", 0, &mut d);
    assert_eq!(
        d.items.iter().map(|d| d.code).collect::<Vec<_>>(),
        ["E_PROFILE_NOT_FIRST"]
    );
    roundtrip("resource R {\nvalue: List<T>\nfn close(own self)\n}\n");
}

#[test]
fn refinements_in_generic_arguments_and_closure_parameters() {
    roundtrip(
        "type A = List<T where self != 0>\ntype B = List<List<T where (self > 0)>>\ntype C = List<T where f(self > 0)>\nfn f() {\nlet f = |x: T where self != 0| x\nlet g = |x: T where (self | 1) != 0| x\n}\n",
    );
}
