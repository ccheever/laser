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
// Follow the spelling rule in the Rust CLI. Every generated argv includes
// at least one actual name and has no terminating help or invalid flag.
fn lookup_name(s: &str) -> bool {
    !s.contains('\0') && (!s.starts_with('-') || (s.len() > 2 && !s.starts_with("--")))
}
fn compare(args: &[String], case: usize) -> u8 {
    let rust = capture(vocab::run, args);
    let order = crate::ORDER.take();
    let got = capture(port::run, args);
    assert_eq!(got, rust, "case {case} args={args:?}");
    assert_eq!(crate::ORDER.take(), order, "order {case} args={args:?}");
    got.0
}
fn edited(s: &str, mode: usize, next: &mut impl FnMut() -> usize) -> String {
    let mut letters: Vec<_> = s.chars().collect();
    let i = next() % letters.len();
    let alphabet = [
        'İ',
        'K',
        'Σ',
        'ẞ',
        'Å',
        'ǅ',
        '\u{200d}',
        '\u{feff}',
        '\u{a0}',
        'Ａ',
        '\u{10400}',
        char::MAX,
        'x',
        '-',
        '_',
        '\n',
        '\u{1}',
    ];
    let c = alphabet[next() % alphabet.len()];
    match mode {
        0 => letters.insert(i, c),
        1 => letters[i] = c,
        2 => {
            letters.remove(i);
        }
        3 => {
            let j = (i + 1) % letters.len();
            letters.swap(i, j);
        }
        4 => return s.to_uppercase(),
        5 => letters.truncate(i),
        6 => return format!("{}{s}", c.to_string().repeat(next() % 9)),
        7 => {
            return format!(
                "{}{s}",
                ["-exact-", "data-", "aria-", "::placeholder ", ":active "][next() % 5]
            )
        }
        8 => return format!("{s}{}", "x".repeat(120 + next() % 41)),
        9 => return format!("{s}s"),
        10 => return s.to_lowercase(),
        11 => return format!("{s}{c}"),
        12 => return format!("{}{}", s, &s[..s.char_indices().nth(i).unwrap().0]),
        _ => (),
    }
    letters.into_iter().collect()
}
pub fn run() {
    let corpus: Vec<Vec<String>> =
        serde_json::from_slice(&std::fs::read("inputs.json").unwrap()).unwrap();
    let mut pool: Vec<_> = corpus
        .iter()
        .flatten()
        .filter(|s| !s.is_empty() && lookup_name(s))
        .collect();
    pool.sort_unstable();
    pool.dedup();
    let (mut refused, mut multi, mut json, mut flags) = (0, 0, 0, 0);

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
        let mut args: Vec<String> = Vec::new();
        if i % 3 == 0 {
            args.push("--json".into());
            json += 1;
        }
        if i % 50 == 0 {
            args.push("--all".into());
        }
        let count = if i % 4 == 0 { 2 + next() % 3 } else { 1 };
        multi += usize::from(count > 1);
        for j in 0..count {
            let base = pool[next() % pool.len()];
            let mut word = if j > 0 && next() % 4 == 0 {
                args.last().unwrap().clone()
            } else {
                edited(base, (i + j) % 14, &mut next)
            };
            if !lookup_name(&word) {
                word.insert(0, 'x');
            }
            assert!(lookup_name(&word));
            args.push(word);
        }
        let code = compare(&args, i);
        assert!(code <= 1, "unexpected usage {args:?}");
        refused += usize::from(code == 1);
        if i % 1024 == 0 {
            args.push(if i % 2048 == 0 { "--help" } else { "--bad" }.into());
            compare(&args, i);
            flags += 1;
        }
        total += 1;
    }
    assert!(refused > 0 && refused < total);
    let mut edges = 0;
    for args in [
        vec!["a".repeat(100_000)],
        vec!["é".repeat(50_000)],
        vec![format!("data-{}", "x".repeat(70_000))],
        vec![char::MAX.to_string().repeat(1000)],
        vec!["slice".to_string(); 2000],
        std::iter::once("--json".into())
            .chain(vec!["cont".into(); 500])
            .collect(),
    ] {
        compare(&args, total + edges);
        edges += 1;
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
    std::println!("generated {total} per reader, 12 readers, plus 128 invalid single bytes each. lookup={total} refused={refused} json={json} multi={multi} extra_flags={flags} large={edges}");
    assert_eq!(total, 1_000_000);
}
