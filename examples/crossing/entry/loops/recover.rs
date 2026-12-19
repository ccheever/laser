fn independent<const UNROLL: bool>(rows: &mut [&mut [u32]], seed: u32, _: u32) -> u32 {
    let first = control::scan::<UNROLL>(rows[0], seed);
    let next = if first == 0 {
        control::scan::<UNROLL>(rows[1], seed)
    } else {
        control::scan::<UNROLL>(rows[0], first)
    };
    if next == 0 {
        seed
    } else {
        control::scan::<UNROLL>(rows[1], next)
    }
}
