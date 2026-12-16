//! Native `main` compositional aggregate ownership tests (both `LinearProtocol` and `AffineRaii`
//! payloads nested in `record` & `sum`, cross-module import ID remapping, positive & negative
//! mutants, `ArenaClear`/`ArenaFill` use-after-move, and non-`Copy` container construction!).
//!
//! @ref LLP 0031.000#summary — Step 16.2 compositional aggregate ownership consolidation

use std::collections::BTreeMap;

use super::*;

const DEFS: &str = r#"
record Ticket { writer: FrameBuffer[u32] }
sum Decision { Send(ticket: Ticket), Stop(writer: FrameBuffer[u32]), Empty }
record Bag { data: Arena[u32], tag: u32 }
sum Work { Ready(bag: Bag), Inline(buf: Arena[u32]), Done }
sum Err { Bad }

fn consume(move w: FrameBuffer[u32]) -> u32 {
  let cap = w.cap
  discard(move w)
  return cap
}

fn consume_bag(move b: Bag) -> u32 {
  return b.tag
}
"#;

fn valid(source: &str) -> IrModule {
    let m = elaborate_source("owned", source);
    assert!(!m.has_errors(), "{source}\n{:?}", m.diagnostics);
    m
}

fn rejects(source: &str, code: &str) {
    let m = elaborate_source("mutant", &format!("{DEFS}\n{source}"));
    let errors: Vec<_> = m
        .diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .collect();
    assert!(
        errors.iter().all(|d| !d.code.starts_with("LSR00")),
        "syntax error instead of ownership test: {source}\n{errors:?}"
    );
    assert!(
        errors.iter().any(|d| d.code == code),
        "expected {code}: {source}\n{errors:?}"
    );
}

#[test]
fn linear_and_affine_ownership_propagate_through_records_sums_and_nesting() {
    let m = valid(&format!(
        r#"{DEFS}
fn route_linear(move w: FrameBuffer[u32], flag: bool) -> Decision {{
  if flag {{ return Decision.Send(move Ticket(move w)) }}
  return Decision.Stop(move w)
}}
fn run_linear(move w: FrameBuffer[u32], flag: bool) -> u32 {{
  let d = route_linear(move w, flag)
  match d {{
    Decision.Send(t) => {{
      if flag {{ return consume(move t.writer) }}
      else {{ return consume(move t.writer) }}
    }}
    Decision.Stop(x) => {{ return consume(move x) }}
    _ => {{ return 0 }}
  }}
}}
fn echo_writer(move w: FrameBuffer[u32]) -> FrameBuffer[u32] {{
  let t = Ticket(move w)
  return t.writer
}}
fn echo_bag_arena(move b: Bag) -> Arena[u32] {{
  return b.data
}}
fn pack_work(in flag: bool) -> Work {{
  var a: Arena[u32] = arena_new(4096)
  let _ok: bool = a.push(7)
  if flag {{
    return Work.Ready(move Bag(move a, 42))
  }}
  return Work.Inline(move a)
}}
"#
    ));
    let ticket = m.records.iter().find(|r| r.name == "Ticket").unwrap();
    let decision = m.sums.iter().find(|s| s.name == "Decision").unwrap();
    let bag = m.records.iter().find(|r| r.name == "Bag").unwrap();
    let work = m.sums.iter().find(|s| s.name == "Work").unwrap();
    assert_eq!(ticket.ownership, OwnershipKind::LinearProtocol);
    assert_eq!(decision.ownership, OwnershipKind::LinearProtocol);
    assert_eq!(bag.ownership, OwnershipKind::AffineRaii);
    assert_eq!(work.ownership, OwnershipKind::AffineRaii);
    assert!(m.type_defs().has_droppable_storage(Ty::Record(bag.id)));
    assert!(m.type_defs().has_droppable_storage(Ty::Sum(work.id)));
    assert!(!m.type_defs().has_droppable_storage(Ty::OwnByteBuf));
    assert_eq!(
        m.type_defs().ownership(Ty::Pool(ticket.id)),
        OwnershipKind::LinearProtocol
    );
}

#[test]
fn rejected_linear_and_affine_ownership_transfers() {
    for stmt in [
        "let t = Ticket(w)\nreturn consume(move w)",
        "let t = Ticket(move w)\nlet cap = w.cap\nreturn consume(move t.writer)",
        "let t = Ticket(move w)\nlet x = t.writer\nlet y = t.writer\nreturn consume(move x)",
        "let cap = consume(move w)\nreturn consume(move w)",
        "let d = Decision.Stop(move w)\nreturn 0",
        "let t = Ticket(move w)\nreturn 0",
        "let t = Ticket(move w)\nlet x = t\nreturn consume(move t.writer)",
        "Ticket(move w)\nreturn 0",
        "let d = Decision.Send(move Ticket(move w))\nreturn w.cap",
        "let x = consume(move w)\nreturn w.cap",
        "discard(move w)\nreturn w.cap",
        "discard(move w)\nw.cap\nreturn 0",
        "let t = Ticket(move w)\nlet x = t.writer\nlet n = t.writer.cap\nreturn consume(move x)",
        "tailcall bogus(move w)",
        "discard(w)\nreturn consume(move w)",
        "bogus(move w)\nreturn 0",
        "var t = Ticket(move w)\nt.writer = t.writer\nreturn consume(move t.writer)",
        "var x = w\nx = x\nreturn consume(move x)",
        "if true { discard(move w) }\nreturn 0",
        "if true { return 0 }\nreturn consume(move w)",
        "while true { break }",
        "while true { discard(move w)\nbreak }\nreturn consume(move w)",
        "while true { discard(move w)\ncontinue }\nreturn consume(move w)",
    ] {
        rejects(
            &format!("fn f(move w: FrameBuffer[u32]) -> u32 {{ {stmt} }}"),
            "LSR1005",
        );
    }

    // AffineRaii aggregate use-after-move, field-read-after-move, ArenaClear/ArenaFill-after-move,
    // missing explicit `move` in Bag/Work constructor, and partial move leaving sibling behind!
    for stmt in [
        "var a: Arena[u32] = arena_new(4096)\nlet b = Bag(a, 1)\nreturn b.tag",
        "var a: Arena[u32] = arena_new(4096)\nlet b = Bag(move a, 1)\nlet n = a.len\nreturn n +% b.tag",
        "var a: Arena[u32] = arena_new(4096)\nlet b = Bag(move a, 1)\na.clear()\nreturn b.tag",
        "var a: Arena[u32] = arena_new(4096)\nlet b = Bag(move a, 1)\nlet used = a.pop()\nreturn b.tag",
        "var a: Arena[u32] = arena_new(4096)\nlet b = Bag(move a, 1)\nlet _ok = a.fill(4, 1)\nreturn b.tag",
        "var a: Arena[u32] = arena_new(4096)\nlet b = Bag(move a, 1)\nlet x = consume_bag(move b)\nreturn x +% b.tag",
        "var a: Arena[u32] = arena_new(4096)\nlet b = Bag(move a, 1)\nlet d1 = b.data\nlet d2 = b.data\nreturn d1.len +% d2.len",
    ] {
        rejects(&format!("fn f() -> u32 {{ {stmt} }}"), "LSR1005");
    }

    // Non-Copy element in Arena/Pool construction MUST be rejected (`drop_fn == NULL`)!
    rejects(
        "fn f() -> u32 { var nested: Arena[Bag] = arena_new(4096)\nreturn nested.len }",
        "LSR1005",
    );
    rejects(
        "fn f() -> u32 { var nested: Pool[Bag] = pool_new(8)\nreturn nested.len }",
        "LSR1005",
    );

    // Parameter mode, caller-owned move, partial move of 2-owner record, recursive aggregate cycle!
    rejects(
        "fn f(move w: FrameBuffer[u32]) -> u32 { return consume(w) }",
        "LSR0107",
    );
    rejects(
        "fn f(in w: FrameBuffer[u32]) -> Ticket { return Ticket(move w) }",
        "LSR1012",
    );
    rejects(
        "fn f(inout t: Ticket) -> FrameBuffer[u32] { return t.writer }",
        "LSR1012",
    );
    rejects(
        "fn f(in d: Decision) -> u32 { match d { Decision.Send(t) => { return consume(move t.writer) } Decision.Stop(w) => { return consume(move w) } Decision.Empty => { return 0 } } }",
        "LSR1012",
    );
    rejects("fn f() -> Ticket { return Ticket(move 0) }", "LSR0105");
    rejects("fn f() -> Decision { return Decision.Stop() }", "LSR0106");
    rejects("fn f() -> FrameBuffer[u32] { return bogus() }", "LSR1005");
    rejects("fn f() -> FrameBuffer[u32] { }", "LSR1005");
    rejects(
        "fn f() -> FrameBuffer[u32] { return arena_new(1) }",
        "LSR1005",
    );
    rejects(
        "record Pair { a: Bag, b: Bag } fn f(move p: Pair) -> Bag { return p.a }",
        "LSR1005",
    );
    rejects(
        "record Cycle { child: Loop } sum Loop { Next(c: Cycle) }",
        "LSR0105",
    );
}

#[test]
fn match_must_unpack_each_owned_alternative_once() {
    for (arms, code) in [
        ("_ => { return 0 }", "LSR1005"),
        ("Decision.Stop(w) => { return consume(move w) }", "LSR0116"),
        ("Decision.Stop => { return 0 } _ => { return 0 }", "LSR1005"),
        ("Decision.Stop(_) => { return 0 } _ => { return 0 }", "LSR1005"),
        (
            "Decision.Stop(w) => { return consume(move w) } Decision.Stop(x) => { return consume(move x) } _ => { return 0 }",
            "LSR0115",
        ),
        (
            "Other.Stop(w) => { return consume(move w) } _ => { return 0 }",
            "LSR0106",
        ),
        (
            "Decision.Send(t) => { return consume(move t.writer) } Decision.Stop(w) => { return 0 } _ => { return 0 }",
            "LSR1005",
        ),
        (
            "Decision.Send(t) => { return consume(move t.writer) } Decision.Stop(w) => { discard(move w) return consume(move w) } _ => { return 0 }",
            "LSR1005",
        ),
    ] {
        rejects(
            &format!("fn f(move d: Decision) -> u32 {{ match d {{ {arms} }} }}"),
            code,
        );
    }
    // Wildcard discarding AffineRaii variant is also rejected; explicit binding & drop is accepted!
    rejects(
        "fn f(move w: Work) -> u32 { match w { _ => { return 0 } } }",
        "LSR1005",
    );
    // Double-match on consumed owned sum is rejected!
    rejects(
        r#"fn f(move d: Decision) -> u32 {
  match d {
    Decision.Send(t) => { discard(move t.writer) }
    Decision.Stop(w) => { discard(move w) }
    _ => {}
  }
  match d {
    Decision.Send(t) => { return consume(move t.writer) }
    Decision.Stop(w) => { return consume(move w) }
    _ => { return 0 }
  }
}"#,
        "LSR1005",
    );
}

#[test]
fn failure_and_fallthrough_cannot_lose_linear_owner_and_imports_remap_cleanly() {
    rejects(
        "fn f(move w: FrameBuffer[u32]) { let t = Ticket(move w) }",
        "LSR1005",
    );
    rejects(
        "fn f(move w: FrameBuffer[u32]) -> u32 facets: fail[Err] { let d = Decision.Stop(move w) fail Err.Bad }",
        "LSR1005",
    );
    rejects(
        r#"fn fail_now() -> u32 facets: fail[Err] { fail Err.Bad }
fn f(move w: FrameBuffer[u32]) -> Decision facets: fail[Err] {
  let d = Decision.Stop(move w)
  let n = try fail_now()
  return d
}"#,
        "LSR1005",
    );
    valid(&format!(
        "{DEFS}\nfn f(move w: FrameBuffer[u32]) -> u32 facets: fail[Err] {{ discard(move w) fail Err.Bad }}"
    ));

    // Cross-module import remapping + missing payload type error LSR0203
    let lib = r#"
pub record Ticket { w: FrameBuffer[u32] }
pub record Other { id: u32 }
pub sum Action { Transfer(t: Ticket) }
pub sum E { Bad }
pub fn relay(move a: Action) -> Action { return a }
pub fn work() -> u32 facets: fail[E] { fail E.Bad }
"#;
    let app = r#"use lib.{relay, Other, E, Action, Ticket, work}
fn f(move a: Action, in x: Other) -> u32 facets: fail[E] {
  let b = relay(move a)
  match b {
    Action.Transfer(t) => { discard(move t.w) }
  }
  return try work()
}"#;
    let compile = |s: &str| {
        elaborate_program(&BTreeMap::from([
            ("lib".to_owned(), lib.to_owned()),
            ("app".to_owned(), s.to_owned()),
        ]))
    };
    let m = compile(app);
    let caller = &m.modules[1];
    assert!(
        !m.has_errors(),
        "{:?} {:?}",
        m.diagnostics,
        caller.diagnostics
    );
    assert_eq!(caller.sums[1].ownership, OwnershipKind::LinearProtocol);
    assert_eq!(
        caller.sums[1].variants[0].fields[0].1,
        Ty::Record(RecordId(1))
    );
    for broken in [
        app.replace("let b =", "let n = try work()\n  let b ="),
        app.replace("discard(move t.w)", ""),
        app.replace("Ticket, ", ""),
    ] {
        let m = compile(&broken);
        assert!(
            m.modules[1]
                .diagnostics
                .iter()
                .any(|d| matches!(d.code, "LSR1005" | "LSR0203")),
            "{broken}\n{:?}",
            m.modules[1].diagnostics
        );
    }
}

#[test]
fn arena_payload_ownership_is_distinct_from_its_backing() {
    // Exercise both payload queries in laws.rs, including optimized builds.
    let src = r#"
record Item {
  id: u32
  age: i32
}
pub fn put(in value: u32) -> bool
  facets: no_gc
{
  var items: Arena[Item] = arena_new(0)
  let ok: bool = items.push(Item(id: value, age: 0))
  return ok
}"#;
    let m=valid(src);
    let id=m.records[0].id;
    assert_eq!(m.type_defs().ownership(Ty::Record(id)), OwnershipKind::Copy);
    assert_eq!(m.type_defs().ownership(Ty::Arena(id)), OwnershipKind::AffineRaii);
    assert_eq!(m.type_defs().ownership(Ty::Pool(id)), OwnershipKind::AffineRaii);
    valid("record Item { n: u32 }\nfn count() -> u32 { var buf: Pool[Item] = pool_new(8)\nreturn buf.len }");
}

#[test]
fn pop_requires_a_mutable_arena_and_exact_method_signature() {
    rejects(
        "fn bad(in a: Arena[u32]) -> bool { return a.pop() }",
        "LSR1003",
    );
    rejects(
        "fn bad(inout a: Arena[u32]) -> bool { return a.pop(1) }",
        "LSR0107",
    );
    rejects(
        "fn bad(inout a: Arena[u32]) -> bool { return a.popp() }",
        "LSR0107",
    );
}
