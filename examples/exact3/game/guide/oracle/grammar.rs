use exact_game_guide::{check_examples, SECTIONS};
fn main() {
    let mut seed = 101u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed as usize
    };
    let parts = [
        "",
        "a",
        "\n",
        "\0",
        "📘",
        "```",
        "// guide:shape:end",
        "\r\n",
        "// guide:shape\n",
        "\t",
        "abc",
        "```rust\n",
    ];
    let mut total = 0;
    for i in 0..1_000_000 {
        let target = if i % 100 == 0 {
            next() % SECTIONS.len()
        } else {
            0
        };
        let mut s = String::new();
        let mut g = String::new();
        for &label in &SECTIONS[..=target] {
            let body = parts[next() % parts.len()];
            let head = format!("// guide:{label}\n");
            let end = format!("// guide:{label}:end");
            let fence = format!("```rust\n{body}```");
            if next() % 5 != 0 {
                s += &head;
            }
            s += body;
            if next() % 5 != 0 {
                s += &end;
            }
            if next() % 5 != 0 {
                g += &fence;
            }
            g += parts[next() % parts.len()];
        }
        let expected = check_examples(&g, &s);
        let code = k::guide_check(g.as_bytes(), s.as_bytes()).unwrap();
        let answer = if code == 0 {
            Ok(())
        } else {
            let label = SECTIONS[((code - 1) / 3) as usize];
            Err(match (code - 1) % 3 {
                0 => format!("guide source has no '{label}' example"),
                1 => format!("guide source has no end for '{label}' example"),
                _ => format!("guide example '{label}' differs from its compiled source"),
            })
        };
        assert_eq!(expected, answer, "case {i} source={s:?} guide={g:?}");
        total += 1;
    }
    println!("{total}");
}
