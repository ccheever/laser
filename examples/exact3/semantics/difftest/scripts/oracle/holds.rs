pub(crate) fn dt_lines(lines: &[String]) -> (Vec<u8>, Vec<u32>) {
    let mut text = Vec::new();
    let mut ends = Vec::new();
    for line in lines {
        text.extend(line.as_bytes());
        ends.push(text.len().try_into().unwrap());
    }
    (text, ends)
}

pub(crate) fn state_holds(
    got: Option<&str>, comparison: contract_syntax::StateComparison, values: &[String],
) -> bool {
    use contract_syntax::StateComparison as C;
    let mode = match comparison { C::Equal => 0, C::In => 1, C::AtLeast => 2, C::AtMost => 3 };
    let (text, ends) = dt_lines(values);
    crate::dt_ffi::dt_script_holds(got.is_some(), got.unwrap_or("").as_bytes(), mode, &text, &ends).unwrap()
}
