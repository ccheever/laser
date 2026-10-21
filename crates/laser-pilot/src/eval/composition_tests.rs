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
resource AppCleanup { }
impl AppCleanup { fn close(own self) { trace_notify(99, "forbidden cleanup") } }
fn init(caps: Caps) -> ChildState { ChildState { count: 0, net: caps.net } }
async fn handle(inout state: ChildState, request: Frozen<i53>) -> Frozen<i53> {
    state.count += 1
    let client = state.net.https_origin("https://example.test").unwrap()
    if request.clone_payload() == 0 {
        state.net.lose_acknowledgement()
        let unknown = await client.post("/write", "body".bytes())
        using app = AppCleanup { }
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
    let world = execute_world(source);
    let child_trace = world.instance_traces.get(&0).expect("retained child trace");
    assert!(
        child_trace
            .iter()
            .any(|r| r.get("kind").and_then(Json::as_str) == Some("retire"))
    );
    let abandoned: Vec<_> = child_trace
        .iter()
        .filter(|r| r.get("action").and_then(Json::as_str) == Some("abandoned"))
        .collect();
    assert_eq!(abandoned.len(), 1);
    assert!(
        abandoned[0]
            .get("recovery_id")
            .and_then(Json::as_str)
            .unwrap()
            .contains("/instance-0:0:")
    );
    assert!(
        !child_trace
            .iter()
            .any(|r| r.get("kind").and_then(Json::as_str) == Some("notify"))
    );
    let seqs: std::collections::BTreeSet<_> = child_trace
        .iter()
        .map(|r| {
            (
                r.get("incarnation").and_then(Json::as_i64),
                r.get("seq").and_then(Json::as_i64),
            )
        })
        .collect();
    assert_eq!(
        seqs.len(),
        child_trace.len(),
        "each incarnation's trace is retained exactly once"
    );
    assert_eq!(
        world
            .heap
            .slots
            .iter()
            .filter(|s| matches!(s.payload, crate::heap::Payload::Object(_)))
            .count(),
        0,
        "child objects never enter the parent heap"
    );
    assert_eq!(
        world.census().get("pending_ops").and_then(Json::as_i64),
        Some(0)
    );
    let actions: Vec<_> = world
        .trace
        .records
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

#[test]
fn derived_from_converts_try_errors_in_sync_and_async_functions() {
    passes(
        r#"
value type Network = { code: i53 }
value type Decode = { message: string }
#[derive(From)] enum Error { Net(Network), Decode(Decode), Text(string) }
fn failed() -> Result<i53, Network> { Err(Network { code: 7 }) }
fn convert() -> Result<i53, Error> { let n = failed()?
Ok(n) }
async fn async_convert() -> Result<i53, Error> { let n = failed()?
Ok(n) }
test "conversion" {
    match convert() { Err(Error.Net(e)) => { assert e.code == 7 }, _ => { assert false } }
    match await async_convert() { Err(Error.Net(e)) => { assert e.code == 7 }, _ => { assert false } }
    match Error.from("text") { Error.Text(s) => { assert s == "text" }, _ => { assert false } }
}
"#,
    );
}

#[test]
fn borrowed_result_is_reserved_before_return_cleanup_delivery() {
    conflicts(
        r#"
object type Owner = { xs: List<i53> }
resource Delivery { alias: Owner }
impl Delivery { fn close(own self) { self.alias.xs[0] = 2 } }
fn lend(owner: Owner) -> []i53 @owner {
    using delivery = Delivery { alias: owner }
    owner.xs[0..1]
}
test "return delivery" {
    let owner = Owner { xs: [1] }
    let view = lend(owner)
    assert view[0] == 1
}
"#,
    );
}

#[test]
fn generated_trait_functions_keep_provided_authority_after_scope_exit() {
    passes(
        r#"
trait Access { fn run(self) -> i53 ! {io} }
object type Service = { n: i53 }
impl Access for Service { fn run(self) -> i53 ! {io} uses clock { self.n + clock.now() } }
test "captured authority" {
    let caps = Caps.fake()
    let service = Service { n: 3 }
    let slot = Box.new(None)
    provide caps.clock as clock { slot.value = Some(Access.of(service)) }
    caps.clock.advance(7)
    let functions = slot.value.unwrap()
    assert functions.run() == 10
}
"#,
    );
}

#[test]
fn read_handle_clone_cannot_regain_write_authority() {
    conflicts(
        r#"
object type Node = { n: i53 }
value type Wrapper = { node: Node }
fn probe(read wrapper: Wrapper) {
    let copied = wrapper.clone()
    copied.node.n = 2
}
test "clone read" { probe(Wrapper { node: Node { n: 1 } }) }
"#,
    );
}

#[test]
fn borrowed_callback_holding_mutable_view_conflicts_at_read_acquisition() {
    conflicts(
        r#"
object type Owner = { xs: List<i53> }
fn probe(read owner: Owner, callback: fn()) {
    assert owner.xs.len() == 1 as size
    callback()
}
test "preexisting exclusive" {
    let owner = Owner { xs: [1] }
    let view: []mut i53 = owner.xs
    probe(owner, || { view[0] = 2 })
}
"#,
    );
}

#[test]
fn inout_result_is_exclusive_before_cleanup_and_writable_in_caller() {
    conflicts(
        r#"
object type Owner = { xs: List<i53> }
resource Delivery { alias: Owner }
impl Delivery { fn close(own self) { let observed = self.alias.xs[0] } }
fn lend(inout owner: Owner) -> []mut i53 @owner {
    using delivery = Delivery { alias: owner }
    owner.xs[0..1]
}
test "exclusive return delivery" {
    let mut owner = Owner { xs: [1] }
    let view = lend(owner)
    assert view[0] == 1
}
"#,
    );
    passes(
        r#"
object type Owner = { xs: List<i53> }
fn lend(inout owner: Owner) -> []mut i53 @owner { owner.xs[0..1] }
test "mutable result" {
    let mut owner = Owner { xs: [1] }
    let view = lend(owner)
    view[0] = 3
    assert view[0] == 3
    assert owner.xs[0] == 3
}
"#,
    );
}

fn execute_world(source: &str) -> World {
    let program = std::sync::Arc::new(crate::eval::program::Program::new(
        &[parsed(source)],
        &Tables::default(),
    ));
    let body = program.tests[0].1.clone();
    let mut scheduler = Scheduler::new(World::default());
    let root = scheduler
        .spawn_root(Box::new(move |cx| {
            Evaluator::new(program, cx).run_block(&body)
        }))
        .unwrap();
    scheduler.run_until_idle().unwrap();
    assert!(
        matches!(scheduler.result(root), Some(Ok(_))),
        "{:?}; child trace: {:?}",
        scheduler.result(root),
        scheduler.world().instance_traces
    );
    scheduler.into_world()
}

#[test]
fn bytes_view_iteration_and_cursor_bounds_are_real_dispatches() {
    passes(
        r#"
test "views" {
    let bytes = "abc".bytes()
    let view = bytes.view()
    let mut sum = 0
    for byte in view { sum += byte as i53 }
    assert sum == 294
    assert view.to_bytes() == bytes
    assert Slice.new(bytes, 3, 1).is_none()
    let mut cursor = Cursor.new([5 as u8])
    assert cursor.peek(1).get(0).unwrap() == 5 as u8
    assert cursor.position() == 0 as size
    assert cursor.take(1).get(0).unwrap() == 5 as u8
    assert cursor.remaining() == 0 as size
}
"#,
    );
    let report = reports(
        r#"test "bounds" { let mut cursor = Cursor.new([1 as u8])
cursor.take(2) }"#,
    )
    .remove(0);
    assert!(report.message.unwrap().contains("E_INDEX_OUT_OF_RANGE"));
}

#[test]
fn child_fake_adapters_share_scripts_and_message_payloads_are_copied() {
    let world = execute_world(
        r#"
value type State = { net: Net, fs: Fs }
fn init(caps: Caps) -> State { State { net: caps.net, fs: caps.fs } }
async fn handle(inout state: State, request: Frozen<List<i53>>) -> Frozen<List<i53>> {
    let client = state.net.https_origin("https://example.test").unwrap()
    let response = await client.get("/child")
    let mut payload = request.clone_payload()
    payload.push(response.unwrap().status)
    state.fs.seed("/child", "copied".bytes())
    Frozen.new(payload)
}
test "broker" {
    let caps = Caps.fake()
    caps.net.respond(201, "ok".bytes())
    let request = Frozen.new([7])
    using worker = Instance.spawn(init, handle, caps).unwrap()
    let reply = (await worker.call(request)).unwrap()
    assert request.clone_payload() == [7]
    assert reply.clone_payload() == [7, 201]
    assert caps.net.requests().len() == 1 as size
    assert caps.fs.read_dir("/").unwrap().read("child").unwrap() == "copied".bytes()
}
"#,
    );
    assert_eq!(world.instance_traces.len(), 1);
    assert_eq!(world.caps[0].requests.len(), 1);
    assert!(world.caps[0].responses.is_empty());
}

#[test]
fn generated_trait_function_fields_preserve_inout_and_own_parameter_modes() {
    passes(
        r#"
value type Prefix = { n: i53 }
trait Append { fn append(self, inout out: List<i53>, own tail: List<i53>) }
impl Append for Prefix {
    fn append(self, inout out: List<i53>, own tail: List<i53>) {
        out.push(self.n)
        out.extend(tail)
    }
}
test "field parameter modes" {
    let functions = Append.of(Prefix { n: 1 })
    let mut out = [0]
    functions.append(out, [2, 3])
    assert out == [0, 1, 2, 3]
}
"#,
    );
}
