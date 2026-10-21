use super::*;

fn limits(world: &mut World, bytes: usize, depth: usize) -> Value {
    world.heap.frozen(Value::Record {
        def: LIMITS,
        fields: vec![
            ("max_bytes".into(), Value::size(bytes)),
            ("max_depth".into(), Value::size(depth)),
            ("max_work".into(), Value::size(8 << 20)),
        ],
    })
}
fn parse(world: &mut World, text: &[u8], bound: Value) -> Value {
    invoke(
        world,
        "json.parse",
        &mut [Value::Bytes(text.to_vec().into()), bound],
    )
    .unwrap()
}
fn unwrap(value: Value) -> Value {
    let Value::Enum {
        def: RESULT,
        variant: 0,
        mut payload,
    } = value
    else {
        panic!("parse error: {value:?}")
    };
    payload.remove(0)
}
fn error_variant(value: Value) -> usize {
    let Value::Enum {
        def: RESULT,
        variant: 1,
        payload,
    } = value
    else {
        panic!("expected error: {value:?}")
    };
    let Value::Enum {
        def: JSON_ERROR,
        variant,
        ..
    } = payload[0]
    else {
        panic!("JsonError")
    };
    variant
}

#[test]
fn compact_round_trips_preserve_all_number_lexemes_and_object_order() {
    let mut world = World::default();
    let bound = invoke(&mut world, "json.limits", &mut []).unwrap();
    assert_eq!(
        field(&world, &bound, "max_bytes").unwrap(),
        Value::size(1 << 20)
    );
    assert_eq!(field(&world, &bound, "max_depth").unwrap(), Value::size(64));
    for (input, canonical) in [
        ("1e400", "1e400"),
        ("-0", "-0"),
        ("0.1", "0.1"),
        (
            "123456789012345678901234567890",
            "123456789012345678901234567890",
        ),
        (" [ true, null, false ] ", "[true,null,false]"),
        (
            r#" {"z":1.2300e+04,"a":1,"z":2} "#,
            r#"{"z":1.2300e+04,"a":1,"z":2}"#,
        ),
        (r#""\uD83D\uDE00\/\b\f\u0000""#, "\"😀/\\b\\f\\u0000\""),
        (r#""\\u0008""#, r#""\\u0008""#),
        ("\"λ😀\"", "\"λ😀\""),
    ] {
        let first = unwrap(parse(&mut world, input.as_bytes(), bound.clone()));
        let output = print(&world, &first).unwrap();
        assert_eq!(output, canonical, "{input}");
        let second = unwrap(parse(&mut world, output.as_bytes(), bound.clone()));
        assert!(world.heap.equal(&first, &second), "{input}");
    }
}

#[test]
fn rfc8259_rejects_bad_grammar_controls_utf8_and_surrogates() {
    let mut world = World::default();
    let bound = invoke(&mut world, "json.limits", &mut []).unwrap();
    for input in [
        "",
        " ",
        "//comment\n0",
        "[1,]",
        "{\"x\":1,}",
        "NaN",
        "Infinity",
        "+1",
        "01",
        "-01",
        "1.",
        ".1",
        "1e",
        "1e+",
        "1e-",
        "--1",
        "true false",
        "[1 2]",
        "{x:1}",
        "\"raw\nnewline\"",
        "\"\u{0}\"",
        r#""\uD800""#,
        r#""\uDC00""#,
        r#""\uD800\u0041""#,
        r#""\u+123""#,
        r#""\u00xz""#,
        r#""\x00""#,
        r#""\q""#,
    ] {
        assert_eq!(
            error_variant(parse(&mut world, input.as_bytes(), bound.clone())),
            0,
            "{input:?}"
        );
    }
    assert_eq!(error_variant(parse(&mut world, &[0xff], bound)), 0);
}

#[test]
fn byte_limit_precedes_allocations_and_container_depth_includes_empty_containers() {
    let mut world = World::default();
    let bound = limits(&mut world, 3, 64);
    let slots = world.heap.slots.len();
    assert_eq!(error_variant(parse(&mut world, b"1234", bound)), 1);
    assert_eq!(world.heap.slots.len(), slots);
    for depth in [0, 1, 2, 64] {
        let bound = limits(&mut world, 1024, depth);
        assert!(!parse(&mut world, b"0", bound.clone()).is_err());
        if depth > 0 {
            let input = format!("{}{}", "[".repeat(depth), "]".repeat(depth));
            let first = unwrap(parse(&mut world, input.as_bytes(), bound.clone()));
            let output = print(&world, &first).unwrap();
            let second = unwrap(parse(&mut world, output.as_bytes(), bound.clone()));
            assert!(world.heap.equal(&first, &second));
        }
        let input = format!("{}{}", "[".repeat(depth + 1), "]".repeat(depth + 1));
        assert_eq!(error_variant(parse(&mut world, input.as_bytes(), bound)), 1);
    }
}

#[test]
fn exact_decimal_conversion_never_rounds_through_a_double() {
    for (text, expected) in [
        ("NaN", None),
        ("+1", None),
        ("--1", None),
        ("01", None),
        ("0efoo", None),
        ("-0", Some(0)),
        ("0.000", Some(0)),
        ("0e999999999999999999999999", Some(0)),
        ("1.2300e+04", Some(12300)),
        ("12.00e-1", None),
        ("1200e-2", Some(12)),
        ("9007199254740991.0", Some(9007199254740991)),
        ("9007199254740991.1", None),
        ("1e400", None),
        ("1e-9999999999999999999999", None),
        ("1e-9223372036854775808", None),
    ] {
        assert_eq!(exact_integer(text), expected, "{text}");
    }
    let mut world = World::default();
    for (text, ok) in [
        ("9007199254740991", true),
        ("-9007199254740991", true),
        ("9007199254740992", false),
        ("0.1", false),
    ] {
        let n = number(&mut world, text.into());
        let value = invoke(&mut world, "number.to_i53", &mut [n]).unwrap();
        assert_eq!(!value.is_err(), ok, "{text}");
    }
    let n = number(&mut world, "1e400".into());
    assert_eq!(
        invoke(&mut world, "number.to_f64", &mut [n]).unwrap(),
        Value::Float(f64::INFINITY)
    );
    let n = number(&mut world, "0.1".into());
    assert_eq!(
        invoke(&mut world, "number.to_f64", &mut [n]).unwrap(),
        Value::Float(0.1)
    );
}

#[test]
fn work_limit_rejects_before_allocation_and_counts_parse_nodes() {
    let mut world = World::default();
    for (text, work, allowed) in [
        (b"0".as_slice(), 0, false),
        (b"0", 1, false),
        (b"    0", 2, false),
        (br#""abcdef""#, 3, false),
        (b"0", 2, true),
        (b"[0]", 4, false),
        (b"[0]", 5, true),
    ] {
        let bound = world.heap.frozen(Value::Record {
            def: LIMITS,
            fields: vec![
                ("max_bytes".into(), Value::size(1024)),
                ("max_depth".into(), Value::size(8)),
                ("max_work".into(), Value::size(work)),
            ],
        });
        let slots = world.heap.slots.len();
        let result = parse(&mut world, text, bound);
        assert_eq!(!result.is_err(), allowed, "{text:?}, budget {work}");
        if !allowed {
            assert_eq!(
                result,
                Value::err(error(1, vec![Value::string("max_work")]))
            );
            assert_eq!(world.heap.slots.len(), slots);
        }
    }
}
