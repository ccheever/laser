use super::review_tests::checked;
use super::*;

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
fn d3_records_generics_tagged_enums_and_nested_options_use_checked_types() {
    passes(
        r#"
#[derive(Schema)] value type Pair<T: Schema> = { first: T, second: Option<T> }
#[derive(Schema)] frozen type Stamp = { code: u8 }
#[derive(Schema)] enum Event<T: Schema> { Idle, Tuple(T, bool), Named { tag: string, row: Pair<T> } }
fn wire<T: Schema>(x: T) -> List<u8> {
    let mut out = List.empty()
    json.encode(x, out)
    out
}
fn bytes(xs: []u8) -> bytes { xs.to_bytes() }
test "generic record and enum mapping" {
    let limits = json.limits()
    let row = json.decode<Pair<i53>>(b"{\"second\":{\"tag\":\"Some\",\"payload\":[2]},\"first\":1}", limits).unwrap()
    assert row.first == 1
    assert row.second.unwrap() == 2
    let mut out = List.empty()
    json.encode(row, out)
    assert bytes(out) == b"{\"first\":1,\"second\":{\"tag\":\"Some\",\"payload\":[2]}}"
    assert wire(row) == out
    let event = Event.Named { tag: "data", row }
    let decoded = json.from_value<Event<i53>>(json.to_value(event)).unwrap()
    assert decoded == event
    assert json.decode<Event<i53>>(b"{\"tag\":\"Idle\"}", limits).unwrap() == Event.Idle
    assert json.decode<Event<i53>>(b"{\"tag\":\"Tuple\",\"payload\":[3,true]}", limits).unwrap() == Event.Tuple(3,true)
    let nested: Option<Option<i53>> = Some(None)
    let dynamic = json.to_value(nested)
    assert json.from_value<Option<Option<i53>>>(dynamic).unwrap() == nested
    assert json.from_value<Result<i53,string>>(json.to_value<Result<i53,string>>(Err("failure"))).unwrap() == Err("failure")
    let stamp = json.decode<Stamp>(b"{\"code\":255}", limits).unwrap()
    assert stamp.code == 255
}
"#,
    );
}

#[test]
fn d3_numeric_bytes_tuples_and_declared_map_keys_round_trip() {
    passes(
        r#"
#[derive(Schema)] value type Data = { signed: i64, unsigned: u64, blob: bytes, pair: (i32, ()), immutable: Frozen<i53> }
test "primitives" {
    let limits = json.limits()
    let row = json.decode<Data>(b"{\"signed\":\"-9223372036854775808\",\"unsigned\":\"18446744073709551615\",\"blob\":\"AP8=\",\"pair\":[-2147483648,null],\"immutable\":7}", limits).unwrap()
    assert row.signed == -9223372036854775808
    assert row.unsigned == 18446744073709551615
    assert row.blob.len() == 2 as size
    assert row.blob[0] == 0
    assert row.blob[1] == 255
    let (left, unit) = row.pair
    assert left == -2147483648
    assert unit == ()
    assert json.from_value<Data>(json.to_value(row)).unwrap() == row
    let mut out = List.empty()
    json.encode<i53>(1, out)
    assert json.decode<i53>(out, limits).unwrap() == 1
    assert json.decode<i8>(b"128", limits) == Err(JsonError.Inexact)
    assert json.decode<u32>(b"-1", limits) == Err(JsonError.Inexact)
    assert json.decode<size>(b"9007199254740992", limits) == Err(JsonError.Inexact)
    assert json.decode<i53>(b"1.2300e+04", limits).unwrap() == 12300
    assert json.decode<i64>(b"\"01\"", limits).is_err()
    assert json.decode<i64>(b"\"+1\"", limits).is_err()
    assert json.decode<i64>(b"\"-0\"", limits).is_err()
    assert json.decode<u64>(b"\"18446744073709551616\"", limits).is_err()
    assert json.decode<bytes>(b"\"AB==\"", limits).is_err()
    assert json.decode<bytes>(b"\"=AAA\"", limits).is_err()
}
test "maps" {
    let limits = json.limits()
    let empty: Map<i53, string> = Map.empty()
    let mut out = List.empty()
    json.encode(empty, out)
    assert out == [91,93]
    assert json.decode<Map<i53, string>>(out, limits).unwrap().len() == 0 as size
    let ordered = json.decode<Map<string, i53>>(b"{\"z\":1,\"a\":2}", limits).unwrap()
    assert ordered.entries() == [("a",2),("z",1)]
    let numeric = json.decode<Map<i53, string>>(b"[[2,\"b\"],[1,\"a\"]]", limits).unwrap()
    assert numeric.entries() == [(1,"a"),(2,"b")]
    assert json.decode<Map<i53, string>>(b"[[1,\"a\"],[1,\"b\"]]", limits).is_err()
    assert json.decode<Map<string, i53>>(b"{\"a\":1,\"a\":2}", limits).is_err()
    let hashed = json.decode<HashMap<string, i53>>(b"{\"z\":1,\"a\":2}", limits).unwrap()
    assert hashed.entries() == [("z",1),("a",2)]
}
"#,
    );
}

#[test]
fn closed_shapes_name_unknown_duplicate_missing_and_nested_paths() {
    passes(
        r#"
#[derive(Schema)] value type Row = { n: i53 }
#[derive(Schema)] value type Outer = { rows: List<Row> }
#[derive(Schema)] enum E { Empty, One(i53), Fields { value: string } }
fn path(err: JsonError) -> string {
    match err { JsonError.Shape { path, expected } => path, _ => "wrong error" }
}
test "closed shapes" {
    let limits = json.limits()
    let bad = json.decode<Outer>(b"{\"rows\":[{\"n\":1,\"extra\":2}]}", limits)
    match bad { Err(e) => {assert path(e) == "$.rows[0].extra"}, Ok(_) => {assert false} }
    let duplicate = json.decode<Row>(b"{\"n\":1,\"n\":2}", limits)
    match duplicate { Err(e) => {assert path(e) == "$.n"}, Ok(_) => {assert false} }
    let absent = json.decode<Row>(b"{}", limits)
    match absent { Err(e) => {assert path(e) == "$.n"}, Ok(_) => {assert false} }
    assert json.decode<E>(b"{\"tag\":\"Empty\",\"payload\":[]}", limits).is_err()
    assert json.decode<E>(b"{\"tag\":\"One\",\"payload\":[1,2]}", limits).is_err()
    assert json.decode<E>(b"{\"tag\":\"One\",\"payload\":[1],\"extra\":0}", limits).is_err()
    assert json.decode<Option<i53>>(b"{\"tag\":\"None\",\"payload\":[1]}", limits).is_err()
    assert json.decode<Option<i53>>(b"null", limits).is_err()
}
"#,
    );
}

#[test]
fn finite_float_mapping_rounds_f32_directly_and_preserves_signed_zero() {
    passes(
        r#"
test "floats" {
    let limits = json.limits()
    let small = json.decode<f32>(b"0.1", limits).unwrap()
    let mut out = List.empty()
    json.encode(small, out)
    assert out == [48,46,49]
    let mut negative = List.empty()
    json.encode(json.decode<f64>(b"-0", limits).unwrap(), negative)
    assert negative == [45,48]
    assert json.decode<f64>(b"1e400", limits).is_err()
    assert json.decode<f32>(b"1e40", limits).is_err()
    let tiny = json.decode<f32>(b"1e-50", limits).unwrap()
    assert tiny == 0.0
}
"#,
    );
}

#[test]
fn nonfinite_encode_rejects_before_writing_any_output() {
    let (files, tables) = checked(
        r#"test "nonfinite" {
    let mut out = List.empty()
    json.encode(1.0 / 0.0, out)
}"#,
    );
    let report = run_tests(&files, &tables, None).remove(0);
    assert_eq!(report.status, "trap");
    assert!(
        report
            .message
            .unwrap()
            .contains("JsonError.Shape at $: finite float")
    );
}

#[test]
fn generic_codec_instantiations_survive_calls_function_values_and_async_suspension() {
    passes(
        r#"
#[derive(Schema)] value type Row = { n: i53 }
fn read<T: Schema>(buf: bytes) -> Result<T, JsonError> { json.decode<T>(buf, json.limits()) }
fn make<T: Schema>(value: T) -> Value { json.to_value(value) }
async fn delayed<T: Schema>(own value: T) -> Value {
    let _ = await yield_now()
    json.to_value(value)
}
test "checked generic instantiations" {
    let row = read<Row>(b"{\"n\":7}").unwrap()
    assert row.n == 7
    let future = delayed(row)
    let value = await future
    assert json.from_value<Row>(value).unwrap() == row
    let decode = read<Row>
    assert decode(b"{\"n\":8}").unwrap().n == 8
    let encode = make<i53>
    assert json.from_value<i53>(encode(9)).unwrap() == 9
}
"#,
    );
}

#[test]
fn cyclic_objects_fail_encoding_instead_of_recursing_without_bound() {
    let (files, tables) = checked(
        r#"
#[derive(Schema)] object type Node = { next: Option<Node> }
test "cyclic schema" {
    let node = Node { next: None }
    node.next = Some(node)
    let mut out = List.empty()
    json.encode(node, out)
}
"#,
    );
    let report = run_tests(&files, &tables, None).remove(0);
    assert_eq!(report.status, "trap");
    assert!(report.message.unwrap().contains("acyclic Schema data"));
}

#[test]
fn schema_mapping_follows_nominal_definitions_when_names_shadow_builtins() {
    passes(
        r#"
#[derive(Schema)] value type Frozen = { n: i53 }
#[derive(Schema)] enum Option { None, Some(Frozen) }
test "nominal schema" {
    let row = json.decode<Frozen>(b"{\"n\":7}", json.limits()).unwrap()
    assert row.n == 7
    assert json.from_value<Frozen>(json.to_value(row)).unwrap() == row
    let event = Option.Some(row)
    assert json.from_value<Option>(json.to_value(event)).unwrap() == event
}
"#,
    );
}

#[test]
fn derived_schema_name_executes_for_records_and_generic_calls() {
    passes(
        r#"
#[derive(Schema)] value type Data = { n: i53 }
#[derive(Schema)] enum Event { Idle, Data(Data) }
fn name<T: Schema>(x: T) -> string { x.schema_name() }
test "schema names" {
    let data = Data { n: 1 }
    assert data.schema_name() == "Data"
    assert name(data) == "Data"
    assert name(Event.Idle) == "Event"
    assert name([1]) == "List<i53>"
}
"#,
    );
}

#[test]
fn typed_ingress_shares_parse_and_decode_work_budget() {
    passes(
        r#"
test "typed work" {
    let defaults = json.limits()
    assert defaults.max_work == 8388608 as size
    let parse_only = Limits { max_bytes: 1024, max_depth: 8, max_work: 2 }
    assert json.parse(b"0", parse_only).is_ok()
    assert json.decode<i53>(b"0", parse_only) == Err(JsonError.Limit { what: "max_work" })
    let collection_limit = { ..parse_only, max_work: 14 }
    assert json.decode<Set<i53>>(b"[1,2]", collection_limit) == Err(JsonError.Limit { what: "max_work" })
    let collection_ok = { ..collection_limit, max_work: 15 }
    assert json.decode<Set<i53>>(b"[1,2]", collection_ok).unwrap().len() == 2 as size
    let enough = { ..parse_only, max_work: 3 }
    assert json.decode<i53>(b"0", enough).unwrap() == 0
    region r {
        assert json.decode_in<i53>(r, b"0", parse_only) == Err(JsonError.Limit { what: "max_work" })
    }
}
"#,
    );
}
