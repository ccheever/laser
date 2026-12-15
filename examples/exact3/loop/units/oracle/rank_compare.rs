pub(super) fn lo_generated_ranks() -> usize {
    let names = [
        "", "a", "ab", "a\0", "é", "aab", "aa", "🍏", "##", "a/", ":", "z",
    ];
    let mut draw = 0x7d27be57187c00abu64;
    let mut next = || {
        draw = draw.wrapping_mul(6364136223846793005).wrapping_add(1);
        draw ^ (draw >> 33)
    };
    for trial in 0..1_000_000 {
        let n = next() as usize % 20;
        let cases: LoCases = (0..n)
            .map(|_| {
                let name = names[next() as usize % names.len()];
                let cost = if trial % 2 == 0 { next() % 6 } else { next() };
                (name.into(), cost)
            })
            .collect();
        let k = lo_rank(&cases);
        let reference = lo_reference(cases);
        assert_eq!(k.0, reference.0, "leaders in trial {trial}");
        assert_eq!(
            k.1.to_bits(),
            reference.1.to_bits(),
            "median in trial {trial}"
        );
    }
    1_000_000
}
