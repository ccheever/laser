use super::*;

const SOURCE: &str = include_str!("../../../../../examples/key_encoder/codec.lsr");

fn reports(source: &str, input: &str) -> Vec<Json> {
    run("fixture.lsr", source, &Json::parse(input).unwrap())
        .unwrap()
        .get("cases")
        .unwrap()
        .as_array()
        .unwrap()
        .to_vec()
}

#[test]
fn actual_pilot_appends_to_existing_encoder_prefix() {
    let result = reports(
        SOURCE,
        r#"{"cases":[{"kind":"encode","n":"-9223372036854775808","output":[19,255]}]}"#,
    );
    assert_eq!(
        result[0].get("status").and_then(Json::as_str),
        Some("Continue")
    );
    assert_eq!(
        result[0].get("output"),
        Some(&Json::parse("[19,255,2,0,0,0,0,0,0,0,0]").unwrap())
    );
}

#[test]
fn actual_pilot_preserves_arbitrary_prior_values_and_absolute_cursor() {
    let result = reports(
        SOURCE,
        r#"{"cases":[{"kind":"decode","input":[9,2,128,0,0,0,0,0,0,1,255],"offset":"2","output":[{"kind":"Null"},{"kind":"Bool","value":true},{"kind":"Int","value":"-7"},{"kind":"String","value":"prior"}]}]}"#,
    );
    assert_eq!(
        result[0].get("status").and_then(Json::as_str),
        Some("Continue")
    );
    assert_eq!(result[0].get("offset").and_then(Json::as_str), Some("10"));
    let values = result[0].get("output").unwrap().as_array().unwrap();
    assert_eq!(values.len(), 5);
    assert_eq!(values[0], Json::parse(r#"{"kind":"Null"}"#).unwrap());
    assert_eq!(
        values[4],
        Json::parse(r#"{"kind":"Int","value":"1"}"#).unwrap()
    );
    assert_eq!(
        result[0].get("input"),
        Some(&Json::parse("[9,2,128,0,0,0,0,0,0,1,255]").unwrap())
    );
}

#[test]
fn actual_pilot_reports_early_none_without_cursor_or_prefix_change() {
    let result = reports(
        SOURCE,
        r#"{"cases":[{"kind":"decode","input":[2,128,0],"offset":"1","output":[{"kind":"Int","value":"-7"}]}]}"#,
    );
    assert_eq!(result[0].get("status").and_then(Json::as_str), Some("None"));
    assert_eq!(result[0].get("offset").and_then(Json::as_str), Some("1"));
    assert_eq!(
        result[0].get("output"),
        Some(&Json::parse(r#"[{"kind":"Int","value":"-7"}]"#).unwrap())
    );
}

#[test]
fn actual_pilot_trap_retains_encoder_prefix_and_pretrap_append() {
    let source = SOURCE.replace("((7 - i) * 8)", "((8 - i) * 8)");
    let result = reports(
        &source,
        r#"{"cases":[{"kind":"encode","n":"1","output":[19,255]}]}"#,
    );
    assert_eq!(result[0].get("status").and_then(Json::as_str), Some("Trap"));
    assert_eq!(
        result[0].get("trap").and_then(Json::as_str),
        Some("E_OVERFLOW")
    );
    assert_eq!(
        result[0].get("output"),
        Some(&Json::parse("[19,255,2]").unwrap())
    );
    assert!(result[0].get("span").unwrap().as_array().is_some());
}

#[test]
fn actual_pilot_bounds_trap_retains_progress_and_output_prefix() {
    let source = SOURCE.replace("input.len() - offset < 8", "input.len() - offset < 7");
    let result = reports(
        &source,
        r#"{"cases":[{"kind":"decode","input":[2,128,0,0,0,0,0,0],"offset":"1","output":[{"kind":"String","value":"before"}]}]}"#,
    );
    assert_eq!(result[0].get("status").and_then(Json::as_str), Some("Trap"));
    assert_eq!(
        result[0].get("trap").and_then(Json::as_str),
        Some("E_INDEX_OUT_OF_RANGE")
    );
    assert_eq!(result[0].get("offset").and_then(Json::as_str), Some("8"));
    assert_eq!(
        result[0].get("output"),
        Some(&Json::parse(r#"[{"kind":"String","value":"before"}]"#).unwrap())
    );
}

#[test]
fn actual_source_guard_nine_and_index_zero_mutations_are_executed() {
    let input =
        r#"{"cases":[{"kind":"decode","input":[2,128,0,0,0,0,0,0,1],"offset":"1","output":[]}]}"#;
    let original = reports(SOURCE, input);
    let guard = reports(
        &SOURCE.replace("input.len() - offset < 8", "input.len() - offset < 9"),
        input,
    );
    assert_eq!(
        original[0].get("status").and_then(Json::as_str),
        Some("Continue")
    );
    assert_eq!(guard[0].get("status").and_then(Json::as_str), Some("None"));
    let index = reports(
        &SOURCE.replace("(input[offset] ^ 128)", "(input[0] ^ 128)"),
        input,
    );
    assert_ne!(original[0].get("output"), index[0].get("output"));
}

#[test]
fn invalid_numeric_and_source_inputs_fail_the_oracle() {
    for input in [
        r#"{"cases":[{"kind":"encode","n":"9223372036854775808","output":[]}]}"#,
        r#"{"cases":[{"kind":"encode","n":"1","output":[256]}]}"#,
    ] {
        assert!(run("fixture.lsr", SOURCE, &Json::parse(input).unwrap()).is_err());
    }
    assert!(source_program(&SOURCE.replace("for i in 0..8", "for i in unknown")).is_err());
}

#[test]
fn actual_size_primitives_check_host_length_and_cursor_arithmetic() {
    let probes = primitive_probes().unwrap();
    assert_eq!(
        probes.get("buffer_allocated").and_then(Json::as_bool),
        Some(false)
    );
    let cases = probes.get("cases").unwrap().as_array().unwrap();
    if usize::BITS == 64 {
        assert_eq!(
            cases[0].get("trap").and_then(Json::as_str),
            Some("E_OVERFLOW")
        );
    }
    assert_eq!(
        cases[1].get("trap").and_then(Json::as_str),
        Some("E_OVERFLOW")
    );
    assert_eq!(
        cases[2].get("value").and_then(Json::as_str),
        Some("9007199254740990")
    );
}

#[test]
fn actual_pilot_checks_signed_minimum_literal_directly() {
    let source = SOURCE.replace(
        "out.push(2)",
        "let minimum: i64 = -9223372036854775808\n        out.push(2)",
    );
    let result = reports(
        &source,
        r#"{"cases":[{"kind":"encode","n":"1","output":[]}]}"#,
    );
    assert_eq!(
        result[0].get("status").and_then(Json::as_str),
        Some("Continue")
    );
}
