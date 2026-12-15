fn canon(x:f64)->u64 {
    crate::dt_ffi::dt_arith_canon(x.to_bits()).unwrap()
}
