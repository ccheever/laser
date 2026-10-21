use super::review_tests::checked;
use super::*;

fn passes(source: &str) {
    let (files, tables) = checked(source);
    for report in run_tests(&files, &tables, None) {
        assert_eq!(report.status, "passed", "{report:?}");
    }
}

#[test]
fn record_updates_preserve_forms_clone_owned_fields_and_evaluate_once_in_order() {
    passes(
        r#"
value type Rows = { n: i53, xs: List<i53> }
object type ObjectRows = { n: i53, xs: List<i53> }
frozen type FrozenRows = { n: i53, xs: List<i53> }
object type Counter = { n: i53 }
fn base(c: Counter, row: ObjectRows) -> ObjectRows {
    c.n += 1
    row
}
fn replacement(c: Counter) -> i53 {
    c.n *= 10
    c.n
}
test "record updates" {
    let c = Counter {n: 0}
    let original = ObjectRows {n: 1, xs: [2]}
    let changed = { ..base(c, original), n: replacement(c) }
    assert c.n == 10
    assert changed.n == 10
    assert changed != original
    changed.xs.push(3)
    assert original.xs == [2]
    assert changed.xs == [2, 3]
    let value = Rows {n: 1, xs: [2]}
    let mut other = { ..value, n: 4 }
    other.xs.push(5)
    assert value.xs == [2]
    assert other.xs == [2, 5]
    let immutable = FrozenRows {n: 1, xs: [2]}
    let updated = { ..immutable, n: 6 }
    assert updated == FrozenRows {n: 6, xs: [2]}
    assert immutable.n == 1
    let xs = [8]
    let short = { ..value, xs }
    assert short.xs == [8]
    assert value.xs == [2]
}
"#,
    );
}

#[test]
fn checked_newtype_modes_move_noncopyable_places_and_preserve_copyable_values() {
    let (files, tables) = checked(
        r#"
type Rows = List<i53> as newtype
type Nonempty = List<i53> where !self.is_empty()
type Id = i53 as newtype
test "nominal owners" {
    let source = [1, 2]
    let wrapped = Rows.new(source)
    let destination = wrapped.inner()
    let candidate = [3]
    let refined = Nonempty.try_new(candidate).unwrap()
    let inner = refined.inner()
    let number = 7
    let id = Id.new(number)
    assert id.inner() == number
    assert id.inner() == number
    let make = Id.new
    assert [1, 2].map(make).map(|x| x.inner()) == [1, 2]
    let _ = await yield_now()
    assert destination == [1, 2]
    assert inner == [3]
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
    assert!(
        scheduler.world().failure.is_none(),
        "{:?}",
        scheduler.world().failure
    );
    let frames = &scheduler.world().schedule.tasks[&task].frames;
    for name in ["source", "wrapped", "candidate", "refined"] {
        let place = frames.iter().flatten().find_map(|f| f.get(name)).unwrap();
        assert_eq!(
            scheduler.world().read(place).unwrap_err().code,
            "E_USE_AFTER_MOVE",
            "{name}"
        );
    }
    scheduler.run_until_idle().unwrap();
    assert!(
        scheduler.result(task).unwrap().is_ok(),
        "{:?}",
        scheduler.result(task)
    );
}

#[test]
fn contract_result_identity_does_not_shadow_a_real_parameter_at_entry() {
    passes(
        r#"
fn bump(inout result: i53) -> i53
    requires result >= 0
    ensures result == old(result) + 1
{
    result += 1
    result
}
async fn double(n: i53) -> i53
    ensures result == old(n) + old(n)
{
    let _ = await yield_now()
    n * 2
}
test "synthetic result" {
    let mut n = 4
    assert bump(n) == 5
    assert n == 5
    let doubled = await double(n)
    assert doubled == 10
}
"#,
    );
}

#[test]
fn missing_checked_capture_facts_are_refused() {
    let (files, mut tables) = checked(
        r#"test "capture" {
    let n = 3
    let f = || n
    assert f() == 3
}"#,
    );
    tables.closures.clear();
    let report = run_tests(&files, &tables, None).remove(0);
    assert!(
        report
            .message
            .unwrap()
            .contains("E_UNSUPPORTED: checked closure captures missing")
    );
}

#[test]
fn checked_trait_dispatch_needs_no_session_table_rewriting() {
    let source = r#"test "traits" {
    assert 1.cmp(2) == Ordering.Less
    assert 1.eq(1)
    assert 1.clone() == 1
    assert 1.hash() == 1.hash()
    assert 1.debug() == "1"
    assert 1.display() == "1"
}"#;
    let (files, tables) = checked(source);
    let program = crate::session::checked_program(&files, &tables);
    for (before, after) in tables.defs.iter().zip(&program.tables.defs) {
        assert_eq!(before.builtin, after.builtin);
    }
    passes(source);
}
