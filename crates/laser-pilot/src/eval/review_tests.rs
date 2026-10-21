use super::*;
use crate::{
    builtins,
    heap::Heap,
    place::{Place, Projection},
    value::*,
};
use laser_sema::DefId;

fn parsed(source: &str) -> File {
    let mut diags = Diagnostics::new();
    let (file, _) = laser_syntax::parse_file(FileId(0), source, 0, &mut diags);
    assert!(!diags.has_errors(), "parse: {:?}", diags.items);
    file
}
fn checked(source: &str) -> (Vec<File>, Tables) {
    let files = vec![parsed(source)];
    let mut diags = Diagnostics::new();
    let tables = laser_sema::check_package(&files, &mut diags);
    assert!(!diags.has_errors(), "check: {:?}", diags.items);
    (files, tables)
}
fn passes(source: &str) {
    let (files, tables) = checked(source);
    for report in run_tests(&files, &tables, None) {
        assert_eq!(
            report.status, "passed",
            "{}: {:?}",
            report.name, report.message
        );
    }
}

#[test]
fn indexed_iterable_is_evaluated_once() {
    passes(
        r#"
object type Counter = { n: i53 }
fn next(c: Counter) -> size {
    c.n += 1
    0
}
test "one evaluation" {
    let c = Counter { n: 0 }
    let xs = [[1, 2]]
    let mut sum = 0
    for x in xs[next(c)] { sum += x }
    assert c.n == 1
    assert sum == 3
}
"#,
    );
}

#[test]
fn iteration_reserves_local_and_value_field_collections() {
    for setup in ["let mut xs = [1, 2]", "let mut v = Rows { xs: [1, 2] }"] {
        let target = if setup.contains("Rows") { "v.xs" } else { "xs" };
        let source = format!(
            "value type Rows = {{ xs: List<i53> }}\ntest \"iteration\" {{\n{setup}\nfor x in {target} {{ {target}.push(x) }}\n}}"
        );
        let (files, tables) = checked(&source);
        let report = run_tests(&files, &tables, None).remove(0);
        assert!(
            report
                .message
                .unwrap_or_default()
                .contains("E_ITER_INVALIDATED")
        );
    }
}

#[test]
fn exclusive_inout_allows_lent_writes_but_rejects_alias_callbacks() {
    let base = r#"
object type Rows = { xs: List<i53> }
fn edit(inout xs: List<i53>, callback: fn() -> ()) {
    xs.push(3)
    callback()
}
"#;
    passes(&format!(
        "{base}\ntest \"lent write\" {{\nlet o = Rows {{ xs: [1, 2] }}\nedit(o.xs, || {{}})\nassert o.xs.len() == 3\n}}"
    ));
    let (files, tables) = checked(&format!(
        "{base}\ntest \"alias\" {{\nlet o = Rows {{ xs: [1, 2] }}\nlet alias = o\nedit(o.xs, || alias.xs.clear())\n}}"
    ));
    let report = run_tests(&files, &tables, None).remove(0);
    assert!(
        report
            .message
            .unwrap_or_default()
            .contains("E_ACCESS_CONFLICT")
    );
}

#[test]
fn move_leaves_a_hole_in_cells_fields_and_elements() {
    let mut heap = Heap::default();
    for value in [Value::int(7), Value::List(vec![Value::int(1)])] {
        let p = heap.cell(value.clone());
        heap.take(&p).unwrap();
        assert_eq!(heap.read(&p).unwrap_err().code, "E_USE_AFTER_MOVE");
        heap.write(&p, value.clone()).unwrap();
        assert_eq!(heap.read(&p).unwrap(), value);
        let parent = heap.cell(Value::List(vec![value.clone()]));
        let mut p = parent.clone();
        p.path.push(Projection::Index(0));
        heap.take(&p).unwrap();
        assert_eq!(heap.read(&p).unwrap_err().code, "E_USE_AFTER_MOVE");
        assert_eq!(heap.read(&parent).unwrap_err().code, "E_USE_AFTER_MOVE");
        heap.write(&p, value.clone()).unwrap();
        assert!(heap.read(&parent).is_ok());
        let obj = heap.object(DefId(5), vec![("x".into(), value)]);
        let mut p = Place::root(obj.reference().unwrap());
        p.path.push(Projection::Field("x".into()));
        heap.take(&p).unwrap();
        assert_eq!(heap.read(&p).unwrap_err().code, "E_USE_AFTER_MOVE");
    }
}

#[test]
fn constant_object_identity_is_cached() {
    // The current checker rejects object constants; exercise Pilot's defensive path.
    let file = parsed(
        r#"
object type Counter = { n: i53 }
const C: Counter = Counter { n: 0 }
test "constant identity" {
    let a = C
    let b = C
    assert a == b
    a.n = 9
    assert b.n == 9
}
"#,
    );
    let report = run_tests(&[file], &Tables::default(), None).remove(0);
    assert_eq!(report.status, "passed", "{:?}", report.message);
}

#[test]
fn derived_object_clone_allocates_and_preserves_nested_handles() {
    let mut world = World::default();
    let inner = world.heap.object(DefId(1), vec![]);
    let a = world.heap.object(
        DefId(2),
        vec![
            ("inner".into(), inner.clone()),
            ("xs".into(), Value::List(vec![Value::int(1)])),
        ],
    );
    let b = builtins::invoke(&mut world, 0, "derive.clone", &mut [a.clone()]).unwrap();
    assert_ne!(a, b);
    let mut p = Place::root(b.reference().unwrap());
    p.path.push(Projection::Field("inner".into()));
    assert_eq!(world.heap.read(&p).unwrap(), inner);
    p.path = vec![Projection::Field("xs".into())];
    world.heap.write(&p, Value::List(vec![])).unwrap();
    p.root = a.reference().unwrap();
    assert_eq!(
        world.heap.read(&p).unwrap(),
        Value::List(vec![Value::int(1)])
    );
}

#[test]
fn local_view_binding_is_explicitly_unsupported() {
    let file = parsed("test \"view\" {\nlet xs = [1]\nlet v: []i53 = xs\n}");
    let report = run_tests(&[file], &Tables::default(), None).remove(0);
    assert!(
        report
            .message
            .unwrap()
            .contains("E_UNSUPPORTED: local-view-binding")
    );
}
