fn document(i: usize, number: &mut impl FnMut() -> usize) -> String {
    let heads = [
        "", ">", "> ", "  > ", "- ", "1. ", "> - ", "# ", "  ", "- [x] ", "[^1]: ",
    ];
    let joins = [
        "", "\n", "\r\n", "\n>", "\n> ", "\n  ", "\n\u{a0}", "\n\t", "\n> > ",
    ];
    let left = [
        "[a](",
        "[](",
        "![x](",
        "[)](",
        "[a](<>",
        "[x](u",
        "<http://x/",
        "\x60 ",
        "\x60\x60 ",
        "**",
        "a _",
        "http://youtu.be/a",
        "~~~",
        "\x60\x60\x60",
        "π ",
    ];
    let right = [
        ")",
        " )",
        "<)",
        ">)",
        "u )",
        "\"t\")",
        "(t))",
        "\x60\\)\x60",
        "\x60",
        " \x60\x60",
        "**",
        "[^a]",
        "<[^x]",
        "~ ",
        "\x60 \nbody\n~~~",
        ")",
        "](a)",
        "(foo)",
        "🐚",
        "\r",
    ];
    let head = heads[number() % heads.len()];
    let join = joins[number() % joins.len()];
    let a = left[number() % left.len()];
    let b = right[number() % right.len()];
    match i % 8 {
        0 => format!("{a}{b}"),
        1 => format!("{head}{a}{join}{b}"),
        2 => format!("{head}[a]({a}{join}{b})"),
        3 => format!("{head}\x60 {a}{join}{b} \x60"),
        4 => format!("{head}{a}{b}{join}{}", right[number() % right.len()]),
        5 => format!("{head}{a}{join}{b}\n{head}[^a]"),
        6 => format!("{head}**{a}{join}{b}**"),
        _ => format!("{head}{a}{join}{b} {a}"),
    }
}
