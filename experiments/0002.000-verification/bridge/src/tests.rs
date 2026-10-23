use super::*;

const SOURCE: &str = include_str!("../../../../examples/key_encoder/codec.lsr");

fn ir(source: &str) -> Json {
    extract("fixture.lsr", source).unwrap()
}
fn kernel(ir: &Json, name: &str) -> Json {
    let mut kernel = ir.get(name).unwrap().clone();
    if let Json::Object(entries) = &mut kernel {
        entries.retain(|(key, _)| key != "selected_span");
    }
    kernel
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

#[test]
fn original_exports_source_terms_and_real_primitive_types() {
    let output = ir(SOURCE);
    let encoder = output.get("encode").unwrap();
    let decoder = output.get("decode").unwrap();
    assert_eq!(encoder.get("tag").unwrap().as_i64(), Some(2));
    assert_eq!(
        encoder.get("loop").unwrap().get("end").unwrap().as_i64(),
        Some(8)
    );
    assert_eq!(
        decoder.get("loop").unwrap().get("end").unwrap().as_i64(),
        Some(7)
    );
    let nodes = output.get("expression_nodes").unwrap().as_array().unwrap();
    for (role, path, expected_type) in [
        ("encode.shift", vec![], "i64"),
        ("encode.shift", vec![2], "i53"),
        ("decode.high", vec![2], "u8"),
        ("decode.step", vec![], "i64"),
    ] {
        let path = Json::Array(path.into_iter().map(|i: u32| i.into()).collect());
        let entry = nodes
            .iter()
            .find(|node| {
                node.get("role").and_then(Json::as_str) == Some(role)
                    && node.get("path") == Some(&path)
            })
            .unwrap();
        assert_eq!(entry.get("type").unwrap().as_str(), Some(expected_type));
    }
}

#[test]
fn binding_renames_preserve_normalized_kernels() {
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
    assert_eq!(kernel(&original, "encode"), kernel(&renamed, "encode"));
    assert_eq!(kernel(&original, "decode"), kernel(&renamed, "decode"));
}

#[test]
fn arithmetic_reassociation_is_extracted_without_replacing_the_formula() {
    let original = ir(SOURCE);
    let edited = ir(&SOURCE.replace("((7 - i) * 8)", "(56 - i * 8)"));
    let new_shift = edited.get("encode").unwrap().get("shift").unwrap();
    assert_ne!(
        original.get("encode").unwrap().get("shift"),
        Some(new_shift)
    );
    assert_eq!(
        new_shift,
        &array(vec![
            string("cast"),
            string("i64"),
            array(vec![
                string("binary"),
                string("-"),
                array(vec![string("int"), 56u32.into()]),
                array(vec![
                    string("binary"),
                    string("*"),
                    array(vec![string("var"), string("i")]),
                    array(vec![string("int"), 8u32.into()])
                ])
            ])
        ])
    );
}

#[test]
fn wrong_byte_order_changes_the_exported_term() {
    let original = ir(SOURCE);
    let edited = ir(&SOURCE.replace("((7 - i) * 8)", "(i * 8)"));
    assert_ne!(
        original.get("encode").unwrap().get("shift"),
        edited.get("encode").unwrap().get("shift")
    );
}

#[test]
fn inserted_effects_and_unmodeled_control_are_rejected() {
    for edited in [
        SOURCE.replace("out.push(2)", "out.push(2)\n        out.push(9)"),
        SOURCE.replace(
            "let shift = ((7 - i) * 8) as i64",
            "let shift = {\n            out.push(9)\n            ((7 - i) * 8) as i64\n          }",
        ),
        SOURCE.replace(
            "n = n * 256 + input[offset] as i64",
            "values.push(Value.Null)\n          n = n * 256 + input[offset] as i64",
        ),
        SOURCE.replace("byte ^ 128", "out.push(9)\n            byte ^ 128"),
        SOURCE.replace(
            "for i in 0..8 {",
            "for i in 0..8 {\n          if i == 3 { break }",
        ),
    ] {
        assert!(extract("effect.lsr", &edited).is_err());
    }
}

#[test]
fn selected_envelope_and_runtime_type_changes_are_rejected() {
    for edited in [
        SOURCE.replace("inout out: List<u8>", "own out: List<u8>"),
        SOURCE.replace("Int(i64)", "Int(u64)"),
        SOURCE.replace("offset += 1\n    match tag", "offset += 2\n    match tag"),
        SOURCE.replace("match value {", "out.push(9)\n    match value {"),
        format!("{SOURCE}\nfn extra() ! {{}} {{}}\n"),
    ] {
        assert!(extract("envelope.lsr", &edited).is_err());
    }
}

#[test]
fn decoder_literal_high_index_is_rejected() {
    let source = SOURCE.replace("(input[offset] ^ 128)", "(input[0] ^ 128)");
    let error = extract("literal-high-index.lsr", &source).unwrap_err();
    assert!(error.contains("require exactly input[offset]"), "{error}");
}

#[test]
fn decoder_literal_loop_index_is_rejected() {
    let source = SOURCE.replace(
        "n = n * 256 + input[offset] as i64",
        "n = n * 256 + input[0] as i64",
    );
    let error = extract("literal-loop-index.lsr", &source).unwrap_err();
    assert!(error.contains("require exactly input[offset]"), "{error}");
}

#[test]
fn decoder_absolute_offset_arithmetic_and_condition_are_rejected() {
    for high in [
        "((input[offset] ^ 128) as i64) + (offset as i64)",
        "if offset == 0 { (input[offset] ^ 128) as i64 } else { 0 as i64 }",
    ] {
        let source = SOURCE.replace("(input[offset] ^ 128) as i64", high);
        let error = extract("absolute-offset.lsr", &source).unwrap_err();
        assert!(error.contains("cannot observe input/offset"), "{error}");
    }
}
