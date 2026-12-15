pub(crate) fn digits(text: &str, radix: u32) -> Result<u128, bool> {
    let mut limbs = [0; 4];
    match st_k::st_digits(text.as_bytes(), radix, &mut limbs).unwrap() {
        0 => Err(false),
        2 => Err(true),
        1 => Ok(limbs
            .into_iter()
            .rev()
            .fold(0u128, |n, d| n << 32 | u128::from(d))),
        _ => unreachable!(),
    }
}

fn decimal(text: &str, exponent: bool) -> bool {
    st_k::st_decimal(text.as_bytes(), exponent).unwrap()
}
