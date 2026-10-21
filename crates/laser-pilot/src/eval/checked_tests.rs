use super::review_tests::checked;
use super::*;

fn passes(source: &str) -> Vec<TestReport> {
    let (files, tables) = checked(source);
    let reports = run_tests(&files, &tables, None);
    assert!(!reports.is_empty());
    for report in &reports {
        assert_eq!(
            report.status, "passed",
            "{}: {:?}",
            report.name, report.message
        );
    }
    reports
}

#[test]
fn copyable_own_arguments_receivers_and_captures_remain_readable() {
    passes(
        r#"
value type Pair = { n: i53, text: string }
enum Choice { Empty, Pair(Pair) }
impl Pair { fn take(own self) -> i53 { self.n } }
fn take(own p: Pair, own c: Choice, own f: fn(i53) -> i53 ! {trap}) -> i53 { f(p.n) }
fn save(p: Pair) -> fn() -> i53 { || p.n }
test "copies" {
    let p = Pair { n: 4, text: "four" }
    let c = Choice.Pair(p)
    let f = |x: i53| x + 1
    assert take(p, c, f) == 5
    assert take(p, c, f) == 5
    assert p.take() == 4
    assert p.take() == 4
    let g = save(p)
    assert g() == 4
    let again = g
    assert g() == again()
    let tuple = (p, c)
    let other = tuple
    assert tuple == other
    let some = Some(p)
    assert some.unwrap() == some.unwrap()
}
"#,
    );
}

#[test]
fn default_copyable_arguments_snapshot_fields_before_callbacks() {
    passes(
        r#"
value type Pair = { n: i53 }
object type Holder = { pair: Pair }
fn read(p: Pair, callback: fn() -> ()) -> i53 {
    callback()
    p.n
}
test "snapshot" {
    let holder = Holder { pair: Pair { n: 1 } }
    assert read(holder.pair, || { holder.pair = Pair { n: 9 } }) == 1
    let read_closure = |p: Pair, callback: fn() -> ()| {
        callback()
        p.n
    }
    assert read_closure(holder.pair, || { holder.pair = Pair { n: 10 } }) == 9
    assert holder.pair.n == 10
}
"#,
    );
}

#[test]
fn default_noncopyable_argument_reserves_even_an_empty_enum_variant() {
    let (files, tables) = checked(
        r#"
enum Choice { Empty, Rows(List<i53>) }
object type Holder = { choice: Choice }
fn read(c: Choice, callback: fn() -> ()) { callback() }
test "reservation" {
    let holder = Holder { choice: Choice.Empty }
    read(holder.choice, || { holder.choice = Choice.Empty })
}
"#,
    );
    let report = run_tests(&files, &tables, None).remove(0);
    assert_eq!(report.status, "trap");
    assert!(report.message.unwrap().contains("E_ACCESS_CONFLICT"));
}

#[test]
fn checked_moves_leave_holes_while_copies_survive_in_world_frames() {
    let (files, tables) = checked(
        r#"
value type Pair = { n: i53 }
enum Choice { Empty, Rows(List<i53>) }
fn transfer(own rows: List<i53>) -> List<i53> { rows }
fn discard(own c: Choice) {}
test "places" {
    let source = [1, 2]
    let destination = transfer(source)
    let empty = Choice.Empty
    discard(empty)
    let local = [3]
    let moved = local
    let copy = Pair { n: 7 }
    let duplicate = copy
    let _ = await yield_now()
    assert destination.len() == 2
    assert copy == duplicate
    assert moved.len() == 1
}
"#,
    );
    let program = Arc::new(Program::new(&files, &tables));
    let block = program.tests[0].1.clone();
    let mut scheduler = Scheduler::new(World::default());
    let task = scheduler
        .spawn_root(Box::new(move |cx| {
            Evaluator::new(program, cx).run_block(&block)
        }))
        .unwrap();
    scheduler.step(task).unwrap();
    let frames = &scheduler.world().schedule.tasks[&task].frames;
    let binding = |name: &str| frames.iter().flatten().find_map(|f| f.get(name)).unwrap();
    for name in ["source", "empty", "local"] {
        assert_eq!(
            scheduler.world().read(binding(name)).unwrap_err().code,
            "E_USE_AFTER_MOVE",
            "{name}"
        );
    }
    assert!(scheduler.world().read(binding("destination")).is_ok());
    assert!(scheduler.world().read(binding("copy")).is_ok());
    scheduler.run_until_idle().unwrap();
    assert!(scheduler.result(task).unwrap().is_ok());
}

#[test]
fn generic_clone_dispatch_covers_checked_value_kinds() {
    passes(
        r#"
value type Pair = { n: i53, rows: List<i53> }
enum Choice { Pair(Pair), Empty }
object type Child = { n: i53 }
object type Holder = { child: Child, rows: List<i53> }
fn identity(n: i53) -> i53 { n }
test "clone" {
    let text = "hello"
    assert text.clone() == text
    let data = b"abc"
    assert data.clone() == data
    let xs = [1, 2]
    let mut copied = xs.clone()
    copied.push(3)
    assert xs.len() == 2
    assert copied.len() == 3
    let mut map = Map.empty<string, i53>()
    let _ = map.insert("a", 1)
    let mut map_copy = map.clone()
    let _ = map_copy.insert("b", 2)
    assert map.len() == 1
    let mut set = Set.empty<i53>()
    set.insert(1)
    let mut set_copy = set.clone()
    set_copy.insert(2)
    assert set.len() == 1
    let tuple = (1, [2])
    assert tuple.clone() == tuple
    let pair = Pair { n: 1, rows: [2] }
    assert pair.clone() == pair
    let choice = Choice.Pair(pair)
    assert choice.clone() == choice
    let child = Child { n: 1 }
    let holder = Holder { child, rows: [3] }
    let holder_copy = holder.clone()
    assert holder_copy == holder
    assert holder_copy.child == child
    holder_copy.rows.push(4)
    assert holder.rows.len() == 2
    let frozen_rows = Frozen.new([1, 2])
    assert frozen_rows.clone() == frozen_rows
    let closure = |n: i53| n + 1
    let closure_copy = closure.clone()
    assert closure_copy(1) == closure(1)
    let function_copy = identity.clone()
    assert function_copy(3) == identity(3)
}
"#,
    );
}

#[test]
fn inherent_and_associated_clone_keep_their_bodies() {
    passes(
        r#"
value type Pair = { n: i53 }
impl Pair { fn clone(self) -> Pair { Pair { n: self.n + 1 } } }
value type Factory = { n: i53 }
impl Factory { fn clone() -> Factory { Factory { n: 42 } } }
test "user clone" {
    let p = Pair { n: 1 }
    assert p.clone().n == 2
    assert Factory.clone().n == 42
}
"#,
    );
}

#[test]
fn function_fields_are_evaluated_once_before_arguments() {
    passes(
        r#"
object type Listener = { callback: fn(i53) -> i53 ! {trap} }
object type Counter = { n: i53 }
fn identity(n: i53) -> i53 { n }
fn replace(listener: Listener) -> i53 {
    listener.callback = |n: i53| n + 100
    1
}
fn make(counter: Counter) -> Listener {
    counter.n += 1
    Listener { callback: identity }
}
fn next(counter: Counter) -> i53 {
    counter.n += 1
    counter.n
}
test "callable fields" {
    let listener = Listener { callback: |n: i53| n + 1 }
    assert listener.callback(replace(listener)) == 2
    assert listener.callback(1) == 101
    let counter = Counter { n: 0 }
    assert make(counter).callback(next(counter)) == 2
    assert counter.n == 2
    let named = Listener { callback: identity }
    assert named.callback(3) == 3
}
"#,
    );
}

#[test]
fn run_and_test_epilogues_have_stable_order_and_replay() {
    let source = r#"
fn main(caps: Caps) {}
test "epilogue" { trace_census("explicit") }
"#;
    let (files, tables) = checked(source);
    let run = || run_main(&files, &tables, &mut Diagnostics::new());
    let a = run();
    let b = run();
    assert_eq!(a.status, "ok");
    assert_eq!(a.trace, b.trace);
    let tail = &a.trace[a.trace.len() - 3..];
    assert_eq!(tail[0].get("kind").and_then(Json::as_str), Some("resource"));
    assert_eq!(tail[0].get("action").and_then(Json::as_str), Some("close"));
    assert_eq!(tail[0].get("owner").and_then(Json::as_i64), Some(0));
    assert_eq!(tail[1].get("kind").and_then(Json::as_str), Some("value"));
    assert_eq!(
        tail[2].get("label").and_then(Json::as_str),
        Some("after-drain")
    );
    let a = passes(source).remove(0);
    let b = passes(source).remove(0);
    assert_eq!(a.trace, b.trace);
    let tail = &a.trace[a.trace.len() - 2..];
    assert_eq!(tail[0].get("action").and_then(Json::as_str), Some("close"));
    assert_eq!(
        tail[1].get("label").and_then(Json::as_str),
        Some("after-drain")
    );
    assert_eq!(tail[1].get("reachable").and_then(Json::as_i64), Some(0));
    assert_eq!(
        tail[1].get("unreachable_cycles").and_then(Json::as_i64),
        Some(0)
    );
    for (seq, record) in a.trace.iter().enumerate() {
        assert_eq!(record.get("seq").and_then(Json::as_i64), Some(seq as i64));
    }
}

#[test]
fn record_update_reserves_object_base_against_alias_mutation() {
    let (files, tables) = checked(
        r#"
object type Pair = { n: i53, rows: List<i53> }
test "update alias" {
    let base = Pair { n: 1, rows: [1] }
    let alias = base
    let updated = { ..base, n: { alias.rows.clear()
        2 } }
}
"#,
    );
    let reports = run_tests(&files, &tables, None);
    assert_eq!(reports.len(), 1);
    assert!(
        reports[0]
            .message
            .as_deref()
            .is_some_and(|m| m.contains("E_ACCESS_CONFLICT")),
        "{reports:?}"
    );
}
