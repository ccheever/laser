fn restored_values() {
    let theme = "forma sample\n\ntheme\n  note.ink = #1d4ed8  scheme=fixed\n";
    let dial = "forma sample\ndials\n  ink: color = #112233\n  r: length = 4 in 1..8\n";
    let both = "forma sample\ndials\n  ink: color = inherit\ntheme\n  ink = #010203\n";
    let roles = "forma sample\ntheme\n  label = #123456\n  Canvas = #abcabc\n";
    for (text, name) in [
        (roles, "-exact-LABEL"),
        (roles, "LABEL"),
        (roles, "canvas"),
        (roles, "-exact-Canvas"),
        (roles, "token:LABEL"),
        (roles, "token:label"),
        (theme, "note.ink"),
        (theme, "token:note.ink"),
        (theme, "dial:note.ink"),
        (theme, "unknown"),
        (theme, ""),
        (dial, "ink"),
        (dial, "r"),
        (dial, "dial:r"),
        (both, "ink"),
        (both, "dial:ink"),
        (both, "token:ink"),
        ("", "none"),
        ("forma s\ntheme\n  x: color = #abcdef\n", "x"),
        ("forma s\ntheme\n  y = 4\n  x = 5\n", "x"),
        ("forma s\ntheme\n  y = 4\n  x = 5\n", "y"),
        ("forma s\ntheme\n  x = 1\n  x = 2\n", "x"),
        ("forma s\ntheme\n  x =\n", "x"),
        ("malformed", "x"),
    ] {
        let value = exact_session::edit::restored_token_value(text, name);
        println!("{}", json!(["restore", text, name, value]));
    }
}
