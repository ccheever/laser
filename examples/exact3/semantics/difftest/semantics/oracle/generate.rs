fn operand(rng: &mut Rng) -> f64 {
    f64::from_bits(crate::dt_ffi::dt_arith_operand(&mut rng.0).unwrap())
}
fn pair(rng: &mut Rng) -> (f64,f64) {
    let mut a=0;
    let b=crate::dt_ffi::dt_arith_pair(&mut rng.0,&mut a).unwrap();
    (f64::from_bits(a),f64::from_bits(b))
}
fn natural(rng: &mut Rng) -> u64 {
    crate::dt_ffi::dt_arith_natural(&mut rng.0).unwrap()
}
