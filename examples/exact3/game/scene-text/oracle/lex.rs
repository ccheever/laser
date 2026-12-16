use crate::{
    k,
    lex::{self, Tok},
    random, Seed, Seeds,
};

fn encode(s: &str, seed: Seeds) -> Vec<u8> {
    let mut faults = Vec::new();
    let tokens = lex::lex(s, &mut faults, seed);
    let mut b = Vec::new();
    for t in tokens {
        b.push(match t.tok {
            Tok::Word(ref w) => {
                assert_eq!(w, &s[t.span.0..t.span.1]);
                1
            }
            Tok::Str(_) => 2,
            Tok::Nl => 3,
            Tok::Indent => 4,
            Tok::Dedent => 5,
            Tok::End => 6,
            Tok::Punct(c) => c as u8,
        });
        for x in [t.at.line, t.at.col, u32::try_from(t.span.0).unwrap(), u32::try_from(t.span.1).unwrap()] {
            b.extend(x.to_le_bytes());
        }
        if let Tok::Str(text) = t.tok {
            b.extend(u32::try_from(text.len()).unwrap().to_le_bytes());
            b.extend(text.as_bytes());
        }
    }
    for (pos, fault) in faults {
        assert!(fault.id == "K-syntax" && fault.at.is_empty() && fault.nearest.is_none());
        b.extend(pos.line.to_le_bytes());
        b.extend(pos.col.to_le_bytes());
        for field in [fault.message, fault.expected, fault.fix] {
            b.extend(field.as_bytes());
            b.push(0);
        }
    }
    b
}

fn compare(s: &str, mode: u8, record: bool) {
    let seed = Seeds(match mode {
        1 => Some(Seed::NulIgnored),
        2 => Some(Seed::WordsUnbounded),
        _ => None,
    });
    crate::lex_limits::adapted::compare_pages(s, seed, 1 + s.len() % 13);
    let rust = encode(s, seed);
    let mut got = vec![0; rust.len()];
    let n = k::st_lex(s.as_bytes(), mode == 1, mode == 2, &mut got).unwrap();
    if got != rust || n != rust.len() as i64 {
        let at = got.iter().zip(&rust).position(|(a, b)| a != b).unwrap_or(0);
        panic!(
            "{s:?} {mode} at {at} n={n}/{} {:?} {:?}",
            rust.len(),
            &got[at..got.len().min(at + 60)],
            &rust[at..rust.len().min(at + 60)]
        );
    }
    if record {
        let mut data = vec![mode];
        data.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
        data.extend(u32::try_from(rust.len()).unwrap().to_le_bytes());
        data.extend(s.as_bytes());
        data.extend(rust);
        for b in data {
            print!("{b:02x}")
        }
        println!();
    }
}

pub fn fixtures() -> Vec<String> {
    use std::path::Path;
    fn harvest(dir: &Path, inputs: &mut Vec<String>) {
        for file in std::fs::read_dir(dir).unwrap() {
            let path = file.unwrap().path();
            if path.is_dir() {
                harvest(&path, inputs);
            }
            if path.extension().is_some_and(|x| x == "scene") {
                inputs.push(std::fs::read_to_string(path).unwrap());
            }
        }
    }
    let source = Path::new(env!("ST_EDIT")).parent().unwrap();
    let mut inputs = vec![String::new()];
    harvest(&source.join("../tests"), &mut inputs);
    harvest(
        &source.join("../../fixtures/lantern-field/content"),
        &mut inputs,
    );
    for s in [
        "\0",
        "\0\0\0",
        "  \0\n",
        "scene s\n\0\n  entity\n",
        "scene s\n  entity \0\n",
        "scene s\n  entity a\n    Named { label: \"a\0\" }\n",
        "\t \r \n  // x\n x\n      y\n   \n   \r x\n  z\n    $\n@",
        "abc\n  x\n    b\n  a\n    c\nz\n",
        "1e+3 -1E-3 0xe-1 1e- 1E+X 1e+0x .5 0X1E+2",
        "a\n  b\n    c\n      d",
        "  ]\n  {\n   $",
        "  \0",
        "  ",
        "//",
        "\rfoo",
        "\"a\\n\\\\\\\"🙂\\u{10ffff}\\u{00000000}\\u{D7FF}\\u{E000}\"",
        "\"\\u{}\\u{D800}\\u{DFFF}\\u{110000}\\u{FFFFFFFFFFF}\\u{0A}\\p\\z\\u!\"",
        "\"a\\u{x\n\" \\",
        "\"\\\nhello\"\n",
        "\"bad\nx",
        "\"\\u{",
        "\"\\",
    ] {
        inputs.push(s.into());
    }
    for i in 0..=255u8 {
        inputs.push(format!("a{}z", i as char));
        inputs.push(format!("\"\\{}\"", i as char));
    }
    for n in [255, 256, 257, 1000] {
        let word = "1".repeat(n);
        inputs.push(format!("{word}e+1 {word}.z {word}"));
        inputs.push(word);
    }
    inputs.sort();
    inputs.dedup();
    inputs
}
pub fn record() {
    for s in fixtures() {
        compare(&s, 0, true)
    }
    // Maximum scalar, then another hex digit before the closing brace.
    for text in [
        r#""\u{10fffe}""#,
        r#""\u{10ffff}""#,
        r#""\u{0010ffff}""#,
        r#""\u{110000}""#,
        r#""\u{10ffff0}""#,
        r#""\u{10FFFF1}""#,
        r#""\u{1100000}""#,
    ] {
        for mode in 0..3 {
            compare(text, mode, true);
        }
    }
    compare("1+2 1-2 1e+2 1E-2 0xe-2 3.0-7", 0, true);
    compare("\0a\0 \"\0\"", 1, true);
    compare(&"A".repeat(257), 2, true);
}

pub fn generate() {
    let mut seed = 482903;
    let pieces = [
        "scene s\n",
        "  entity a\n",
        " {",
        "a: ",
        "\n",
        "  ",
        "    ",
        "}",
        "-",
        "/",
        "::",
        "//\n",
        "//",
        "0xe",
        "1e+0",
        "\r",
        "\t",
        "\"",
        "\\",
        "\\u{",
        "\\u{D800}",
        "\\u{00ff}",
        r#""\u{10fffe}""#,
        r#""\u{10ffff}""#,
        r#""\u{0010ffff}""#,
        r#""\u{110000}""#,
        r#""\u{10ffff0}""#,
        r#""\u{10FFFF1}""#,
        r#""\u{1100000}""#,
        "[[[[",
        "]]",
        "x.9",
        "@a/b",
        "\0",
        "Ø",
        "🧭",
        "$",
        "(#",
        "2E-2",
        ")",
        "  //\n",
    ];
    let mut total = 0;
    for i in 0..1_000_000 {
        let mut s = String::new();
        for _ in 0..random(&mut seed) % 14 {
            s.push_str(pieces[random(&mut seed) % pieces.len()]);
        }
        if i % 128 == 0 {
            s.push_str(&"A".repeat(255 + random(&mut seed) % 3));
        }
        if i % 7 == 0 {
            s.push((random(&mut seed) as u8) as char);
        }
        compare(&s, (i % 3) as u8, false);
        total += 1;
    }
    println!("{total}");
}
