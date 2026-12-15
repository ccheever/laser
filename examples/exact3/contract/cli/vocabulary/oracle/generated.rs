// Pin the reference indexes once. The corpus checks every returned byte.
use crate::{
    capture, port, raw_concepts as concepts, raw_frames as frames, raw_functions,
    raw_recipes as recipes, vocab, vocab_k::ffi,
};
use std::collections::HashMap;
type Writer = fn(&[u8], &mut [u8]) -> Result<i64, ffi::LaserError>;
fn check(f: Writer, key: &[u8], expected: &str, buf: &mut [u8], short: bool) {
    let cap = expected.len().saturating_sub(usize::from(short));
    let n = f(key, &mut buf[..cap]).unwrap();
    let status = if std::str::from_utf8(key).is_err() {
        -2
    } else if cap < expected.len() {
        -1
    } else {
        cap as i64
    };
    assert_eq!(n, status, "key={key:?} expected={expected:?}");
    if n >= 0 {
        assert_eq!(&buf[..cap], expected.as_bytes(), "key={key:?}");
    }
}
fn fields(v: Vec<String>) -> String {
    v.into_iter().map(|s| s + "\0").collect()
}
pub fn run() {
    let mut table = HashMap::new();
    for c in concepts::concepts() {
        let row = format!(
            "{}\0{}\0{}\0{}\0",
            c.name,
            c.title,
            c.names.join(", "),
            c.answer
        );
        for key in std::iter::once(c.name).chain(c.names.iter().copied()) {
            table
                .entry(key)
                .or_insert((row.clone(), c.text(), fields(c.contract())));
        }
    }
    let mut roster = HashMap::new();
    for f in contract::functions::functions() {
        let sig = f.signature.unwrap_or_default();
        let mut row = format!("{}\0{}\0", f.name, sig);
        for r in f.rows {
            row += &format!("{}\0{}\0{}\0", r.call, r.rule, r.example)
        }
        row.push('\0');
        roster.insert(f.name, (sig, row));
    }
    let mut state = 1116015u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state as usize
    };
    let mut buf = vec![0u8; 1 << 20];
    let mut keys: Vec<_> = table
        .keys()
        .copied()
        .chain(roster.keys().map(String::as_str))
        .chain(
            recipes::RECIPES
                .iter()
                .chain(recipes::PATTERNS)
                .map(|r| r.0),
        )
        .chain([
            "navigate",
            "FrameNewWindow",
            "reload",
            "partition",
            "data-",
            "-x",
            "-h",
            "--all",
            "--json",
            "--help",
            "ß",
            "\r",
            "\n",
            "a/b.md",
            "test",
            "",
        ])
        .collect();
    keys.sort_unstable();
    let alphabet = [
        "", "🧭", "a", ".", "(", ")", "\n", "\t", "\r", "`", "α", " ", "xx", "/", "_", "-",
        ".length", "\u{a0}", "\u{200a}", "\u{1}",
    ];
    let mut total = 0;
    for i in 0..1_000_000 {
        let key = keys[next() % keys.len()];
        let a = alphabet[next() % alphabet.len()];
        let b = alphabet[next() % alphabet.len()];
        let name = match i % 12 {
            0 => key.to_string(),
            1 => format!("x/{key}.md"),
            2 => format!("{key}{a}"),
            3 => format!("{a}{key}{b}"),
            4 => format!("{key}{}", next()),
            5 => format!("{a}{b}"),
            6 => format!("{}{}", char::from((i / 12) as u8), key),
            7 => format!("{a}/x/{key}"),
            8 => format!("{}{}", key, a.repeat(next() % 64)),
            _ => format!("{a}{}{b}", next()),
        };
        let short = i % 13 == 0;
        let input = name.as_bytes();
        let c = table.get(name.as_str());
        let f = roster.get(&name);
        let recipe = recipes::recipe(&name)
            .map(|(k, r)| format!("{k}\0{r}"))
            .unwrap_or_default();
        let pattern = recipes::pattern(&name)
            .map(|(k, r)| format!("{k}\0{r}"))
            .unwrap_or_default();
        let lookups: [(Writer, &str); 9] = [
            (ffi::cli_recipe, &recipe),
            (ffi::cli_pattern, &pattern),
            (ffi::cli_frame_note, frames::note(&name).unwrap_or_default()),
            (
                ffi::cli_frame_command,
                frames::command(&name).unwrap_or_default(),
            ),
            (ffi::cli_function, f.map_or("", |v| &v.1)),
            (ffi::cli_signature, f.map_or("", |v| &v.0)),
            (ffi::cli_concept, c.map_or("", |v| &v.0)),
            (ffi::cli_concept_text, c.map_or("", |v| &v.1)),
            (ffi::cli_concept_contract, c.map_or("", |v| &v.2)),
        ];
        for (writer, expected) in lookups {
            check(writer, input, expected, &mut buf, short);
        }
        let call = format!("`{name}({a})`, `{key}.length` {b}`{name}()`");
        check(
            ffi::cli_vocab_names,
            call.as_bytes(),
            &fields(raw_functions::reference_names(&call)),
            &mut buf,
            short,
        );
        let answer = format!("{a}```contract{b}\n{name}\n```\n```contract\n{a}\n```{b}");
        let concept = concepts::Concept {
            name: "",
            title: "",
            names: vec![],
            answer: answer.leak(), // The reference requires a static document. Reclaimed at process exit.
        };
        check(
            ffi::cli_vocab_blocks,
            concept.answer.as_bytes(),
            &fields(concept.contract()),
            &mut buf,
            short,
        );
        let mut args = if name.contains('\0') {
            vec!["--help".to_owned(), key.to_owned()]
        } else {
            vec![name]
        };
        if i % 1024 != 0 {
            args.push(if next() & 1 == 0 { "--help" } else { "--bad" }.into());
        } else if next() & 1 == 0 {
            args.insert(0, "--json".into());
        }
        assert_eq!(
            capture(port::run, &args),
            capture(vocab::run, &args),
            "args={args:?}"
        );
        total += 1;
    }
    for b in 128..=255 {
        for f in [
            ffi::cli_recipe as Writer,
            ffi::cli_pattern,
            ffi::cli_frame_note,
            ffi::cli_frame_command,
            ffi::cli_function,
            ffi::cli_signature,
            ffi::cli_concept,
            ffi::cli_concept_text,
            ffi::cli_concept_contract,
            ffi::cli_vocab_names,
            ffi::cli_vocab_blocks,
        ] {
            check(f, &[b], "", &mut buf, false);
        }
        assert_eq!(
            ffi::cli_vocab_run(&[b, 0], &mut buf, &mut [], &mut [0; 3]).unwrap(),
            -2
        );
    }
    std::println!("generated {total} per reader, 12 readers, plus 128 invalid single bytes each");
    assert_eq!(total, 1_000_000);
}
