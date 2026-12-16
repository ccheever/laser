include!("fixture.rs");

fn sample(label: &str, before: u64, after: u64) {
    let pass = after.saturating_sub(before) <= 350 * 64;
    println!("{label}\t{before}\t{after}\t{pass}");
}

fn main() {
    let small = fixture_source(50);
    let large = fixture_source(400);
    for (name, compile) in [
        ("compiled", contract::compile as fn(&str) -> _),
        ("inline", contract::compile_inline),
    ] {
        let before = compile(&small).unwrap();
        let after = compile(&large).unwrap();
        assert_eq!(after.component_defs.is_empty(), name == "inline");
        sample(
            name,
            before.encode().len() as u64,
            after.encode().len() as u64,
        );
    }
    for (a, b) in [
        (0, 0),
        (8, 1),
        (1, 22400),
        (1, 22401),
        (1, 22402),
        (u64::MAX, 0),
        (u64::MAX - 22400, u64::MAX),
        (0, u64::MAX),
    ] {
        sample("edge", a, b);
    }
    let mut seed = 1191u64;
    for _ in 0..32 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let a = seed >> 1;
        sample("seed", a, a + seed % 44800);
    }
}
