use super::review_tests::parsed;
use super::*;

// LANE-STUB: the checker lane supplies tables for the new syntax on integration.
fn reports(source: &str) -> Vec<TestReport> {
    run_tests(&[parsed(source)], &Tables::default(), None)
}
fn passes(source: &str) {
    let results = reports(source);
    assert!(!results.is_empty());
    for report in results {
        assert_eq!(
            report.status, "passed",
            "{}: {:?}",
            report.name, report.message
        );
    }
}
fn conflicts(source: &str) {
    let report = reports(source).remove(0);
    assert_eq!(report.status, "trap", "{:?}", report.message);
    assert!(
        report
            .trace
            .iter()
            .any(|r| r.get("code").and_then(Json::as_str) == Some("E_ACCESS_CONFLICT")),
        "{:?}",
        report.trace
    );
}
#[test]
fn read_alias_and_reentrant_callback_write_trap() {
    for body in [
        "alias.n = 2",
        "let callback = || { alias.n = 2 }\ncallback()",
    ] {
        conflicts(&format!(
            r#"
object type State = {{ n: i53 }}
fn probe(read state: State, alias: State) {{
    assert state.n == 1
    {body}
}}
test "read conflict" {{
    let state = State {{ n: 1 }}
    probe(state, state)
}}
"#
        ));
    }
}
#[test]
fn read_unreached_object_is_writable_and_scopes_release() {
    passes(
        r#"
object type State = { n: i53 }
value type Pair = { a: State, b: State }
fn probe(read pair: Pair, other: State) {
    assert pair.a.n == 1
    other.n = 9
    assert pair.b.n == 9
}
test "unread remainder" {
    let a = State { n: 1 }
    let b = State { n: 2 }
    let pair = Pair { a: a, b: b }
    probe(pair, b)
    a.n = 3
    b.n = 4
}
"#,
    );
}
#[test]
fn read_scope_checks_preexisting_exclusive_and_counts_nested_acquisitions() {
    use crate::{
        place::{Place, Projection, ReservationKind},
        value::*,
    };
    let mut world = World::default();
    let object = world.heap.object(
        laser_sema::DefId(0),
        vec![("xs".into(), Value::List(vec![]))],
    );
    let owner = object.reference().unwrap();
    let mut field = Place::root(owner);
    field.path.push(Projection::Field("xs".into()));
    let exclusive = world.reserve(&field, ReservationKind::Exclusive);
    let outer = world.begin_read();
    assert_eq!(
        world.touch_read(0, outer, owner).unwrap_err().code,
        "E_ACCESS_CONFLICT"
    );
    world.release(exclusive);
    world.touch_read(0, outer, owner).unwrap();
    world.touch_read(0, outer, owner).unwrap();
    let inner = world.begin_read();
    world.touch_read(0, inner, owner).unwrap();
    assert_eq!(world.reservations.len(), 2);
    world.end_read(inner);
    assert!(world.check_write(&field, false).is_err());
    world.end_read(outer);
    assert!(world.check_write(&field, false).is_ok());
    assert_eq!(
        world
            .trace
            .records
            .iter()
            .filter(|r| r.get("kind").and_then(Json::as_str) == Some("reservation"))
            .count(),
        2
    );
}
#[test]
fn immutable_slice_views_and_cursor_lending() {
    passes(
        r#"
test "buffers" {
    let b = "abcd".bytes()
    let s = Slice.new(b, 1, 2).unwrap()
    assert s.len() == 2 as size
    assert s.start() == 1 as size
    assert s.sub(1, 1).unwrap().to_bytes() == "c".bytes()
    assert s.sub(2, 1).is_none()
    let v = s.view()
    assert v.len() == 2 as size
    assert v[0] == 98 as u8
    let mut cursor = Cursor.new([1 as u8, 2 as u8, 3 as u8])
    let first = cursor.take(2)
    assert first.get(1).unwrap() == 2 as u8
    assert cursor.remaining() == 1 as size
    let last = cursor.peek(1)
    assert last[0] == 3 as u8
    assert cursor.position() == 2 as size
}
"#,
    );
}
#[test]
fn result_view_blocks_second_handle_until_last_use() {
    conflicts(
        r#"
object type State = { xs: List<i53> }
fn lend(state: State) -> []i53 @state { state.xs[0..1] }
test "lent owner" {
    let state = State { xs: [1] }
    let alias = state
    let view = lend(state)
    alias.xs[0] = 2
    assert view[0] == 1
}
"#,
    );
    passes(
        r#"
object type State = { xs: List<i53> }
fn lend(state: State) -> []i53 @state { state.xs[0..1] }
test "last use" {
    let state = State { xs: [1] }
    let view = lend(state)
    assert view[0] == 1
    state.xs[0] = 2
    assert state.xs[0] == 2
}
"#,
    );
}

#[test]
fn generated_projections_patches_derived_from_and_trait_records_execute() {
    passes(r#"
value type Author = { name: string, secret: string }
value type PublicAuthor = Author.{ name }
value type Article = { title: string, author: Author, hits: i53 }
value type Card = Article.{ title, author: PublicAuthor, count: hits }
value type Edit = Article.patch { title }
value type One = { n: i53 }
value type Two = { text: string }
#[derive(From)] enum Error { First(One), Second(Two) }
trait Counter { fn count(self) -> i53 }
impl Counter for One { fn count(self) -> i53 { self.n } }
test "generation" {
    let mut article = Article { title: "before", author: Author { name: "public", secret: "private" }, hits: 7 }
    let card = Card.from(article)
    assert card.title == "before"
    assert card.author.name == "public"
    assert card.count == 7
    let edit = Edit { title: Patch.Set("after") }
    edit.apply(article)
    assert article.title == "after"
    assert article.hits == 7
    let one = One { n: 4 }
    let err = Error.from(one)
    match err { Error.First(x) => assert_eq(x.n, 4), Error.Second(_) => { assert false } }
    let functions = Counter.of(one)
    assert functions.count() == 4
}
"#.replace("assert_eq(x.n, 4)", "{ assert x.n == 4 }").as_str());
}

#[test]
fn child_fault_retires_pending_io_abandons_obligations_and_restarts() {
    let source = r#"
object type ChildState = { count: i53, net: Net }
fn init(caps: Caps) -> ChildState { ChildState { count: 0, net: caps.net } }
async fn handle(inout state: ChildState, request: Frozen<i53>) -> Frozen<i53> {
    state.count += 1
    let client = state.net.https_origin("https://example.test").unwrap()
    if request.clone_payload() == 0 {
        state.net.lose_acknowledgement()
        let unknown = await client.post("/write", "body".bytes())
        using scope = Scope.new()
        let pending = scope.spawn(async { await client.get("/read") })
        await yield_now()
        assert false, "child damaged"
    }
    Frozen.new(state.count)
}
test "isolated child" {
    let caps = Caps.fake()
    trace_census("parent-before")
    using worker = Instance.spawn(init, handle, caps).unwrap()
    assert worker.faulted() == false
    assert (await worker.call(Frozen.new(1))).unwrap().clone_payload() == 1
    let trapped = await worker.call(Frozen.new(0))
    match trapped {
        Err(Fault.Trapped { code, message, abandoned }) => {
            assert code == "E_ASSERT_FAILED"
            assert abandoned.len() == 1 as size
        },
        _ => { assert false },
    }
    assert worker.faulted()
    let closed = await worker.call(Frozen.new(1))
    match closed { Err(Fault.Closed) => (), _ => { assert false } }
    assert worker.restart().is_ok()
    assert worker.faulted() == false
    assert (await worker.call(Frozen.new(1))).unwrap().clone_payload() == 1
    trace_census("parent-after")
}
"#;
    let report = reports(source).remove(0);
    assert_eq!(report.status, "passed", "{:?}", report.message);
    let actions: Vec<_> = report
        .trace
        .iter()
        .filter(|r| r.get("kind").and_then(Json::as_str) == Some("instance"))
        .map(|r| r.get("action").and_then(Json::as_str).unwrap())
        .collect();
    assert_eq!(
        actions,
        [
            "spawn", "call", "call", "fault", "call", "restart", "call", "close"
        ]
    );
}
