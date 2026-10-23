use key_encoder::{decode, encode, Value};

#[test]
fn withheld_empty_input_and_tuples() {
    assert_eq!(decode(&[]), Some(vec![]));
    let mut out = Vec::new();
    encode(&[], &mut out);
    assert!(out.is_empty());
    let tuple = vec![Value::Int(42), Value::String("x\0y\0".into()), Value::Bool(true), Value::Null, Value::Int(-42), Value::String(String::new())];
    let mut enc = Vec::new();
    encode(&tuple, &mut enc);
    assert_eq!(decode(&enc), Some(tuple));
}

#[test]
fn withheld_order_across_types_and_extremes() {
    let ordered = vec![Value::Null, Value::Bool(false), Value::Bool(true), Value::Int(i64::MIN), Value::Int(-2), Value::Int(-1), Value::Int(0), Value::Int(1), Value::Int(255), Value::Int(256), Value::Int(i64::MAX), Value::String("".into()), Value::String("\0".into()), Value::String("\0\0".into()), Value::String("a".into()), Value::String("a\0".into()), Value::String("ab".into()), Value::String("b".into()), Value::String("λ".into()), Value::String("😀".into())];
    let mut previous: Option<Vec<u8>> = None;
    for value in ordered {
        let mut enc = Vec::new();
        encode(std::slice::from_ref(&value), &mut enc);
        assert_eq!(decode(&enc), Some(vec![value.clone()]));
        if let Some(before) = &previous { assert!(before < &enc); }
        previous = Some(enc);
    }
}

#[test]
fn withheld_malformed_inputs_beyond_the_worked_examples() {
    assert!(decode(&[2, 128, 0, 0, 0, 0, 0, 0]).is_none());
    assert!(decode(&[3, 0, 255]).is_none());
    assert!(decode(&[3, 97, 0, 2, 0, 0]).is_none());
    assert!(decode(&[3, 255, 254, 0, 0]).is_none());
    assert!(decode(&[0, 4]).is_none());
    assert!(decode(&[1, 0, 1]).is_none());
    assert!(decode(&[3, 0, 0, 2]).is_none());
    assert!(decode(&[3, 237, 160, 128, 0, 0]).is_none());
}
