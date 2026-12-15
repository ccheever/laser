fn lower_dim(
    d: &Dimension,
    env: &Env,
    calc: &mut el::CalcTable,
    auto_default: LengthValue,
) -> LengthValue {
    let mut bytes = [0; 20];
    assert_eq!(
        cli_k::cli_layout_dimension(&crate::dimension_loan::pack(d, env), &mut bytes).unwrap(),
        20
    );
    let a = u64::from_le_bytes(bytes[4..12].try_into().unwrap());
    let b = u64::from_le_bytes(bytes[12..].try_into().unwrap());
    match bytes[0] {
        0 => auto_default,
        1 => LengthValue::Keyword(el::SizeKeyword::MinContent),
        2 => LengthValue::Keyword(el::SizeKeyword::MaxContent),
        3 => LengthValue::Keyword(el::SizeKeyword::FitContent),
        4 => LengthValue::Px(f32::from_bits(a as u32)),
        5 => LengthValue::Percent(f32::from_bits(a as u32)),
        6 => LengthValue::AuthoredPercent(el::AuthoredPercentage::from_basis_points(a as i32)),
        7 => LengthValue::Calc(calc.insert(CalcExpression {
            px: f64::from_bits(a),
            fraction: f64::from_bits(b),
            percent: Default::default(),
        })),
        _ => panic!("invalid K dimension"),
    }
}
