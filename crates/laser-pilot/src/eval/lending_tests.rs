use super::{review_tests::checked, *};

fn report(source: &str) -> (String, Option<String>) {
    let (files, tables) = checked(source);
    let report = run_tests(&files, &tables, None).remove(0);
    (report.status, report.message)
}

// Builtin receivers are lent out of their place for one call instead of
// copied; the program must observe exactly what the copying path produced.
#[test]
fn lent_receivers_mutate_and_read_in_place() {
    let (status, message) = report(
        r#"
object type Rows = { xs: List<i53>, n: i53 }
value type Pair = { a: List<i53>, b: List<i53> }
fn fill(inout xs: List<i53>) {
    xs.push(1)
    xs.push(2)
    xs.insert(0, 0)
}
fn total(xs: []i53) -> i53 {
    let mut t: i53 = 0
    let mut i: size = 0
    while i < xs.len() {
        t += xs[i]
        i += 1
    }
    t
}
test "in place" {
    let mut local: List<i53> = List.empty()
    fill(local)
    assert local == [0, 1, 2]
    assert local.len() == 3
    assert local.first() == Some(0)
    assert local.get(2) == Some(2)
    assert total(local) == 3
    let rows = Rows { xs: [5], n: 0 }
    rows.xs.push(6)
    fill(rows.xs)
    assert rows.xs == [0, 5, 6, 1, 2]
    assert rows.xs.last() == Some(2)
    let mut p = Pair { a: [1], b: [2] }
    let a = p.a
    p.b.push(3)
    assert p.b == [2, 3]
    assert p.b.len() == 2
    assert a == [1]
}
"#,
    );
    assert_eq!(status, "passed", "{message:?}");
}

#[test]
fn lent_receivers_keep_access_conflicts() {
    for body in ["assert a.xs.len() == 1", "a.xs.push(2)"] {
        let (status, message) = report(&format!(
            r#"
object type Rows = {{ xs: List<i53> }}
fn edit(inout xs: List<i53>, callback: fn() -> () ! {{alloc, trap}}) {{ callback() }}
test "lent field" {{
    let a = Rows {{ xs: [1] }}
    edit(a.xs, || {{ {body} }})
}}
"#
        ));
        assert_ne!(status, "passed", "{body}");
        assert!(
            message
                .as_deref()
                .is_some_and(|m| m.contains("E_ACCESS_CONFLICT")),
            "{body}: {message:?}"
        );
    }
}

#[test]
fn refused_in_place_mutation_traps_like_the_copy() {
    let (status, message) = report(
        r#"
test "insert past the end" {
    let mut xs: List<i53> = [1]
    xs.insert(5, 0)
}
"#,
    );
    assert_ne!(status, "passed");
    assert!(message.unwrap().contains("E_INDEX_OUT_OF_RANGE"));
}

#[test]
fn streaming_caller_buffer_view_expires_each_iteration() {
    let (status, message) = report(include_str!(
        "../../../../tests/native/streaming_allocations.lsr"
    ));
    assert_eq!(status, "passed", "{message:?}");
}
