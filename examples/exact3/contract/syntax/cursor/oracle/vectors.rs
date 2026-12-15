use contract_syntax::{CstChild, CstNode, lex_cst, parse_cst};
use std::io::Write;
fn word(buf: &mut Vec<u8>, n: usize) {
    buf.extend(u32::try_from(n).unwrap().to_le_bytes());
}
fn node(n: &CstNode, out: &mut Vec<u8>, parent: u32, idx: &mut u32) {
    let id = *idx;
    *idx += 1;
    for x in [
        n.kind as usize,
        n.start,
        n.end,
        parent as usize,
        n.node_count(),
        n.token_count(),
        n.is_balanced() as usize,
        n.address.len(),
    ] {
        word(out, x);
    }
    out.extend(n.address.as_bytes());
    assert_eq!(n.text().len(), n.end - n.start);
    for c in &n.children {
        if let CstChild::Node(child) = c {
            node(child, out, id, idx);
        }
    }
}
fn record(s: &str, out: &mut impl Write) {
    // All expected values come from the public, unchanged crate.
    let tree = parse_cst(s);
    let leaves = lex_cst(s);
    let events = cs_capture::captured_events(s);
    assert_eq!(s, tree.text());
    assert_eq!(leaves.len(), tree.token_count());
    let mut row = vec![];
    for v in [s.len(), leaves.len(), events.len(), tree.node_count()] {
        word(&mut row, v);
    }
    row.extend(s.as_bytes());
    for ev in events {
        for u in ev {
            row.extend(u.to_le_bytes());
        }
    }
    for t in leaves {
        assert_eq!(t.text, &s[t.start..t.end]);
        for x in [
            t.kind as usize,
            t.start,
            t.end,
            t.line as usize,
            t.col as usize,
        ] {
            word(&mut row, x);
        }
    }
    node(&tree, &mut row, u32::MAX, &mut 0);
    for offset in [0, s.len() / 2, s.len(), s.len() + 1] {
        let address = tree
            .node_at(offset)
            .map(|n| n.address.as_str())
            .unwrap_or("");
        word(&mut row, offset);
        word(&mut row, address.len());
        row.extend(address.as_bytes());
    }
    let wrapped = match s.len() % 3 {
        0 => format!("if ready:\r\n{s}"),
        1 => s.to_string(),
        _ => "x\n".to_string(),
    };
    let slipped = if s.len() % 2 == 0 {
        "component App\n  view\n    text \"ok\"\n"
    } else {
        s
    };
    let report = contract_syntax::measure_edit_geometry(s, &wrapped, slipped);
    word(&mut row, wrapped.len());
    row.extend(wrapped.as_bytes());
    word(&mut row, contract_syntax::parse(slipped).is_ok() as usize);
    word(&mut row, report.wrap_diff_lines);
    word(&mut row, report.silent_reparent_on_slip as usize);
    word(&mut row, report.cst_roundtrip_exact as usize);
    out.write_all(&(row.len() as u32).to_le_bytes()).unwrap();
    out.write_all(&row).unwrap();
}
mod edited;
fn main() {
    edited::generate();
    let mut sink = std::fs::File::create("trees.bin").unwrap();
    let tests = include_str!(concat!(
        env!("RUST_TREE"),
        "/contract/syntax/tests/it/fmt.rs"
    ));
    let fixture = tests
        .split_once("assert_eq!(parse_cst(src).text()")
        .unwrap()
        .0
        .rsplit_once("let src = r##\"")
        .unwrap()
        .1
        .split_once("\"##;")
        .unwrap()
        .0;
    record(fixture, &mut sink);
    let samples = [
        "",
        " ",
        "x\nx\r\nx\n",
        "x\r\nx\r\n",
        "x\r",
        "[] [",
        "([x)]",
        "{//}",
        "(//)",
        "[//]",
        "[\"unclosed]",
        "}?\r\r -{🙂?//-// [}",
        " ( ( ] ",
        "(x)()",
        "{[({})]}",
        ")a(b{",
        "\u{feff}2px //\r\n",
        "α🙂",
        "a[0]\r\n",
        "x #abc + 1.0 \"y\" \x60z\x60 /-",
        "component C:\n  view:\n    text(\"a\")\n",
        "component C {\nview {}\n}",
        "type X = { a: string }\n",
        "fn foo(x: number) -> number = x+2\n",
        "(".repeat(18).leak(),
    ];
    for s in samples {
        record(s, &mut sink);
    }
    let alphabet = [
        "(", ")", "{", "}", "[", "]", "x", " ", "\n", "//foo\n", "/-", "0", "🙂", ":", "1px",
    ];
    let mut seed = 0x5ca1eu32;
    for _ in 0..96 {
        let mut s = String::new();
        for _ in 0..(seed % 23) + 1 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push_str(alphabet[(seed >> 8) as usize % alphabet.len()]);
        }
        record(&s, &mut sink);
    }
    println!(
        "{} reference CST vectors (one test fixture and 96 seeded cases)",
        1 + samples.len() + 96
    );
    let mut f = std::fs::File::create("keywords.lsrk").unwrap();
    writeln!(f, "pub fn test_cs_cursor_reserved() -> bool:").unwrap();
    for s in contract_syntax::grammar_table::KEYWORDS.iter().chain(&[
        "and", "or", "not", "when", "in", "as", "if", "else", "case", "none", "some", "fn", "for",
        "match", "false", "true", "no", "",
    ]) {
        writeln!(
            f,
            "  if cs_is_reserved(b{s:?})!={}: return false",
            contract_syntax::is_reserved(s)
        )
        .unwrap();
    }
    writeln!(f, "  return true").unwrap();
}
