use super::*;

const SOURCE: &str = include_str!("../../../../../examples/key_encoder/codec.lsr");

fn ir(source: &str) -> Json {
    extract("fixture.lsr", source).unwrap()
}

fn rename_identifier(source: &str, from: &str, to: &str) -> String {
    let mut output = String::new();
    let mut word = String::new();
    for ch in source.chars().chain(std::iter::once('\0')) {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            word.push(ch);
        } else {
            output.push_str(if word == from { to } else { &word });
            word.clear();
            if ch != '\0' {
                output.push(ch);
            }
        }
    }
    output
}

fn without_locations(value: &Json) -> Json {
    match value {
        Json::Object(entries) => Json::Object(
            entries
                .iter()
                .filter(|(key, _)| !matches!(key.as_str(), "span" | "selected_span"))
                .map(|(key, value)| (key.clone(), without_locations(value)))
                .collect(),
        ),
        Json::Array(entries) => array(entries.iter().map(without_locations).collect()),
        other => other.clone(),
    }
}

fn body<'a>(output: &'a Json, name: &str) -> &'a [Json] {
    output
        .get(name)
        .unwrap()
        .get("body")
        .unwrap()
        .as_array()
        .unwrap()
}

#[test]
fn complete_original_retains_guards_offsets_types_and_all_statements() {
    let output = ir(SOURCE);
    assert_eq!(
        output.get("schema").and_then(Json::as_str),
        Some("laser-codec-integer-complete-ir-v1")
    );
    assert_eq!(body(&output, "encode").len(), 2);
    let decode = body(&output, "decode");
    assert_eq!(decode.len(), 6);
    assert_eq!(decode[0].get("kind").and_then(Json::as_str), Some("if"));
    assert_eq!(
        decode[0]
            .get("condition")
            .unwrap()
            .get("right")
            .unwrap()
            .get("value")
            .and_then(Json::as_str),
        Some("8")
    );
    assert_eq!(
        decode[3].get("binding").and_then(Json::as_str),
        Some("offset")
    );
    let range = &decode[4];
    assert_eq!(range.get("type").and_then(Json::as_str), Some("i53"));
    assert_eq!(range.get("body").unwrap().as_array().unwrap().len(), 2);
    let ranges = output.get("integer_ranges").unwrap();
    assert_eq!(
        ranges
            .get("i53")
            .unwrap()
            .get("minimum")
            .and_then(Json::as_str),
        Some("-9007199254740991")
    );
    assert_eq!(
        ranges
            .get("size")
            .unwrap()
            .get("maximum")
            .and_then(Json::as_str),
        Some("9007199254740991")
    );
}

#[test]
fn guard_nine_and_absolute_zero_read_are_preserved_for_counterexamples() {
    let output = ir(&SOURCE.replace("input.len() - offset < 8", "input.len() - offset < 9"));
    assert_eq!(
        body(&output, "decode")[0]
            .get("condition")
            .unwrap()
            .get("right")
            .unwrap()
            .get("value")
            .and_then(Json::as_str),
        Some("9")
    );
    let output = ir(&SOURCE.replace("(input[offset] ^ 128)", "(input[0] ^ 128)"));
    let read = body(&output, "decode")[1]
        .get("value")
        .unwrap()
        .get("value")
        .unwrap()
        .get("left")
        .unwrap();
    assert_eq!(read.get("kind").and_then(Json::as_str), Some("index"));
    assert_eq!(
        read.get("index")
            .unwrap()
            .get("kind")
            .and_then(Json::as_str),
        Some("int")
    );
    assert_eq!(
        read.get("index")
            .unwrap()
            .get("value")
            .and_then(Json::as_str),
        Some("0")
    );
}

#[test]
fn additional_lets_early_returns_and_absolute_cursor_arithmetic_are_not_dropped() {
    let source = SOURCE.replace(
        "let high =",
        "let observed: size = offset\n        if observed == 1 { return None }\n        let high =",
    );
    let output = ir(&source);
    let decode = body(&output, "decode");
    assert_eq!(decode.len(), 8);
    assert_eq!(decode[1].get("kind").and_then(Json::as_str), Some("let"));
    assert_eq!(
        decode[1]
            .get("value")
            .unwrap()
            .get("binding")
            .and_then(Json::as_str),
        Some("offset")
    );
    assert_eq!(
        decode[2].get("then").unwrap().as_array().unwrap()[0]
            .get("kind")
            .and_then(Json::as_str),
        Some("return_none")
    );
    let source = SOURCE.replace(
        "(input[offset] ^ 128) as i64",
        "((input[offset] ^ 128) as i64) + (offset as i64)",
    );
    let output = ir(&source);
    let value = body(&output, "decode")[1].get("value").unwrap();
    assert_eq!(value.get("kind").and_then(Json::as_str), Some("binary"));
    assert_eq!(
        value
            .get("right")
            .unwrap()
            .get("value")
            .unwrap()
            .get("binding")
            .and_then(Json::as_str),
        Some("offset")
    );
}

#[test]
fn additional_pushes_are_represented_and_impure_expression_blocks_rejected() {
    let output = ir(&SOURCE.replace("out.push(2)", "out.push(2)\n        out.push(9)"));
    assert_eq!(body(&output, "encode").len(), 3);
    assert_eq!(
        body(&output, "encode")[1]
            .get("value")
            .unwrap()
            .get("value")
            .and_then(Json::as_str),
        Some("9")
    );
    let source = SOURCE.replace(
        "let shift = ((7 - i) * 8) as i64",
        "let shift = { out.push(9)\n            ((7 - i) * 8) as i64 }",
    );
    assert!(
        extract("impure.lsr", &source)
            .unwrap_err()
            .contains("unsupported complete expression")
    );
}

#[test]
fn negative_literal_uses_pilots_single_signed_literal_check() {
    let output = ir(&SOURCE.replace(
        "out.push(2)",
        "let minimum: i64 = -9223372036854775808\n        out.push(2)",
    ));
    let value = body(&output, "encode")[0].get("value").unwrap();
    assert_eq!(value.get("kind").and_then(Json::as_str), Some("int"));
    assert_eq!(
        value.get("value").and_then(Json::as_str),
        Some("-9223372036854775808")
    );
    assert_eq!(value.get("type").and_then(Json::as_str), Some("i64"));
    assert_eq!(
        value.get("source_form").and_then(Json::as_str),
        Some("negative_literal")
    );
}

#[test]
fn binding_renames_and_reassociation_remain_supported() {
    let original = ir(SOURCE);
    let mut renamed = SOURCE.to_string();
    for (from, to) in [
        ("i", "position"),
        ("n", "number"),
        ("shift", "bit_count"),
        ("byte", "octet"),
        ("high", "first"),
        ("offset", "cursor"),
        ("input", "encoded"),
        ("out", "destination"),
        ("values", "items"),
        ("value", "item"),
    ] {
        renamed = rename_identifier(&renamed, from, to);
    }
    let renamed = ir(&renamed);
    for branch in ["encode", "decode"] {
        assert_eq!(
            without_locations(original.get(branch).unwrap()),
            without_locations(renamed.get(branch).unwrap())
        );
    }
    let edited = ir(&SOURCE.replace("((7 - i) * 8)", "(56 - i * 8)"));
    assert_ne!(
        without_locations(original.get("encode").unwrap()),
        without_locations(edited.get("encode").unwrap())
    );
}

#[test]
fn unsupported_control_shadowing_and_envelope_changes_fail_closed() {
    for source in [
        SOURCE.replace(
            "let high =",
            "let mut offset: size = offset\n        let high =",
        ),
        SOURCE.replace(
            "for i in 0..8 {",
            "for i in 0..8 {\n          if i == 3 { break }",
        ),
        SOURCE.replace("offset += 1\n    match tag", "offset += 2\n    match tag"),
        SOURCE.replace("let high =", "let borrowed = input\n        let high ="),
        format!("{SOURCE}\nfn extra() ! {{}} {{}}\n"),
    ] {
        assert!(extract("unsupported.lsr", &source).is_err());
    }
}
