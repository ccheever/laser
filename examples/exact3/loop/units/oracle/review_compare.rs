pub(super) fn lo_review_compare() -> usize {
    let mut seed = 0x9baef112u64;
    let mut draw = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed ^ (seed >> 33)
    };
    let mut inputs = lo_review_inputs();
    for _ in 0..1_000_000 {
        let n = draw() as usize % inputs.len();
        let (u, command) = &mut inputs[n];
        u.measured_ms = match draw() % 4 {
            0 => None,
            1 => Some(3498 + draw() % 6),
            _ => Some(draw()),
        };
        u.id = format!("unit_λ{:x}", draw());
        if let Some(s) = u.prepare.as_mut() {
            if s.len() > 48 {
                s.clear();
            }
            s.push(['x', ' ', '\r', '\t', '\n', '/', 'λ'][draw() as usize % 7]);
        }
        assert_eq!(
            lo_review(u, command.clone()),
            lo_review_stock::run(u, command.clone())
        );
    }
    1_000_000
}
