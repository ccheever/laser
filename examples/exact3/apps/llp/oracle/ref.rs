fn main() {
    let mut seed = 42u32;
    let mut inputs = vec!["", "X", "1211", "CoreEngine", "AaAa", "aAaa", "aa"]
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
        let result = llp_terminal::corpus::count_ci(s, "a");
        let bytes = s
            .as_bytes()
            .iter()
            .map(|b| format!("\\x{b:02x}"))
            .collect::<String>();
        println!("llp_count(s: b\"{}\", q: b\"a\")=={}", bytes, result);
    }
}
