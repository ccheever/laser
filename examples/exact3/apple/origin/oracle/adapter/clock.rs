fn bracket_wall(
    elapsed: &mut impl FnMut() -> f64,
    wall: &mut impl FnMut() -> SystemTime,
) -> (SystemTime, f64) {
    let mut state = [0u64; 4];
    let mut dates = [UNIX_EPOCH; 8];
    loop {
        let before = elapsed();
        dates[state[0] as usize] = wall();
        if !ao_bracket(&mut state, before, elapsed()).unwrap() {
            return (dates[state[1] as usize], f64::from_bits(state[3]));
        }
    }
}

fn boot_clock(offset: f64, elapsed: f64) -> Result<f64, String> {
    match ao_boot(offset, elapsed).unwrap() {
        u64::MAX => {
            let start = ao_live(offset, elapsed).unwrap();
            Err(format!(
                "the launch clock reads {start} ms as the boot starts, past the clock range of {MAX_CLOCK_MS} ms; launch with a smaller clock"
            ))
        }
        word => Ok(f64::from_bits(word)),
    }
}
