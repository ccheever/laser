fn main() {
    let mut seed = 42u32;
    let mut inputs = vec!["", "X", "openrouter", "openai", "anthropic", "ollama"]
        .into_iter()
        .map(String::from)
        .collect::<Vec<_>>();
    for n in 1..10 {
        inputs.push(
            (0..n)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    (97 + ((seed >> 16) % 4) as u8) as char
                })
                .collect(),
        );
    }
    for s in &inputs {
        let result = harness_terminal::keys::var_for(s).map_or(0, |v| {
            harness_terminal::keys::NAMES
                .iter()
                .position(|k| *k == v)
                .unwrap()
                + 1
        });
        let bytes = s
            .as_bytes()
            .iter()
            .map(|b| format!("\\x{b:02x}"))
            .collect::<String>();
        println!("ha_provider(s: b\"{}\")=={}", bytes, result);
    }
}
