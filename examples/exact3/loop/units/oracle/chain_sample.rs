fn lo_chain_inputs() -> Vec<(String, bool, usize)> {
    let mut list = Vec::new();
    for text in [
        "",
        "\ntrue",
        "\rtrue",
        "\r",
        "x\ny",
        "x\ry",
        "env",
        "bad '",
        "bun test foo '",
        "bun test",
        "bun test a",
        "bun test a b c",
        "bux test a",
        "bun lest a",
        "sh -c 'bun test a && bun test b c'",
        "bun test a | bun test b",
        "bun test a || bun test b",
        "bun test a ; bun test b",
        "true && true",
        "a && bun test x y && other && bun test z",
        "a || b && bun test c",
        "env A=b bun test x",
        "&& true",
        "a&&b",
        "bun test a && bun test b && bun test c d",
        "bun test a a a a",
        "bun test game/é",
        "cargo test -p name",
        "bun test a\n&& bun test b",
        "x && sh -c 'echo b | bun test c'",
    ] {
        for bun in [true, false] {
            for fail in 0..=4 {
                list.push((text.to_string(), bun, fail));
            }
        }
    }
    list
}
