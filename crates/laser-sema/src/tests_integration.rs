use super::*;

fn parsed(sources: &[(&str, &str)]) -> (Tables, Diagnostics) {
    let mut diags = Diagnostics::new();
    let mut files = vec![];
    let mut paths = vec![];
    let mut next = 0;
    for (n, (path, source)) in sources.iter().enumerate() {
        let id = FileId(n as u32);
        let (file, end) = laser_syntax::parse_file(id, source, next, &mut diags);
        files.push(file);
        paths.push((id, (*path).into()));
        next = end;
    }
    clean(&diags);
    let tables = check_package_with_paths(&files, &paths, &mut diags);
    (tables, diags)
}
pub(super) fn checked(source: &str) -> (Tables, Diagnostics) {
    parsed(&[("test.lsr", source)])
}
pub(super) fn errors(source: &str, expected: &[&str]) {
    let (_, diags) = checked(source);
    let mut actual = diags
        .items
        .iter()
        .filter(|d| d.is_error())
        .map(|d| d.code)
        .collect::<Vec<_>>();
    let mut expected = expected.to_vec();
    actual.sort();
    expected.sort();
    assert_eq!(actual, expected, "{:#?}", diags.items);
}

#[test]
fn directory_modules_share_private_items_and_import_directories() {
    let (_, d) = parsed(&[
        (
            "codec/first.lsr",
            "fn private() -> i53 { 1 }\npub fn answer() -> i53 ! {} { private() }",
        ),
        ("codec/second.lsr", "fn same_module() -> i53 { private() }"),
        (
            "tests.lsr",
            "import codec.{answer}\ntest \"directory\" { assert answer() == 1 }",
        ),
    ]);
    clean(&d);
}

#[test]
fn copyable_payloads_handles_and_function_fields() {
    errors(
        r#"
value type Pair<T> = { x: T, y: (i53, string) }
enum Choice { Empty, Pair(Pair<bool>) }
object type Listener = { callback: fn(i53) -> i53 ! {trap} }
fn consume(own c: Choice) {}
fn use_copy(c: Choice, listener: Listener) {
 consume(c)
 consume(c)
 let other = listener.clone()
 assert other == listener
 let callback = listener.callback.clone()
 assert callback(1) == listener.callback(1)
 let same = callback
 assert callback(2) == same(2)
 let list = [listener, other].clone()
}
"#,
        &[],
    );
    errors(
        r#"
value type Owned = { xs: List<i53> }
fn consume(own x: Owned) {}
fn bad(own x: Owned) { consume(x)
 consume(x) }
"#,
        &["E_USE_AFTER_MOVE"],
    );
}

#[test]
fn trait_policies_keep_float_and_derivation_boundaries() {
    errors(
        r#"
value type Plain = { n: i53 }
fn good(x: Plain) { let copy = x.clone()
 assert copy == x }
fn bad(x: Plain) { x.debug() }
fn float_comparison(x: f64, y: f64) { assert x < y }
fn float_hash(x: f64) { x.hash() }
"#,
        // §6 defines IEEE operators directly; float comparison does not require Ord.
        &["E_MISSING_BOUND", "E_MISSING_BOUND"],
    );
    errors(
        r#"
#[derive(Debug, Display, Ord, Hash, Default)]
value type Derived = { n: i53 }
fn good(x: Derived) {
 x.debug()
 x.display()
 x.hash()
 assert x < Derived.default()
}
"#,
        &[],
    );
}

#[test]
fn effect_subsumption_and_discarded_blocks() {
    errors(
        r#"
object type Callback = { f: fn(i53) ! {io} }
fn output() { let callback = Callback { f: |n: i53| () }
 callback.f(1)
 if true { 42 }
 for x in [1] { x }
 while false { 99 }
 match true { true => 1, false => false }
 42 }
test "discard" { 43 }
"#,
        // P5 discards the joined value; incompatible match arms still fail.
        &["E_TYPE_MISMATCH"],
    );
    let (_, d) = checked(
        r#"
fn wants(f: fn() ! {}) {}
fn bad(console: Console) { wants(|| console.print("x")) }
"#,
    );
    has(&d, "E_TYPE_MISMATCH");
    assert!(
        d.items
            .iter()
            .any(|d| d.message.contains("! {}") && d.message.contains("! {io}")),
        "{:#?}",
        d.items
    );
    errors("fn consumed() -> i53 { { true } }", &["E_TYPE_MISMATCH"]);
}

#[test]
fn literal_context_is_symmetric_and_accepts_integer_boundaries() {
    errors(
        r#"
fn numbers(n: size, x: i64) {
 let left = 1 + x
 let right = x + 1
 assert left == right
 let n1 = 1..n
 let n2 = n..1
 for i in 1..(n - 1) { let checked: size = i }
 let maximum: u64 = 18446744073709551615
 let minimum: i64 = -9223372036854775808
}
"#,
        &[],
    );
    errors(
        "fn bad(x: size, y: i64) { let range = x..y }",
        &["E_IMPLICIT_CONVERSION"],
    );
    errors(
        "fn bad() { let x: i64 = 9223372036854775808 }",
        &["E_TYPE_MISMATCH"],
    );
}

#[test]
fn views_borrow_only_at_default_parameters() {
    errors(
        r#"
fn view(xs: []u8) -> List<u8> {
 assert xs.len() >= 0
 assert xs.is_empty() || xs.get(0).is_some()
 let bytes = xs.to_bytes()
 for x in xs { assert x == xs[0] }
 xs.to_list()
}
fn mutable_view(xs: []mut u8) { xs.len() }
fn owned(own xs: List<u8>) {
 view(xs)
 view(xs)
 view([1, 2])
 view(b"abc")
 let f: fn([]u8) -> size = |view: []u8| view.len()
 f(xs)
 f(b"abc")
}
"#,
        &[],
    );
    errors(
        "fn owned(xs: List<u8>) {}\nfn bad(xs: []u8) { owned(xs) }",
        &["E_TYPE_MISMATCH"],
    );
    errors(
        "fn owns(own xs: []u8) {}\nfn bad(xs: List<u8>) { owns(xs) }",
        &["E_TYPE_MISMATCH"],
    );
}

#[test]
fn copyable_default_parameters_can_escape_but_views_cannot() {
    errors(
        r#"
object type Obj = { n: i53 }
fn escape(o: Obj, n: i53, console: Console, scope: Handle<Scope>) -> fn() -> i53 {
 let f = || n
 match scope.spawn(async { console.print("ok")
 assert o.n == n }) { Ok(task) => task.close(), Err(_) => () }
 f
}
"#,
        &[],
    );
    errors(
        r#"
fn bad(xs: []i53, scope: Handle<Scope>) {
 match scope.spawn(async { assert xs[0] == 1 }) { Ok(task) => task.close(), Err(_) => () }
}
"#,
        &["E_CLOSURE_CAPTURES_VIEW"],
    );
}

#[test]
fn resource_close_checks_fields_and_partial_moves_preserve_siblings() {
    errors(
        r#"
resource Child { fn close(own self) }
impl Child { fn close(own self) {} }
resource Parent { child: Child, fn close(own self) }
impl Parent { fn close(own self) { self.child.close() } }
value type Pair = { left: List<i53>, right: List<i53> }
fn good(own pair: Pair) {
 let a = pair.left
 let b = pair.right
}
"#,
        &[],
    );
    errors(
        r#"
value type Pair = { left: List<i53>, right: List<i53> }
fn bad(own pair: Pair) {
 let a = pair.left
 let b = pair.left
}
"#,
        &["E_USE_AFTER_MOVE"],
    );
    errors(
        "resource Child { fn close(own self) }
impl Child { fn close(own self) {} }\nresource Bad { child: Child, fn close(own self) }
impl Bad { fn close(own self) {} }",
        &["E_RESOURCE_UNCLOSED"],
    );
}

#[test]
fn transient_region_results_can_be_matched_and_promoted() {
    errors(
        r#"
value type Message = { rows: List<i53> }
enum Failure { Invalid }
fn decode(r: Region) -> Result<Message @r, Failure> { Ok(r.new(Message { rows: [1] })) }
fn good() -> List<i53> {
 region r {
  match decode(r) { Ok(message) => { let owned = promote(message)
 owned.rows }, Err(_) => [0] }
 }
}
"#,
        &[],
    );
    errors(
        r#"
value type Message = { rows: List<i53> }
fn bad() -> Message { region r { r.new(Message { rows: [1] }) } }
"#,
        &["E_REGION_ESCAPE"],
    );
}

#[test]
fn shorthand_variants_main_and_associated_functions() {
    errors(
        r#"
value type Thing = { n: i53 }
impl Thing { fn make(n: i53) -> Thing { Thing { n } } }
fn closed() -> Result<(), Closed> { Err(Closed) }
fn cancelled() -> Result<(), Cancelled> { Err(Cancelled) }
fn text(bytes: bytes) -> string { string.from_utf8(bytes.slice(0, bytes.len())).unwrap() }
async fn main(caps: Caps) {
 match closed() { Ok(_) => (), Err(Closed) => () }
 match cancelled() { Ok(_) => (), Err(Cancelled) => () }
 let t = Thing.make(1)
 let _ = await yield_now()
}
"#,
        &[],
    );
}

#[test]
fn await_and_async_cleanup_match_pilot_boundaries() {
    errors(
        "fn bad() { using scope = Scope.new() }",
        &["E_AWAIT_OUTSIDE_ASYNC"],
    );
    errors(
        "async fn good() { using scope = Scope.new()\n let _ = await yield_now() }",
        &[],
    );
    errors(
        "test \"bad\" { assert (await yield_now()).is_ok() }",
        &["E_UNSUPPORTED"],
    );
    errors(
        "async fn good() -> Result<(), Cancelled> { let result = (await yield_now())?\n Ok(result) }",
        &[],
    );
    errors("fn bad() { trace_census(\"bad\") }", &["E_UNSUPPORTED"]);
    errors(
        "test \"trace\" { trace_census(\"pending\")\n trace_notify(1, \"row\") }",
        &[],
    );
}

#[test]
fn resource_fields_must_be_closed_on_every_branch() {
    errors(
        r#"
resource Child { fn close(own self) }
impl Child { fn close(own self) {} }
resource Parent { child: Child, flag: bool, fn close(own self) }
impl Parent { fn close(own self) { if self.flag { self.child.close() } } }
"#,
        &["E_RESOURCE_UNCLOSED"],
    );
    errors(
        r#"
resource Child { fn close(own self) }
impl Child { fn close(own self) {} }
resource Parent { child: Child, flag: bool, fn close(own self) }
impl Parent { fn close(own self) {
 if self.flag { self.child.close() } else { self.child.close() }
} }
"#,
        &[],
    );
}

#[test]
fn nested_statement_await_cannot_hide_live_operands() {
    errors(
        "test \"nested\" { let n = 1 + { let result = await yield_now()\n 2 } }",
        &["E_UNSUPPORTED"],
    );
    errors(
        "test \"nested\" { let result = { let result = await yield_now()\n result } }",
        &[],
    );
}

#[test]
fn probes_allow_test_helpers_but_reject_production_reachability() {
    let helper = "fn helper() { trace_notify(1, \"row\") }\n";
    errors(&format!("{helper}test \"helper\" {{ helper() }}"), &[]);
    errors(
        &format!("{helper}fn main(caps: Caps) {{ helper() }}\ntest \"helper\" {{ helper() }}"),
        &["E_UNSUPPORTED"],
    );
}
#[test]
fn async_cleanup_is_checked_after_private_effect_inference() {
    errors(
        "resource R { fn close(own self) }\nimpl R { fn close(own self) { using scope = Scope.new() } }\nfn bad() { using r = R {} }",
        &["E_AWAIT_OUTSIDE_ASYNC", "E_AWAIT_OUTSIDE_ASYNC"],
    );
}

#[test]
fn copied_function_handles_preserve_view_capture_checks() {
    errors(
        "fn identity(own f: fn() -> i53) -> fn() -> i53 { let copy = f\n copy }",
        &[],
    );
    let callback = "type Callback = fn() -> i53 ! {trap}\n";
    errors(
        &format!(
            "{callback}fn bad(xs: []i53, flag: bool) -> Callback {{ let f = if flag {{ || xs[0] }} else {{ || 0 }}\n f }}"
        ),
        &["E_CLOSURE_CAPTURES_VIEW"],
    );
    errors(
        &format!("{callback}fn bad(xs: []i53) -> Callback {{ let f = || xs[0]\n || f() }}"),
        &["E_CLOSURE_CAPTURES_VIEW"],
    );
    errors(
        &format!(
            "{callback}fn identity(own f: Callback) -> Callback {{ f }}\nfn bad(xs: []i53) {{ identity(|| xs[0]) }}"
        ),
        &["E_CLOSURE_CAPTURES_VIEW"],
    );
    errors(
        &format!(
            "{callback}enum Wrapper {{ Callback(Callback) }}\nfn bad(xs: []i53) -> Wrapper {{ Wrapper.Callback(|| xs[0]) }}"
        ),
        &["E_CLOSURE_CAPTURES_VIEW"],
    );
    errors(
        &format!("{callback}fn bad(xs: []i53) -> (Callback, i53) {{ (|| xs[0], 0) }}"),
        &["E_CLOSURE_CAPTURES_VIEW"],
    );
}

#[test]
fn consumed_unit_blocks_still_require_unit_and_callback_branches_join_effects() {
    errors("fn bad() { let value: () = { 1 } }", &["E_TYPE_MISMATCH"]);
    errors(
        "fn good(flag: bool, x: i53) { let callback = match flag { true => || 0, false => || x + 1 }\n callback() }",
        &[],
    );
}

#[test]
fn effect_row_hints_do_not_hide_other_type_differences_or_reject_subsets() {
    let (_, diagnostics) =
        checked("fn wants(f: fn() ! {io, trap}) {}\nfn good() { wants(|| { assert false }) }");
    assert!(!diagnostics.has_errors(), "{:?}", diagnostics.items);
    let (_, diagnostics) = checked(
        "fn wants(f: fn(i53) ! {}) {}\nfn bad(console: Console) { wants(|s: string| console.print(s)) }",
    );
    has(&diagnostics, "E_TYPE_MISMATCH");
    assert!(
        diagnostics
            .items
            .iter()
            .all(|d| !d.message.contains("differ only in their effect rows"))
    );
}

#[test]
fn effect_row_repairs_preserve_required_body_effects() {
    for (expected, widened, missing) in [("io", "io, trap", true), ("", "trap", false)] {
        let signature = format!("fn wants(f: fn() ! {{{expected}}}) {{}}\n");
        let body = "fn call() { wants(|| { assert false }) }";
        let (_, diagnostics) = checked(&format!("{signature}{body}"));
        let errors = diagnostics
            .items
            .iter()
            .filter(|d| d.is_error())
            .collect::<Vec<_>>();
        assert_eq!(errors.len(), 1, "{:?}", diagnostics.items);
        let diagnostic = errors[0];
        assert_eq!(diagnostic.code, "E_TYPE_MISMATCH");
        assert!(
            diagnostic
                .message
                .contains("extra effects in found row: {trap}")
        );
        assert_eq!(
            diagnostic
                .message
                .contains("missing effects in found row: {io}"),
            missing
        );
        assert!(diagnostic.message.contains(&format!(
            "widen the expected type's effect row to `! {{{widened}}}`"
        )));
        assert!(!diagnostic.message.contains("annotate"));

        // Both advertised repairs must actually make the call type-check.
        let (_, repaired) = checked(&format!("fn wants(f: fn() ! {{{widened}}}) {{}}\n{body}"));
        assert!(!repaired.has_errors(), "{:?}", repaired.items);
        let (_, repaired) = checked(&format!("{signature}fn call() {{ wants(|| ()) }}"));
        assert!(!repaired.has_errors(), "{:?}", repaired.items);

        // Neither annotating away trap nor annotating the union fixes the original call.
        for annotation in [expected, widened] {
            let (_, invalid) = checked(&format!(
                "{signature}fn call() {{ let f: fn() ! {{{annotation}}} = || {{ assert false }}\n wants(f) }}"
            ));
            has(&invalid, "E_TYPE_MISMATCH");
        }
    }
    errors(
        "fn wants(f: fn() ! {io, trap}) {}\nfn call() { let f: fn() ! {io, trap} = || { assert false }\n wants(f) }",
        &[],
    );
}
