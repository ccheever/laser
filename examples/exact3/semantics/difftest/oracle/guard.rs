include!(env!("DT_RNG"));
fn main() {
    let mut state = 0;
    assert_eq!(
        ffi::dt_rng_pick(&mut state, 0),
        Err(ffi::LaserError::ContractViolation)
    );
    println!("empty pick");
    assert_eq!(
        ffi::dt_rng_weighted(&mut state, &[]),
        Err(ffi::LaserError::ContractViolation)
    );
    assert_eq!(state, 0);
    println!("empty weights");
    assert_eq!(ffi::dt_rng_pick(&mut state, 1), Ok(0));
    println!("singleton pick");
    assert_eq!(ffi::dt_rng_weighted(&mut state, &[1]), Ok(0));
    println!("singleton weights");
}
