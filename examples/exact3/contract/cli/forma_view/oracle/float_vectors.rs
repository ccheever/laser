fn float_vectors() {
    let f = exact_forma::check(
        "forma t\n\ntheme\n  dim: text-shadow = 1.75px space.sm\n",
        &contract_lower::forma_vocab(),
    )
    .unwrap();
    let exact_forma::Value::Shadow(s) = &f.tokens[0].values[0] else {
        panic!()
    };
    let mut one = s.list[0].clone();
    let samples = [
        0.,
        -0.,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(1),
        f64::from_bits(0xfff8000000000017),
        f64::MIN_POSITIVE,
        f64::MAX,
        1.75,
        -123.125,
    ];
    for value in samples {
        one.lengths[0] = exact_forma::ShadowLength::Px(value);
        let expected = json!(one_shadow_columns(s.text, &one));
        let loan = fv::shadow_loan(std::slice::from_ref(&one));
        let actual = loan.write(23, 1);
        for (name, col) in expected.as_object().unwrap() {
            let bits = |v: &Value| v["lengths"][0].as_f64().map(f64::to_bits);
            assert_eq!(bits(col), bits(&actual[name]), "input {value:?} {name}");
        }
        vector(23, 1, loan, expected);
    }
}
