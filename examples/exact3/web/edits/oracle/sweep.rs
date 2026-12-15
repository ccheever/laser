#[path = "candidate.rs"]
mod candidate;
#[path = "paint_ranges.rs"]
mod reference;

fn main() {
    let words = [
        "",
        "1",
        "-0",
        "1.5",
        "1px",
        "\"a\"",
        "\"café\"",
        "\"\\u0000\"",
        "\"\\\"\"",
        "// x",
        "(",
        "1e+4",
        "?",
        "🦀",
        "é",
        "`a`",
        "\"",
        "false",
        "1.2.3",
        " .5",
        "\t",
        "1 2",
        "\\",
        "0xff",
        "\r\n",
        "\0",
    ];
    let mut seed = 37104u32;
    let mut next = |len: usize| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as usize % len
    };
    let mut count = 0;
    let mut accepted = 0;
    for i in 0..1_000_000 {
        let prefix = [
            "",
            "  ",
            "x\n  view\n    ",
            "\u{2003}",
            "text \"X\" color=",
            "x=(",
        ][next(6)];
        let tail = ["", " // suffix", "\r\n", " )", "\n\n", ":", " + 1"][next(7)];
        let a = format!("{prefix}{}{tail}", words[next(words.len())]);
        let b = format!("{prefix}{}{tail}", words[next(words.len())]);
        let token = next(5) == 0;
        let x = reference::Shift::literal(&a, &b, token);
        let y = candidate::Shift::literal(&a, &b, token);
        accepted += usize::from(x.is_some());
        assert_eq!(
            serde_json::to_value(x).unwrap(),
            serde_json::to_value(y).unwrap(),
            "{i}: {a:?} {b:?} {token}"
        );
        count += 1;
    }
    println!("{count} cases, {accepted} shifts");
}
