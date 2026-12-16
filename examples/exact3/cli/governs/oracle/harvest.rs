#[cfg(not(bench))]
mod fixtures;
// The unmodified discover.rs with one accessor for its private lexer
// (written beside this file by oracle/fuzz.py `private`).
#[cfg(not(bench))]
#[allow(dead_code, unused_imports)]
mod stock_discover;
#[cfg(not(bench))]
#[allow(dead_code, unused_imports)]
mod stock_tree;
// The unmodified checks.rs, for its private package map; it reaches the
// stock crate's public `discover`.
#[cfg(not(bench))]
#[allow(dead_code, unused_imports)]
mod stock_checks;
#[cfg(not(bench))]
mod discover {
    pub use exact_governs::discover::*;
}
use exact_governs::cite::scan;
use serde_json::json;
use std::hint::black_box;

fn spans(text: &str) -> Vec<u32> {
    scan(text)
        .iter()
        .flat_map(|c| {
            [
                c.start as u32,
                c.end as u32,
                (c.end + c.section.as_ref().map_or(0, |s| s.len() + 1)) as u32,
            ]
        })
        .collect()
}

fn inputs() -> Vec<String> {
    let source = include_str!(concat!(env!("RUST_TREE"), "/cli/governs/src/cite.rs"));
    let mut cases: Vec<String> = source
        .split("#[cfg(test)]")
        .last()
        .unwrap()
        .lines()
        .filter_map(|line| line.split('"').nth(1))
        .filter(|s| s.contains("LLP "))
        .map(String::from)
        .collect();
    assert_eq!(cases.len(), 8);
    cases.extend(
        [
            "",
            "LLP ",
            "_LLP 0000",
            "éLLP 9999 or 1122.1234",
            "LLP 0000 step 2.0",
            "LLP 0111 AB2a",
            "LLP 0010 §3...",
            "LLP 1999.111.222 or 0909 AA12",
        ]
        .map(String::from),
    );
    let mut seed = 0x5eed_u32;
    for _ in 0..32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        cases.push(format!(
            "LLP {:04}.{:03} {}",
            seed % 10000,
            (seed >> 10) % 1000,
            ["A2", "step 42.", "§7a", "and 1111", "X", "EE3", "or 6666", "ZZZ0"]
                [(seed >> 29) as usize]
        ));
    }
    cases
}

#[cfg(bench)]
include!(concat!(env!("WORK_DIR"), "/abi/gv.rs"));

fn main() {
    #[cfg(not(bench))]
    if let Ok(case) = std::env::var("GV_ORACLE_CASE") {
        fixtures::panic_case(&case);
        return;
    }
    #[cfg(not(bench))]
    records();
    #[cfg(not(bench))]
    fixtures::harvest();
    #[cfg(not(bench))]
    fixtures::audit();
    #[cfg(not(bench))]
    fixtures::paths();
    #[cfg(not(bench))]
    fixtures::copied_edges();
    #[cfg(not(bench))]
    fixtures::checks_edges();
    #[cfg(not(bench))]
    fixtures::cli_edges();
    #[cfg(not(bench))]
    fixtures::tree_edges();
    #[cfg(not(bench))]
    fixtures::answer_edges();
    #[cfg(not(bench))]
    fixtures::real();
    #[cfg(bench)]
    {
        let data = inputs().join("\n").repeat(8);
        let expected = spans(&data);
        let use_k = std::env::args().nth(1).unwrap() == "K";
        let start = std::time::Instant::now();
        for _ in 0..1000 {
            let got = if use_k {
                let mut dst = vec![0; data.len()];
                let n = gv_scan(black_box(data.as_bytes()), &mut dst).unwrap();
                dst.truncate(n as usize);
                dst
            } else {
                spans(black_box(&data))
            };
            assert_eq!(got, expected);
        }
        println!("{}", start.elapsed().as_nanos());
    }
    #[cfg(not(bench))]
    for text in [
        "\u{2003}\"str\"#[\u{e9}\"unclosed\\",
        "#[a = \"x\\",
        "#![a = \"\\",
        "#[path = \"a.rs\"] mod m;",
        "#[a[b]] fn f() {}",
        "#[a = \"x\\\"y]\"] fn g() {}",
        "#[\u{e9}",
        "/* nested /* inner */ outer */ fn r#fn() { b'a'; '\\''; 'static; c\"x\"; br##\"x\"##; }",
        "#[unclosed",
        "'\\u{1f600}' '\\\u{e9}' '\\",
        // kmutate on discover.lsrk: raw strings and raw identifiers, and
        // the punctuation the lexer drops.
        "r\"mod x;\" r#\"fn y\"# fn z",
        "r##abc br#def cr#ghi r#1x",
        "r#Zed r#zed r#_u r#",
        // kmutate on discover.lsrk: a raw identifier whose first letter is
        // not ASCII, and `r#` before a non-ASCII character that is no letter.
        "r#\u{e9}a r#\u{4e00}x r#\u{df} r#\u{1f600} r#\u{b7}x",
        ": < > ( ) , ! - & * . ? @",
        // kmutate on unicode.lsrk: scalars whose lead or last byte sits at a
        // bound of the UTF-8 decoder (C2, DF, E0, EF, F0, F4 and BF), at a
        // token start and inside a word.
        "\u{aa}x \u{b5}y \u{ba}z \u{4bf}w \u{7ff}v \u{800}u \u{fff}t \u{ffff}s \u{10000}r \u{100000}q \u{10ffff}p",
        "a\u{aa} b\u{4bf} c\u{800} d\u{fbf} e\u{10000} f\u{100000} g\u{10ffff} h\u{3bf}",
        // kmutate on pool.lsrk: Unicode white space at a token start, and
        // three-byte letters that share its first bytes.
        "a\u{1680}b\u{2000}c\u{200a}d\u{2028}e\u{2029}f\u{202f}g\u{205f}h\u{3000}i\u{85}j\u{a0}k",
        "\u{1681}x \u{1640}y \u{1000}z \u{200b}w \u{2027}v \u{2060}u \u{205e}t \u{3001}s",
    ] {
        let tokens: Vec<_> = stock_discover::oracle_lex(text)
            .into_iter()
            .map(|(kind, word)| json!([kind, word]))
            .collect();
        println!("{}", json!(["trace", {"files": {}, "ops": [[13, text]]}, tokens]));
    }
    // kmutate on lib.lsrk: the private `#[path]` reader (op 14).
    #[cfg(not(bench))]
    for attrs in [
        vec![],
        vec!["path = \"a.rs\""],
        vec!["test", "path = \"b.rs\"", "path=\"c.rs\""],
        vec!["path", "path = x", "pathx = \"a\"", " path=\"q\" "],
        vec!["path = \"unterminated", "path=\"\""],
        vec!["cfg(test)"],
    ] {
        let attrs: Vec<String> = attrs.into_iter().map(String::from).collect();
        let answer = stock_discover::oracle_path_attribute(&attrs);
        println!("{}", json!(["trace", {"files": {}, "ops": [[14, attrs]]}, answer]));
    }
    #[cfg(not(bench))]
    for text in inputs() {
        println!("{}", json!(["scan", text, spans(&text)]));
    }
    // kmutate on cite.lsrk: a section mark at the end of the text or before
    // a non-digit. Kept out of inputs(), which is also the bench corpus.
    #[cfg(not(bench))]
    for text in ["LLP 1000 \u{a7}", "LLP 1000 step ", "LLP 1000 \u{a7}x", "LLP 1000 step x", "LLP 1000 \u{a7}1", "LLP 1000 step 1"] {
        println!("{}", json!(["scan", text, spans(text)]));
    }
}

/// A record's private `by_number` as K publishes it (`index`): for a record
/// just parsed or read it is each document's number and its place, since
/// `Record::parse` inserts `documents.len()` and then pushes the document.
#[cfg(not(bench))]
pub fn by_number(rec: &exact_governs::record::Record) -> serde_json::Value {
    let mut m = serde_json::Map::new();
    for (i, d) in rec.documents.iter().enumerate() {
        m.insert(d.number.clone(), json!(i));
    }
    serde_json::Value::Object(m)
}
#[cfg(not(bench))]
pub fn documents(docs: &[exact_governs::record::Document]) -> Vec<serde_json::Value> {
    docs.iter().map(|d| {
        let pats:Vec<_>=d.governs.iter().map(|p|json!({"text":p.text,"line":p.line})).collect();
        let props:Vec<_>=d.properties.iter().map(|p|json!({"id":p.id,"statement":p.statement,"check":p.check,"status":p.status,"line":p.line})).collect();
        json!({"file":d.file,"number":d.number,"title":d.title,"stated":d.stated,"stub":d.stub,"governs":pats,"properties":props,"supersedes":d.supersedes,"superseded_by":d.superseded_by})
    }).collect()
}
#[cfg(not(bench))]
fn problems(rec: &exact_governs::record::Record) -> Vec<serde_json::Value> {
    rec.problems.iter().map(|p| json!({"range":p.range,"message":p.message})).collect()
}
#[cfg(not(bench))]
fn records() {
    use exact_governs::{copied::Copy, record::{Pattern, Record}};
    let mut cases: Vec<Vec<(String, String)>> = vec![];
    include!(concat!(env!("WORK_DIR"), "/record_inputs.rs"));
    cases.push(vec![]);
    let repeated = (
        "llp/1177-a.rfc.md".to_string(),
        "# LLP 1177: Abc\n**Type:** RFC\n**Status:** Draft\n".to_string(),
    );
    cases.push(vec![repeated.clone(), repeated]);
    cases.push(vec![(
        "llp/0000-a.rfc.md".into(),
        "# LLP 0000: Á\r\n**Governs:** `a/`, `a/`\r\n**Governs:** bad\n## Properties\n".into(),
    )]);
    cases.push(vec![
        (
            "llp/1000-a.rfc.md".into(),
            "# LLP 1000: Title\u{2002}\n**Type:** RFC\n**Status:** Draft\n**Supersedes:** LLP 2000\n## Properties\n| Id | Statement | Check | Status |\n|---|---|---|---|\n|\n| `1000/a-b` | Good | `cargo test -p x` | holds |\n| `1000/a--b` | Bad | `cargo test -p x` | holds |\n".into(),
        ),
        (
            "llp/2000-b.rfc.md".into(),
            "# LLP 2000: Other\n**Type:** RFC\n**Status:** Draft\n".into(),
        ),
    ]);
    // kmutate on record.lsrk: pattern characters Governs refuses, a table
    // header with no rule, a Related line, a last line ending in a bare
    // carriage return, and one file listed twice with different text.
    let head = "# LLP 1000: A\n**Type:** RFC\n**Status:** Draft\n";
    for text in [
        "**Governs:** `a\\b`, `c*`, `d?`, `e[f]`, `g h`, `ok/`\n",
        "**Governs:** `x*`\n",
        "**Governs:** `x?`\n",
        "**Governs:** `x[`\n",
        "**Governs:** `x y`\n",
        "**Governs:** `x\\`\n",
        "**Related:** LLP 0002\n",
        "## Properties\n| Id | Statement | Check | Status |\n| `1000/a` | S | `cargo test -p x` | holds |\n",
        "## Properties\n| Id | Statement | Check | Status |\n|---|---|---|\n",
        "**Governs:** `src/`\r",
        // kmutate on record.lsrk: path parts `.`, `..` and empty inside a
        // pattern, a one-character last part, supersession items that are
        // not `LLP <number>`, and table headers with one wrong cell.
        "**Governs:** `a/./b`, `a//b`, `x/../y`, `./x`, `../y`, `z/.`, `/abs`, `src/a`, `a/b/c`, `q/`\n",
        "**Supersedes:** LLP abc, 2000, LLP 12x, LLP 3000\n",
        "**Superseded by:** 4000\n",
        "## Properties\n| Id | Statement | Check | State |\n|---|---|---|---|\n",
        "## Properties\n| ID | Statement | Check | Status |\n|---|---|---|---|\n",
        "## Properties\n| Id | Statement | Check | Status | More |\n|---|---|---|---|---|\n",
        "## Properties\n| Id | Statement | Command | Status |\n|---|---|---|---|\n",
    ] {
        cases.push(vec![("llp/1000-a.rfc.md".into(), format!("{head}{text}"))]);
    }
    cases.push(vec![("llp/1000-a.rfc.md".into(), "# LLP 1000: A\r\n**Type:** RFC\r\n**Status:** Draft\r".into())]);
    for text in [
        "# LLP 1000: A\r",
        "# LLP 1000: A\n**Type:** RFC\n**Status:** Draft\n**Bad line\r",
        "# LLP 1000: A\n**Type:** RFC\n**Status:** Draft\n## Properties\n| Id | Statement | Check | Status |\n|---|---|---|---|\n| `1000/a` | S | `cargo test -p x` | holds |\r",
        "# LLP 1000: A\n**Type:** RFC\n**Status:** Draft\n## Properties\n| Id | Statement | Check | Status |\r",
    ] {
        cases.push(vec![("llp/1000-a.rfc.md".into(), text.into())]);
    }
    // The converse check reads the line from the first file of that name,
    // even when that file's document was refused.
    cases.push(vec![
        ("llp/1000-a.rfc.md".into(), "bad\n\n\n\n\n**Supersedes:** LLP 2000\n".into()),
        ("llp/1000-a.rfc.md".into(), format!("{head}**Supersedes:** LLP 2000\n")),
    ]);
    cases.push(vec![
        ("llp/1000-a.rfc.md".into(), format!("{head}**Supersedes:** LLP 2000\n")),
        ("llp/1000-a.rfc.md".into(), format!("{head}\n\n**Supersedes:** LLP 3000\n**Superseded by:** LLP 4000\n")),
        ("llp/3000-c.rfc.md".into(), "# LLP 3000: C\n**Type:** RFC\n**Status:** Draft\n".into()),
    ]);
    for files in cases {
        let rec = Record::parse(&files);
        let index = by_number(&rec);
        // kmutate on lib.lsrk: Record::get, as the index of the document.
        for number in ["1000", "2000", "1177", "0000", "9999", "", "1000 "] {
            let at = rec.get(number).map(|d| rec.documents.iter().position(|x| std::ptr::eq(x, d)).unwrap());
            println!("{}", json!(["trace", {"files": {}, "ops": [[100, [index, number]]]}, at]));
        }
        println!(
            "{}",
            json!([1,files,{"documents":documents(&rec.documents),"problems":problems(&rec),"index":index}])
        );
    }
    for text in ["vendor/taffy/", "Cargo.toml"] {
        let p = Pattern {
            text: text.into(),
            line: 1,
        };
        let c = Copy {
            path: text.into(),
            from: String::new(),
            oracle: String::new(),
            check: String::new(),
            gate: false,
            file: String::new(),
        };
        for path in [
            "vendor/taffy",
            "vendor/taffy/src/lib.rs",
            "vendor/taffyx",
            "vendor",
            "",
            "Cargo.toml",
            "Cargo.toml/x",
        ] {
            println!(
                "{}",
                json!([
                    "pattern",
                    [text, path],
                    [p.is_dir(), p.contains(path), p.within(path), c.touches(path)]
                ])
            );
        }
    }
}
