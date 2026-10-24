use super::review_tests::parsed;
use super::*;

fn checked(source: &str) -> (laser_syntax::ast::File, Tables) {
    let file = parsed(source);
    let mut diagnostics = Diagnostics::new();
    let tables = laser_sema::check_package(std::slice::from_ref(&file), &mut diagnostics);
    assert!(!diagnostics.has_errors(), "{:#?}", diagnostics.items);
    (file, tables)
}
fn reports(source: &str) -> Vec<TestReport> {
    let (file, tables) = checked(source);
    run_tests(&[file], &tables, None)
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
    assert_conflict(reports(source).remove(0));
}
fn assert_conflict(report: TestReport) {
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
// These deliberately invalid programs exercise Pilot's defense in depth after
// asserting the checker rejects exactly the documented unsupported/static path.
fn unchecked(source: &str, expected: &[&str]) -> laser_syntax::ast::File {
    let file = parsed(source);
    let mut diagnostics = Diagnostics::new();
    laser_sema::check_package(std::slice::from_ref(&file), &mut diagnostics);
    let actual: std::collections::BTreeSet<_> = diagnostics
        .items
        .iter()
        .filter(|d| d.is_error())
        .map(|d| d.code)
        .collect();
    assert_eq!(
        actual,
        expected.iter().copied().collect(),
        "{:#?}",
        diagnostics.items
    );
    file
}
fn unchecked_conflicts(expected: &[&str], source: &str) {
    assert_conflict(run_tests(&[unchecked(source, expected)], &Tables::default(), None).remove(0));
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
        vec![("xs".into(), Value::List((vec![]).into()))],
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
value type State = { xs: List<i53> }
fn lend(state: State) -> []i53 @state { state.xs[0..1] }
object type Holder = { state: State }
test "lent owner" {
    let holder = Holder { state: State { xs: [1] } }
    let alias = holder
    let view = lend(holder.state)
    alias.state.xs[0] = 2
    assert view[0] == 1
}
"#,
    );
    passes(
        r#"
value type State = { xs: List<i53> }
fn lend(state: State) -> []i53 @state { state.xs[0..1] }
test "last use" {
    let mut state = State { xs: [1] }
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
    let source = include_str!("../../../../tests/conformance/instances/lost_ack_fault.lsr");
    let world = execute_world(&source);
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
    let converted = await async_convert()
    match converted { Err(Error.Net(e)) => { assert e.code == 7 }, _ => { assert false } }
    match Error.from("text") { Error.Text(s) => { assert s == "text" }, _ => { assert false } }
}
"#,
    );
}

#[test]
fn borrowed_result_is_reserved_before_return_cleanup_delivery() {
    conflicts(
        r#"
value type Owner = { xs: List<i53> }
object type Holder = { owner: Owner }
resource Delivery { alias: Holder, fn close(own self) ! {trap} }
impl Delivery { fn close(own self) { self.alias.owner.xs[0] = 2 } }
fn lend(owner: Owner, alias: Holder) -> []i53 @owner {
    using delivery = Delivery { alias: alias }
    owner.xs[0..1]
}
test "return delivery" {
    let holder = Holder { owner: Owner { xs: [1] } }
    let alias = holder
    let view = lend(holder.owner, alias)
    assert view[0] == 1
}
"#,
    );
}

#[test]
fn generated_trait_functions_keep_provided_authority_after_scope_exit() {
    passes(
        r#"
trait Access { fn run(self) -> i53 ! {io, trap} uses clock }
object type Service = { n: i53 }
impl Access for Service { fn run(self) -> i53 ! {io, trap} uses clock { self.n + clock.now() } }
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
    let _ = unchecked(
        r#"
object type Node = { n: i53 }
value type Wrapper = { node: Node }
fn probe(read wrapper: Wrapper) {
    let copied = wrapper.clone()
    copied.node.n = 2
}
test "clone read" { probe(Wrapper { node: Node { n: 1 } }) }
"#,
        &["E_READ_WRITE"],
    );
    conflicts(
        r#"
object type Node = { n: i53 }
value type Wrapper = { node: Node }
fn probe(read wrapper: Wrapper, alias: Node) {
    let copied = wrapper.clone()
    assert copied.node.n == 1
    alias.n = 2
}
test "clone read" { let node = Node { n: 1 }
probe(Wrapper { node: node }, node) }
"#,
    );
}

#[test]
fn borrowed_callback_holding_mutable_view_conflicts_at_read_acquisition() {
    conflicts(
        r#"
value type Owner = { xs: List<i53> }
object type Holder = { owner: Owner }
fn lend(inout owner: Owner) -> []mut i53 @owner { owner.xs[0..1] }
fn probe(read holder: Holder, callback: fn() ! {trap}) {
    assert holder.owner.xs.len() == 1 as size
    callback()
}
test "preexisting exclusive" {
    let holder = Holder { owner: Owner { xs: [1] } }
    let view = lend(holder.owner)
    probe(holder, || { view[0] = 2 })
}
"#,
    );
}

#[test]
fn inout_result_is_exclusive_before_cleanup_and_writable_in_caller() {
    conflicts(
        r#"
value type Owner = { xs: List<i53> }
object type Holder = { owner: Owner }
resource Delivery { alias: Holder, fn close(own self) ! {trap} }
impl Delivery { fn close(own self) { let observed = self.alias.owner.xs[0] } }
fn lend(inout owner: Owner, alias: Holder) -> []mut i53 @owner {
    using delivery = Delivery { alias: alias }
    owner.xs[0..1]
}
test "exclusive return delivery" {
    let holder = Holder { owner: Owner { xs: [1] } }
    let alias = holder
    let view = lend(holder.owner, alias)
    assert view[0] == 1
}
"#,
    );
    passes(
        r#"
value type Owner = { xs: List<i53> }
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
    let (file, tables) = checked(source);
    execute_program(file, tables)
}
fn execute_program(file: laser_syntax::ast::File, tables: Tables) -> World {
    let program = std::sync::Arc::new(crate::eval::program::Program::new(&[file], &tables));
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
    let result = await worker.call(request)
    let reply = result.unwrap()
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
trait Append { fn append(self, inout out: List<i53>, own tail: List<i53>) ! {alloc} }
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

#[test]
fn checked_child_fault_restart_and_copied_messages_follow_the_prelude() {
    let world = execute_world(
        r#"
value type State = { count: i53, fs: Fs }
fn init(caps: Caps) -> State { State { count: 0, fs: caps.fs } }
async fn handle(inout state: State, request: Frozen<i53>) -> Frozen<i53> {
    state.count += 1
    assert request.clone_payload() != 0
    state.fs.seed("/child", "copied".bytes())
    Frozen.new(state.count)
}
test "checked child" {
    let caps = Caps.fake()
    using worker = Instance.spawn(init, handle, caps).unwrap()
    let request = Frozen.new(1)
    let first = await worker.call(request)
    assert first.unwrap().clone_payload() == 1
    assert request.clone_payload() == 1
    let trapped = await worker.call(Frozen.new(0))
    match trapped {
        Err(Fault.Trapped { code, message, abandoned }) => { assert code == "E_ASSERT_FAILED" },
        _ => { assert false },
    }
    let closed = await worker.call(request)
    match closed { Err(Fault.Closed) => (), _ => { assert false } }
    assert worker.restart().is_ok()
    let next = await worker.call(request)
    assert next.unwrap().clone_payload() == 1
    assert caps.fs.read_dir("/").unwrap().read("child").unwrap() == "copied".bytes()
}
"#,
    );
    assert!(
        world.instance_traces[&0]
            .iter()
            .any(|r| r.get("incarnation").and_then(Json::as_i64) == Some(1))
    );
    assert_eq!(
        world.census().get("pending_ops").and_then(Json::as_i64),
        Some(0)
    );
}

#[test]
fn checked_generated_frozen_patch_and_generic_error_conversion() {
    passes(
        r#"
frozen type Article = { title: string, tags: List<i53> }
value type Edit = Article.patch { title, tags }
value type Card = Article.{ title, tags }
enum Failure { Failed }
#[derive(From)] enum Wrapped<T> { Error(T) }
fn source() -> Result<i53,Failure> { Err(Failure.Failed) }
fn convert() -> Result<i53,Wrapped<Failure>> { Ok(source()?) }
test "frozen generation" {
    let mut article = Article { title: "before", tags: [1, 2] }
    let old = article
    let edit = Edit { title: Patch.Set("after"), tags: Patch.Set([3]) }
    edit.apply(article)
    assert old.title == "before"
    assert old.tags == [1, 2]
    assert article.title == "after"
    assert article.tags == [3]
    let card = Card.from(article)
    assert card.tags == [3]
    match convert() { Err(Wrapped.Error(Failure.Failed)) => (), _ => { assert false } }
}
"#,
    );
}

#[test]
fn checked_callable_modes_and_view_aliases_use_checker_facts() {
    passes(
        r#"
fn call(f: fn(inout List<i53>) ! {alloc}, inout values: List<i53>) { f(values) }
value type Owner = { xs: List<i53> }
object type Holder = { owner: Owner }
fn lend(owner: Owner) -> []i53 @owner { owner.xs[0..1] }
test "modes and liveness" {
    let mut values = [1]
    call(|xs| { xs.push(2) }, values)
    assert values == [1, 2]
    let holder = Holder { owner: Owner { xs: [3] } }
    let original = lend(holder.owner)
    let alias = original
    assert alias[0] == 3
    holder.owner.xs[0] = 4
    for n in 0..2 {
        let view = lend(holder.owner)
        assert view[0] == 4
    }
    holder.owner.xs[0] = 5
}
"#,
    );
}

#[test]
fn nested_return_cleanup_sees_exclusive_result_reservation() {
    for (result, suffix) in [
        ("return owner.xs[0..1]", "\nowner.xs[0..1]"),
        ("owner.xs[0..1]", " else { owner.xs[0..1] }"),
    ] {
        conflicts(&format!(
            r#"
value type Owner = {{ xs: List<i53> }}
object type Holder = {{ owner: Owner }}
resource Delivery {{ alias: Holder, fn close(own self) ! {{trap}} }}
impl Delivery {{ fn close(own self) {{ let observed = self.alias.owner.xs[0] }} }}
fn lend(inout owner: Owner, alias: Holder) -> []mut i53 @owner {{
    if true {{
        using delivery = Delivery {{ alias: alias }}
        {result}
    }}{suffix}
}}
test "nested result" {{
    let holder = Holder {{ owner: Owner {{ xs: [1] }} }}
    let alias = holder
    let view = lend(holder.owner, alias)
    assert view[0] == 1
}}
"#
        ));
    }
}

#[test]
fn read_patterns_acquire_on_touch_and_fresh_results_do_not_inherit_read() {
    conflicts(
        r#"
object type Cell = { n: i53 }
value type Pair = { a: Cell, b: Cell }
fn probe(read pair: Pair, alias: Cell) {
    match pair { Pair { a, b } => { assert a.n == 1
        alias.n = 2 } }
}
test "pattern read" {
    let a = Cell { n: 1 }
    probe(Pair { a: a, b: Cell { n: 9 } }, a)
}
"#,
    );
    passes(
        r#"
object type Cell = { n: i53 }
fn fresh(n: i53) -> Cell { Cell { n: n } }
fn probe(read cell: Cell) {
    let other = fresh(cell.n)
    other.n = 7
    assert cell.n == 1
    assert other.n == 7
}
test "fresh result" { probe(Cell { n: 1 }) }
"#,
    );
}

#[test]
fn child_fault_preserves_submitted_write_recovery() {
    let source = include_str!("../../../../tests/conformance/instances/pending_fault.lsr").replace(
        "assert abandoned.is_empty()",
        "assert abandoned.len() == 1 as size",
    );
    let world = execute_world(&source);
    let trace = &world.instance_traces[&0];
    assert!(
        !trace
            .iter()
            .any(|r| r.get("kind").and_then(Json::as_str) == Some("notify"))
    );
    assert_eq!(
        trace
            .iter()
            .filter(|r| r.get("kind").and_then(Json::as_str) == Some("retire"))
            .count(),
        2
    );
    assert_eq!(
        trace
            .iter()
            .filter(|r| r.get("action").and_then(Json::as_str) == Some("abandoned"))
            .count(),
        1
    );
}

#[test]
fn checked_child_falsifiers_expose_retirement_through_instance_trace() {
    for (source, retired) in [
        (
            include_str!("../../../../tests/conformance/instances/pending_fault.lsr"),
            2,
        ),
        (
            include_str!("../../../../tests/conformance/instances/lost_ack_fault.lsr"),
            1,
        ),
    ] {
        let (file, tables) = checked(source);
        let program = std::sync::Arc::new(crate::eval::program::Program::new(&[file], &tables));
        let body = program.tests[0].1.clone();
        let mut session = crate::session::Session::new();
        let root = session.evaluate(program, body, &[], None).unwrap();
        assert_eq!(
            session
                .outcome(root)
                .unwrap()
                .get("status")
                .and_then(Json::as_str),
            Some("done")
        );
        let trace = session.instance_trace(0);
        assert_eq!(
            trace
                .iter()
                .filter(|r| r.get("kind").and_then(Json::as_str) == Some("retire"))
                .count(),
            retired
        );
        assert!(
            !trace
                .iter()
                .any(|r| r.get("kind").and_then(Json::as_str) == Some("notify"))
        );
        let abandoned: Vec<_> = trace
            .iter()
            .filter(|r| r.get("action").and_then(Json::as_str) == Some("abandoned"))
            .collect();
        assert_eq!(abandoned.len(), 1);
        assert_eq!(
            abandoned[0].get("recovery_id").and_then(Json::as_str),
            Some("session/instance-0:0:0")
        );
    }
}

#[test]
fn shutdown_of_suspended_evaluation_never_records_completion_without_the_world() {
    for coverage_enabled in [false, true] {
        let (file, tables) = checked(
            r#"
test "parked" {
    let caps = Caps.fake()
    let response = await caps.net.https_origin("https://example.com").unwrap().get("/1")
    assert response.is_ok()
}
"#,
        );
        let program = std::sync::Arc::new(crate::eval::program::Program::new(&[file], &tables));
        let body = program.tests[0].1.clone();
        let mut world = World::default();
        world.coverage_enabled = coverage_enabled;
        let mut scheduler = Scheduler::new(world);
        let root = scheduler
            .spawn_root(Box::new(move |cx| {
                let result = Evaluator::new(program, cx).run_block(&body);
                assert!(result.is_err());
                assert!(cx.world.is_none());
                result
            }))
            .unwrap();
        scheduler.run_until_idle().unwrap();
        assert!(scheduler.result(root).is_none());
        let performed = scheduler.world().performed_sites.clone();
        assert_eq!(performed.is_empty(), !coverage_enabled);
        let world = scheduler.into_world();
        assert_eq!(world.performed_sites, performed);
        assert!(world.loop_back_edges.is_empty());
    }
}

#[test]
fn byte_view_keeps_original_storage_after_field_replacement() {
    passes(
        r#"
object type Buffer = { data: bytes }
test "stable bytes" {
    let buffer = Buffer { data: "abc".bytes() }
    let alias = buffer
    let view = buffer.data.view()
    alias.data = "".bytes()
    assert view.to_bytes() == "abc".bytes()
}
"#,
    );
}

#[test]
fn closing_and_restarting_idle_children_preserves_parent_adapter_updates() {
    for action in [
        "worker.close()",
        "assert worker.restart().is_ok()\nworker.close()",
    ] {
        passes(&format!(
            r#"
fn init(caps: Caps) -> i53 {{ 0 }}
async fn handle(inout state: i53, request: Frozen<i53>) -> Frozen<i53> {{ request }}
test "adapter snapshots" {{
    let caps = Caps.fake()
    let worker: Instance<i53, i53> = Instance.spawn(init, handle, caps).unwrap()
    caps.fs.seed("/parent", "saved".bytes())
    caps.net.respond(201, "queued".bytes())
    caps.clock.advance(10)
    {action}
    assert caps.fs.read_dir("/").unwrap().read("parent").unwrap() == "saved".bytes()
    assert caps.clock.now() == 10
    let client = caps.net.https_origin("https://example.test").unwrap()
    let response = await client.get("/queued")
    assert response.unwrap().status == 201
}}
"#
        ));
    }
}

#[test]
fn child_clock_advance_wakes_parent_sleepers_and_deadlines() {
    passes(
        r#"
fn init(caps: Caps) -> Clock { caps.clock }
async fn handle(inout clock: Clock, request: Frozen<i53>) -> Frozen<i53> {
    clock.advance(10)
    request
}
test "wake parent" {
    let caps = Caps.fake()
    using worker = Instance.spawn(init, handle, caps).unwrap()
    using scope = Scope.new()
    using sleeper = scope.spawn(async { await caps.clock.sleep(10) })
    using expiring = Scope.new()
    expiring.deadline(caps.clock, 10)
    using cancelled = expiring.spawn(async { await caps.clock.sleep(100) })
    let _ = await yield_now()
    let result = await worker.call(Frozen.new(1))
    assert result.unwrap().clone_payload() == 1
    let woke = await sleeper.join()
    assert woke.is_ok()
    let expired = await cancelled.join()
    assert expired.unwrap().is_err()
    assert caps.clock.now() == 10
}
"#,
    );
}

#[test]
fn child_console_output_is_appended_once_including_faults_and_restart() {
    let world = execute_world(
        r#"
fn init(caps: Caps) -> Console { caps.console.print("init\n")
caps.console }
async fn handle(inout console: Console, request: Frozen<i53>) -> Frozen<i53> {
    console.print("call\n")
    assert request.clone_payload() != 0
    request
}
test "output" {
    let caps = Caps.fake()
    using worker = Instance.spawn(init, handle, caps).unwrap()
    let result = await worker.call(Frozen.new(1))
    assert result.unwrap().clone_payload() == 1
    let fault = await worker.call(Frozen.new(0))
    assert fault.is_err()
    assert worker.restart().is_ok()
    assert caps.console.output() == ["init\n", "call\n", "call\n", "init\n"]
}
"#,
    );
    assert_eq!(world.stdout, "init\ncall\ncall\ninit\n");
}

#[test]
fn record_update_keeps_first_touch_read_reservation() {
    conflicts(
        r#"
object type Cell = { n: i53 }
value type Row = { n: i53 }
fn probe(read cell: Cell, alias: Cell) {
    let base = Row { n: 0 }
    let updated = { ..base, n: cell.n }
    assert updated.n == 1
    alias.n = 2
}
test "record update loan" { let cell = Cell { n: 1 }
probe(cell, cell) }
"#,
    );
}

#[test]
fn object_destructuring_acquires_first_touch_read_reservation() {
    conflicts(
        r#"
object type Cell = { n: i53 }
fn probe(read cell: Cell, alias: Cell) {
    match cell { Cell { n } => { assert n == 1
        alias.n = 2 } }
}
test "destructure read" { let cell = Cell { n: 1 }
probe(cell, cell) }
"#,
    );
}

#[test]
fn inner_read_binding_does_not_attach_unrelated_outer_scope() {
    passes(
        r#"
object type Cell = { n: i53 }
fn inner(read alias: Cell, read cell: Cell) { assert cell.n == 1 }
fn outer(read cell: Cell) {
    let other = Cell { n: 1 }
    inner(cell, other)
    other.n = 3
}
test "scope ownership" { outer(Cell { n: 0 }) }
"#,
    );
}

#[test]
fn noncopyable_read_argument_reserves_its_backing() {
    unchecked_conflicts(
        &[],
        r#"
object type Owner = { xs: List<i53> }
fn probe(read xs: List<i53>, alias: Owner) {
    assert xs[0] == 1
    alias.xs[0] = 2
}
test "read list" { let owner = Owner { xs: [1] }
probe(owner.xs, owner) }
"#,
    );
}

#[test]
fn temporary_buffer_receiver_does_not_borrow_assignment_target() {
    passes(
        r#"test "temporary bytes" {
    let mut n = 0
    n = "A".bytes().view()[0] as i53
    assert n == 65
}"#,
    );
}

#[test]
fn cursor_lends_disjoint_ranges_while_position_remains_readable() {
    passes(
        r#"test "cursor range" {
    let mut cursor = Cursor.new([1 as u8, 2 as u8, 3 as u8])
    let first = cursor.take(1)
    assert cursor.remaining() == 2 as size
    let next = cursor.peek(1)
    assert next[0] == 2 as u8
    assert first[0] == 1 as u8
}"#,
    );
}

#[test]
fn corrupted_cursor_position_traps_instead_of_underflowing() {
    let file = unchecked(
        r#"test "corrupt cursor" {
    let mut cursor = Cursor.new([1 as u8])
    cursor.pos = 2 as size
    let remaining = cursor.remaining()
}"#,
        &["E_UNKNOWN_FIELD"],
    );
    let report = run_tests(&[file], &Tables::default(), None).remove(0);
    assert!(report.message.unwrap().contains("E_INDEX_OUT_OF_RANGE"));
}

#[test]
fn mutable_slice_is_exclusive_before_any_result_conversion() {
    conflicts(
        r#"
object type Owner = { xs: List<i53> }
test "mutable slice creation" {
    let owner = Owner { xs: [1] }
    let alias = owner
    let view: []mut i53 = owner.xs[0..1]
    let observed = alias.xs[0]
    assert view[0] == 1
}
"#,
    );
}

#[test]
fn subrange_loans_allow_disjoint_indexes_and_other_views() {
    passes(
        r#"
object type Owner = { xs: List<i53> }
test "disjoint ranges" {
    let owner = Owner { xs: [1, 2, 3] }
    let alias = owner
    let first: []mut i53 = owner.xs[0..1]
    alias.xs[2] = 9
    let last: []mut i53 = alias.xs[2..3]
    first[0] = 7
    last[0] = 8
    assert first[0] == 7
    assert last[0] == 8
}
"#,
    );
}

#[test]
fn subrange_loans_still_reject_overlap_and_backing_replacement() {
    for mutation in [
        "alias.xs[0] = 9",
        "alias.xs = [9]",
        "let other: []mut i53 = alias.xs[0..2]\nassert other[0] == 1",
    ] {
        conflicts(&format!(
            r#"
object type Owner = {{ xs: List<i53> }}
test "overlap" {{
    let owner = Owner {{ xs: [1, 2, 3] }}
    let alias = owner
    let first: []mut i53 = owner.xs[0..1]
    {mutation}
    assert first[0] == 1
}}
"#
        ));
    }
}

#[test]
fn stored_views_keep_their_backing_reservations() {
    for container in [
        "Box.new((view, 0))",
        "Frozen.new((view, 0))",
        "let mut map = Map.empty()\nlet _ = map.insert(0, (view, 0))\nmap",
    ] {
        unchecked_conflicts(
            &["E_VIEW_STORED"],
            &format!(
                r#"
test "stored view defense" {{
    let mut xs = [1, 2]
    let held = {{
        let view: []i53 = xs[0..2]
        {container}
    }}
    xs[0] = 9
    let _ = held
}}
"#
            ),
        );
    }
}

#[test]
fn generated_patch_updates_noncopyable_record_in_place() {
    passes(
        r#"
value type Article = { title: string, tags: List<i53> }
value type Edit = Article.patch { title }
test "noncopyable patch" {
    let mut article = Article { title: "before", tags: [1, 2] }
    let edit = Edit { title: Patch.Set("after") }
    edit.apply(article)
    assert article.title == "after"
    assert article.tags == [1, 2]
    let replacement = Patch.Set([3]).apply([4])
    assert replacement == [3]
}
"#,
    );
}

#[test]
fn child_handler_contract_is_async_and_stalls_become_faults() {
    let (_, tables) = checked("");
    let spawn = tables
        .fn_sigs
        .values()
        .find(|s| tables.def(s.def).builtin.as_deref() == Some("instance.spawn"))
        .unwrap();
    assert!(matches!(
        spawn.params[1].2,
        laser_sema::Ty::Fn { is_async: true, .. }
    ));
    passes(
        r#"
fn init(caps: Caps) -> Net { caps.net }
async fn handle(inout net: Net, request: Frozen<i53>) -> Frozen<i53> {
    let client = net.https_origin("https://example.test").unwrap()
    let _ = await client.get("/never-completes")
    request
}
test "stalled child" {
    let caps = Caps.fake()
    let worker: Instance<i53, i53> = Instance.spawn(init, handle, caps).unwrap()
    let result = await worker.call(Frozen.new(1))
    match result {
        Err(Fault.Trapped { code, message, abandoned }) => {
            assert code == "E_ASYNC_STALLED"
            assert abandoned.is_empty()
        },
        _ => { assert false },
    }
    worker.close()
}
"#,
    );
}
