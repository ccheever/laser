pub(super) fn lo_scope_compare() -> usize {
    let samples = lo_scope_inputs();
    let mut seed = 0x5ca11ab1effu64;
    let mut draw = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed ^ (seed >> 33)
    };
    for _ in 0..1_000_000 {
        let a = &samples[draw() as usize % samples.len()];
        let b = &samples[draw() as usize % samples.len()];
        let mut step = Step {
            joined: None,
            assignments: a.assignments.clone(),
            words: b.words.clone(),
        };
        if draw() % 2 == 0 {
            let at = draw() as usize % (a.words.len() + 1);
            step.words.extend_from_slice(&a.words[at..]);
        }
        if draw() % 3 == 0 && !step.words.is_empty() {
            let at = draw() as usize % step.words.len();
            step.words[at].push(['x', '-', '=', '&', ' ', 'λ'][draw() as usize % 6]);
        }
        assert_eq!(lo_reference(&step), lo_scope_step(&step));
    }
    1_000_000
}
