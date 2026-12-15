fn main() {
    fixtures();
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
use exact_plan::Value;
use exact_terminal::CallHandler;
use llp_terminal::{corpus::*, LlpReader};
include!("adapter/wire.rs");
fn esc(s: &[u8]) -> String {
    s.iter().map(|x| format!("\\x{x:02x}")).collect()
}
fn fixtures() {
    let dir = std::env::current_dir().unwrap().join("fixtures");
    std::fs::create_dir_all(&dir).unwrap();
    for name in [
        "1172.005-slug.rfc.md",
        "1211-terminal.md",
        "4294967295-test.md",
        "4294967296-x.md",
        "-x.md",
        "0000-root.md",
        "1..2-gap.md",
        "1.-a",
        "10",
        "AB",
        "",
        "12.0.4-b",
    ] {
        let (number, key) = parse_llp_number(name);
        let hash = key
            .iter()
            .fold(0u32, |h, x| h.wrapping_mul(31).wrapping_add(*x));
        println!(
            "llp_numcase(s: b\"{}\", len: {}, count: {}, hash: {hash})",
            esc(name.as_bytes()),
            number.len(),
            key.len()
        );
    }
    let mut reader = LlpReader::starting_at(dir.display().to_string());
    for (name, body) in [
        (
            "0000-root.md",
            "# Home\n\n**Type:** RFC\n**Status:** Draft\n\nHello CoreEngine\n\n---\n\n## Intro",
        ),
        (
            "1211-reader.md",
            "# LLP 1211\n\nSome text\nnext\n\n```rs\nlet a = 1;\n```",
        ),
        ("12.42-section.md", " **Type:** Spec \n# Hello\n\nBody"),
        ("unmarked.md", "plain text"),
        ("AGENTS.md", "skip"),
        ("a.MD", "skip"),
    ] {
        std::fs::write(dir.join(name), body).unwrap()
    }
    for e in scan_corpus(&dir) {
        let mut b = vec![];
        encode(
            &Value::record(vec![
                Value::str(&e.id),
                Value::str(&e.number),
                Value::Number(e.sort_key.len() as f64),
                Value::Number(e.depth as f64),
                Value::str(&e.title),
                Value::str(&e.title_lower),
                Value::str(&e.kind),
                Value::str(&e.status),
                Value::str(&e.body_lower),
            ]),
            &mut b,
        );
        println!(
            "llp_entrycase(name: b\"{}\", s: b\"{}\", expected: b\"{}\")",
            e.path.file_name().unwrap().to_str().unwrap(),
            esc(e.body.as_bytes()),
            esc(&b)
        );
        let Value::Record(page) = reader
            .call(
                "page",
                &[
                    Value::str(&e.path.display().to_string()),
                    Value::str("CoreEngine"),
                ],
            )
            .unwrap()
        else {
            panic!()
        };
        let Value::List(blocks) = &page[7] else {
            panic!()
        };
        let mut rows = vec![];
        for v in blocks.iter() {
            let Value::Record(f) = v else { panic!() };
            rows.push(Value::record((1..=4).map(|i| f[i].clone()).collect()));
        }
        b.clear();
        encode(&Value::list(rows), &mut b);
        println!(
            "llp_blockcase(s: b\"{}\", expected: b\"{}\")",
            esc(e.body.as_bytes()),
            esc(&b)
        );
    }
    for q in ["1211", "CoreEngine", "a", "aa", ""] {
        let c = count_ci("1211 CoreEngine coreengine aaaa", q);
        println!("llp_count(s: b\"1211 CoreEngine coreengine aaaa\", q: b\"{q}\")=={c}")
    }
}
