use crate::{lex, parse, random, Seed, Seeds};
pub(crate) mod decoded {
    use crate::{
        k as st_k,
        lex::{Tok, Token},
        parse::*,
        Fault, Pos, Seed, Seeds,
    };
    include!("adapter/tree.rs");
    pub(super) fn input(tokens: Vec<Token>, seed: Seeds, b: &mut Vec<u8>) {
        let t = Tree::read(tokens, false, seed).unwrap();
        b.extend(u32::try_from(t.tags.len()).unwrap().to_le_bytes());
        b.extend(&t.tags);
        for end in t.ends {
            b.extend(end.to_le_bytes());
        }
        b.extend(t.pool.as_bytes());
    }
}
fn compare(text: &str, mode: u8, save: bool) {
    let seeds = Seeds(match mode {
        1 => Some(Seed::NamesUnchecked),
        2 => Some(Seed::SegmentsUnbounded),
        4 => Some(Seed::ValueNestingUnchecked),
        8 => Some(Seed::EntityNestingUnchecked),
        _ => None,
    });
    assert_eq!(parse::is_ident(text),crate::k::st_is_ident(text.as_bytes()).unwrap(),"{text:?}");
    assert_eq!(parse::is_key(text,seeds),crate::k::st_is_key(text.as_bytes(),mode==2).unwrap(),"{text:?} {mode}");
    let t = lex::lex(text, &mut vec![], seeds);
    let (mut f, mut g) = (vec![], vec![]);
    let a = parse::parse(t.clone(), &mut f, seeds);
    let b = decoded::parse(t.clone(), &mut g, seeds);
    assert_eq!(f, g, "{text:?} {mode}");
    assert_eq!(format!("{a:?}"), format!("{b:?}"), "{text:?} {mode}");
    assert_eq!(
        format!("{:?}", parse::parsed_value(text)),
        format!("{:?}", decoded::parsed_value(text)),
        "{text:?}"
    );
    if !save {
        return;
    }
    let mut data = vec![mode];
    decoded::input(t, seeds, &mut data);
    data.extend(a.1.to_le_bytes());
    data.extend(u32::try_from(a.0.len()).unwrap().to_le_bytes());
    data.extend(u32::try_from(f.len()).unwrap().to_le_bytes());
    for (_, fault) in f {
        let msg = [fault.message, fault.expected, fault.fix, fault.at].join("\0");
        data.extend(u32::try_from(msg.len()).unwrap().to_le_bytes());
        data.extend(msg.bytes());
    }
    for byte in data {
        print!("{byte:02x}")
    }
    println!();
}
pub fn record() {
    for s in [
        "", "1", " 1", "1 ", "1 // a", r#""x""#, "a(x)", "[1,2]", "@x", "{x:2}", "1 2", "1\n",
        "#abc", "1\0",
    ] {
        compare(s, 0, false);
    }
    let mut cases = crate::lexical::fixtures();
    for s in ["","tiles a","scene","prefab","table","looks","prefab p(t","table of a::","table of 3","scene a\n  C::T","table of A\n  -","scene s\n  use","scene s\n  use t","prefab p(T)\n  entity a\n    C {f: [-1, #abc, @, @a/b, $foo, \"a\", Foo({x: y})]}\n    use p as k","scene a\n  entity a\n    entity b\n      Z\n  entity c","scene 123\nscene b","!\n  !\n  !\nscene s","table of a::b\n  a 1\n  b 2","looks A\n  a {x: 1}"]{cases.push(s.into())}
    for s in [
        "(1 x", "[1 x", "{x:1 y", "{1", "{x", "-", "#", "$", "@x/", "@a/1.2./", "()", "some(1)",
        "x x", "\"a\"", "!", "",
    ] {
        cases.push(format!("table of A\n  k {s}\n  y true"))
    }
    cases.push(format!("table of A\n  k @{}b", "a/".repeat(33)));
    cases.push(format!("table of {}B", "a::".repeat(16)));
    cases.push(format!(
        "table of A\n  k {}0{}",
        "[".repeat(33),
        "]".repeat(33)
    ));
    cases.push(format!(
        "scene s\n{}",
        (1..35)
            .map(|n| format!("{}entity k\n", "  ".repeat(n)))
            .collect::<String>()
    ));
    cases.push(format!(
        "scene s\n{}",
        (1..=32)
            .map(|n| format!("{}entity k\n", "  ".repeat(n)))
            .collect::<String>()
    ));
    cases.sort();
    cases.dedup();
    for s in cases {
        for mode in [0, 1, 2, 4, 8] {
            compare(&s, mode, true)
        }
    }
}
pub fn generate() {
    let mut seed = 296741;
    let tokens = [
        "a", "a.b", "0", "1", "b", "entity", "use", "as", "table", "looks", "scene", "prefab",
        "of", "::", "/", ":", "{", "}", "[", "]", "(", ")", "-", "$", "@", "#", "\"a\"", "\n",
        "\n  ", "\n    ", "\n      ", ",", " ", "", " ",
    ];
    let prefix = [
        "scene s\n  ",
        "scene s\n  entity a\n    C ",
        "table of X\n  a ",
        "looks X\n  k ",
        "prefab p(t)\n  use ",
        "",
        "scene ",
        "",
        "table of ",
        "",
        "table of X\n  a {x: ",
    ];
    for i in 0..1_000_000 {
        let mut s = String::from(prefix[random(&mut seed) % prefix.len()]);
        for _ in 0..random(&mut seed) % 15 {
            s.push_str(tokens[random(&mut seed) % tokens.len()]);
            if random(&mut seed) % 3 == 0 {
                s.push(' ')
            }
        }
        compare(&s, [0, 1, 2, 4, 8][i % 5], false);
    }
    println!("1000000");
}

pub fn edits() {
    fn field(data: &mut Vec<u8>, s: &str) {
        data.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
        data.extend(s.as_bytes());
    }
    for text in [
        "table of X\n  a {b: 1, c: [2, 3], d: (1,2), e: Some(2), f: {b: 4}, g: {}}\n",
        "looks of X\n  a {f: {b: \"ü\"}, b: 4}\n",
        "table of Y\n  a 1\ntable of X\n  a 2\n",
        "table of X\n  a {}\n",
        "scene s\ntable of X\n  z 1\ntable of X\n  a 2",
    ] {
        let files = [(String::new(), text.to_owned())];
        for path in [
            "X/a",
            "X/a/b",
            "X/a/f/b",
            "X/a/b/d",
            "X/a/c/0",
            "X/a/c/1",
            "X/a/c/2",
            "X/a/c/xyz",
            "X/a/0",
            "X/a/d/2",
            "X/a/d/1",
            "X/a/f/z",
            "X/a/e/0",
            "X/a/z",
            "X/a/u/y",
            "X/a/g/z",
        ] {
            for (mode, seed) in [
                (0, None),
                (1, Some(Seed::FieldAnywhere)),
                (2, Some(Seed::InsertBare)),
                (3, Some(Seed::SpanShort)),
            ] {
                let value = "\u{2002} [1, 2] \t\r\n";
                let seeds = Seeds(seed);
                let answer = crate::edits::splice(&files, path, value, seeds);
                let tokens = lex::lex(text, &mut vec![], seeds);
                let mut data = vec![mode];
                decoded::input(tokens.clone(), seeds, &mut data);
                for t in tokens {
                    data.extend(u32::try_from(t.span.0).unwrap().to_le_bytes());
                    data.extend(u32::try_from(t.span.1).unwrap().to_le_bytes());
                }
                for s in [text, path, value] {
                    field(&mut data, s)
                }
                match answer {
                    Err(f) => data.push(f.why as u8),
                    Ok(r) => {
                        data.push(0);
                        data.extend(u32::try_from(r.span.0).unwrap().to_le_bytes());
                        data.extend(u32::try_from(r.span.1).unwrap().to_le_bytes());
                        field(&mut data, &r.text);
                    }
                }
                for x in data {
                    print!("{x:02x}")
                }
                println!();
            }
        }
    }
}
