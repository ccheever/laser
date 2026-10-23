use super::*;
use crate::{
    builtins,
    heap::Heap,
    place::{Place, Projection},
    value::*,
};
use laser_sema::DefId;

pub(super) fn parsed(source: &str) -> File {
    let mut diags = Diagnostics::new();
    let (file, _) = laser_syntax::parse_file(FileId(0), source, 0, &mut diags);
    assert!(!diags.has_errors(), "parse: {:?}", diags.items);
    file
}
pub(super) fn checked(source: &str) -> (Vec<File>, Tables) {
    let files = vec![parsed(source)];
    let mut diags = Diagnostics::new();
    let tables = laser_sema::check_package(&files, &mut diags);
    assert!(!diags.has_errors(), "check: {:?}", diags.items);
    (files, tables)
}
pub(super) fn unchecked(source: &str, expected: &[&str]) -> (Vec<File>, Tables) {
    let file = parsed(source);
    let mut diags = Diagnostics::new();
    laser_sema::check_package(std::slice::from_ref(&file), &mut diags);
    let mut codes: Vec<_> = diags
        .items
        .iter()
        .filter(|d| d.is_error())
        .map(|d| d.code)
        .collect();
    codes.sort();
    let mut expected = expected.to_vec();
    expected.sort();
    assert_eq!(
        codes, expected,
        "unchecked fixture diagnostics: {:?}",
        diags.items
    );
    assert!(
        !expected.is_empty(),
        "accepted fixtures must use checked tables"
    );
    (vec![file], Tables::default())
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
    for value in [Value::int(7), Value::List((vec![Value::int(1)]).into())] {
        let p = heap.cell(value.clone());
        heap.take(&p).unwrap();
        assert_eq!(heap.read(&p).unwrap_err().code, "E_USE_AFTER_MOVE");
        heap.write(&p, value.clone()).unwrap();
        assert_eq!(heap.read(&p).unwrap(), value);
        let parent = heap.cell(Value::List((vec![value.clone()]).into()));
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
fn derived_object_clone_copies_the_handle_and_preserves_identity() {
    let mut world = World::default();
    let inner = world.heap.object(DefId(1), vec![]);
    let a = world.heap.object(
        DefId(2),
        vec![
            ("inner".into(), inner.clone()),
            ("xs".into(), Value::List((vec![Value::int(1)]).into())),
        ],
    );
    let b = builtins::invoke(&mut world, 0, "derive.clone", &mut [a.clone()]).unwrap();
    assert_eq!(a, b);
    let mut p = Place::root(b.reference().unwrap());
    p.path.push(Projection::Field("inner".into()));
    assert_eq!(world.heap.read(&p).unwrap(), inner);
    p.path = vec![Projection::Field("xs".into())];
    world.heap.write(&p, Value::List((vec![]).into())).unwrap();
    p.root = a.reference().unwrap();
    assert_eq!(world.heap.read(&p).unwrap(), Value::List((vec![]).into()));
}

#[test]
fn local_view_binding_lends_the_backing_until_last_use() {
    // P27 replaces the former unsupported local view with a real reservation.
    let file = parsed("test \"view\" {\nlet xs = [1]\nlet v: []i53 = xs\nassert v[0] == 1\n}");
    let report = run_tests(&[file], &Tables::default(), None).remove(0);
    assert_eq!(report.status, "passed", "{:?}", report.message);
}

#[test]
fn direct_view_binding_place_faults_have_the_initializer_span() {
    // The checker rejects direct List-to-view bindings; exercise both the
    // place-formation and backing-read paths without widening that subset.
    for (source, initializer) in [
        (
            include_str!("../../../../tests/conformance/evaluation/view_missing_row.lsr"),
            "rows[5].cells",
        ),
        (
            "test \"missing list\" {\nlet rows = [[1]]\nlet view: []i53 = rows[5]\n}",
            "rows[5]",
        ),
    ] {
        let (files, tables) = unchecked(source, &["E_TYPE_MISMATCH"]);
        let report = run_tests(&files, &tables, None).remove(0);
        assert_eq!(report.status, "trap");
        assert!(report.message.unwrap().starts_with("E_INDEX_OUT_OF_RANGE:"));
        let start = source.find(initializer).unwrap() as u32;
        assert_eq!(
            report.span,
            Some(Span::new(
                FileId(0),
                start,
                start + initializer.len() as u32
            ))
        );
    }
}

#[test]
fn integer_try_from_uses_each_destination_type() {
    use laser_sema::types::IntKind;
    for kind in [
        IntKind::I8,
        IntKind::I16,
        IntKind::I32,
        IntKind::I64,
        IntKind::U8,
        IntKind::U16,
        IntKind::U32,
        IntKind::U64,
        IntKind::I53,
        IntKind::Size,
    ] {
        let (lo, hi) = kind.range();
        for n in [lo - 1, lo, hi, hi + 1] {
            let value = crate::numbers::intrinsic(
                "try_from",
                &[
                    Value::Int { kind, value: 0 },
                    Value::Int {
                        kind: IntKind::I64,
                        value: n,
                    },
                ],
            )
            .unwrap();
            assert_eq!(
                value,
                if (lo..=hi).contains(&n) {
                    Value::some(Value::Int { kind, value: n })
                } else {
                    Value::none()
                }
            );
        }
        let file = parsed(&format!(
            "test \"conversion\" {{\nlet x = {}.try_from(1)\nassert x.is_some()\n}}",
            kind.name()
        ));
        let report = run_tests(&[file], &Tables::default(), None).remove(0);
        assert_eq!(report.status, "passed", "{:?}", report.message);
    }
}

#[test]
fn view_intrinsics_preserve_elements_and_check_bounds() {
    let mut world = World::default();
    for source in [
        Value::List(
            (vec![Value::Int {
                kind: laser_sema::types::IntKind::U8,
                value: 65,
            }])
            .into(),
        ),
        Value::Bytes(vec![65].into()),
    ] {
        assert_eq!(
            builtins::invoke(&mut world, 0, "view.len", &mut [source.clone()]).unwrap(),
            Value::size(1)
        );
        assert_eq!(
            builtins::invoke(&mut world, 0, "view.is_empty", &mut [source.clone()]).unwrap(),
            Value::Bool(false)
        );
        assert_eq!(
            builtins::invoke(
                &mut world,
                0,
                "view.get",
                &mut [source.clone(), Value::size(1)]
            )
            .unwrap(),
            Value::none()
        );
        assert_eq!(
            builtins::invoke(
                &mut world,
                0,
                "view.get",
                &mut [source.clone(), Value::size(0)]
            )
            .unwrap(),
            Value::some(Value::Int {
                kind: laser_sema::types::IntKind::U8,
                value: 65
            })
        );
        assert_eq!(
            builtins::invoke(&mut world, 0, "view.to_bytes", &mut [source.clone()]).unwrap(),
            Value::Bytes(vec![65].into())
        );
        assert_eq!(
            builtins::invoke(&mut world, 0, "view.to_list", &mut [source]).unwrap(),
            Value::List(
                (vec![Value::Int {
                    kind: laser_sema::types::IntKind::U8,
                    value: 65
                }])
                .into()
            )
        );
    }
}

#[test]
fn same_named_enums_in_distinct_modules_keep_resolved_identity() {
    let mut diags = Diagnostics::new();
    let (left, next) =
        laser_syntax::parse_file(FileId(0), "pub enum Message { Number(i53) }", 0, &mut diags);
    let (right, _) = laser_syntax::parse_file(
        FileId(1),
        "pub enum Message { Number(i53) }",
        next,
        &mut diags,
    );
    let files = vec![left, right];
    let tables = laser_sema::check_package_with_paths(
        &files,
        &[
            (FileId(0), "left/mod.lsr".into()),
            (FileId(1), "right/mod.lsr".into()),
        ],
        &mut diags,
    );
    assert!(!diags.has_errors(), "{:?}", diags.items);
    let program = Program::new(&files, &tables);
    let enums: Vec<_> = tables
        .defs
        .iter()
        .enumerate()
        .filter(|(_, d)| d.name == "Message" && d.kind == laser_sema::DefKind::Enum)
        .map(|(i, _)| DefId(i as u32))
        .collect();
    assert_eq!(enums.len(), 2);
    for parent in enums {
        let variant = tables.variants[&parent][0].0;
        assert_eq!(
            program.constructor_def(variant, vec![Value::int(7)]),
            Some(Value::Enum {
                def: parent,
                variant: 0,
                payload: vec![Value::int(7)]
            })
        );
    }
}

#[test]
fn host_console_remains_buffered() {
    let mut world = World::new("host", false);
    world.fresh_caps(true);
    let cap = Value::Cap(CapRef {
        set: 0,
        kind: CapKind::Console,
    });
    builtins::invoke(
        &mut world,
        0,
        "console.print",
        &mut [cap, Value::string("buffered")],
    )
    .unwrap();
    assert_eq!(world.stdout, "buffered");
    assert_eq!(world.caps[0].output, ["buffered"]);
}

#[test]
fn smoke_program_buffers_expected_output() {
    let (files, tables) = checked(
        r#"
value type Pair = { a: i53, b: i53 }
enum Choice { Left(i53), Right(i53) }
fn sum(pair: Pair) -> i53 { pair.a + pair.b }
fn pick(c: Choice) -> i53 {
  match c {
    Choice.Left(n) => n,
    Choice.Right(n) => n + 1,
  }
}
fn main(caps: Caps) -> Result<(), NetError> ! {io, alloc, trap} {
  let xs = [sum(Pair { a: 2, b: 3 }), 7]
  let mut total: i53 = 0
  for x in xs { total += x }
  let c = pick(Choice.Right(xs[1]))
  caps.console.print(`sum=${xs[0]} total=${total} pick=${c}\n`)
  Ok(())
}
"#,
    );
    let mut diags = Diagnostics::new();
    let report = run_main(&files, &tables, &mut diags);
    assert_eq!(report.status, "ok", "{:?}", diags.items);
    assert_eq!(report.stdout, "sum=5 total=12 pick=8\n");
}

#[test]
fn frozen_list_get_keeps_the_original_readonly_backing() {
    let mut world = crate::world::World::default();
    let frozen = world
        .heap
        .frozen(Value::List((vec![Value::int(1), Value::int(2)]).into()));
    let root = frozen.reference().unwrap();
    let view = builtins::invoke(&mut world, 0, "frozen.list_get", &mut [frozen]).unwrap();
    let Value::View { place, start, len } = view else {
        panic!("expected borrowed slice")
    };
    assert_eq!(place.root, root);
    assert!(place.readonly);
    assert_eq!((start, len), (0, 2));
    assert!(place.path.is_empty());
    let mut element = *place;
    element.path.push(Projection::Index(0));
    assert!(world.heap.write(&element, Value::int(9)).is_err());
    assert_eq!(world.heap.read(&element).unwrap(), Value::int(1));
}
